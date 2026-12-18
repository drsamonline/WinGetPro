# Exhaustive Enhancement Plan (`WinGetPro Suite`)

This roadmap outlines high-leverage, low-bloat enhancements built around Windows 10 (`4 GB` RAM / HDD efficiency) while preserving our core invariants: **zero background daemon overhead when closed** and **100% parity between CLI and GUI**.

---

## Phase 1 — Streaming & Profile Portability (**Shipped in v1.1.0**)
1. **True Server-Sent Events (`SSE`) Console Stream:** **Implemented (`GET /api/job/<id>/stream` + `EventSource` in `gui/static/app.js`).**
2. **WinGet Bundle Export / Import (`Profile Snapshots`):** **Implemented (`wgpro export` / `wgpro import` + `POST /api/export-bundle` JSON download in GUI).**
3. **Structured `--json` Output Flag in `wgpro.exe`:** **Implemented (`search --json`, `upgrades --json`, `list --json`; consumed by `/api/upgrades`).**

---

## Phase 2 — Deeper Windows Package & Pin Management (**Pinning Shipped in v1.1.0; Remaining Planned**)
4. **Package Version Pinning (`winget pin`):** **Implemented (`wgpro pin list|add|remove|reset`, GUI `Pins` tab, `Pin Checked`, `Unpin`).**
5. **WinGet Settings Editor (`settings.json` GUI Card):**
   - Visual toggles inside Deeper Options for `%LOCALAPPDATA%\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\settings.json` (`visual.progressBar`, `installBehavior.preferences.scope`, `telemetry.disable = true`).
6. **Local Installer & Portable Unpack Helper:**
   - Support drag-and-drop `.yaml` local manifests (`winget install -m <manifest.yaml>`) and hash verification (`--ignore-local-archive-malware-scan` warning prompt).

---

## Phase 3 — Native Desktop Polish & Window Integration
7. **Zero-Browser Native WebView2 Shell (Optional Slim Launcher):**
   - Add an optional `webview2` feature or thin Win32 `HWND` host alongside the Edge `--app` mode fallback so the app shows its own custom Windows 10 taskbar icon and titlebar color without sharing Edge extensions/GPU cache.
8. **Rich Package Metadata & Dependency Tree View:**
   - Parse `winget show` output into clean colour-coded key-value tiles (Publisher, License, SHA256 Installer Hash, Release Notes URL, Homepage link) instead of raw plain text inside the Inspect modal.
9. **Operation History & Undo Queue:**
   - Store session install/uninstall receipts in `%LOCALAPPDATA%\WinGetPro\history.jsonl` (capped at `200` entries) with a 1-click **"Reinstall Removed App"** recovery action.

---

## Phase 4 — Deep System Hygiene Integration
10. **Broken ARP / Orphaned Uninstall Registry Cleaner (Opt-In Dry-Run):**
    - Add `wgpro orphans` to safely list HKLM/HKCU Uninstall entries whose `InstallLocation` / `UninstallString` targets no longer exist on disk (read-only by default, backup `.reg` export before any cleanup).
11. **Direct WinGet Source Health & Cache Repair (`wgpro source-repair`):** **Implemented (`wgpro source-repair` + GUI `Repair Sources` button running `winget source reset --force && winget source update`).**

---

## Phase 5 — Verification & Release Automation
12. **Headless Playwright UI E2E Suite:**
    - Automated browser test suite verifying all 8 tile clicks, Deeper Options preset state transitions, checklist selection counts, inline confirm banner cancellation/acceptance, keyboard shortcuts (`Ctrl+K`, `Escape`), and `1366x768` viewport fit without horizontal overflow.
13. **Single-Command Versioned Release Script:**
    - PowerShell release script compiling both `CLI\wgpro.exe` + `GUI\WinGetPro_GUI.exe` (`cargo test`, `clippy`, `pytest`, `node --check`), generating SHA-256 checksums in `WinGetPro_Suite\CHECKSUMS.txt`.
