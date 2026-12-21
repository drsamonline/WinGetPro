<div align="center">

<!-- Win10-Inspired SVG Header -->
<h1>WinGetPro Suite</h1>

<p><strong>Zero-Dependency Rust CLI + Zero-Console Windows 10 Flask GUI for WinGet</strong><br />
Search, install, uninstall, update all apps, and trigger <strong>Force Install</strong>, <strong>Force Update</strong> &amp; <strong>Force Uninstall</strong> (with unambiguous MSI Registry <code>{GUID}</code> recovery).</p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D7?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-CLI%20(0%20Crates)-CE422B?style=for-the-badge&logo=rust&logoColor=white" alt="Rust CLI Zero Dependencies" />
  <img src="https://img.shields.io/badge/Python-Flask%203.x%20GUI-107C10?style=for-the-badge&logo=flask&logoColor=white" alt="Flask GUI" />
  <img src="https://img.shields.io/badge/Theme-Win10%20Colourful%20Boxes-881798?style=for-the-badge" alt="Win10 Colourful Theme" />
  <img src="https://img.shields.io/badge/License-MIT-FFB900?style=for-the-badge" alt="MIT License" />
</p>

</div>

---

## Why WinGetPro Suite?

Built for lean Windows 10 systems (`4 GB` RAM / HDD friendly) without Node/Electron overhead:

- **Native Rust CLI (`cli/wgpro.exe`)** — Pure `std` Rust (`0` external crates), compiled into a fast portable binary with interactive menu fallback and clean CLI aliases.
- **Zero-Console Desktop GUI (`gui/WinGetPro_GUI.exe`)** — Native `#![windows_subsystem = "windows"]` launcher starts Flask headless on `127.0.0.1` and opens a standalone Chromium `--app` window (auto-closing Flask when you exit the window).
- **Windows 10 Colourful Tile UI & Multi-Select Checklists** — Compact jewel-toned Win10 cards (`#0078D7`, `#107C10`, `#008575`, `#881798`, `#D83B01`, `#D13438`, `#B4009E`, `#0099BC`), batch checkboxes across *Upgrades*, *Search*, and *Installed* tabs, plus collapsible **Deeper Options** with 1-click presets.
- **Real Force Escalations:**
  - `force-install`: Runs `--force --silent`; automatically retries with `--scope machine` if elevated Admin context blocks user-scope packages.
  - `force-update`: Runs bulk `--force --include-unknown`, parses stubborn failures, and retries individual IDs cleanly (or falls back to `install --force` on a single ID).
  - `force-uninstall`: Runs `--force --all-versions --purge --silent`, then scans `HKLM`/`WOW6432Node`/`HKCU` Uninstall hives and triggers `msiexec.exe /x {GUID} /qn /norestart` only when one validated MSI `{GUID}` matches unambiguously.

---

## Architecture

```mermaid
flowchart LR
    User["User (Terminal / Desktop)"] --> CLI["cli/wgpro.exe (Rust std CLI)"]
    User --> Launcher["gui/WinGetPro_GUI.exe (No-Console Win32)"]
    Launcher -->|CREATE_NO_WINDOW| Flask["gui/app.py (Flask 127.0.0.1)"]
    Flask -->|Standard & Force Flows| CLI
    Flask -->|Extended --location / --override| Winget["winget.exe"]
    CLI --> Winget
    CLI -->|Unambiguous MSI Fallback| MsiExec["msiexec.exe /x GUID"]
```

---

## Quick Start

### 1. Prerequisites
- **Windows 10 / 11** with App Installer (`winget` CLI available)
- **Rust toolchain** (1.75+ stable) to build `cli/wgpro.exe` & `gui/WinGetPro_GUI.exe`
- **Python 3.11+** (`pip install -r gui/requirements.txt`) + Edge or Chrome for desktop `--app` mode

### 2. Build & Run Locally

```powershell
# 1. Build CLI + zero-console GUI launcher & run full verification

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="WinGetPro: Zero-Dependency Rust CLI + Zero-Console Windows 10 Flask GUI for WinGet Search, install, uninstall, update all apps, and trigger Force Install, Force Update &amp; Force Uninstall (with unambiguous MSI Registry {GUID} recovery)." width="100%">
</p>
<!-- visual:end -->
.\scripts\build_release.ps1

# 2. Setup GUI environment cleanly
python -m venv gui\.venv
.\gui\.venv\Scripts\pip.exe install -r gui\requirements.txt

# 3. Launch Desktop GUI (no CMD window)
.\gui\WinGetPro_GUI.exe
```

### 3. CLI Usage Examples

```powershell
wgpro search 7zip -n 10 --json       # Structured JSON catalog search
wgpro upgrades --json                # List upgradable apps as JSON
wgpro install Git.Git -h             # Silent install (auto --id --exact)
wgpro force-install MartinStorsjo.LLVM-MinGW.UCRT  # Force + auto machine-scope retry
wgpro update-all                     # Update all apps incl. Unknown versions
wgpro force-update                   # Bulk force upgrade + stubborn ID retry
wgpro uninstall Mozilla.Firefox      # Clean uninstall
wgpro force-uninstall BrokenApp      # Force purge + unambiguous MSI GUID fallback
wgpro pin add Microsoft.Office --blocking  # Lock package against update-all
wgpro export apps.json --include-versions  # Export WinGet reinstall bundle JSON
wgpro source-repair                  # Reset & refresh WinGet CDN sources
wgpro doctor                         # Verify winget version & configured sources
```

---

## Deeper Options Supported in GUI

| Group | Controls & Flags |
|---|---|
| **Quick Presets** | `Balanced Safe` &bull; `Max Force` &bull; `Purge & Clean` |
| **Execution & Force** | `--force`, `--silent`, `--accept-package-agreements`, `--accept-source-agreements`, `--include-unknown`, `--disable-interactivity`, `--allow-reboot` |
| **Targeting & Scope** | `--exact`, `--scope` (`auto` / `machine` / `user`), `--architecture` (`x64` / `x86` / `arm64`), `--source` (`winget` / `msstore` / `winget-font`), `--count` |
| **Deep Uninstall & Overrides** | `--purge`, `--all-versions`, unambiguous MSI `{GUID}` recovery, `--version`, `--location`, `--override` |

---

## Repository Structure

```text
WinGetPro-GitHub/
├── .github/
│   ├── ISSUE_TEMPLATE/          # Bug report & feature request templates
│   └── workflows/
│       ├── ci.yml               # Rust (fmt, clippy, test, build) + Pytest + JS + Docs guard
│       └── release.yml          # Tagged & manual Windows x64 portable zip + SHA256 release
├── cli/                         # Single-binary Rust CLI + Win32 GUI launcher source
├── gui/                         # Flask backend, Win10 colourful UI templates/CSS/JS & tests
├── scripts/                     # Unified local build & test runner
├── docs/                        # Guides, Code Audit Report, Enhancement Plan & check_docs.py
├── CHANGELOG.md
├── CONTRIBUTING.md
├── LICENSE                      # MIT License
├── PRIVACY.md
├── README.md
└── SECURITY.md
```

---

## Documentation & Verification

| Document / Check | Link / Command | Scope |
|---|---|---|
| User & CLI Reference | [docs/USER_AND_CLI_GUIDE.md](docs/USER_AND_CLI_GUIDE.md) | All CLI commands, GUI tiles, checklists & Deeper Options |
| Code & Security Audit | [docs/ARCHITECTURE_AND_CODE_AUDIT_REPORT.md](docs/ARCHITECTURE_AND_CODE_AUDIT_REPORT.md) | Boundary sanitization, fixed bugs (`AUD-01`..`AUD-05`) & module boundaries |
| Enhancement Roadmap | [docs/EXHAUSTIVE_ENHANCEMENT_PLAN.md](docs/EXHAUSTIVE_ENHANCEMENT_PLAN.md) | Phases 1–5 roadmap (SSE, bundles, `--json`, `pin`, WebView2, E2E) |
| Doc Path Guard | `python docs/check_docs.py` | Verifies every cited path in docs resolves cleanly |
| Test Suites | `cargo test` (`cli/`) &bull; `pytest -v` (`gui/`) | Rust workflow/parser tests + Flask endpoint/builder tests |