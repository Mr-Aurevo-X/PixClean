:: SPDX-License-Identifier: GPL-3.0-or-later
:: Copyright (C) 2026 Mr-Aurevo-X
:: Author: Mr-Aurevo-X

@echo off
REM Tauri v2 build -> src-tauri\target\release\bundle\nsis\PixClean_<ver>_x64-setup.exe
cd /d "%~dp0"
REM Keep the builder's user folder out of the binary: panic messages carry the
REM source paths of the crates (%USERPROFILE%\.cargo\registry\...).
if "%USERPROFILE%"=="%USERPROFILE: =%" (set "RUSTFLAGS=--remap-path-prefix=%USERPROFILE%=~") else (echo Warning: the user folder contains a space, source paths are not remapped.)
if not exist "node_modules\@tauri-apps\cli\" (
  call npm install --no-fund --no-audit || exit /b 1
)
call npm run build || (echo Build failed. & exit /b 1)
for %%F in ("src-tauri\target\release\bundle\nsis\*-setup.exe") do (
  echo OK: %%~fF
)
