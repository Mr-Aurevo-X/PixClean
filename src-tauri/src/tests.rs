// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X

//! Engine tests on synthetic images (built in memory, never real photos).

use std::io::Cursor;

use crate::containers::{self, Fmt};

fn encode(fmt: image::ImageFormat, rgba: bool) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(37, 23, |x, y| {
        image::Rgba([
            (x * 7) as u8,
            (y * 11) as u8,
            90,
            if rgba { (x * 5) as u8 } else { 255 },
        ])
    });
    let dynimg = if rgba {
        image::DynamicImage::ImageRgba8(img)
    } else {
        image::DynamicImage::ImageRgb8(image::DynamicImage::ImageRgba8(img).to_rgb8())
    };
    let mut v = Vec::new();
    dynimg.write_to(&mut Cursor::new(&mut v), fmt).unwrap();
    v
}

fn jpeg_seg(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = vec![0xFF, marker];
    v.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    v.extend_from_slice(payload);
    v
}

fn tiff_with_artist(name: &str) -> Vec<u8> {
    let f = exif::Field {
        tag: exif::Tag::Artist,
        ifd_num: exif::In::PRIMARY,
        value: exif::Value::Ascii(vec![name.as_bytes().to_vec()]),
    };
    let mut w = exif::experimental::Writer::new();
    w.push_field(&f);
    let mut c = Cursor::new(Vec::new());
    w.write(&mut c, false).unwrap();
    c.into_inner()
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn jpeg_strip_removes_app_segments_and_trailer() {
    let base = encode(image::ImageFormat::Jpeg, false);
    let mut exif = b"Exif\0\0".to_vec();
    exif.extend(tiff_with_artist("Secret Person"));
    let mut d = base[..2].to_vec();
    d.extend(jpeg_seg(0xE1, &exif));
    d.extend(jpeg_seg(
        0xE1,
        b"http://ns.adobe.com/xap/1.0/\0<x>secret-xmp</x>",
    ));
    d.extend(jpeg_seg(0xFE, b"secret comment"));
    d.extend(jpeg_seg(0xED, b"Photoshop 3.0\0secret-iptc"));
    d.extend(&base[2..]);
    d.extend(b"\xFF\xD8secret-trailer\xFF\xD9");

    let raw = containers::read_meta(Fmt::Jpeg, &d).unwrap();
    assert!(raw.exif.is_some() && raw.xmp.is_some());
    assert_eq!(raw.texts.len(), 1);
    assert!(raw.other.iter().any(|o| o.contains("IPTC")));

    let out = containers::strip(Fmt::Jpeg, &d, None).unwrap();
    for s in [
        &b"Secret Person"[..],
        b"secret-xmp",
        b"secret comment",
        b"secret-iptc",
        b"secret-trailer",
    ] {
        assert!(
            !contains(&out, s),
            "leaked {:?}",
            String::from_utf8_lossy(s)
        );
    }
    assert_eq!(
        containers::image_payload(Fmt::Jpeg, &out),
        containers::image_payload(Fmt::Jpeg, &d)
    );
    let a = image::load_from_memory(&d).unwrap().to_rgba8();
    let b = image::load_from_memory(&out).unwrap().to_rgba8();
    assert_eq!(a.as_raw(), b.as_raw());
}

#[test]
fn jpeg_rewrite_replaces_exif_only() {
    let base = encode(image::ImageFormat::Jpeg, false);
    let mut d = base[..2].to_vec();
    d.extend(jpeg_seg(0xFE, b"keep me"));
    d.extend(&base[2..]);
    let t = tiff_with_artist("New Artist");
    let out = containers::rewrite(Fmt::Jpeg, &d, Some(&t), &[]).unwrap();
    assert!(contains(&out, b"New Artist") && contains(&out, b"keep me"));
    let raw = containers::read_meta(Fmt::Jpeg, &out).unwrap();
    assert_eq!(raw.exif.unwrap(), t);
}

#[test]
fn jpeg_jfif_thumbnail_is_removed() {
    let base = encode(image::ImageFormat::Jpeg, false);
    // JFIF 1.01, no units, 1:1 density, 2 x 1 RGB thumbnail with a marker.
    let mut jfif = b"JFIF\0\x01\x01\x00\x00\x01\x00\x01\x02\x01".to_vec();
    jfif.extend(b"THUMB!");
    let mut d = base[..2].to_vec();
    d.extend(jpeg_seg(0xE0, &jfif));
    d.extend(&base[2..]);

    let raw = containers::read_meta(Fmt::Jpeg, &d).unwrap();
    assert!(raw.other.iter().any(|o| o == "JFIF thumbnail"));

    let t = tiff_with_artist("New Artist");
    for out in [
        containers::strip(Fmt::Jpeg, &d, None).unwrap(),
        containers::rewrite(Fmt::Jpeg, &d, Some(&t), &[]).unwrap(),
    ] {
        assert!(!contains(&out, b"THUMB!"));
        assert!(contains(&out, b"JFIF\0"));
        let raw = containers::read_meta(Fmt::Jpeg, &out).unwrap();
        assert!(!raw.other.iter().any(|o| o == "JFIF thumbnail"));
        let a = image::load_from_memory(&d).unwrap().to_rgba8();
        let b = image::load_from_memory(&out).unwrap().to_rgba8();
        assert_eq!(a.as_raw(), b.as_raw());
    }
}

#[test]
fn png_strip_keeps_image_chunks() {
    let base = encode(image::ImageFormat::Png, true);
    let chunks = [
        containers_test_chunk(b"tEXt", b"Author\0Secret Person"),
        containers_test_chunk(b"eXIf", &tiff_with_artist("Secret Person")),
        containers_test_chunk(b"prVt", b"secret-private"),
    ];
    let mut d = base[..33].to_vec(); // signature + IHDR
    for c in &chunks {
        d.extend(c);
    }
    d.extend(&base[33..]);
    let raw = containers::read_meta(Fmt::Png, &d).unwrap();
    assert!(raw.exif.is_some());
    assert_eq!(
        raw.texts,
        vec![("Author".to_string(), "Secret Person".to_string())]
    );
    let out = containers::strip(Fmt::Png, &d, None).unwrap();
    assert!(!contains(&out, b"Secret Person") && !contains(&out, b"secret-private"));
    assert_eq!(
        containers::image_payload(Fmt::Png, &out),
        containers::image_payload(Fmt::Png, &d)
    );
    image::load_from_memory(&out).unwrap();
}

fn containers_test_chunk(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = (data.len() as u32).to_be_bytes().to_vec();
    v.extend_from_slice(ty);
    v.extend_from_slice(data);
    let mut crc = flate2::Crc::new();
    crc.update(ty);
    crc.update(data);
    v.extend_from_slice(&crc.sum().to_be_bytes());
    v
}

#[test]
fn webp_simple_gets_vp8x_when_exif_added() {
    let d = encode(image::ImageFormat::WebP, true); // lossless VP8L, simple layout
    let t = tiff_with_artist("Someone");
    let out = containers::rewrite(Fmt::Webp, &d, Some(&t), &[]).unwrap();
    assert_eq!(&out[12..16], b"VP8X");
    assert_eq!(out[20] & 0x08, 0x08, "EXIF flag");
    assert_eq!(out[20] & 0x10, 0x10, "alpha flag");
    let a = image::load_from_memory(&d).unwrap().to_rgba8();
    let b = image::load_from_memory(&out).unwrap().to_rgba8();
    assert_eq!(a.as_raw(), b.as_raw());
    assert_eq!(
        containers::read_meta(Fmt::Webp, &out)
            .unwrap()
            .exif
            .unwrap(),
        t
    );

    let stripped = containers::strip(Fmt::Webp, &out, None).unwrap();
    assert!(!contains(&stripped, b"Someone"));
    assert_eq!(stripped[20] & 0x0C, 0, "EXIF/XMP flags cleared");
}

#[test]
fn unique_suffix_never_overwrites() {
    let dir = std::env::temp_dir().join(format!("pixclean-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("a.jpg");
    assert_eq!(
        crate::meta::unique_suffix(&src, "_clean"),
        dir.join("a_clean.jpg")
    );
    std::fs::write(dir.join("a_clean.jpg"), b"x").unwrap();
    assert_eq!(
        crate::meta::unique_suffix(&src, "_clean"),
        dir.join("a_clean_2.jpg")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_non_images() {
    assert!(containers::detect(b"GIF89a....").is_none());
    assert!(containers::read_meta(Fmt::Jpeg, b"\xFF\xD8\xFF\xE1\xFF\xFF").is_err());
}

fn save_jpeg_with_gps(lat: &str, lon: &str, clear: bool) -> Result<serde_json::Value, String> {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "pixclean-gps-{}-{}",
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("a.jpg");
    std::fs::write(&src, encode(image::ImageFormat::Jpeg, false)).unwrap();
    let edits: crate::meta::Edits = serde_json::from_value(serde_json::json!({
        "gpsLat": lat, "gpsLon": lon, "clearGps": clear,
    }))
    .unwrap();
    let res = crate::meta::save_with_edits(&src, &edits);
    std::fs::remove_dir_all(&dir).unwrap();
    res
}

#[test]
fn edit_refuses_a_gps_entry_that_cannot_be_written() {
    for (lat, lon) in [
        ("48,85", ""),
        ("", "2.35"),
        ("abc", "2.35"),
        ("91", "2.35"),
        ("48.85", "181"),
    ] {
        assert_eq!(
            save_jpeg_with_gps(lat, lon, false).unwrap_err(),
            "invalid_gps",
            "{lat} / {lon}"
        );
    }
}

#[test]
fn edit_accepts_valid_or_empty_gps() {
    let set = save_jpeg_with_gps("48,85", "2.35", false).unwrap();
    assert_eq!(set["gpsSet"], true);
    assert_eq!(set["gpsCleared"], false);
    assert_eq!(save_jpeg_with_gps("", "", false).unwrap()["gpsSet"], false);
    assert_eq!(
        save_jpeg_with_gps("91", "2.35", true).unwrap()["gpsSet"],
        false
    );
}

#[test]
fn edit_reports_gps_cleared_only_when_one_was_there() {
    let dir = std::env::temp_dir().join(format!("pixclean-gps-cleared-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("a.jpg");
    std::fs::write(&src, encode(image::ImageFormat::Jpeg, false)).unwrap();
    let edit = |path: &std::path::Path, lat: &str, lon: &str| {
        let edits: crate::meta::Edits =
            serde_json::from_value(serde_json::json!({ "gpsLat": lat, "gpsLon": lon })).unwrap();
        crate::meta::save_with_edits(path, &edits).unwrap()
    };
    assert_eq!(edit(&src, "", "")["gpsCleared"], false);
    let with_gps = edit(&src, "48.85", "2.35");
    let with_gps = std::path::PathBuf::from(with_gps["outPath"].as_str().unwrap());
    assert_eq!(edit(&with_gps, "", "")["gpsCleared"], true);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unreadable_settings_are_left_as_they_are() {
    let dir = std::env::temp_dir().join(format!("pixclean-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("user-settings.json");
    let patch = || crate::obj(serde_json::json!({ "language": "en" }));

    for broken in ["{\"accent\": \"#e03545\",", "[1]"] {
        std::fs::write(&path, broken).unwrap();
        assert!(crate::merge_json(&path, patch()).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
        assert!(crate::read_json(&path).is_empty());
    }
    for empty in ["", "\u{feff}\r\n"] {
        std::fs::write(&path, empty).unwrap();
        assert_eq!(crate::merge_json(&path, patch()).unwrap(), patch());
    }
    std::fs::write(&path, "\u{feff}{\"accent\": \"#e03545\"}").unwrap();
    let merged = crate::merge_json(&path, patch()).unwrap();
    assert_eq!(merged["accent"], "#e03545");
    assert_eq!(crate::read_json(&path), merged);

    std::fs::remove_file(&path).unwrap();
    assert!(crate::merge_json(&path, patch()).is_ok());
    std::fs::remove_dir_all(&dir).unwrap();
}
