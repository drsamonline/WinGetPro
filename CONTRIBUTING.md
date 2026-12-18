# Contributing to WinGetPro Suite

Thank you for helping improve WinGetPro Suite!

## Development Workflow

1. **Keep CLI & GUI Decoupled Cleanly:**
   - Pure Rust logic (`0` external crates in `cli/Cargo.toml`) lives in `cli/src/`.
   - Flask backend & Win10 UI assets live in `gui/`.
2. **Write Tests First:**
   - Rust tests (`cli/tests/cli_and_workflows.rs`) must use `ProcessRunner` fakes rather than mutating packages on the developer machine.
   - Python tests (`gui/tests/test_gui_backend.py`) must use fake runners with Flask `test_client()`.
3. **Run All Local Gates Before Opening a PR:**
   ```powershell
   cargo test --manifest-path cli/Cargo.toml
   cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings
   python -m pytest gui/tests -v
   node --check gui/static/app.js
   python docs/check_docs.py
   ```
