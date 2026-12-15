# Isolated runtime (Windows)

PixClean is a **Windows desktop** app built with **Tauri v2**: a small native Rust binary that renders its HTML/JS UI with the **Microsoft Edge WebView2 Runtime** (built into Windows 10/11). It needs no Python, no admin rights and no network: images are processed locally (the only optional call is the GitHub version check, which can be turned off in **About**).

A Linux Docker image cannot run it. Isolation means a **frozen Windows runtime**, not a container OS swap.

## 1. Keep a known-good installer

Each GitHub Release ships `PixClean_<version>_x64-setup.exe` (NSIS, per-user install). Keep the installer of a version that works for you: reinstalling it restores that exact build. Preferences live outside the install folder and survive reinstalls. The release also ships `SHA256SUMS.txt`: keep it with the installer to check the file before reinstalling (see `RELEASES.md`).

## 2. Windows Sandbox

Create a `.wsb` file (example):

```xml
<Configuration>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>C:\path\to\folder-with-setup</HostFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>cmd.exe /c echo Run PixClean_*_x64-setup.exe from the mapped folder</Command>
  </LogonCommand>
</Configuration>
```

Run the setup inside the sandbox. Windows Sandbox includes WebView2 on current Windows builds; on older ones, install the WebView2 Runtime first.

## 3. Building from source

Pinned toolchain: Rust stable (see `rust-version` in `src-tauri/Cargo.toml`), Node.js LTS, `@tauri-apps/cli` pinned in `package.json`, Rust crates locked in `src-tauri/Cargo.lock`. `Build.cmd` produces the same NSIS installer.

## 4. No OS-forever promise

The publisher does **not** guarantee future Windows builds. Keeping an installer + sandbox is how the app stays usable without waiting for patches.

## 5. Windows SmartScreen ("potentially unsafe")

Windows may flag the app as **potentially unsafe** or show "Windows protected your PC": official installers are **not Authenticode-signed** (no paid publisher code-signing certificate) and may lack Microsoft download reputation. That is a **SmartScreen reputation warning**, not an antivirus malware verdict. You can build from source with `Build.cmd` if you prefer. Check the installer against `SHA256SUMS.txt` from the same release. See also `TERMS.md`.
