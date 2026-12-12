# Release channels

PixClean ships through the GitHub Releases of this repository:

**https://github.com/Mr-Aurevo-X/PixClean/releases**

Releases carry:

| Asset | What it is |
|:--|:--|
| `PixClean_<version>_x64-setup.exe` | **Recommended.** NSIS installer: per-user install (no admin), Start-menu shortcut, uninstaller. |
| `PixClean_<version>_x64-setup.zip` | Transition only, up to 2.2.0: the same installer in a zip. PixClean 2.0.2 and older only announce a new version when the release has a `PixClean.exe` or a `.zip`, so this zip lets them see 2.2.0. It will be dropped from the next release, which will ship the installer alone. |

Updates are never downloaded by the app: when the optional version check finds a newer release, it only offers to open the release page.

## Stable

Production tags (`vX.Y.Z`) on the default branch. GitHub "Latest" non-prerelease. Use this unless you are testing.

## Beta

Prerelease tags named `*-beta.*` (GitHub prerelease flag). Expect breakage. Not for daily machines.

## Nightly / Dev

Convention only: `nightly-YYYYMMDD`. There is no automated nightly build; build from source to try unreleased changes.

## Isolation

Keep the installer of a known-good version and use Windows Sandbox when you want the app to outlive host OS churn. See `ISOLATION.md`.
