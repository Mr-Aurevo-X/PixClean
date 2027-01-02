// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X

//! Container-level JPEG / PNG / WebP handling.
//!
//! Metadata is read, removed or replaced by walking the file's segments /
//! chunks. Compressed image data (JPEG scans, PNG IDAT, WebP VP8/VP8L/ALPH)
//! is copied byte for byte: nothing is ever decoded and re-encoded here.

use std::io::Read;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fmt {
    Jpeg,
    Png,
    Webp,
}

impl Fmt {
    pub fn name(self) -> &'static str {
        match self {
            Fmt::Jpeg => "JPEG",
            Fmt::Png => "PNG",
            Fmt::Webp => "WEBP",
        }
    }
}

pub fn detect(d: &[u8]) -> Option<Fmt> {
    if d.len() >= 3 && d[0] == 0xFF && d[1] == 0xD8 && d[2] == 0xFF {
        Some(Fmt::Jpeg)
    } else if d.len() >= 8 && d[..8] == PNG_SIG {
        Some(Fmt::Png)
    } else if d.len() >= 12 && &d[..4] == b"RIFF" && &d[8..12] == b"WEBP" {
        Some(Fmt::Webp)
    } else {
        None
    }
}

/// Everything metadata-like found in a file, before interpretation.
#[derive(Default, Debug)]
pub struct RawMeta {
    /// Raw TIFF structure (no `Exif\0\0` prefix).
    pub exif: Option<Vec<u8>>,
    pub xmp: Option<String>,
    pub icc: bool,
    /// Free text: PNG tEXt/zTXt/iTXt (key, value), JPEG COM ("Comment", …).
    pub texts: Vec<(String, String)>,
    /// Other removable blocks, by display name (IPTC, MPF, trailer…).
    pub other: Vec<String>,
}

const EXIF_PREFIX: &[u8] = b"Exif\0\0";
const XMP_PREFIX: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const XMP_EXT_PREFIX: &[u8] = b"http://ns.adobe.com/xmp/extension/\0";
const PNG_SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn err(msg: &str) -> String {
    msg.to_string()
}

fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

// ---------------------------------------------------------------- JPEG ---

#[derive(Debug)]
enum JItem {
    /// Marker segment with a length field. `start..end` covers FF xx + length + payload.
    Seg {
        marker: u8,
        start: usize,
        end: usize,
    },
    /// Marker without payload (RSTn, TEM).
    Standalone { marker: u8 },
    /// Entropy-coded scan data following an SOS segment.
    Entropy { start: usize, end: usize },
}

struct Jpeg {
    items: Vec<JItem>,
    /// Offset just past EOI (None if the file is truncated).
    eoi_end: Option<usize>,
}

fn parse_jpeg(d: &[u8]) -> Result<Jpeg, String> {
    if d.len() < 4 || d[0] != 0xFF || d[1] != 0xD8 {
        return Err(err("not a JPEG"));
    }
    let mut items = Vec::new();
    let mut pos = 2usize;
    let mut eoi_end = None;
    while pos < d.len() {
        if d[pos] != 0xFF {
            return Err(err("corrupt JPEG (marker expected)"));
        }
        // Skip fill bytes.
        while pos < d.len() && d[pos] == 0xFF {
            pos += 1;
        }
        if pos >= d.len() {
            break;
        }
        let marker = d[pos];
        let mstart = pos - 1;
        pos += 1;
        match marker {
            0xD9 => {
                eoi_end = Some(pos);
                break;
            }
            0xD0..=0xD7 | 0x01 => items.push(JItem::Standalone { marker }),
            0x00 => return Err(err("corrupt JPEG (stray 0xFF00)")),
            _ => {
                if pos + 2 > d.len() {
                    return Err(err("truncated JPEG segment"));
                }
                let len = u16::from_be_bytes([d[pos], d[pos + 1]]) as usize;
                if len < 2 || pos + len > d.len() {
                    return Err(err("corrupt JPEG segment length"));
                }
                let end = pos + len;
                items.push(JItem::Seg {
                    marker,
                    start: mstart,
                    end,
                });
                pos = end;
                if marker == 0xDA {
                    // Entropy-coded data until the next real marker.
                    let s = pos;
                    let mut i = pos;
                    while i + 1 < d.len() {
                        if d[i] == 0xFF {
                            let m = d[i + 1];
                            if m == 0x00 || (0xD0..=0xD7).contains(&m) || m == 0xFF {
                                i += 1;
                                continue;
                            }
                            break;
                        }
                        i += 1;
                    }
                    if i + 1 >= d.len() {
                        i = d.len();
                    }
                    items.push(JItem::Entropy { start: s, end: i });
                    pos = i;
                }
            }
        }
    }
    Ok(Jpeg { items, eoi_end })
}

fn jpeg_payload(d: &[u8], start: usize, end: usize) -> &[u8] {
    &d[start + 4..end]
}

/// True if this APPn / COM segment is safe to keep in a cleaned file.
fn jpeg_keep_on_strip(marker: u8, payload: &[u8]) -> bool {
    match marker {
        0xE0 => payload.starts_with(b"JFIF\0"),
        0xE2 => payload.starts_with(b"ICC_PROFILE\0"),
        0xEE => payload.starts_with(b"Adobe"),
        0xE1 | 0xE3..=0xED | 0xEF | 0xFE => false,
        _ => true, // DQT, DHT, SOFn, DRI, SOS, DNL, …
    }
}

fn jpeg_meta(d: &[u8]) -> Result<RawMeta, String> {
    let j = parse_jpeg(d)?;
    let mut m = RawMeta::default();
    let mut ext_xmp = false;
    for it in &j.items {
        let JItem::Seg { marker, start, end } = *it else {
            continue;
        };
        let p = jpeg_payload(d, start, end);
        match marker {
            0xE1 if p.starts_with(EXIF_PREFIX) => {
                if m.exif.is_none() {
                    m.exif = Some(p[EXIF_PREFIX.len()..].to_vec());
                }
            }
            0xE1 if p.starts_with(XMP_PREFIX) => {
                m.xmp = Some(String::from_utf8_lossy(&p[XMP_PREFIX.len()..]).into_owned());
            }
            0xE1 if p.starts_with(XMP_EXT_PREFIX) => ext_xmp = true,
            0xE2 if p.starts_with(b"ICC_PROFILE\0") => m.icc = true,
            0xE2 if p.starts_with(b"MPF\0") => m.other.push("MPF".into()),
            0xED => m.other.push("IPTC / Photoshop".into()),
            0xFE => {
                let text = String::from_utf8_lossy(p)
                    .trim_matches('\0')
                    .trim()
                    .to_string();
                m.texts.push(("Comment".into(), text));
            }
            0xE0 if p.starts_with(b"JFIF\0") => {
                if jfif_has_thumbnail(p) {
                    m.other.push("JFIF thumbnail".into());
                }
            }
            0xEE if p.starts_with(b"Adobe") => {}
            0xE0..=0xEF => {
                let id: String = p
                    .iter()
                    .take_while(|&&c| c != 0 && (0x20..0x7F).contains(&c))
                    .take(24)
                    .map(|&c| c as char)
                    .collect();
                let name = if id.is_empty() {
                    format!("APP{}", marker - 0xE0)
                } else {
                    format!("APP{} {}", marker - 0xE0, id)
                };
                m.other.push(name);
            }
            _ => {}
        }
    }
    if ext_xmp && m.xmp.is_none() {
        m.xmp = Some(String::new());
    }
    if let Some(e) = j.eoi_end {
        if d.len() > e && d[e..].iter().any(|&b| b != 0) {
            m.other.push("Trailer".into());
        }
    }
    Ok(m)
}

/// JFIF APP0 payload: "JFIF\0", version (2), units (1), densities (4),
/// thumbnail width and height (1 + 1), then an RGB thumbnail.
const JFIF_HEADER_LEN: usize = 14;

fn jfif_has_thumbnail(p: &[u8]) -> bool {
    p.len() > JFIF_HEADER_LEN || (p.len() == JFIF_HEADER_LEN && p[12] != 0 && p[13] != 0)
}

/// The JFIF APP0 segment without its thumbnail (0 x 0), or None if it has none.
fn jfif_without_thumbnail(p: &[u8]) -> Option<Vec<u8>> {
    if p.len() < JFIF_HEADER_LEN || !jfif_has_thumbnail(p) {
        return None;
    }
    let mut v = Vec::with_capacity(4 + JFIF_HEADER_LEN);
    v.extend_from_slice(&[0xFF, 0xE0]);
    v.extend_from_slice(&((2 + JFIF_HEADER_LEN) as u16).to_be_bytes());
    v.extend_from_slice(&p[..12]);
    v.extend_from_slice(&[0, 0]);
    Some(v)
}

fn jpeg_app1_exif(tiff: &[u8]) -> Result<Vec<u8>, String> {
    let len = 2 + EXIF_PREFIX.len() + tiff.len();
    if len > 0xFFFF {
        return Err(err("EXIF block too large for JPEG"));
    }
    let mut v = Vec::with_capacity(len + 2);
    v.extend_from_slice(&[0xFF, 0xE1]);
    v.extend_from_slice(&(len as u16).to_be_bytes());
    v.extend_from_slice(EXIF_PREFIX);
    v.extend_from_slice(tiff);
    Ok(v)
}

/// Rebuild a JPEG. `keep` decides which APPn/COM segments survive;
/// `exif` (TIFF bytes) is inserted after the leading APP0 segments.
fn jpeg_rebuild(
    d: &[u8],
    keep: &dyn Fn(u8, &[u8]) -> bool,
    exif: Option<&[u8]>,
    keep_trailer: bool,
) -> Result<Vec<u8>, String> {
    let j = parse_jpeg(d)?;
    let mut out = Vec::with_capacity(d.len());
    out.extend_from_slice(&[0xFF, 0xD8]);
    let mut exif_pending = exif.map(jpeg_app1_exif).transpose()?;
    for it in &j.items {
        match *it {
            JItem::Seg { marker, start, end } => {
                if exif_pending.is_some() && marker != 0xE0 {
                    out.extend_from_slice(&exif_pending.take().unwrap_or_default());
                }
                if ((0xE0..=0xEF).contains(&marker) || marker == 0xFE)
                    && !keep(marker, jpeg_payload(d, start, end))
                {
                    continue;
                }
                // The JFIF thumbnail is a copy of the picture: never carried over.
                if marker == 0xE0 {
                    if let Some(seg) = jfif_without_thumbnail(jpeg_payload(d, start, end)) {
                        out.extend_from_slice(&seg);
                        continue;
                    }
                }
                out.extend_from_slice(&d[start..end]);
            }
            JItem::Standalone { marker } => out.extend_from_slice(&[0xFF, marker]),
            JItem::Entropy { start, end } => out.extend_from_slice(&d[start..end]),
        }
    }
    // A truncated input (no EOI) is kept as it is, like the original.
    if let Some(e) = j.eoi_end {
        out.extend_from_slice(&[0xFF, 0xD9]);
        if keep_trailer {
            out.extend_from_slice(&d[e..]);
        }
    }
    Ok(out)
}

// ----------------------------------------------------------------- PNG ---

struct PngChunk<'a> {
    ty: [u8; 4],
    data: &'a [u8],
    /// Whole chunk (length + type + data + CRC).
    raw: &'a [u8],
}

fn parse_png(d: &[u8]) -> Result<Vec<PngChunk<'_>>, String> {
    if d.len() < 8 || d[..8] != PNG_SIG {
        return Err(err("not a PNG"));
    }
    let mut pos = 8;
    let mut out = Vec::new();
    while pos + 12 <= d.len() {
        let len = u32::from_be_bytes([d[pos], d[pos + 1], d[pos + 2], d[pos + 3]]) as usize;
        let end = pos
            .checked_add(12)
            .and_then(|v| v.checked_add(len))
            .ok_or_else(|| err("corrupt PNG chunk"))?;
        if end > d.len() {
            return Err(err("truncated PNG chunk"));
        }
        let ty = [d[pos + 4], d[pos + 5], d[pos + 6], d[pos + 7]];
        out.push(PngChunk {
            ty,
            data: &d[pos + 8..pos + 8 + len],
            raw: &d[pos..end],
        });
        pos = end;
        if &ty == b"IEND" {
            break;
        }
    }
    Ok(out)
}

fn png_chunk(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(data.len() + 12);
    v.extend_from_slice(&(data.len() as u32).to_be_bytes());
    v.extend_from_slice(ty);
    v.extend_from_slice(data);
    let mut crc = flate2::Crc::new();
    crc.update(ty);
    crc.update(data);
    v.extend_from_slice(&crc.sum().to_be_bytes());
    v
}

const PNG_KEEP: &[&[u8; 4]] = &[
    b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"sBIT",
    b"bKGD", b"pHYs", b"hIST", b"sPLT", b"cICP", b"mDCv", b"cLLi", b"acTL", b"fcTL", b"fdAT",
];

fn png_keep_on_strip(ty: &[u8; 4]) -> bool {
    // Unknown critical chunks (uppercase first letter) must never be dropped.
    PNG_KEEP.contains(&ty) || ty[0].is_ascii_uppercase()
}

fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .take(16 * 1024 * 1024)
        .read_to_end(&mut out)
        .ok()?;
    Some(out)
}

/// Decode a tEXt / zTXt / iTXt chunk into (key, value).
fn png_text(ty: &[u8; 4], data: &[u8]) -> Option<(String, String)> {
    let nul = data.iter().position(|&c| c == 0)?;
    let key = latin1(&data[..nul]);
    let rest = &data[nul + 1..];
    let value = match ty {
        b"tEXt" => latin1(rest),
        b"zTXt" => latin1(&inflate(rest.get(1..)?)?),
        b"iTXt" => {
            let compressed = *rest.first()? == 1;
            let rest = rest.get(2..)?;
            let n1 = rest.iter().position(|&c| c == 0)?;
            let rest = &rest[n1 + 1..];
            let n2 = rest.iter().position(|&c| c == 0)?;
            let text = &rest[n2 + 1..];
            if compressed {
                String::from_utf8_lossy(&inflate(text)?).into_owned()
            } else {
                String::from_utf8_lossy(text).into_owned()
            }
        }
        _ => return None,
    };
    Some((key, value))
}

fn png_meta(d: &[u8]) -> Result<RawMeta, String> {
    let mut m = RawMeta::default();
    for c in parse_png(d)? {
        match &c.ty {
            b"eXIf" => {
                let data = c.data.strip_prefix(EXIF_PREFIX).unwrap_or(c.data);
                m.exif = Some(data.to_vec());
            }
            b"iCCP" => m.icc = true,
            b"tEXt" | b"zTXt" | b"iTXt" => {
                if let Some((k, v)) = png_text(&c.ty, c.data) {
                    if k == "XML:com.adobe.xmp" {
                        m.xmp = Some(v);
                    } else {
                        m.texts.push((k, v));
                    }
                }
            }
            b"tIME" if c.data.len() == 7 => {
                let y = u16::from_be_bytes([c.data[0], c.data[1]]);
                let v = format!(
                    "{y:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    c.data[2], c.data[3], c.data[4], c.data[5], c.data[6]
                );
                m.texts.push(("tIME".into(), v));
            }
            ty if !png_keep_on_strip(ty) => m.other.push(format!("PNG {}", latin1(ty))),
            _ => {}
        }
    }
    Ok(m)
}

/// Encode a PNG text chunk: tEXt when the value is Latin-1, else iTXt.
fn png_text_chunk(key: &str, value: &str) -> Vec<u8> {
    let key_l1: Vec<u8> = key
        .chars()
        .filter(|&c| (c as u32) < 256)
        .map(|c| c as u8)
        .collect();
    if value.chars().all(|c| (c as u32) < 256 && c != '\0') {
        let mut data = key_l1;
        data.push(0);
        data.extend(value.chars().map(|c| c as u8));
        png_chunk(b"tEXt", &data)
    } else {
        let mut data = key_l1;
        data.extend_from_slice(&[0, 0, 0, 0, 0]); // nul, uncompressed, method, lang nul, key nul
        data.extend_from_slice(value.as_bytes());
        png_chunk(b"iTXt", &data)
    }
}

/// Rebuild a PNG keeping chunks for which `keep` is true; `extra` chunks
/// (eXIf, text…) are inserted right before the first IDAT.
fn png_rebuild(
    d: &[u8],
    keep: &dyn Fn(&[u8; 4], &[u8]) -> bool,
    extra: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    let chunks = parse_png(d)?;
    let mut out = Vec::with_capacity(d.len());
    out.extend_from_slice(&PNG_SIG);
    let mut pending = true;
    for c in &chunks {
        if pending && (&c.ty == b"IDAT" || &c.ty == b"IEND") {
            for e in extra {
                out.extend_from_slice(e);
            }
            pending = false;
        }
        if keep(&c.ty, c.data) {
            out.extend_from_slice(c.raw);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- WebP ---

struct WChunk<'a> {
    id: [u8; 4],
    data: &'a [u8],
}

fn parse_webp(d: &[u8]) -> Result<Vec<WChunk<'_>>, String> {
    if d.len() < 12 || &d[..4] != b"RIFF" || &d[8..12] != b"WEBP" {
        return Err(err("not a WebP"));
    }
    let riff_end = (u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize + 8).min(d.len());
    let mut pos = 12;
    let mut out = Vec::new();
    while pos + 8 <= riff_end {
        let id = [d[pos], d[pos + 1], d[pos + 2], d[pos + 3]];
        let len = u32::from_le_bytes([d[pos + 4], d[pos + 5], d[pos + 6], d[pos + 7]]) as usize;
        let start = pos + 8;
        let end = start
            .checked_add(len)
            .ok_or_else(|| err("corrupt WebP chunk"))?;
        if end > d.len() {
            return Err(err("truncated WebP chunk"));
        }
        out.push(WChunk {
            id,
            data: &d[start..end],
        });
        pos = end + (len & 1);
    }
    Ok(out)
}

fn webp_write(chunks: &[(Vec<u8>, [u8; 4])]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(b"WEBP");
    for (data, id) in chunks {
        body.extend_from_slice(id);
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(data);
        if data.len() & 1 == 1 {
            body.push(0);
        }
    }
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

const WEBP_KEEP: &[&[u8; 4]] = &[
    b"VP8 ", b"VP8L", b"VP8X", b"ALPH", b"ANIM", b"ANMF", b"ICCP",
];
const VP8X_ICC: u8 = 0x20;
const VP8X_ALPHA: u8 = 0x10;
const VP8X_EXIF: u8 = 0x08;
const VP8X_XMP: u8 = 0x04;

/// Canvas size and alpha flag of a simple (non-VP8X) WebP image chunk.
fn webp_simple_info(id: &[u8; 4], data: &[u8]) -> Option<(u32, u32, bool)> {
    match id {
        b"VP8 " if data.len() >= 10 && data[3..6] == [0x9D, 0x01, 0x2A] => {
            let w = u16::from_le_bytes([data[6], data[7]]) & 0x3FFF;
            let h = u16::from_le_bytes([data[8], data[9]]) & 0x3FFF;
            Some((w as u32, h as u32, false))
        }
        b"VP8L" if data.len() >= 5 && data[0] == 0x2F => {
            let bits = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let w = (bits & 0x3FFF) + 1;
            let h = ((bits >> 14) & 0x3FFF) + 1;
            let alpha = (bits >> 28) & 1 == 1;
            Some((w, h, alpha))
        }
        _ => None,
    }
}

fn webp_meta(d: &[u8]) -> Result<RawMeta, String> {
    let mut m = RawMeta::default();
    for c in parse_webp(d)? {
        match &c.id {
            b"EXIF" => {
                let data = c.data.strip_prefix(EXIF_PREFIX).unwrap_or(c.data);
                m.exif = Some(data.to_vec());
            }
            b"XMP " => m.xmp = Some(String::from_utf8_lossy(c.data).into_owned()),
            b"ICCP" => m.icc = true,
            id if !WEBP_KEEP.contains(&id) => m.other.push(format!("WebP {}", latin1(id))),
            _ => {}
        }
    }
    Ok(m)
}

/// Rebuild a WebP. Image chunks are kept as-is; `keep_meta` keeps the
/// original EXIF / XMP chunks; `exif` replaces the EXIF chunk.
fn webp_rebuild(d: &[u8], keep_meta: bool, exif: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let chunks = parse_webp(d)?;
    let mut kept: Vec<(Vec<u8>, [u8; 4])> = Vec::new();
    let mut xmp: Option<Vec<u8>> = None;
    for c in &chunks {
        match &c.id {
            b"EXIF" => {}
            b"XMP " => {
                if keep_meta {
                    xmp = Some(c.data.to_vec());
                }
            }
            id if WEBP_KEEP.contains(&id) => kept.push((c.data.to_vec(), c.id)),
            _ => {
                if keep_meta {
                    kept.push((c.data.to_vec(), c.id));
                }
            }
        }
    }
    let need_ext = exif.is_some() || xmp.is_some();
    let has_vp8x = kept.first().map(|(_, id)| id == b"VP8X").unwrap_or(false);
    if need_ext && !has_vp8x {
        let (data, id) = kept.first().ok_or_else(|| err("empty WebP"))?;
        let (w, h, alpha) =
            webp_simple_info(id, data).ok_or_else(|| err("unsupported WebP layout"))?;
        let mut x = vec![0u8; 10];
        if alpha {
            x[0] |= VP8X_ALPHA;
        }
        x[4..7].copy_from_slice(&(w - 1).to_le_bytes()[..3]);
        x[7..10].copy_from_slice(&(h - 1).to_le_bytes()[..3]);
        kept.insert(0, (x, *b"VP8X"));
    }
    if let Some((x, id)) = kept.first_mut() {
        if id == b"VP8X" && !x.is_empty() {
            x[0] &= !(VP8X_EXIF | VP8X_XMP);
            if exif.is_some() {
                x[0] |= VP8X_EXIF;
            }
            if xmp.is_some() {
                x[0] |= VP8X_XMP;
            }
            let has_icc = chunks.iter().any(|c| &c.id == b"ICCP");
            if !has_icc {
                x[0] &= !VP8X_ICC;
            }
        }
    }
    if let Some(e) = exif {
        kept.push((e.to_vec(), *b"EXIF"));
    }
    if let Some(x) = xmp {
        kept.push((x, *b"XMP "));
    }
    Ok(webp_write(&kept))
}

// -------------------------------------------------------------- public ---

pub fn read_meta(fmt: Fmt, d: &[u8]) -> Result<RawMeta, String> {
    match fmt {
        Fmt::Jpeg => jpeg_meta(d),
        Fmt::Png => png_meta(d),
        Fmt::Webp => webp_meta(d),
    }
}

/// Remove every metadata block. `exif` (usually an Orientation-only TIFF)
/// is written back when given.
///
/// Only the container is rebuilt: the compressed image data is copied byte
/// for byte, never decoded and encoded again. The pixels travel untouched,
/// only their luggage is left behind, so a cleaned copy loses no quality.
pub fn strip(fmt: Fmt, d: &[u8], exif: Option<&[u8]>) -> Result<Vec<u8>, String> {
    match fmt {
        Fmt::Jpeg => jpeg_rebuild(d, &jpeg_keep_on_strip, exif, false),
        Fmt::Png => {
            let extra: Vec<Vec<u8>> = exif.map(|e| png_chunk(b"eXIf", e)).into_iter().collect();
            png_rebuild(d, &|ty, _| png_keep_on_strip(ty), &extra)
        }
        Fmt::Webp => webp_rebuild(d, false, exif),
    }
}

/// Keys of PNG text chunks replaced by the edit form (lowercase).
pub const PNG_EDIT_KEYS: &[&str] = &[
    "artist",
    "author",
    "copyright",
    "description",
    "comment",
    "software",
];

/// XMP properties that repeat when the picture was taken or digitized.
const XMP_DATES: &[&str] = &[
    "exif:DateTimeOriginal",
    "exif:DateTimeDigitized",
    "photoshop:DateCreated",
    "xmp:CreateDate",
];

/// The XMP packet without `XMP_DATES`, written as elements or as attributes.
fn without_dates(xmp: &str) -> String {
    let mut out = xmp.to_string();
    for name in XMP_DATES {
        let close = format!("</{name}>");
        let mut from = 0;
        while let Some(at) = out[from..].find(name).map(|i| from + i) {
            from = at + name.len();
            let before = out[..at].chars().next_back();
            let element = out[..at].ends_with('<') && out[from..].starts_with([' ', '>', '/']);
            let end = if element {
                let Some(gt) = out[from..].find('>').map(|i| from + i) else {
                    break;
                };
                if out[..gt].ends_with('/') {
                    Some(gt + 1)
                } else {
                    out[gt..].find(&close).map(|i| gt + i + close.len())
                }
            } else if before.is_some_and(char::is_whitespace) {
                let value = out[from..]
                    .trim_start()
                    .strip_prefix('=')
                    .map(str::trim_start);
                value.and_then(|v| {
                    let quote = v.chars().next().filter(|c| matches!(c, '"' | '\''))?;
                    let len = v[1..].find(quote)?;
                    Some(out.len() - v.len() + len + 2)
                })
            } else {
                None
            };
            if let Some(end) = end {
                let start = if element {
                    at - 1 // its "<"
                } else {
                    out[..at].trim_end().len()
                };
                out.replace_range(start..end, "");
                from = start;
            }
        }
    }
    out
}

/// Rewrites every XMP block of the file without its dates.
fn strip_xmp_dates(fmt: Fmt, d: &[u8]) -> Result<Vec<u8>, String> {
    let clean = |packet: &[u8]| match std::str::from_utf8(packet) {
        Ok(text) => without_dates(text).into_bytes(),
        Err(_) => packet.to_vec(),
    };
    match fmt {
        Fmt::Jpeg => {
            let mut out = Vec::with_capacity(d.len());
            let mut done = 0;
            for it in parse_jpeg(d)?.items {
                let JItem::Seg {
                    marker: 0xE1,
                    start,
                    end,
                } = it
                else {
                    continue;
                };
                let Some(packet) = jpeg_payload(d, start, end).strip_prefix(XMP_PREFIX) else {
                    continue;
                };
                let packet = clean(packet);
                out.extend_from_slice(&d[done..start]);
                out.extend_from_slice(&[0xFF, 0xE1]);
                let len = 2 + XMP_PREFIX.len() + packet.len();
                out.extend_from_slice(&(len as u16).to_be_bytes());
                out.extend_from_slice(XMP_PREFIX);
                out.extend_from_slice(&packet);
                done = end;
            }
            out.extend_from_slice(&d[done..]);
            Ok(out)
        }
        Fmt::Png => {
            let mut out = PNG_SIG.to_vec();
            for c in parse_png(d)? {
                let text = matches!(&c.ty, b"tEXt" | b"zTXt" | b"iTXt");
                match text.then(|| png_text(&c.ty, c.data)).flatten() {
                    Some((key, value)) if key == "XML:com.adobe.xmp" => {
                        let mut data = key.into_bytes();
                        data.extend_from_slice(&[0, 0, 0, 0, 0]);
                        data.extend(without_dates(&value).into_bytes());
                        out.extend(png_chunk(b"iTXt", &data));
                    }
                    _ => out.extend_from_slice(c.raw),
                }
            }
            Ok(out)
        }
        Fmt::Webp => {
            let chunks: Vec<(Vec<u8>, [u8; 4])> = parse_webp(d)?
                .iter()
                .map(|c| {
                    let data = if &c.id == b"XMP " {
                        clean(c.data)
                    } else {
                        c.data.to_vec()
                    };
                    (data, c.id)
                })
                .collect();
            Ok(webp_write(&chunks))
        }
    }
}

/// Replace the EXIF block (None = remove it) and, for PNG, the edited text
/// chunks. With `new_date`, the dates that XMP and the PNG "Creation Time" text
/// hold go too. Every other block is kept.
pub fn rewrite(
    fmt: Fmt,
    d: &[u8],
    exif: Option<&[u8]>,
    png_texts: &[(String, String)],
    new_date: bool,
) -> Result<Vec<u8>, String> {
    let out = match fmt {
        Fmt::Jpeg => jpeg_rebuild(
            d,
            &|marker, p| !(marker == 0xE1 && p.starts_with(EXIF_PREFIX)),
            exif,
            true,
        ),
        Fmt::Png => {
            let mut extra: Vec<Vec<u8>> = exif.map(|e| png_chunk(b"eXIf", e)).into_iter().collect();
            for (k, v) in png_texts {
                extra.push(png_text_chunk(k, v));
            }
            png_rebuild(
                d,
                &|ty, data| match ty {
                    b"eXIf" => false,
                    b"tEXt" | b"zTXt" | b"iTXt" => match png_text(ty, data) {
                        Some((k, _)) => {
                            let k = k.to_lowercase();
                            !(PNG_EDIT_KEYS.contains(&k.as_str())
                                || new_date && k == "creation time")
                        }
                        None => true,
                    },
                    _ => true,
                },
                &extra,
            )
        }
        Fmt::Webp => webp_rebuild(d, true, exif),
    }?;
    if new_date {
        strip_xmp_dates(fmt, &out)
    } else {
        Ok(out)
    }
}

/// Compressed image payload only (for "pixels untouched" checks in tests).
#[cfg(test)]
pub fn image_payload(fmt: Fmt, d: &[u8]) -> Vec<u8> {
    match fmt {
        Fmt::Jpeg => {
            let j = parse_jpeg(d).unwrap();
            let mut v = Vec::new();
            for it in &j.items {
                match *it {
                    JItem::Seg { marker, start, end }
                        if !((0xE0..=0xEF).contains(&marker) || marker == 0xFE) =>
                    {
                        v.extend_from_slice(&d[start..end])
                    }
                    JItem::Entropy { start, end } => v.extend_from_slice(&d[start..end]),
                    _ => {}
                }
            }
            v
        }
        Fmt::Png => parse_png(d)
            .unwrap()
            .iter()
            .filter(|c| &c.ty == b"IDAT")
            .flat_map(|c| c.data.to_vec())
            .collect(),
        Fmt::Webp => parse_webp(d)
            .unwrap()
            .iter()
            .filter(|c| [b"VP8 ", b"VP8L", b"ALPH", b"ANMF"].contains(&&c.id))
            .flat_map(|c| c.data.to_vec())
            .collect(),
    }
}
