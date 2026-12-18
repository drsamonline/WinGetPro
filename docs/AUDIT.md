# Audit — WinGetPro Suite

**Repository:** https://github.com/drsamonline/WinGetPro
**Audit date:** 2026-12-18
**Version audited:** 1.1.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | no syntax errors |
| Python linted | `ruff check` (default rules) | clean after autofix |
| Python test suite | `pytest gui/tests` | 7 passed |
| Workflow YAML parsed | `yaml.safe_load` | all workflows valid |
| Repository's own doc guard | `docs/check_docs.py` | passes |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- `python -m pytest gui/tests` — **7 passed**. The strongest Python suite in the fleet, and it
  parses real `winget` table output, which is the part most likely to break.
- `ruff check` — 13 findings. Three needed judgement rather than autofix:
  - `subprocess.run` without an explicit `check` argument — set to `check=False` so the intent
    matches the sibling projects and a non-zero exit cannot raise unexpectedly.
  - Two `startswith` calls collapsed into one tuple form.
  - A deliberately broad `except Exception` in the batch worker — kept, with a `noqa` and a
    reason, because a worker thread must not die mid-batch.
- `docs/check_docs.py` — 27 files and links verified.
- `winget_service.py` spawns `winget` via argv with a timeout, `CREATE_NO_WINDOW` and typed
  handlers for `TimeoutExpired`, `FileNotFoundError` and `OSError`. No shell.

## Observations from reading the code

- **12 Rust test functions**, the most of the Flask-backed projects.
- The MSI `{GUID}` recovery path is the interesting engineering here: unambiguous uninstall when
  `winget` itself gives up. That path deserves the most tests, because it writes to the registry.
- Parsing `winget list` output by fixed column offsets is inherently brittle across `winget`
  versions. The parser has offsets and a header-skip, but a version bump that changes spacing will
  mis-attribute columns silently rather than fail loudly.

## Risks worth tracking

1. **Column-offset parsing of `winget` output** is the top fragility. A changed column layout
   produces plausible-but-wrong rows, which is worse than an error.
2. **Force Uninstall writes to the MSI registry.** High consequence, and the least observable path.
3. **No pinned minimum `winget` version check.** An old App Installer produces different output
   and different exit codes.

## Changed in this pass

- `check=False` made explicit; `startswith` tuple form; broad catch documented.
- Import order modernised (ruff autofix).
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test` and clippy on Windows.
2. `winget list` parsing against the current `winget` release *and* one older App Installer build.
3. Force Uninstall on a throwaway VM, with the registry diff captured before and after.
4. `pytest gui/tests -v` on Windows.

