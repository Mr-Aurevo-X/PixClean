// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X

//! Metadata analysis, preview, stripping and editing (port of host.py).

use std::io::Cursor;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use exif::{Context, Field, In, Rational, Tag, Value};
use serde_json::{json, Map, Value as Json};

use crate::containers::{self, Fmt, RawMeta};

pub const SUPPORTED_EXT: &[&str] = &["jpg", "jpeg", "png", "webp"];

// ------------------------------------------------------------ labels ---

const GROUP_EXIF: &str = "EXIF";
const GROUP_GPS: &str = "GPS";
const GROUP_XMP: &str = "XMP";
const GROUP_TEXT: &str = "TEXT";
const GROUP_ICC: &str = "ICC";

/// Group title, FR then EN.
fn group_title(group: &str) -> (&'static str, &'static str) {
    match group {
        GROUP_EXIF => ("EXIF", "EXIF"),
        GROUP_GPS => ("GPS", "GPS"),
        GROUP_XMP => ("XMP", "XMP"),
        GROUP_TEXT => ("Texte / commentaires", "Text / comments"),
        _ => ("ICC", "ICC"),
    }
}

/// Group description, FR then EN.
fn group_desc(group: &str) -> (&'static str, &'static str) {
    match group {
        GROUP_EXIF => (
            "Informations techniques inscrites par l'appareil ou le logiciel.",
            "Technical data written by the camera or the software.",
        ),
        GROUP_GPS => (
            "Localisation géographique de la prise de vue.",
            "Where the photo was taken.",
        ),
        GROUP_XMP => (
            "Métadonnées étendues (Adobe / IPTC) : titre, mots-clés, droits…",
            "Extended metadata (Adobe / IPTC): title, keywords, rights…",
        ),
        GROUP_TEXT => (
            "Champs texte libres intégrés dans le fichier.",
            "Free text fields stored in the file.",
        ),
        _ => (
            "Profil colorimétrique intégré à l'image.",
            "Colour profile embedded in the image.",
        ),
    }
}

/// Hint for a tag that has no entry in `tag_info`, FR then EN.
fn group_fallback(group: &str) -> (&'static str, &'static str) {
    match group {
        GROUP_EXIF => (
            "Donnée technique EXIF de l'appareil / du logiciel.",
            "Technical EXIF data from the camera or software.",
        ),
        GROUP_GPS => ("Donnée de localisation GPS.", "GPS location data."),
        GROUP_XMP => ("Métadonnée étendue XMP.", "Extended XMP metadata."),
        GROUP_TEXT => (
            "Champ texte intégré dans le fichier.",
            "Text field stored in the file.",
        ),
        GROUP_ICC => (
            "Information de profil colorimétrique.",
            "Colour profile information.",
        ),
        _ => (
            "Métadonnée intégrée au fichier.",
            "Metadata stored in the file.",
        ),
    }
}

/// Label and one-line explanation: FR label, FR hint, EN label, EN hint
/// (same table as host.py, plus the kamadak-exif spellings of a few tags).
type TagInfo = (&'static str, &'static str, &'static str, &'static str);

fn tag_info(key: &str) -> Option<TagInfo> {
    Some(match key {
        "Artist" => (
            "Auteur / Artiste",
            "Personne créditée comme auteur de l'image.",
            "Author / Artist",
            "Person credited as the author of the image.",
        ),
        "Copyright" => (
            "Copyright",
            "Mention de droits d'auteur sur l'image.",
            "Copyright",
            "Copyright notice of the image.",
        ),
        "ImageDescription" => (
            "Description",
            "Légende ou description de l'image.",
            "Description",
            "Caption or description of the image.",
        ),
        "Software" => (
            "Logiciel",
            "Appareil ou logiciel ayant produit / édité l'image.",
            "Software",
            "Camera or software that produced or edited the image.",
        ),
        "DateTime" => (
            "Date de modification",
            "Date/heure de dernière modification du fichier.",
            "Date modified",
            "Date and time the file was last changed.",
        ),
        "DateTimeOriginal" => (
            "Date de prise de vue",
            "Date/heure à laquelle la photo a été prise.",
            "Date taken",
            "Date and time the photo was taken.",
        ),
        "DateTimeDigitized" => (
            "Date de numérisation",
            "Date/heure de numérisation de l'image.",
            "Date digitized",
            "Date and time the image was digitized.",
        ),
        "Make" => (
            "Marque de l'appareil",
            "Fabricant de l'appareil photo.",
            "Camera make",
            "Maker of the camera.",
        ),
        "Model" => (
            "Modèle de l'appareil",
            "Modèle de l'appareil photo.",
            "Camera model",
            "Model of the camera.",
        ),
        "LensModel" => (
            "Objectif",
            "Modèle de l'objectif utilisé.",
            "Lens",
            "Model of the lens used.",
        ),
        "HostComputer" => (
            "Ordinateur",
            "Machine ayant traité l'image.",
            "Computer",
            "Computer that processed the image.",
        ),
        "Orientation" => (
            "Orientation",
            "Sens dans lequel l'image doit être affichée.",
            "Orientation",
            "Which way up the image should be shown.",
        ),
        "ExposureTime" => (
            "Temps d'exposition",
            "Durée d'ouverture de l'obturateur.",
            "Exposure time",
            "How long the shutter was open.",
        ),
        "FNumber" => (
            "Ouverture (f/)",
            "Ouverture du diaphragme.",
            "Aperture (f/)",
            "Aperture of the lens.",
        ),
        "ISOSpeedRatings" | "PhotographicSensitivity" => (
            "Sensibilité ISO",
            "Sensibilité du capteur.",
            "ISO sensitivity",
            "Sensitivity of the sensor.",
        ),
        "FocalLength" => (
            "Distance focale",
            "Focale de l'objectif (en mm).",
            "Focal length",
            "Focal length of the lens (mm).",
        ),
        "FocalLengthIn35mmFilm" => (
            "Focale équiv. 35 mm",
            "Focale ramenée au format 35 mm.",
            "35 mm equiv. focal length",
            "Focal length converted to the 35 mm format.",
        ),
        "Flash" => (
            "Flash",
            "État du flash lors de la prise de vue.",
            "Flash",
            "Flash state when the photo was taken.",
        ),
        "ExposureProgram" => (
            "Programme d'exposition",
            "Mode d'exposition de l'appareil.",
            "Exposure program",
            "Exposure mode of the camera.",
        ),
        "MeteringMode" => (
            "Mesure de lumière",
            "Méthode de mesure de la lumière.",
            "Metering mode",
            "How the light was measured.",
        ),
        "WhiteBalance" => (
            "Balance des blancs",
            "Réglage de la balance des blancs.",
            "White balance",
            "White balance setting.",
        ),
        "ExposureBiasValue" => (
            "Correction d'expo.",
            "Correction d'exposition appliquée.",
            "Exposure bias",
            "Exposure compensation applied.",
        ),
        "XResolution" => (
            "Résolution X",
            "Densité de points horizontale.",
            "X resolution",
            "Horizontal dot density.",
        ),
        "YResolution" => (
            "Résolution Y",
            "Densité de points verticale.",
            "Y resolution",
            "Vertical dot density.",
        ),
        "ResolutionUnit" => (
            "Unité de résolution",
            "Unité des résolutions (pouce/cm).",
            "Resolution unit",
            "Unit of the resolutions (inch/cm).",
        ),
        "ColorSpace" => (
            "Espace colorimétrique",
            "Espace de couleurs de l'image.",
            "Colour space",
            "Colour space of the image.",
        ),
        "ExifImageWidth" | "PixelXDimension" => (
            "Largeur (EXIF)",
            "Largeur en pixels notée dans l'EXIF.",
            "Width (EXIF)",
            "Width in pixels recorded in the EXIF.",
        ),
        "ExifImageHeight" | "PixelYDimension" => (
            "Hauteur (EXIF)",
            "Hauteur en pixels notée dans l'EXIF.",
            "Height (EXIF)",
            "Height in pixels recorded in the EXIF.",
        ),
        "YCbCrPositioning" => (
            "Positionnement YCbCr",
            "Détail technique d'encodage des couleurs.",
            "YCbCr positioning",
            "Technical detail of the colour encoding.",
        ),
        "Latitude" => (
            "Latitude",
            "Coordonnée nord/sud de la prise de vue.",
            "Latitude",
            "North/south coordinate of the shot.",
        ),
        "Longitude" => (
            "Longitude",
            "Coordonnée est/ouest de la prise de vue.",
            "Longitude",
            "East/west coordinate of the shot.",
        ),
        "Altitude" => (
            "Altitude",
            "Altitude de la prise de vue.",
            "Altitude",
            "Altitude of the shot.",
        ),
        "GPSVersionID" => (
            "Version GPS",
            "Version du format des données GPS.",
            "GPS version",
            "Version of the GPS data format.",
        ),
        "GPSLatitudeRef" => (
            "Réf. latitude",
            "Hémisphère nord (N) ou sud (S).",
            "Latitude ref.",
            "Northern (N) or southern (S) hemisphere.",
        ),
        "GPSLongitudeRef" => (
            "Réf. longitude",
            "Est (E) ou ouest (W).",
            "Longitude ref.",
            "East (E) or west (W).",
        ),
        "GPSAltitudeRef" => (
            "Réf. altitude",
            "Référence d'altitude (niveau de la mer).",
            "Altitude ref.",
            "Altitude reference (sea level).",
        ),
        "GPSTimeStamp" => (
            "Heure GPS (UTC)",
            "Heure UTC fournie par le GPS.",
            "GPS time (UTC)",
            "UTC time given by the GPS.",
        ),
        "GPSDateStamp" => (
            "Date GPS (UTC)",
            "Date UTC fournie par le GPS.",
            "GPS date (UTC)",
            "UTC date given by the GPS.",
        ),
        "GPSProcessingMethod" => (
            "Méthode GPS",
            "Méthode de localisation utilisée.",
            "GPS method",
            "Positioning method used.",
        ),
        "XMP" => (
            "XMP",
            "Métadonnées étendues (droits, mots-clés, titre…).",
            "XMP",
            "Extended metadata (rights, keywords, title…).",
        ),
        "icc_profile" => (
            "Profil ICC",
            "Profil de couleurs intégré à l'image.",
            "ICC profile",
            "Colour profile embedded in the image.",
        ),
        "Comment" => (
            "Commentaire",
            "Commentaire texte intégré au fichier.",
            "Comment",
            "Text comment stored in the file.",
        ),
        "IPTC / Photoshop" => (
            "IPTC / Photoshop",
            "Bloc IPTC (légende, auteur, mots-clés, lieu…).",
            "IPTC / Photoshop",
            "IPTC block (caption, author, keywords, place…).",
        ),
        "MPF" => (
            "MPF (images secondaires)",
            "Images supplémentaires (aperçus, vues multiples) dans le fichier.",
            "MPF (secondary images)",
            "Extra images (previews, multiple views) stored in the file.",
        ),
        "JFIF thumbnail" => (
            "Miniature JFIF",
            "Petite copie de l'image dans l'en-tête JFIF.",
            "JFIF thumbnail",
            "Small copy of the image in the JFIF header.",
        ),
        "Trailer" => (
            "Données après la fin d'image",
            "Octets ajoutés après la fin de l'image (souvent une autre image ou des données d'appli).",
            "Data after end of image",
            "Bytes appended after the image (often another image or app data).",
        ),
        _ => return None,
    })
}

/// Value shown for a block that is present but has no readable text.
const PRESENT: (&str, &str) = ("présent", "present");

fn entry(key: &str, value: String, group: &str) -> Json {
    entry_v(key, value.clone(), value, group)
}

fn entry_v(key: &str, value: String, value_en: String, group: &str) -> Json {
    let (label, hint, label_en, hint_en) = match tag_info(key) {
        Some(t) => t,
        None => {
            let (h, he) = group_fallback(group);
            (key, h, key, he)
        }
    };
    json!({
        "key": key,
        "value": value,
        "valueEn": value_en,
        "label": label,
        "hint": hint,
        "labelEn": label_en,
        "hintEn": hint_en,
    })
}

fn present(key: &str, group: &str) -> Json {
    entry_v(key, PRESENT.0.into(), PRESENT.1.into(), group)
}

// ------------------------------------------------------------- helpers ---

/// Collapse whitespace, drop NULs, cap the length (as `_fmt_value`).
fn tidy(s: &str, limit: usize) -> String {
    let out = s
        .replace('\0', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if out.chars().count() > limit {
        let mut t: String = out.chars().take(limit - 1).collect();
        t.push('…');
        t
    } else {
        out
    }
}

fn is_pointer(tag: Tag) -> bool {
    matches!(
        tag,
        Tag::ExifIFDPointer
            | Tag::GPSInfoIFDPointer
            | Tag::InteropIFDPointer
            | Tag::JPEGInterchangeFormat
            | Tag::JPEGInterchangeFormatLength
    )
}

fn tag_name(tag: Tag) -> String {
    let s = tag.to_string();
    if s.starts_with("Tag(") {
        format!("0x{:04X}", tag.number())
    } else {
        s
    }
}

fn field_text(f: &Field, exif: &exif::Exif) -> String {
    match &f.value {
        Value::Ascii(parts) => parts
            .iter()
            .map(|p| {
                String::from_utf8_lossy(p)
                    .trim_matches('\0')
                    .trim()
                    .to_string()
            })
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        Value::Undefined(bytes, _)
            if f.tag == Tag::UserComment || f.tag == Tag::GPSProcessingMethod =>
        {
            let b = if bytes.len() >= 8 {
                &bytes[8..]
            } else {
                &bytes[..]
            };
            String::from_utf8_lossy(b)
                .trim_matches('\0')
                .trim()
                .to_string()
        }
        // Raw number, as the Python app showed it (1 = normal, 6 = 90° CW…).
        _ if f.tag == Tag::Orientation => f
            .value
            .get_uint(0)
            .map(|o| o.to_string())
            .unwrap_or_default(),
        _ => f.display_value().with_unit(exif).to_string(),
    }
}

fn ascii_field(exif: Option<&exif::Exif>, tag: Tag, ifd: In) -> String {
    let Some(exif) = exif else {
        return String::new();
    };
    match exif.get_field(tag, ifd).map(|f| &f.value) {
        Some(Value::Ascii(parts)) => parts
            .first()
            .map(|p| {
                String::from_utf8_lossy(p)
                    .trim_matches('\0')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn rational(v: &Rational) -> f64 {
    if v.denom == 0 {
        0.0
    } else {
        v.num as f64 / v.denom as f64
    }
}

fn dms_to_deg(exif: &exif::Exif, val: Tag, refr: Tag) -> Option<f64> {
    let f = exif.get_field(val, In::PRIMARY)?;
    let Value::Rational(r) = &f.value else {
        return None;
    };
    if r.len() < 3 {
        return None;
    }
    let mut deg = rational(&r[0]) + rational(&r[1]) / 60.0 + rational(&r[2]) / 3600.0;
    let reference = ascii_field(Some(exif), refr, In::PRIMARY).to_uppercase();
    if reference == "S" || reference == "W" {
        deg = -deg;
    }
    Some((deg * 1e6).round() / 1e6)
}

fn parse_exif(raw: &RawMeta) -> Option<exif::Exif> {
    let data = raw.exif.as_ref()?;
    let mut r = exif::Reader::new();
    r.continue_on_error(true);
    match r.read_raw(data.clone()) {
        Ok(e) => Some(e),
        Err(exif::Error::PartialResult(p)) => Some(p.into_inner().0),
        Err(_) => None,
    }
}

/// Image orientation (1–8), 1 when absent.
fn orientation(exif: Option<&exif::Exif>) -> u32 {
    exif.and_then(|e| e.get_field(Tag::Orientation, In::PRIMARY))
        .and_then(|f| f.value.get_uint(0))
        .filter(|o| (1..=8).contains(o))
        .unwrap_or(1)
}

/// Identifying EXIF fields: everything except structure pointers, the
/// thumbnail IFD and Orientation (kept on purpose after cleaning).
fn exif_fields(exif: &exif::Exif) -> impl Iterator<Item = &Field> {
    exif.fields()
        .filter(|f| f.ifd_num == In::PRIMARY && !is_pointer(f.tag) && f.tag != Tag::Orientation)
}

// ------------------------------------------------------------ loading ---

pub struct Loaded {
    pub fmt: Fmt,
    pub data: Vec<u8>,
    pub raw: RawMeta,
    pub exif: Option<exif::Exif>,
}

pub fn load(path: &Path) -> Result<Loaded, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let fmt = containers::detect(&data).ok_or_else(|| "unsupported".to_string())?;
    let raw = containers::read_meta(fmt, &data)?;
    let exif = parse_exif(&raw);
    Ok(Loaded {
        fmt,
        data,
        raw,
        exif,
    })
}

/// Same keys as host.py `_meta_report`.
pub fn report(l: &Loaded) -> Map<String, Json> {
    let mut exif_count = 0usize;
    let mut has_gps = false;
    if let Some(e) = &l.exif {
        for f in exif_fields(e) {
            exif_count += 1;
            if f.tag.context() == Context::Gps {
                has_gps = true;
            }
        }
    }
    let has_xmp = l.raw.xmp.is_some();
    let text_count = l.raw.texts.len() + l.raw.other.len();
    let has_text = text_count > 0;
    let has_exif = exif_count > 0;
    let mut m = Map::new();
    m.insert("hasExif".into(), json!(has_exif));
    m.insert("hasGps".into(), json!(has_gps));
    m.insert("hasXmp".into(), json!(has_xmp));
    m.insert("hasIcc".into(), json!(l.raw.icc));
    m.insert("hasText".into(), json!(has_text));
    m.insert("exifCount".into(), json!(exif_count));
    m.insert(
        "metaCount".into(),
        json!(exif_count + usize::from(has_xmp) + text_count),
    );
    m.insert("hasAny".into(), json!(has_exif || has_xmp || has_text));
    m
}

fn thumbnail(l: &Loaded, box_px: u32) -> Result<(u32, u32, String), String> {
    let f = match l.fmt {
        Fmt::Jpeg => image::ImageFormat::Jpeg,
        Fmt::Png => image::ImageFormat::Png,
        Fmt::Webp => image::ImageFormat::WebP,
    };
    let mut img = image::load_from_memory_with_format(&l.data, f).map_err(|e| e.to_string())?;
    let (w, h) = (img.width(), img.height());
    if let Some(o) = image::metadata::Orientation::from_exif(orientation(l.exif.as_ref()) as u8) {
        img.apply_orientation(o);
    }
    let thumb = img.thumbnail(box_px, box_px).to_rgba8();
    let mut png = Vec::new();
    thumb
        .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    Ok((w, h, format!("data:image/png;base64,{b64}")))
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn analyze(path: &Path) -> Result<Json, String> {
    let l = load(path)?;
    let size = l.data.len() as u64;
    let (w, h, thumb) = thumbnail(&l, 240)?;
    let mut item = Map::new();
    item.insert("ok".into(), json!(true));
    item.insert("name".into(), json!(file_name(path)));
    item.insert("path".into(), json!(path.to_string_lossy()));
    item.insert("format".into(), json!(l.fmt.name()));
    item.insert("width".into(), json!(w));
    item.insert("height".into(), json!(h));
    item.insert("sizeBytes".into(), json!(size));
    item.insert("thumb".into(), json!(thumb));
    item.extend(report(&l));
    Ok(Json::Object(item))
}

// ------------------------------------------------------------ preview ---

pub fn read_metadata(path: &Path) -> Result<Json, String> {
    let l = load(path)?;
    let exif = l.exif.as_ref();
    let mut groups = Vec::new();

    let mut exif_entries = Vec::new();
    let mut gps_entries = Vec::new();
    let (mut gps_lat, mut gps_lon) = (String::new(), String::new());
    if let Some(e) = exif {
        for f in e
            .fields()
            .filter(|f| f.ifd_num == In::PRIMARY && !is_pointer(f.tag))
        {
            if f.tag.context() == Context::Gps {
                continue;
            }
            let v = tidy(&field_text(f, e), 160);
            if !v.is_empty() && exif_entries.len() < 60 {
                exif_entries.push(entry(&tag_name(f.tag), v, GROUP_EXIF));
            }
        }
        if let Some(lat) = dms_to_deg(e, Tag::GPSLatitude, Tag::GPSLatitudeRef) {
            gps_lat = format!("{lat:.6}");
            gps_entries.push(entry("Latitude", gps_lat.clone(), GROUP_GPS));
        }
        if let Some(lon) = dms_to_deg(e, Tag::GPSLongitude, Tag::GPSLongitudeRef) {
            gps_lon = format!("{lon:.6}");
            gps_entries.push(entry("Longitude", gps_lon.clone(), GROUP_GPS));
        }
        if let Some(Value::Rational(r)) =
            e.get_field(Tag::GPSAltitude, In::PRIMARY).map(|f| &f.value)
        {
            if let Some(a) = r.first() {
                gps_entries.push(entry(
                    "Altitude",
                    format!("{:.1} m", rational(a)),
                    GROUP_GPS,
                ));
            }
        }
        for f in e
            .fields()
            .filter(|f| f.ifd_num == In::PRIMARY && f.tag.context() == Context::Gps)
        {
            if matches!(
                f.tag,
                Tag::GPSLatitude | Tag::GPSLongitude | Tag::GPSAltitude
            ) {
                continue;
            }
            let v = tidy(&field_text(f, e), 160);
            if !v.is_empty() {
                gps_entries.push(entry(&tag_name(f.tag), v, GROUP_GPS));
            }
        }
    }
    let push_group = |groups: &mut Vec<Json>, group: &str, entries: Vec<Json>| {
        if !entries.is_empty() {
            let (t, t_en) = group_title(group);
            let (d, d_en) = group_desc(group);
            groups.push(json!({
                "group": group,
                "title": t,
                "titleEn": t_en,
                "desc": d,
                "descEn": d_en,
                "entries": entries,
            }));
        }
    };
    push_group(&mut groups, GROUP_EXIF, exif_entries);
    push_group(&mut groups, GROUP_GPS, gps_entries);
    if let Some(x) = &l.raw.xmp {
        let e = if x.trim().is_empty() {
            present("XMP", GROUP_XMP)
        } else {
            entry("XMP", tidy(x, 400), GROUP_XMP)
        };
        push_group(&mut groups, GROUP_XMP, vec![e]);
    }
    let mut text_entries = Vec::new();
    for (k, v) in &l.raw.texts {
        let v = tidy(v, 160);
        if !v.is_empty() {
            text_entries.push(entry(k, v, GROUP_TEXT));
        }
    }
    for o in &l.raw.other {
        text_entries.push(present(o, GROUP_TEXT));
    }
    push_group(&mut groups, GROUP_TEXT, text_entries);
    if l.raw.icc {
        push_group(
            &mut groups,
            GROUP_ICC,
            vec![present("icc_profile", GROUP_ICC)],
        );
    }

    // Editable fields: EXIF first, PNG text as fallback.
    let text_of = |keys: &[&str]| text_of(&l.raw, keys);
    let or = |a: String, b: String| if a.is_empty() { b } else { a };
    let fields = json!({
        "artist": or(ascii_field(exif, Tag::Artist, In::PRIMARY), text_of(&["Artist", "Author"])),
        "copyright": or(ascii_field(exif, Tag::Copyright, In::PRIMARY), text_of(&["Copyright"])),
        "description": or(ascii_field(exif, Tag::ImageDescription, In::PRIMARY), text_of(&["Description", "Comment"])),
        "software": or(ascii_field(exif, Tag::Software, In::PRIMARY), text_of(&["Software"])),
        "dateTime": capture_date(&l),
        "gpsLat": gps_lat,
        "gpsLon": gps_lon,
    });
    let has_gps = !gps_lat.is_empty() || !gps_lon.is_empty();
    Ok(json!({
        "ok": true,
        "path": path.to_string_lossy(),
        "name": file_name(path),
        "format": l.fmt.name(),
        "hasAny": !groups.is_empty(),
        "groups": groups,
        "fields": fields,
        "hasGps": has_gps,
    }))
}

/// The first of the PNG texts `keys` that says something.
fn text_of(raw: &RawMeta, keys: &[&str]) -> String {
    for k in keys {
        if let Some((_, v)) = raw
            .texts
            .iter()
            .find(|(tk, v)| tk.eq_ignore_ascii_case(k) && !v.trim().is_empty())
        {
            return v.replace('\0', "").trim().to_string();
        }
    }
    String::new()
}

/// When the picture was taken: EXIF DateTimeOriginal, else the PNG "Creation Time" text.
fn capture_date(l: &Loaded) -> String {
    let exif = ascii_field(l.exif.as_ref(), Tag::DateTimeOriginal, In::PRIMARY);
    if exif.is_empty() {
        text_of(&l.raw, &["Creation Time"])
    } else {
        exif
    }
}

/// Writes `new` as the capture date in `fields`, or removes it when empty. The fractions of a
/// second and the time zone of the old date leave with it. The digitization date follows,
/// unless it is another, later one (a scanned print).
fn set_capture_date(fields: &mut Vec<Field>, exif: Option<&exif::Exif>, new: &str) {
    let original = ascii_field(exif, Tag::DateTimeOriginal, In::PRIMARY);
    let digitized = ascii_field(exif, Tag::DateTimeDigitized, In::PRIMARY);
    let scanned_later = !new.is_empty() && digitized != original && digitized.as_str() >= new;
    let mut old = vec![
        Tag::DateTimeOriginal,
        Tag::SubSecTimeOriginal,
        Tag::OffsetTimeOriginal,
    ];
    if !scanned_later {
        old.extend([
            Tag::DateTimeDigitized,
            Tag::SubSecTimeDigitized,
            Tag::OffsetTimeDigitized,
        ]);
    }
    fields.retain(|f| !old.contains(&f.tag));
    if new.is_empty() {
        return;
    }
    fields.push(ascii(Tag::DateTimeOriginal, new));
    if !digitized.is_empty() && !scanned_later {
        fields.push(ascii(Tag::DateTimeDigitized, new));
    }
}

// -------------------------------------------------------------- output ---

/// `photo.jpg` -> `photo{suffix}.jpg`, then `photo{suffix}_2.jpg`… (never overwrites).
pub fn unique_suffix(path: &Path, suffix: &str) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let base = dir.join(format!("{stem}{suffix}{ext}"));
    if !base.exists() {
        return base;
    }
    (2..)
        .map(|i| dir.join(format!("{stem}{suffix}_{i}{ext}")))
        .find(|p| !p.exists())
        .expect("unbounded")
}

/// Write without ever replacing an existing file (race-safe `create_new`).
fn write_new(path: &Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(data).map_err(|e| e.to_string())
}

fn write_tiff(fields: &[Field], little_endian: bool) -> Result<Option<Vec<u8>>, String> {
    if fields.is_empty() {
        return Ok(None);
    }
    let mut w = exif::experimental::Writer::new();
    for f in fields {
        w.push_field(f);
    }
    let mut buf = Cursor::new(Vec::new());
    w.write(&mut buf, little_endian)
        .map_err(|e| e.to_string())?;
    Ok(Some(buf.into_inner()))
}

fn orientation_only_tiff(o: u32) -> Result<Option<Vec<u8>>, String> {
    if o == 1 {
        return Ok(None);
    }
    let f = Field {
        tag: Tag::Orientation,
        ifd_num: In::PRIMARY,
        value: Value::Short(vec![o as u16]),
    };
    write_tiff(&[f], false)
}

pub fn strip(path: &Path) -> Result<Json, String> {
    let l = load(path)?;
    let before = report(&l);
    let keep_exif = orientation_only_tiff(orientation(l.exif.as_ref()))?;
    let cleaned = containers::strip(l.fmt, &l.data, keep_exif.as_deref())?;
    let out = unique_suffix(path, "_clean");
    write_new(&out, &cleaned)?;
    let after_l = load(&out)?;
    let after = report(&after_l);
    let size = cleaned.len() as u64;
    let b = |k: &str| before.get(k).and_then(Json::as_bool).unwrap_or(false);
    Ok(json!({
        "ok": true,
        "source": path.to_string_lossy(),
        "outPath": out.to_string_lossy(),
        "outName": file_name(&out),
        "outDir": out.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        "removedExif": b("hasExif"),
        "removedGps": b("hasGps"),
        "removedXmp": b("hasXmp"),
        "beforeMeta": before.get("metaCount").cloned().unwrap_or(json!(0)),
        "afterMeta": after.get("metaCount").cloned().unwrap_or(json!(0)),
        "afterHasAny": after.get("hasAny").cloned().unwrap_or(json!(false)),
        "sizeBytes": size,
    }))
}

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Edits {
    artist: Option<String>,
    copyright: Option<String>,
    description: Option<String>,
    software: Option<String>,
    date_time: Option<String>,
    gps_lat: Option<Json>,
    gps_lon: Option<Json>,
    clear_gps: Option<bool>,
}

fn s(v: &Option<String>) -> String {
    v.as_deref().unwrap_or("").trim().to_string()
}

fn js(v: &Option<Json>) -> String {
    match v {
        Some(Json::String(s)) => s.trim().replace(',', "."),
        Some(Json::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn deg_to_dms(value: f64) -> Vec<Rational> {
    let v = value.abs();
    let deg = v.trunc();
    let min_full = (v - deg) * 60.0;
    let min = min_full.trunc();
    let sec = ((min_full - min) * 60.0 * 10000.0).round() as u32;
    vec![
        Rational {
            num: deg as u32,
            denom: 1,
        },
        Rational {
            num: min as u32,
            denom: 1,
        },
        Rational {
            num: sec,
            denom: 10000,
        },
    ]
}

fn ascii(tag: Tag, v: &str) -> Field {
    Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Ascii(vec![v.as_bytes().to_vec()]),
    }
}

/// True if an XMP packet holds GPS coordinates (exif:GPSLatitude, …).
fn xmp_has_gps(xmp: Option<&str>) -> bool {
    xmp.is_some_and(|x| x.contains("GPSLatitude") || x.contains("GPSLongitude"))
}

pub fn save_with_edits(path: &Path, edits: &Edits) -> Result<Json, String> {
    let l = load(path)?;
    let artist = s(&edits.artist);
    let copyright = s(&edits.copyright);
    let description = s(&edits.description);
    let software = s(&edits.software);
    // `None` when the capture date is the one the form showed: every date then stays.
    let new_date = edits
        .date_time
        .as_deref()
        .map(str::trim)
        .filter(|d| *d != capture_date(&l));
    let clear_gps = edits.clear_gps.unwrap_or(false);
    let (lat_s, lon_s) = (js(&edits.gps_lat), js(&edits.gps_lon));
    let mut gps: Option<(f64, f64)> = None;
    let gps_typed = !lat_s.is_empty() || !lon_s.is_empty();
    if !clear_gps && gps_typed {
        match (lat_s.parse::<f64>(), lon_s.parse::<f64>()) {
            (Ok(lat), Ok(lon))
                if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) =>
            {
                gps = Some((lat, lon));
            }
            _ => return Err("invalid_gps".to_string()),
        }
    }
    let had_gps = l.exif.as_ref().is_some_and(|e| {
        e.fields()
            .any(|f| f.ifd_num == In::PRIMARY && f.tag.context() == Context::Gps)
    });

    let edited = [
        Tag::Artist,
        Tag::Copyright,
        Tag::ImageDescription,
        Tag::Software,
    ];
    // Keep IFD0 + Exif + Interop fields; drop the edited tags, every GPS
    // field (rewritten below or removed) and the thumbnail IFD.
    let mut fields: Vec<Field> = l
        .exif
        .as_ref()
        .map(|e| {
            e.fields()
                .filter(|f| f.ifd_num == In::PRIMARY && !is_pointer(f.tag))
                .filter(|f| f.tag.context() != Context::Gps && !edited.contains(&f.tag))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    for (tag, v) in [
        (Tag::Artist, &artist),
        (Tag::Copyright, &copyright),
        (Tag::ImageDescription, &description),
        (Tag::Software, &software),
    ] {
        if !v.is_empty() {
            fields.push(ascii(tag, v));
        }
    }
    if let Some(new) = new_date {
        set_capture_date(&mut fields, l.exif.as_ref(), new);
    }
    if let Some((lat, lon)) = gps {
        let g = |tag, value| Field {
            tag,
            ifd_num: In::PRIMARY,
            value,
        };
        fields.push(g(Tag::GPSVersionID, Value::Byte(vec![2, 3, 0, 0])));
        fields.push(g(
            Tag::GPSLatitudeRef,
            Value::Ascii(vec![if lat >= 0.0 {
                b"N".to_vec()
            } else {
                b"S".to_vec()
            }]),
        ));
        fields.push(g(Tag::GPSLatitude, Value::Rational(deg_to_dms(lat))));
        fields.push(g(
            Tag::GPSLongitudeRef,
            Value::Ascii(vec![if lon >= 0.0 {
                b"E".to_vec()
            } else {
                b"W".to_vec()
            }]),
        ));
        fields.push(g(Tag::GPSLongitude, Value::Rational(deg_to_dms(lon))));
    }
    let le = l.exif.as_ref().map(|e| e.little_endian()).unwrap_or(false);
    let tiff = write_tiff(&fields, le)?;

    let mut png_texts = Vec::new();
    if l.fmt == Fmt::Png {
        for (k, v) in [
            ("Artist", &artist),
            ("Copyright", &copyright),
            ("Description", &description),
            ("Software", &software),
        ] {
            if !v.is_empty() {
                png_texts.push((k.to_string(), v.clone()));
            }
        }
        if let Some(new) = new_date.filter(|d| !d.is_empty()) {
            png_texts.push(("Creation Time".to_string(), new.to_string()));
        }
    }
    let data = containers::rewrite(
        l.fmt,
        &l.data,
        tiff.as_deref(),
        &png_texts,
        new_date.is_some(),
    )?;
    let out = unique_suffix(path, "_edited");
    write_new(&out, &data)?;
    let size = data.len() as u64;
    Ok(json!({
        "ok": true,
        "source": path.to_string_lossy(),
        "outPath": out.to_string_lossy(),
        "outName": file_name(&out),
        "outDir": out.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        "sizeBytes": size,
        "gpsSet": gps.is_some(),
        "gpsCleared": gps.is_none() && had_gps,
        // The XMP block is copied as it is: it may still hold a location.
        "xmpGps": xmp_has_gps(l.raw.xmp.as_deref()),
    }))
}

pub fn is_supported(path: &Path) -> bool {
    path.extension()
        .map(|e| SUPPORTED_EXT.contains(&e.to_string_lossy().to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn analyze_many(paths: &[String]) -> Vec<Json> {
    paths
        .iter()
        .map(|p| {
            let path = Path::new(p);
            if !is_supported(path) {
                return json!({ "ok": false, "name": file_name(path), "path": p, "error": "unsupported" });
            }
            analyze(path).unwrap_or_else(|e| json!({ "ok": false, "name": file_name(path), "path": p, "error": e }))
        })
        .collect()
}
