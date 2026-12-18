# Privacy Notice

**WinGetPro Suite runs 100% locally on your Windows device.**

- **No Telemetry or Accounts:** Neither `cli/wgpro.exe` nor `gui/WinGetPro_GUI.exe` collects usage metrics, crash uploads, analytics, or user identifiers.
- **Network Requests:** All outbound package metadata queries and downloads are performed solely by Microsoft's official `winget.exe` against your configured Windows Package Manager sources (`winget`, `msstore`, etc.) when you trigger a search, install, update, or `doctor` command.
- **Local Files:** Chromium `--app` mode stores isolated window session state in `%LOCALAPPDATA%\WinGetPro_GUI_Profile`. Removing that folder resets local window state completely.
