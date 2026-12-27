// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X

//! PixClean — Tauri host. Commands mirror the old pywebview `Api` class
//! (see `ui/tauri-bridge.js`), and return `{ ok, … }` objects, never errors.

#[doc(hidden)]
pub mod containers;
#[doc(hidden)]
pub mod meta;

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value as Json};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const RELEASE_REPO: &str = "Mr-Aurevo-X/PixClean";
const APP_SLUG: &str = "pixclean";
/// Origin of this build, shown in the About box. Forks should change it (TRADEMARK.md).
const BUILD_ORIGIN: &str = "mr-aurevo-x/pixclean";
const DEFAULT_ACCENT: &str = "#14b8a6";
const CRYPTO_JSON: &str = include_str!("../resources/crypto_donations.json");

// ------------------------------------------------------------ settings ---

fn suite_dir() -> PathBuf {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData").join("Local"))
        })
        .unwrap_or_default();
    local.join("Mr-Aurevo-X")
}

fn user_settings_path() -> PathBuf {
    suite_dir().join("user-settings.json")
}

fn app_settings_path() -> PathBuf {
    suite_dir().join(format!("{APP_SLUG}-settings.json"))
}

fn read_json(path: &Path) -> Map<String, Json> {
    read_json_strict(path).unwrap_or_default()
}

/// Missing or empty file: no setting yet. Anything else that is not a JSON object is an error.
fn read_json_strict(path: &Path) -> Result<Map<String, Json>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(e.to_string()),
    };
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(text) {
        Ok(Json::Object(map)) => Ok(map),
        Ok(_) => Err("not a JSON object".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// A file that cannot be read is left as it is: user-settings.json is shared by the Mr-Aurevo-X apps,
/// and writing `patch` alone would erase the settings of the others.
fn merge_json(path: &Path, patch: Map<String, Json>) -> Result<Map<String, Json>, String> {
    write_over(path, read_json_strict(path)?, patch)
}

fn write_over(
    path: &Path,
    mut cur: Map<String, Json>,
    patch: Map<String, Json>,
) -> Result<Map<String, Json>, String> {
    cur.extend(patch);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text =
        serde_json::to_string_pretty(&Json::Object(cur.clone())).map_err(|e| e.to_string())? + "\n";
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(cur)
}

fn suite_str(key: &str) -> Option<String> {
    read_json(&user_settings_path())
        .get(key)
        .and_then(Json::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn valid_hex(s: &str) -> bool {
    s.starts_with('#') && (s.len() == 4 || s.len() == 7)
}

fn suite_accent() -> String {
    if let Ok(env) = std::env::var("MRAUREVOX_ACCENT") {
        if valid_hex(env.trim()) {
            return env.trim().to_string();
        }
    }
    suite_str("accent")
        .filter(|s| valid_hex(s))
        .unwrap_or_else(|| DEFAULT_ACCENT.into())
}

fn suite_language() -> String {
    let env = std::env::var("MRAUREVOX_LANG")
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if env == "fr" || env == "en" {
        return env;
    }
    match suite_str("language").map(|s| s.to_lowercase()) {
        Some(l) if l == "en" || l == "fr" => l,
        _ => "fr".into(),
    }
}

fn suite_theme() -> String {
    match suite_str("theme").map(|s| s.to_lowercase()) {
        Some(t) if t == "dark" || t == "light" => t,
        _ => "dark".into(),
    }
}

fn update_check_enabled() -> bool {
    match read_json(&user_settings_path()).get("checkGithubUpdates") {
        Some(v) => v.as_bool().unwrap_or(true),
        None => {
            // Legacy per-app opt-out, migrated once (as updater.py).
            if read_json(&app_settings_path()).get("checkUpdates") == Some(&Json::Bool(false)) {
                let _ = merge_json(
                    &user_settings_path(),
                    obj(json!({ "checkGithubUpdates": false })),
                );
                false
            } else {
                true
            }
        }
    }
}

fn obj(v: Json) -> Map<String, Json> {
    v.as_object().cloned().unwrap_or_default()
}

#[tauri::command]
fn get_suite_settings() -> Json {
    json!({ "ok": true, "accent": suite_accent(), "language": suite_language(), "theme": suite_theme() })
}

#[tauri::command]
fn set_suite_language(lang: Option<String>) -> Json {
    let key = if lang.unwrap_or_default().trim().eq_ignore_ascii_case("en") {
        "en"
    } else {
        "fr"
    };
    match merge_json(&user_settings_path(), obj(json!({ "language": key }))) {
        Ok(_) => json!({ "ok": true, "language": key }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn set_check_updates(enabled: Option<bool>) -> Json {
    let enabled = enabled.unwrap_or(true);
    match merge_json(
        &user_settings_path(),
        obj(json!({ "checkGithubUpdates": enabled })),
    ) {
        Ok(_) => json!({
            "ok": true,
            "checkGithubUpdates": enabled,
            "checkUpdates": enabled,
            "path": user_settings_path().to_string_lossy(),
        }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn get_update_prefs() -> Json {
    let enabled = update_check_enabled();
    let skip = read_json(&app_settings_path())
        .get("skipVersion")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string();
    json!({
        "ok": true,
        "checkGithubUpdates": enabled,
        "checkUpdates": enabled,
        "autoUpdate": false,
        "skipVersion": skip,
        "repo": RELEASE_REPO,
        "repoUrl": format!("https://github.com/{RELEASE_REPO}"),
    })
}

#[tauri::command]
fn dismiss_update(version: Option<String>) -> Json {
    let v = version
        .unwrap_or_default()
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    if !v.is_empty() {
        // PixClean's own file: a damaged one is simply written again.
        let path = app_settings_path();
        let _ = write_over(&path, read_json(&path), obj(json!({ "skipVersion": v })));
    }
    json!({ "ok": true, "skipVersion": if v.is_empty() { Json::Null } else { json!(v) } })
}

#[tauri::command]
fn get_version(app: tauri::AppHandle) -> Json {
    json!({
        "ok": true,
        "version": app.package_info().version.to_string(),
        "repo": RELEASE_REPO,
        "origin": BUILD_ORIGIN,
    })
}

#[tauri::command]
fn get_about_local_paths(app: tauri::AppHandle) -> Json {
    let mut paths = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        paths.push(json!({
            "id": "app",
            "label": "Installation (dossier de l’exe)",
            "labelEn": "Install (exe folder)",
            "path": dir.to_string_lossy(),
            "hint": "Désinstaller via Paramètres Windows › Applications (ou uninstall.exe dans ce dossier).",
            "hintEn": "Uninstall via Windows Settings › Apps (or uninstall.exe in this folder).",
        }));
    }
    paths.push(json!({
        "id": "settings",
        "label": "Préférences PixClean",
        "labelEn": "PixClean prefs",
        "path": app_settings_path().to_string_lossy(),
        "hint": "Fichier app (skipVersion…) — safe à supprimer.",
        "hintEn": "App file (skipVersion…) — safe to delete.",
    }));
    paths.push(json!({
        "id": "shared",
        "label": "Préférences partagées (accent, langue, vérif. maj)",
        "labelEn": "Shared prefs (accent, language, update check)",
        "path": user_settings_path().to_string_lossy(),
        "hint": "user-settings.json partagé (checkGithubUpdates) — à garder si d’autres apps restent.",
        "hintEn": "Shared user-settings.json (checkGithubUpdates) — keep if other apps remain.",
    }));
    if let Ok(dir) = app.path().app_local_data_dir() {
        paths.push(json!({
            "id": "webview",
            "label": "Cache du moteur WebView2",
            "labelEn": "WebView2 engine cache",
            "path": dir.to_string_lossy(),
            "hint": "Recréé au prochain lancement — peut être supprimé après la désinstallation.",
            "hintEn": "Recreated at next start — can be deleted after uninstalling.",
        }));
    }
    let legacy = suite_dir().join("PixClean-tmp");
    if legacy.is_dir() {
        paths.push(json!({
            "id": "legacy-tmp",
            "label": "Ancien dossier temporaire (version 2.0.2 et antérieures)",
            "labelEn": "Old temporary folder (version 2.0.2 and older)",
            "path": legacy.to_string_lossy(),
            "hint": "Copies d'images déposées dans les anciennes versions — peut être supprimé.",
            "hintEn": "Copies of images dropped in old versions — can be deleted.",
        }));
    }
    json!({ "ok": true, "paths": paths })
}

// ------------------------------------------------------- links / clipboard ---

/// Owners accepted for a release page. The repositories are moving from Mr-Aurevo-X to MrAurevo:
/// GitHub redirects the old address, and `html_url` then names the new owner. Exact names only,
/// compared in lower case.
const RELEASE_OWNERS: [&str; 2] = ["mr-aurevo-x", "mraurevo"];

fn allowed_release_url(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("https://") else {
        return false;
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_lowercase();
    let org = path.split('/').next().unwrap_or("").to_lowercase();
    (host == "github.com" || host == "www.github.com")
        && RELEASE_OWNERS.contains(&org.as_str())
        && path.to_lowercase().contains("/releases")
        && !raw
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '\\')
}

#[tauri::command]
fn open_release_page(app: tauri::AppHandle, url: Option<String>) -> Json {
    let raw = url.unwrap_or_default().trim().to_string();
    let raw = if raw.is_empty() {
        format!("https://github.com/{RELEASE_REPO}/releases/latest")
    } else {
        raw
    };
    if !allowed_release_url(&raw) {
        return json!({ "ok": false, "error": "release URL rejected" });
    }
    match app.opener().open_url(&raw, None::<&str>) {
        Ok(()) => json!({ "ok": true, "url": raw }),
        Err(e) => json!({ "ok": false, "error": e.to_string(), "url": raw }),
    }
}

#[tauri::command]
fn open_support_url(app: tauri::AppHandle, kind: Option<String>) -> Json {
    let key = kind.unwrap_or_default().trim().to_lowercase();
    let url = match key.as_str() {
        "discord" => "https://discord.com/users/406891052516114442",
        _ => return json!({ "ok": false, "error": format!("unknown support kind: {key:?}") }),
    };
    match app.opener().open_url(url, None::<&str>) {
        Ok(()) => json!({ "ok": true, "kind": key, "url": url }),
        Err(e) => json!({ "ok": false, "error": e.to_string(), "url": url }),
    }
}

fn copy_to_clipboard(text: &str) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_text(text.to_string()))
        .map_err(|e| e.to_string())
}

fn crypto_assets() -> Vec<Json> {
    let data: Json =
        serde_json::from_str(CRYPTO_JSON.trim_start_matches('\u{feff}')).unwrap_or(Json::Null);
    let mut out = Vec::new();
    for row in data
        .get("assets")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        let g = |k: &str| {
            row.get(k)
                .and_then(Json::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let (id, addr) = (g("id").to_lowercase(), g("address"));
        if id.is_empty() || addr.is_empty() {
            continue;
        }
        let mut item = json!({ "id": id, "symbol": g("symbol"), "name": g("name"), "network": g("network"), "address": addr });
        if !g("note").is_empty() {
            item["note"] = json!(g("note"));
        }
        out.push(item);
    }
    out
}

#[tauri::command]
fn list_crypto_donations() -> Json {
    let assets = crypto_assets();
    json!({ "ok": true, "count": assets.len(), "assets": assets })
}

#[tauri::command]
fn copy_crypto_address(asset_id: Option<String>) -> Json {
    let key = asset_id.unwrap_or_default().trim().to_lowercase();
    if key.is_empty() {
        return json!({ "ok": false, "error": "missing asset id" });
    }
    let Some(row) = crypto_assets().into_iter().find(|r| r["id"] == json!(key)) else {
        return json!({ "ok": false, "error": format!("unknown asset: {key:?}") });
    };
    let address = row["address"].as_str().unwrap_or("").to_string();
    if let Err(e) = copy_to_clipboard(&address) {
        return json!({ "ok": false, "error": e, "asset": key });
    }
    let n = address.chars().count();
    let preview = if n > 16 {
        format!(
            "{}...{}",
            address.chars().take(8).collect::<String>(),
            address.chars().skip(n - 6).collect::<String>()
        )
    } else {
        address.clone()
    };
    json!({ "ok": true, "asset": key, "symbol": row["symbol"], "network": row["network"], "preview": preview })
}

// ---------------------------------------------------------------- core ---

#[tauri::command]
async fn pick_images(app: tauri::AppHandle) -> Json {
    let pictures = app.path().picture_dir().ok().filter(|p| p.is_dir());
    let all_files = if suite_str("language").as_deref() == Some("en") {
        "All files (*.*)"
    } else {
        "Tous les fichiers (*.*)"
    };
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("Images (*.jpg;*.jpeg;*.png;*.webp)", meta::SUPPORTED_EXT)
        .add_filter(all_files, &["*"]);
    if let Some(dir) = pictures.or_else(|| app.path().home_dir().ok()) {
        dialog = dialog.set_directory(dir);
    }
    let Some(files) = dialog.blocking_pick_files() else {
        return json!({ "ok": false, "error": "cancelled", "items": [] });
    };
    let paths: Vec<String> = files
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let items = tauri::async_runtime::spawn_blocking(move || meta::analyze_many(&paths))
        .await
        .unwrap_or_default();
    json!({ "ok": true, "items": items })
}

#[tauri::command]
async fn analyze_paths(paths: Option<Vec<String>>) -> Json {
    let paths = paths.unwrap_or_default();
    let items = tauri::async_runtime::spawn_blocking(move || meta::analyze_many(&paths))
        .await
        .unwrap_or_default();
    json!({ "ok": true, "items": items })
}

#[tauri::command]
async fn read_metadata(path: Option<String>) -> Json {
    let p = path.unwrap_or_default();
    let src = PathBuf::from(&p);
    if !src.is_file() {
        return json!({ "ok": false, "error": "not_found", "path": p });
    }
    tauri::async_runtime::spawn_blocking(move || {
        meta::read_metadata(&src).unwrap_or_else(|e| json!({ "ok": false, "error": e, "path": p }))
    })
    .await
    .unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() }))
}

#[tauri::command]
async fn save_with_edits(path: Option<String>, edits: Option<meta::Edits>) -> Json {
    let p = path.unwrap_or_default();
    let src = PathBuf::from(&p);
    if !src.is_file() {
        return json!({ "ok": false, "source": p, "error": "not_found" });
    }
    let edits = edits.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        meta::save_with_edits(&src, &edits)
            .unwrap_or_else(|e| json!({ "ok": false, "source": p, "error": e }))
    })
    .await
    .unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() }))
}

#[tauri::command]
async fn strip(paths: Option<Vec<String>>) -> Json {
    let paths = paths.unwrap_or_default();
    let results: Vec<Json> = tauri::async_runtime::spawn_blocking(move || {
        paths
            .iter()
            .map(|p| {
                let src = Path::new(p);
                if !src.is_file() {
                    return json!({ "ok": false, "source": p, "error": "not_found" });
                }
                meta::strip(src).unwrap_or_else(|e| json!({ "ok": false, "source": p, "error": e }))
            })
            .collect()
    })
    .await
    .unwrap_or_default();
    let cleaned = results.iter().filter(|r| r["ok"] == json!(true)).count();
    json!({ "ok": true, "results": results, "cleaned": cleaned })
}

#[tauri::command]
fn reveal(app: tauri::AppHandle, path: Option<String>) -> Json {
    let target = PathBuf::from(path.unwrap_or_default());
    if !target.exists() {
        return json!({ "ok": false, "error": "not_found" });
    }
    match app.opener().reveal_item_in_dir(&target) {
        Ok(()) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_suite_settings,
            set_suite_language,
            set_check_updates,
            get_update_prefs,
            dismiss_update,
            get_version,
            get_about_local_paths,
            open_release_page,
            open_support_url,
            list_crypto_donations,
            copy_crypto_address,
            pick_images,
            analyze_paths,
            read_metadata,
            save_with_edits,
            strip,
            reveal,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PixClean");
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod release_owner {
    use super::*;

    #[test]
    fn both_owners_are_accepted_and_nothing_else() {
        for ok in [
            "https://github.com/Mr-Aurevo-X/PixClean/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/PixClean/releases/tag/v9.0.0",
            "https://github.com/mraurevo/PixClean/releases/latest",
        ] {
            assert!(allowed_release_url(ok), "{ok}");
        }
        for bad in [
            "https://github.com/mraurevo-x/PixClean/releases/tag/v9.0.0",
            "https://github.com/mr-aurevo/PixClean/releases/tag/v9.0.0",
            "https://github.com/evil/MrAurevo/PixClean/releases/tag/v9.0.0",
            "https://github.com.evil.example/MrAurevo/PixClean/releases/tag/v9.0.0",
            "https://github.com@evil.example/MrAurevo/PixClean/releases/tag/v9.0.0",
            "http://github.com/MrAurevo/PixClean/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/PixClean",
            "",
        ] {
            assert!(!allowed_release_url(bad), "{bad}");
        }
    }
}
