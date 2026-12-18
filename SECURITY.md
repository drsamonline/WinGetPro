# Security Policy

## Trust Boundaries & Safety Guarantees

1. **No Shell Execution:** All process invocations in `cli/src/` (`std::process::Command`) and `gui/winget_service.py` (`subprocess.run` / `subprocess.Popen`) pass argument vectors directly — never `cmd.exe /c` or `shell=True`.
2. **Input Sanitization:** Empty strings and control characters (`\0`, `\r`, `\n`) are rejected at both CLI argument parsing and Flask JSON/query handlers.
3. **Strict MSI Fallback Validation:** Before running `msiexec.exe /x`, MSI product codes are validated against `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` hex format (`parse_msi_guid`), short queries (`< 3` chars) are skipped, and ambiguous multi-match registry scans abort cleanly.
4. **Loopback Isolation:** The Flask server binds strictly to `127.0.0.1` on an OS-assigned ephemeral port (`find_free_port`) and never opens an external network interface.

## Reporting a Vulnerability

Please open a private security advisory on GitHub rather than posting unpatched exploits in public issues.
