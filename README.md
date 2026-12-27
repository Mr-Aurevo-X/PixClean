# PixClean

A local image metadata cleaner for Windows: see what a JPEG, PNG or WebP file says about you (camera, date, GPS location, author…), edit it, or strip it all without re-encoding the picture.

[![Latest release](https://img.shields.io/github/v/release/MrAurevo/PixClean?style=flat-square&label=&color=e53935)](https://github.com/MrAurevo/PixClean/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-informational?style=flat-square)

![PixClean](docs/screenshots/ui.png)

## Features

- Add JPEG, PNG and WebP images by drag and drop or with the **Add** button; each card shows a thumbnail, the format, the size and badges for EXIF, GPS, XMP and text metadata.
- **Metadata present**: every field is listed with a plain-language name, a one-line explanation and its value (EXIF, GPS, XMP, comments and text chunks, IPTC, ICC profile, JFIF thumbnail, data after the end of the image).
- **Clean**: removes EXIF, GPS, XMP, IPTC, comments, text chunks, embedded thumbnails and trailing data, and writes `name_clean.ext` next to the original. The image data is copied byte for byte, never re-encoded: no quality loss. The colour profile and the orientation are kept.
- **Edit**: add or change author, copyright, description, software, date and GPS coordinates (or remove the GPS position), saved as `name_edited.ext`.
- **The original file is never changed or replaced**: a new copy gets `_clean`, `_edited`, then `_clean_2` and so on.
- **Clean all** for the whole list.
- French and English interface, chosen in the app.
- No account, no telemetry: your images never leave your PC.

PixClean removes what is stored in the file. It cannot remove what the picture itself shows (faces, street signs, screens, reflections): check before you share.

## Download

Get the latest version from [Releases](https://github.com/MrAurevo/PixClean/releases/latest):

- **`PixClean_<version>_x64-setup.exe`**: the installer. It installs for the current user, without administrator rights, and adds a Start menu shortcut. Uninstall it from Windows Settings › Apps. To update, run the newer installer: your preferences are kept.

Check the download against the SHA-256 published with the release:

```powershell
Get-FileHash .\PixClean_2.2.0_x64-setup.exe -Algorithm SHA256
```

```bash
sha256sum PixClean_2.2.0_x64-setup.exe
```

PixClean needs the Microsoft Edge WebView2 runtime, which Windows 10 and 11 normally include; the installer fetches it if it is missing.

> [!NOTE]
> **SmartScreen or antivirus warning?** The app is not code-signed, so Windows SmartScreen may warn about an unknown publisher, and an antivirus may flag it by mistake (false positive). Check that the file comes from the [releases](https://github.com/MrAurevo/PixClean/releases) and that its SHA-256 matches the one published there, then choose "More info" › "Run anyway". If it does not match, do not run it. Never turn off your antivirus for it: when in doubt, build it from source.

Requirements: Windows 10 or 11, 64-bit.

## Privacy

- No telemetry, no account, no analytics. Your images, their metadata and their file names are never sent anywhere.
- The only network request PixClean makes on its own is the optional version check: it reads the latest release from `api.github.com`. Turn it off in **About**; then PixClean makes no network request except the links you click.
- When a newer version exists, a banner offers to open its release page. The app never downloads or installs anything by itself.
- Everything stays on this PC: the `_clean` and `_edited` copies next to your images, your language and update-check choice in `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (shared with other Mr-Aurevo-X apps), a skipped version in `%LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json`, the WebView2 cache in `%LOCALAPPDATA%\be.mraurevo.pixclean\`. **About** lists these paths.

Details: [PRIVACY.md](PRIVACY.md).

## Build from source

PixClean is a [Tauri 2](https://tauri.app) app: a Rust backend in `src-tauri/` and an HTML/JS interface in `ui/`. You need Node.js, stable Rust (MSVC toolchain) and the WebView2 runtime.

```powershell
npm ci
npm test
cd src-tauri
cargo test
cd ..
npm run desktop
```

Installer (NSIS):

```powershell
.\Build.cmd
```

`Build.cmd` runs `npm run build` (`tauri build`). The installer lands in `src-tauri\target\release\bundle\nsis\`. `Lancer.cmd` starts the local release build if there is one, otherwise dev mode.

- `src-tauri/src/containers.rs` reads and rebuilds the JPEG, PNG and WebP containers; `meta.rs` analyses, cleans and edits; `tests.rs` checks them on synthetic images.
- `src-tauri/examples/pixclean_cli.rs` is a small command-line front end for manual checks; `tests/make_fixtures.py` makes synthetic test images (never real photos).
- `ui/vendor/pc-command-kit/` is a copy of the Mr-Aurevo-X UI kit; `ui/legal/` holds the legal texts shown in **About**. More: [RELEASES.md](RELEASES.md), [ISOLATION.md](ISOLATION.md).

### Legacy Python version

Versions up to 2.0.2 were built with Python, pywebview and PyInstaller. That code is no longer in the source tree; it stays in the Git history. Migration notes: [docs/MIGRATION-TAURI.md](docs/MIGRATION-TAURI.md).

## Support the project

If PixClean is useful to you, you can support the author: https://mraurevo.com/#support. Donations are voluntary, not a license fee, and buy no support, update or right; see [TERMS.md](TERMS.md).

## Security

Please report vulnerabilities privately: see [SECURITY.md](SECURITY.md).

## Contributing

Issues are welcome (bugs, ideas); pull requests are not accepted. Never attach a real photo to an issue. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Disclaimer

> [!IMPORTANT]
> **Provided as is, without warranty of any kind.** You use it at your own risk. To the extent permitted by law, the author is not liable for any damage or loss of data.
>
> **The only official downloads are the [releases of this repository](https://github.com/MrAurevo/PixClean/releases).** The author is not responsible for copies, modified versions or downloads offered anywhere else.

## License

PixClean is free software under the GNU General Public License, version 3 or later: GPL-3.0-or-later, see [LICENSE](LICENSE) (unofficial French summary: [LICENSE.fr.md](LICENSE.fr.md)). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); name and logo in [TRADEMARK.md](TRADEMARK.md).

Versions 2.1.1 and earlier were released under the PolyForm Noncommercial License 1.0.0 and stay under that licence.

---

https://mraurevo.com
