:: Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
:: SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X - PixClean (LEGACY Python/pywebview) - kept for reference
REM Builds _legacy-python\dist\PixClean.exe with PyInstaller (uses ..\ui).
cd /d "%~dp0"
if exist "%~dp0..\.venv\Scripts\python.exe" (
  "%~dp0..\.venv\Scripts\python.exe" -m PyInstaller --noconfirm --clean PixClean.spec
) else (
  python -m PyInstaller --noconfirm --clean PixClean.spec
)
if exist "dist\PixClean.exe" (
  echo OK: %~dp0dist\PixClean.exe
) else (
  echo Build failed.
  exit /b 1
)
