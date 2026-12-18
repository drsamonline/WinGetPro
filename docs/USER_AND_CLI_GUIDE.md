# User & CLI Reference Guide (`WinGetPro Suite`)

## 1. CLI Mode (`CLI\wgpro.exe` / `wgpro`)

Running `wgpro.exe` with arguments executes directly and forwards `winget`'s exit code. Running `wgpro.exe` with zero arguments launches an interactive text menu.

### Command Reference

| Command & Aliases | Syntax | Behavior |
|---|---|---|
| **Search** (`search`, `find`, `s`) | `wgpro search <query> [-e] [-s source] [-n N]` | Queries Winget (`--accept-source-agreements`). |
| **Install** (`install`, `add`, `i`) | `wgpro install <pkg> [-e] [-f] [-h] [--scope user\|machine] [-v ver]` | Automatically uses `--id <pkg> --exact` for `Publisher.Package` IDs. |
| **Force Install** (`force-install`, `fi`) | `wgpro force-install <pkg> [flags]` | Runs `--force --silent`. If elevated admin context blocks user-scope packages and no `--scope` was locked, retries once with `--scope machine`. |
| **Uninstall** (`uninstall`, `remove`, `rm`, `u`) | `wgpro uninstall <pkg> [-e] [-f] [-h] [--purge] [--all-versions]` | Removes package cleanly. |
| **Force Uninstall** (`force-uninstall`, `fu`) | `wgpro force-uninstall <pkg>` | Runs `--force --all-versions --purge --silent`. On failure, scans `HKLM`/`HKCU` Uninstall keys (`query_term >= 3` chars). If **one** unambiguous validated MSI `{GUID}` matches, runs `msiexec.exe /x {GUID} /qn /norestart`; aborts if ambiguous to avoid removing the wrong app. |
| **Update All** (`update-all`, `upgrade-all`, `up`, `update`) | `wgpro update-all [pkg] [-f] [-h] [--allow-reboot]` | Runs `winget upgrade --all --include-unknown` (or single package upgrade). |
| **Force Update** (`force-update`, `force-upgrade`, `fup`) | `wgpro force-update [pkg\|all]` | Runs bulk `--force --include-unknown --silent`, parses any remaining upgradable rows, and retries stubborn IDs individually; on a single ID failure, falls back to `install --force --exact`. |
| **Inventory / Info** | `wgpro list [query]` / `wgpro show <pkg>` / `wgpro doctor` | Lists local packages, inspects metadata, or verifies `winget` sources. |

---

## 2. Desktop GUI Mode (`GUI\WinGetPro_GUI.exe`)

### Launch & Lifecycle
- Double-clicking `GUI\WinGetPro_GUI.exe` starts Flask silently via `pythonw.exe` on `127.0.0.1:<free_port>` (`0` CMD window) and opens Microsoft Edge or Chrome in standalone `--app` window mode with an isolated profile (`%LOCALAPPDATA%\WinGetPro_GUI_Profile`).
- Closing the GUI window terminates the browser process and cleanly shuts down Flask (`0 MB` lingering idle footprint).

### Action Tiles (Compact 4x2 Win10 Metro Grid)
- **Cobalt Blue (`Search Apps`):** Runs search or focuses catalog input (`Ctrl+K` / `/`).
- **Emerald Green (`Install Checked`) / Deep Teal (`Force Install`):** Batch installs all checked rows (supports direct `+ Add ID`).
- **Royal Plum (`Update All`) / Sunset Orange (`Force Update`):** Upgrades checked items or all upgradable apps.
- **Crimson (`Uninstall`) / Magenta (`Force Uninstall`):** Shows an inline confirmation banner, then removes checked packages (with `--purge`, `--all-versions`, and unambiguous MSI GUID recovery).
- **Electric Cyan (`Installed Apps`) / Gold (`Doctor`):** Loads local installed packages or verifies `winget` sources.

### Deeper Options & Quick Presets
Click **Deeper Options** in the tab strip to reveal 4 compact option boxes + 3 one-click presets:
- **Presets:** `Balanced Safe`, `Max Force` (enables `--force`, `--scope machine`, `--disable-interactivity`), `Purge & Clean` (`--force`, `--purge`, `--all-versions`).
- **WinGet-Only Overrides:** Adding `--location`, `--architecture`, `--override`, `--source`, `--disable-interactivity`, unchecking `--accept-agreements`, or unchecking `--include-unknown` automatically escalates command generation to `winget.exe` directly while showing the exact command in the **CLI Preview** strip.
