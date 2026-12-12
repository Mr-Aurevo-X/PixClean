/**
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (C) 2026 Mr-Aurevo-X
 * Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X
 */
/**
 * Tauri v2 bridge: recreates the old pywebview `window.pywebview.api`
 * on top of `invoke()` so app.js / hub-chrome.js / suite-boot.js /
 * support-crypto.js keep working unchanged. Must load before them.
 *
 * Also forwards native drag & drop (real file paths) to app.js through the
 * `pixclean:drop` / `pixclean:dragstate` DOM events.
 */
(function () {
  "use strict";
  const T = window.__TAURI__;
  if (!T || !T.core) return; // plain browser preview: no backend

  const invoke = T.core.invoke;
  const win = () => T.window.getCurrentWindow();
  const REPO = "Mr-Aurevo-X/PixClean";
  const RELEASES = `https://github.com/${REPO}/releases/latest`;

  const call = (cmd, args) => invoke(cmd, args || {}).catch((e) => ({ ok: false, error: String(e) }));
  const safe = async (fn) => {
    try { await fn(); return { ok: true }; } catch (e) { return { ok: false, error: String(e) }; }
  };

  const EDGE = {
    top: "North", bottom: "South", left: "West", right: "East",
    "top-left": "NorthWest", "top-right": "NorthEast",
    "bottom-left": "SouthWest", "bottom-right": "SouthEast",
  };

  function normVersion(raw) {
    const s = String(raw || "").trim().replace(/^v/i, "");
    const m = s.match(/^(\d+(?:\.\d+)*)/);
    return m ? m[1] : s;
  }
  function isNewer(remote, local) {
    const p = (v) => { const a = normVersion(v).split(".").map((x) => parseInt(x, 10) || 0); while (a.length < 3) a.push(0); return a; };
    const r = p(remote), l = p(local);
    for (let i = 0; i < Math.max(r.length, l.length); i++) {
      if ((r[i] || 0) !== (l[i] || 0)) return (r[i] || 0) > (l[i] || 0);
    }
    return false;
  }

  /** GitHub "latest release" check (read-only; never downloads). */
  async function checkForUpdate() {
    const prefs = await call("get_update_prefs");
    const ver = await call("get_version");
    const local = normVersion((ver && ver.version) || "0.0.0");
    const meta = {
      autoUpdate: false,
      checkUpdates: !!prefs.checkGithubUpdates,
      checkGithubUpdates: !!prefs.checkGithubUpdates,
      mode: "installer",
      gitClone: false,
      repo: REPO,
    };
    if (!prefs.checkGithubUpdates) {
      return Object.assign({ ok: true, updateAvailable: false, local, remote: null, error: null,
        reason: "check_disabled", htmlUrl: RELEASES }, meta);
    }
    let res;
    try {
      res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28" },
      });
    } catch (e) {
      return Object.assign({ ok: false, updateAvailable: false, local, remote: null, error: String(e) }, meta);
    }
    if (res.status === 404) {
      return Object.assign({ ok: true, updateAvailable: false, local, remote: null, error: null, reason: "no_releases" }, meta);
    }
    if (!res.ok) {
      return Object.assign({ ok: false, updateAvailable: false, local, remote: null, error: `HTTP ${res.status}` }, meta);
    }
    const release = await res.json();
    const tag = String(release.tag_name || release.name || "").trim();
    const remote = normVersion(tag);
    const assets = Array.isArray(release.assets) ? release.assets : [];
    const asset = assets.find((a) => /setup\.exe$/i.test(a.name || "")) ||
      assets.find((a) => /\.exe$/i.test(a.name || "")) || null;
    let available = !!(remote && isNewer(remote, local));
    if (prefs.skipVersion && normVersion(prefs.skipVersion) === remote) available = false;
    return Object.assign({
      ok: true,
      updateAvailable: available,
      local,
      remote: remote || null,
      tag: tag || null,
      name: release.name,
      body: String(release.body || "").slice(0, 2000),
      htmlUrl: release.html_url || RELEASES,
      assetName: asset ? asset.name : null,
      assetUrl: asset ? asset.browser_download_url : null,
      error: null,
    }, meta);
  }

  const api = {
    // window chrome (hub-chrome.js)
    window_minimize: () => safe(() => win().minimize()),
    window_toggle_maximize: () => safe(() => win().toggleMaximize()),
    window_close: () => safe(() => win().close()),
    window_start_drag: () => safe(() => win().startDragging()),
    // A maximised window is not resized by its edges (they are hidden then).
    window_start_resize: (edge) =>
      safe(async () => {
        if (await win().isMaximized()) return;
        await win().startResizeDragging(EDGE[edge] || "East");
      }),
    // No pointer-driven SetWindowPos here: returning ok:false makes
    // hub-chrome.js fall back to native resize dragging.
    get_window_bounds: async () => ({ ok: false }),
    set_window_bounds: async () => ({ ok: false }),

    // suite settings
    get_suite_settings: () => call("get_suite_settings"),
    get_suite_accent: async () => { const s = await call("get_suite_settings"); return { ok: true, accent: s.accent }; },
    get_suite_language: async () => { const s = await call("get_suite_settings"); return { ok: true, language: s.language }; },
    get_suite_theme: async () => { const s = await call("get_suite_settings"); return { ok: true, theme: s.theme }; },
    set_suite_language: (lang) => call("set_suite_language", { lang }),

    // version / updates
    get_version: () => call("get_version"),
    get_update_prefs: () => call("get_update_prefs"),
    set_update_check_pref: (enabled) => call("set_check_updates", { enabled: !!enabled }),
    set_check_updates: (enabled) => call("set_check_updates", { enabled: !!enabled }),
    set_auto_update: (enabled) => call("set_auto_update", { enabled: !!enabled }),
    dismiss_update: (version) => call("dismiss_update", { version: version || "" }),
    check_for_update: () => checkForUpdate().catch((e) => ({ ok: false, updateAvailable: false, error: String(e) })),
    apply_update: async () => ({
      ok: false, applied: false, error: "in_app_update_disabled",
      message: "Install from GitHub Releases in your browser.",
      repoUrl: RELEASES, htmlUrl: RELEASES,
    }),
    open_release_page: (url) => call("open_release_page", { url: url || "" }),
    get_about_local_paths: () => call("get_about_local_paths"),

    // support
    open_support_url: (kind) => call("open_support_url", { kind: kind || "" }),
    list_crypto_donations: () => call("list_crypto_donations"),
    copy_crypto_address: (assetId) => call("copy_crypto_address", { assetId: assetId || "" }),
    copy_text: (text) => call("copy_text", { text: String(text == null ? "" : text) }),

    // core
    pick_images: () => call("pick_images"),
    analyze_paths: (paths) => call("analyze_paths", { paths: paths || [] }),
    // HTML5 drops are intercepted by the native window; kept for API parity.
    add_dropped: async (name) => ({ ok: false, error: "use_native_drop", name }),
    read_metadata: (path) => call("read_metadata", { path: path || "" }),
    save_with_edits: (path, edits) => call("save_with_edits", { path: path || "", edits: edits || {} }),
    strip: (paths) => call("strip", { paths: paths || [] }),
    reveal: (path) => call("reveal", { path: path || "" }),
    clear_temp: () => call("clear_temp"),
  };

  window.pywebview = window.pywebview || {};
  window.pywebview.api = api;
  window.pywebview.platform = "tauri";

  const fire = () => window.dispatchEvent(new Event("pywebviewready"));
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", fire, { once: true });
  else setTimeout(fire, 0);

  // Native drag & drop → real paths.
  try {
    T.webview.getCurrentWebview().onDragDropEvent((ev) => {
      const p = ev.payload || {};
      if (p.type === "enter" || p.type === "over") {
        window.dispatchEvent(new CustomEvent("pixclean:dragstate", { detail: { active: true } }));
      } else if (p.type === "leave") {
        window.dispatchEvent(new CustomEvent("pixclean:dragstate", { detail: { active: false } }));
      } else if (p.type === "drop") {
        window.dispatchEvent(new CustomEvent("pixclean:dragstate", { detail: { active: false } }));
        window.dispatchEvent(new CustomEvent("pixclean:drop", { detail: { paths: p.paths || [] } }));
      }
    });
  } catch (_) {}
})();
