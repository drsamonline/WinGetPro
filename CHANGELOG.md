# Changelog

All notable changes to **WinGetPro Suite** will be documented in this file.

## [1.1.0] - 2026-12-14

### Added
- **Structured `--json` CLI Output:** `wgpro search ... --json`, `wgpro upgrades --json`, and `wgpro list ... --json` emitted with zero external crates via pure-Rust RFC-8259 string escaping.
- **Package Pinning (`pin`), Bundle Profiles (`export` / `import`), and `source-repair`:** CLI + GUI support for `pin add --blocking`, `pin remove`, `pin list`, `pin reset`, WinGet JSON bundle export (`POST /api/export-bundle`), and automated `winget source reset --force && winget source update`.
- **Real-Time Server-Sent Events (`SSE`):** Added `GET /api/job/<job_id>/stream` for instant console updates (with graceful fallback to polling) plus structured metadata cards in the Details modal.

## [1.0.0] - 2026-12-14

### Added
- Zero-dependency native Rust CLI (`cli/wgpro.exe`) with interactive menu fallback and subcommands: `search`, `install`, `force-install`, `uninstall`, `force-uninstall`, `update-all`, `force-update`, `list`, `show`, `doctor`.
- Zero-console Windows GUI launcher (`cli/src/bin/wingetpro_gui.rs` -> `WinGetPro_GUI.exe`) using `#![windows_subsystem = "windows"]` + `CREATE_NO_WINDOW`.
- Python Flask GUI (`gui/`) with compact `4x2` Windows 10 Colourful Box tiles, multi-select package checklists across Upgrades/Search/Installed tabs, collapsible Deeper Options drawer with 3 presets (`Balanced Safe`, `Max Force`, `Purge & Clean`), inline non-blocking confirmation bar, CLI preview strip, and streaming console log.
- GitHub Actions CI (`ci.yml`), automated Windows x64 Release packaging (`release.yml`), and doc-claims path guard (`docs/check_docs.py`).

### Security & Audit Hardening
- Guarded `force-uninstall` MSI registry fallback against short suffixes (`< 3` chars) and ambiguous multiple matches (`AUD-01`).
- Fixed HTTP 400 validation for non-numeric `/api/job/<id>?offset=` (`AUD-02`), Deeper Options `source`/`accept_agreements`/`include_unknown` routing (`AUD-03`), `90s` capture timeout + bounded `JobRegistry` (`AUD-04`), and `1366x768` compact layout ergonomics (`AUD-05`).
