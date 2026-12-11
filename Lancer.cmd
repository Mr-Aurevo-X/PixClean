:: Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
:: SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X - PixClean - 100% local - free - updates not guaranteed
REM Dev launcher: release exe if built, else "tauri dev" (hot reload of ui\).
REM Legacy Python launcher: _legacy-python\Lancer-python.cmd
cd /d "%~dp0"
if exist "%~dp0src-tauri\target\release\pixclean.exe" (
  start "" /D "%~dp0" "%~dp0src-tauri\target\release\pixclean.exe"
  exit /b 0
)
if not exist "node_modules\@tauri-apps\cli\" (
  call npm install --no-fund --no-audit || exit /b 1
)
call npm run desktop
