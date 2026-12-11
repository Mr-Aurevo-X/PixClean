# Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
"""Generate synthetic test images full of metadata (never real photos).

Usage: python tests/make_fixtures.py [out_dir]   (default: tests/fixtures)
"""
import io
import struct
import sys
import zlib
from pathlib import Path

from PIL import Image, ImageCms, ImageDraw
from PIL.PngImagePlugin import PngInfo

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent / "fixtures")
OUT.mkdir(parents=True, exist_ok=True)

XMP = (b'<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/">'
       b'<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description '
       b'xmlns:dc="http://purl.org/dc/elements/1.1/" dc:creator="Jean Testeur" '
       b'xmlns:exif="http://ns.adobe.com/exif/1.0/" exif:GPSLatitude="48,51.5N"/></rdf:RDF></x:xmpmeta>'
       b'<?xpacket end="w"?>')
ICC = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()


def picture(w=320, h=200, mode="RGB"):
    im = Image.new(mode, (w, h))
    d = ImageDraw.Draw(im)
    for x in range(0, w, 8):
        d.line([(x, 0), (w - x, h)], fill=(x % 256, (x * 3) % 256, 200) + ((128,) if mode == "RGBA" else ()))
    d.rectangle([20, 20, 120, 90], fill=(255, 40, 40) + ((255,) if mode == "RGBA" else ()))
    d.text((140, 30), "PixClean test", fill=(255, 255, 255) + ((255,) if mode == "RGBA" else ()))
    return im


def exif_block(orientation=6):
    ex = Image.Exif()
    ex[0x010F] = "TestMake"          # Make
    ex[0x0110] = "TestCam 3000"      # Model
    ex[0x013B] = "Jean Testeur"      # Artist
    ex[0x8298] = "(c) Test"          # Copyright
    ex[0x0131] = "FakeEditor 1.0"    # Software
    ex[0x0132] = "2024:05:06 07:08:09"
    ex[0x010E] = "Secret description"
    ex[0x0112] = orientation
    exif_ifd = ex.get_ifd(0x8769)
    exif_ifd[0x9003] = "2024:05:06 07:08:09"
    exif_ifd[0xA431] = "SN-123456789"   # BodySerialNumber
    exif_ifd[0x829A] = (1, 125)
    gps = ex.get_ifd(0x8825)
    gps[0] = b"\x02\x03\x00\x00"
    gps[1] = "N"
    gps[2] = (48.0, 51.0, 29.88)
    gps[3] = "E"
    gps[4] = (2.0, 17.0, 40.2)
    gps[6] = 35.5
    return ex


def jpeg_insert(data: bytes, segments: list[bytes]) -> bytes:
    """Insert raw marker segments right after SOI."""
    return data[:2] + b"".join(segments) + data[2:]


def seg(marker: int, payload: bytes) -> bytes:
    return bytes([0xFF, marker]) + struct.pack(">H", len(payload) + 2) + payload


def make_jpegs():
    im = picture()
    buf = io.BytesIO()
    im.save(buf, "JPEG", quality=88, exif=exif_block(6), icc_profile=ICC)
    data = buf.getvalue()
    iptc = b"Photoshop 3.0\x008BIM\x04\x04\x00\x00\x00\x00\x00\x10\x1c\x02\x50\x00\x0cJean Testeur\x00\x00"
    extra = [seg(0xE1, b"http://ns.adobe.com/xap/1.0/\x00" + XMP), seg(0xED, iptc),
             seg(0xFE, b"Commentaire secret: 12 rue du Test"), seg(0xEC, b"Ducky\x00\x01\x00\x04\x00\x00\x00\x3c")]
    # Insert after JFIF APP0 if present, else after SOI.
    (OUT / "photo_full.jpg").write_bytes(jpeg_insert(data, extra))

    # Progressive JPEG + secondary image appended after EOI (MPF-like trailer).
    buf = io.BytesIO()
    im.save(buf, "JPEG", quality=80, progressive=True, exif=exif_block(1))
    second = io.BytesIO()
    picture(64, 48).save(second, "JPEG", exif=exif_block(1))
    (OUT / "progressive_trailer.jpg").write_bytes(buf.getvalue() + second.getvalue())

    # Bare JPEG (no metadata at all) with restart markers.
    buf = io.BytesIO()
    picture().convert("L").save(buf, "JPEG", quality=90)
    (OUT / "bare.jpeg").write_bytes(buf.getvalue())

    # CMYK JPEG (Adobe APP14 must survive).
    buf = io.BytesIO()
    picture().convert("CMYK").save(buf, "JPEG", quality=90, exif=exif_block(1))
    (OUT / "cmyk.jpg").write_bytes(buf.getvalue())


def make_pngs():
    im = picture(mode="RGBA")
    info = PngInfo()
    info.add_text("Author", "Jean Testeur")
    info.add_text("Comment", "Commentaire secret", zip=True)
    info.add_itxt("Description", "Légende avec accents — été", lang="fr")
    info.add_itxt("XML:com.adobe.xmp", XMP.decode())
    buf = io.BytesIO()
    im.save(buf, "PNG", pnginfo=info, exif=exif_block(1), icc_profile=ICC, dpi=(300, 300))
    data = buf.getvalue()
    # Add a tIME chunk + a private ancillary chunk before IEND.
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    tail = chunk(b"tIME", struct.pack(">HBBBBB", 2024, 5, 6, 7, 8, 9)) + chunk(b"prVt", b"private-data")
    (OUT / "graphic_full.png").write_bytes(data[:-12] + tail + data[-12:])

    buf = io.BytesIO()
    picture().convert("P").save(buf, "PNG")
    (OUT / "palette_bare.png").write_bytes(buf.getvalue())


def make_webps():
    im = picture()
    buf = io.BytesIO()
    im.save(buf, "WEBP", quality=85, exif=exif_block(3), icc_profile=ICC, xmp=XMP)
    (OUT / "lossy_full.webp").write_bytes(buf.getvalue())

    buf = io.BytesIO()
    picture(mode="RGBA").save(buf, "WEBP", lossless=True, exif=exif_block(1))
    (OUT / "lossless_alpha.webp").write_bytes(buf.getvalue())

    buf = io.BytesIO()
    im.save(buf, "WEBP", quality=70)
    (OUT / "simple_bare.webp").write_bytes(buf.getvalue())

    buf = io.BytesIO()
    picture(mode="RGBA").save(buf, "WEBP", lossless=True)
    (OUT / "simple_lossless_bare.webp").write_bytes(buf.getvalue())


make_jpegs()
make_pngs()
make_webps()
for p in sorted(OUT.iterdir()):
    print(f"{p.name:32} {p.stat().st_size:8} o")
