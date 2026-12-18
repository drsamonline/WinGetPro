@echo off
setlocal
set "GUI_DIR=%~dp0"
if exist "%GUI_DIR%WinGetPro_GUI.exe" (
  start "" "%GUI_DIR%WinGetPro_GUI.exe"
) else if exist "%GUI_DIR%.venv\Scripts\pythonw.exe" (
  start "" "%GUI_DIR%.venv\Scripts\pythonw.exe" "%GUI_DIR%launch_gui.py"
) else (
  start "" pythonw.exe "%GUI_DIR%launch_gui.py"
)
