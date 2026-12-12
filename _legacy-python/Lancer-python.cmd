:: SPDX-License-Identifier: GPL-3.0-or-later
:: Copyright (C) 2026 Mr-Aurevo-X
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X - PixClean (LEGACY Python/pywebview) - kept for reference
cd /d "%~dp0"
if exist "%~dp0..\.venv\Scripts\pythonw.exe" (
  start "" /D "%~dp0" "%~dp0..\.venv\Scripts\pythonw.exe" "%~dp0host\host.py"
) else (
  start "" /D "%~dp0" pythonw "%~dp0host\host.py"
)
