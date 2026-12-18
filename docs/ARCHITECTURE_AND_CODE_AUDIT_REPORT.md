# Architecture & Code Audit Report (`WinGetPro Suite`)

**Audit Date:** `2026-12-14`  
**Audit Scope:** Full static, security, clean-code, and UI/UX review across `WinGetPro_Suite\CLI` (Rust `std` + Win32 launcher) and `WinGetPro_Suite\GUI` (Python Flask + Vanilla JS/CSS).

---

## 1. System Architecture

1. **Zero-Dependency CLI Core (`CLI\src\`):**
   - Pure Rust `std` library design (`0` external crates, `0` `.unwrap()` calls in production paths).
   - Strict separation between pure parsing/command construction (`cli.rs`, `parser.rs`, `command_spec.rs`), process execution (`runner.rs` via `ProcessRunner` trait), and workflow orchestration (`workflow.rs`).
2. **Zero-Console Desktop Launcher (`CLI\src\bin\wingetpro_gui.rs`):**
   - Compiled with `#![windows_subsystem = "windows"]` so Explorer double-clicks create zero terminal windows.
   - Spawns `GUI\.venv\Scripts\pythonw.exe launch_gui.py` with `CREATE_NO_WINDOW (0x08000000)` and falls back to native Win32 `MessageBoxW` on missing-file errors.
3. **Flask GUI Server (`GUI\app.py`, `GUI\winget_service.py`):**
   - Bound strictly to loopback (`127.0.0.1:<ephemeral_port>`).
   - Routes standard workflows through `CLI\wgpro.exe` (preserving auto machine-scope retry, stubborn upgrade retry, and MSI fallback), and escalates to `winget.exe` directly when extended flags (`--location`, `--architecture`, `--override`, `--source`, `--disable-interactivity`) are chosen.
   - `JobRegistry` runs batch checklist commands asynchronously on daemon threads and streams incremental lines to `/api/job/<id>`.

---

## 2. Adversarial Code Audit Findings & Fixes Applied

| ID | Severity | Location | Finding | Resolution Applied |
|---|---|---|---|---|
| **AUD-01** | High | `CLI/src/workflow.rs:73` | Broad/ambiguous MSI fallback: splitting short IDs (e.g., `Acme.UI`) or matching multiple Uninstall keys could match an unintended MSI product during `force-uninstall`. | Enforced `query_term.len() >= 3`, collected matches across `HKLM`/`WOW6432Node`/`HKCU` first, and aborted with an explicit ambiguity error when `matches.len() > 1`. Backed by `force_uninstall_refuses_ambiguous_or_short_msi_fallback_matches`. |
| **AUD-02** | High | `GUI/app.py:119` | Unhandled `ValueError` in `/api/job/<job_id>` when `?offset=` was non-numeric, returning HTTP 500. | Wrapped `int()` conversion in `try/except ValueError` returning structured JSON `400 Bad Request`. Backed by `test_source_filter_agreements_and_bad_job_offset_are_handled`. |
| **AUD-03** | High | `GUI/winget_service.py:113` | Functional bypass: `DeeperOptions.needs_direct_winget()` omitted `self.source`, `not self.accept_agreements`, and `not self.include_unknown`, causing those Deeper Options UI controls to be ignored during `wgpro` routing. | Added all three checks to `needs_direct_winget()` and wired `--source` into `_build_direct_winget_upgrade`. Backed by unit test. |
| **AUD-04** | Medium | `GUI/winget_service.py:249-355` | Read-only subprocess capture (`run_captured`) lacked a timeout, `JobRegistry._jobs` grew unbounded over long sessions, and install/upgrade builders duplicated 10 lines of common flag logic. | Added `timeout_s=90` with `TimeoutExpired` handling (`exit 124`), pruned finished jobs when `len(_jobs) >= 25`, and extracted `_append_common_winget_flags()`. |
| **AUD-05** | Medium | `GUI/static/app.js`, `templates/index.html`, `static/style.css` | Tall 4x2 tiles + expanded 4-column options pushed the Checklist Table below the fold on `1366x768` screens; blocking OS `confirm()` interrupted flow; preview joined commands with `&&` (unsupported in PowerShell 5.1). | Redesigned into compact `~50px`-tall horizontal jewel Metro cards + collapsible Deeper Options drawer with 3 quick presets, inline non-blocking confirm banner, `Ctrl+K`/`Esc` shortcuts, `tabular-nums`, and `;` command preview separator. |

---

## 3. Security & Boundary Posture Checklist

- **Shell Injection Prevention:** Both Rust (`std::process::Command`) and Python (`subprocess.run` / `Popen`) pass argument vectors directly without `cmd.exe /c` or `shell=True`.
- **Control Character Rejection:** Package names, queries, versions, locations, and overrides reject `\0`, `\r`, `\n`, and empty inputs at both CLI (`cli.rs`) and HTTP API (`winget_service.py`) boundaries.
- **MSI GUID Validation:** `parse_msi_guid` accepts strictly uppercase/hex `{8-4-4-4-12}` strings (`len == 38`) before calling `msiexec.exe`.
- **XSS Prevention:** All dynamic table cells in `static/app.js` sanitize text via `escapeHtml()` (`textContent` encoding) rather than raw HTML interpolation.
- **Loopback Isolation:** Flask binds strictly to `127.0.0.1` on an OS-assigned free port; zero public network listener.
