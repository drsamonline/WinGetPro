# WinGetPro Desktop GUI (`GUI\WinGetPro_GUI.exe`)

Windows 10 Colourful Box & Fluent Checklist interface powered by Python Flask and our standalone Rust CLI (`..\CLI\wgpro.exe`). Runs with **zero console / CMD windows** via `WinGetPro_GUI.exe` (`#![windows_subsystem = "windows"]`).

## Highlights
- **Compact Win10 Colourful Mini-Cards (`4x2` Grid):** Cobalt Blue, Emerald, Teal, Plum, Orange, Crimson, Magenta, and Cyan tiles with frosted SVG icon medallions sized cleanly for `1366x768` laptop displays.
- **Interactive Multi-Select Checklists:** Check/uncheck individual or multiple packages across *Upgrades*, *Search*, and *Installed* tabs (plus `+ Add ID`, `All / None / Invert`, filter bar, and Details modal).
- **Deeper Options Panel + Quick Presets:** Collapsible drawer with 1-click **Balanced Safe**, **Max Force**, and **Purge & Clean** presets controlling `--force`, `--silent`, `--exact`, `--scope`, `--architecture`, `--source`, `--count`, `--version`, `--location`, `--override`, `--purge`, `--all-versions`, `--include-unknown`, `--disable-interactivity`, and `--allow-reboot`.
- **Non-Blocking Safety & Shortcuts:** Inline confirmation bar for destructive uninstalls, `Ctrl+K` / `/` search shortcut, `Esc` modal close, live CLI preview bar, and streaming job console.

## Launch
Double-click **`WinGetPro_GUI.exe`** (or run `Launch_WinGetPro_GUI.bat` / `.venv\Scripts\pythonw.exe launch_gui.py`).
