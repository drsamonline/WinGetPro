# WinGetPro CLI (`CLI\wgpro.exe`)

A fast, zero-dependency single-binary Rust helper for Windows `winget` (`x86_64-pc-windows-gnullvm`). See `..\docs\USER_AND_CLI_GUIDE.md` for complete flags and workflows.

## Commands

| Task | Command | Behavior |
|---|---|---|
| Interactive Menu | `wgpro` | Console prompt menu for search, install, uninstall, updates, and doctor |
| Search Apps | `wgpro search <query> [-e] [-s winget\|msstore] [-n N]` | Searches Winget cleanly (`--accept-source-agreements`) |
| Install App | `wgpro install <pkg> [-e] [-h] [--scope user\|machine] [-v ver]` | Automatically adds `--id --exact` when given `Publisher.Package` |
| **Force Install** | `wgpro force-install <pkg>` (or `fi`) | Silent `--force`; auto-retries with `--scope machine` if elevated admin context blocks user-scope packages |
| Uninstall App | `wgpro uninstall <pkg> [-h] [--purge] [--all-versions]` | Clean Winget uninstall |
| **Force Uninstall** | `wgpro force-uninstall <pkg>` (or `fu`) | `--force --all-versions --purge --silent`, plus unambiguous MSI `{GUID}` registry fallback (`msiexec /x {GUID} /qn /norestart`, requires `query_term >= 3` chars) |
| **Update All** | `wgpro update-all` (or `up`) | `winget upgrade --all --include-unknown --accept-package-agreements --accept-source-agreements` |
| **Force Update** | `wgpro force-update [pkg\|all]` (or `fup`) | Bulk `--force` upgrade across unknown versions, then retries stubborn remaining packages individually (or force-reinstalls a single stuck ID) |
| List / Info / Health | `wgpro list [query]` / `wgpro show <pkg>` / `wgpro doctor` | Installed apps, package metadata, and Winget health check |

## Build & Test

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release --bin wgpro --bin WinGetPro_GUI
```
