# Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
"""Compare the Rust cleaner with the legacy Python one on synthetic fixtures.

Usage: python tests/verify.py <cli.exe> <work_dir>
Copies tests/fixtures into <work_dir>, cleans each image with both engines,
then checks metadata removal and pixel equality (Pillow decode).
"""
import json
import shutil
import subprocess
import sys
import types
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent.parent
CLI = Path(sys.argv[1])
WORK = Path(sys.argv[2])
FIX = ROOT / "tests" / "fixtures"

sys.modules["webview"] = types.ModuleType("webview")  # host.py imports it at top level
sys.path.insert(0, str(ROOT / "_legacy-python" / "host"))
import host as legacy  # noqa: E402

SENSITIVE = [b"Jean Testeur", b"TestMake", b"TestCam", b"SN-123456789", b"Secret",
             b"secret", b"FakeEditor", b"adobe:ns:meta", b"Photoshop 3.0", b"Ducky", b"prVt"]


def run(*args):
    out = subprocess.run([str(CLI), *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if out.returncode:
        raise SystemExit(out.stderr)
    return json.loads(out.stdout)


def pixels(path):
    with Image.open(path) as im:
        im.load()
        frames = []
        try:
            from PIL import ImageSequence
            for fr in ImageSequence.Iterator(im):
                frames.append(fr.convert("RGBA").tobytes())
        except Exception:
            frames.append(im.convert("RGBA").tobytes())
        return im.format, im.size, im.mode, frames, im.getexif(), dict(im.info)


def diff_stats(a, b):
    with Image.open(a) as x, Image.open(b) as y:
        x = x.convert("RGBA"); y = y.convert("RGBA")
        if x.size != y.size:
            return f"size {x.size} vs {y.size}"
        d = ImageChops.difference(x, y)
        ext = d.getextrema()
        return "identical" if all(hi == 0 for _, hi in ext) else f"max channel diff {max(hi for _, hi in ext)}"


if WORK.exists():
    shutil.rmtree(WORK)
(WORK / "rust").mkdir(parents=True)
(WORK / "py").mkdir(parents=True)
failures = 0
rows = []
for src in sorted(FIX.iterdir()):
    r_in = WORK / "rust" / src.name
    p_in = WORK / "py" / src.name
    shutil.copy2(src, r_in)
    shutil.copy2(src, p_in)
    before = run("analyze", r_in)[0]
    res = run("strip", r_in)[0]
    if not res.get("ok"):
        print("FAIL", src.name, res); failures += 1; continue
    out = Path(res["outPath"])
    raw = out.read_bytes()
    leaks = [s.decode() for s in SENSITIVE if s in raw]
    fmt0, size0, mode0, px0, _, _ = pixels(src)
    fmt1, size1, mode1, px1, exif1, info1 = pixels(out)
    exif_keys = sorted(int(k) for k in exif1.keys())
    gps = bool(exif1.get_ifd(0x8825))
    orient0 = Image.open(src).getexif().get(0x0112, 1)
    orient1 = exif1.get(0x0112, 1)
    meta_left = [k for k in info1 if k in ("xmp", "XML:com.adobe.xmp", "comment", "photoshop",
                                         "Author", "Comment", "Description")]
    same_px = (px0 == px1) and size0 == size1 and mode0 == mode1
    ok = (not leaks) and same_px and not gps and exif_keys in ([], [0x0112]) and not meta_left \
        and res["afterHasAny"] is False and orient0 == orient1
    # Python legacy.
    py = legacy._strip_path(p_in)
    py_vs_orig = diff_stats(src, py["outPath"])
    rows.append((src.name, before["metaCount"], src.stat().st_size, res["sizeBytes"], Path(py["outPath"]).stat().st_size,
                 "identical" if same_px else "DIFFERENT", py_vs_orig, leaks, exif_keys, meta_left,
                 "icc" if "icc_profile" in info1 else "-", "icc" if "icc_profile" in Image.open(py["outPath"]).info else "-"))
    if not ok:
        failures += 1
        print("FAIL", src.name, dict(orient=(orient0, orient1), leaks=leaks, same_px=same_px, gps=gps, exif=exif_keys, left=meta_left, res=res))

print(f"{'file':28} {'meta':>4} {'orig':>7} {'rust':>7} {'py':>7}  rust-pixels  py-pixels            exif-left  ICC r/py")
for r in rows:
    print(f"{r[0]:28} {r[1]:>4} {r[2]:>7} {r[3]:>7} {r[4]:>7}  {r[5]:11}  {r[6]:20} {str(r[8]):10} {r[10]}/{r[11]}")
print("FAILURES:", failures)
sys.exit(1 if failures else 0)
