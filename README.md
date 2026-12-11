# PixClean

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

**EXIF · GPS · XMP metadata stripper for Windows: 100% local, 100% free, no re-encoding.**

No telemetry. Updates are best-effort and not guaranteed.

---

## Screenshot

![PixClean](docs/screenshots/ui.png)

## Download

**[➜ Latest release (PixClean_x.y.z_x64-setup.exe)](https://github.com/Mr-Aurevo-X/PixClean/releases/latest)**

Download the `PixClean_<version>_x64-setup.exe` installer and run it (per-user install, no admin rights). To uninstall, use Windows Settings › Apps.

Windows may flag the app as potentially unsafe: the binaries are not Authenticode-signed (no paid publisher certificate). That is a SmartScreen reputation warning, not an antivirus verdict.

---

## Features

- **Drag & drop** JPEG · PNG · WebP images, or use the **Add** button.
- **Detection** of EXIF, GPS, XMP, IPTC and comment metadata.
- **"Metadata present" panel**: when an image is selected, every field is listed with a plain-language name, a short explanation ("GPS = location", "Artist = author"…) and its current value. Images with no metadata show an explicit empty state.
- **Add / edit**: an always-visible form to add or change Author, Copyright, Description, Software, Capture date and GPS coordinates, even on a bare image. **Save with this metadata** writes a `name_edited.ext` copy.
- **Lossless cleaning**: strips EXIF, GPS, XMP, IPTC, comments and private blocks **without re-encoding** the image (identical pixels; color profile and orientation kept) and saves a `name_clean.ext` copy next to the original. **The original is never modified.**
- Thumbnail preview, file size, dimensions, format. French / English interface.

100% offline (Tauri + Rust).

---

## Privacy

- **100% local**: your images never leave your PC.
- The only optional network call is the GitHub Releases version check, which can be turned off in **About**.
- Free for personal, noncommercial use. See [`PRIVACY.md`](PRIVACY.md) and [`TERMS.md`](TERMS.md).

---

## Build (dev)

Requirements: Rust (stable), Node.js, WebView2 (included in Windows 11).

```bat
Build.cmd
```

This produces `src-tauri/target/release/bundle/nsis/PixClean_<version>_x64-setup.exe`.
Dev run: `Lancer.cmd` (`npm run desktop`, live reload of `ui/`).

- UI: `ui/` (HTML/JS) plus `ui/tauri-bridge.js` (bridge to the Rust `invoke` commands).
- Engine: `src-tauri/src/` (`containers.rs` = JPEG/PNG/WebP containers, `meta.rs` = analysis / editing).
- Tests: `cargo test` in `src-tauri/`, then `python tests/make_fixtures.py` and `python tests/verify.py <pixclean_cli.exe> <folder>` (synthetic images, compared with the former Python engine).
- Former Python version (pywebview + PyInstaller): `_legacy-python/`. Details: [`docs/MIGRATION-TAURI.md`](docs/MIGRATION-TAURI.md).

---

## Support

Optional tips (the app stays free):

[![Crypto](https://img.shields.io/badge/Crypto-tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

This is a read-only public distribution: no pull requests or issues (see [`CONTRIBUTING.md`](CONTRIBUTING.md)).

---

## License

PixClean is licensed under the **PolyForm Noncommercial License 1.0.0**: see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). Trademarks: [`TRADEMARK.md`](TRADEMARK.md).

Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.

---

Dreamed by **Mr-Aurevo-X**. Cursor made the dream real.

[Discord](https://discord.com/users/406891052516114442) · [Crypto tips](https://github.com/Mr-Aurevo-X#user-content-support)
