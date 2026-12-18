"""Verify that key source, script, and doc paths cited in README.md and docs/ exist."""
from __future__ import annotations

from pathlib import Path
import re
import sys

REPO_ROOT = Path(__file__).resolve().parents[1]
REQUIRED_FILES = [
    "README.md",
    "LICENSE",
    "SECURITY.md",
    "PRIVACY.md",
    "CONTRIBUTING.md",
    "CHANGELOG.md",
    ".gitignore",
    ".gitattributes",
    ".github/workflows/ci.yml",
    ".github/workflows/release.yml",
    "cli/Cargo.toml",
    "cli/Cargo.lock",
    "cli/src/main.rs",
    "cli/src/bin/wingetpro_gui.rs",
    "cli/tests/cli_and_workflows.rs",
    "gui/app.py",
    "gui/winget_service.py",
    "gui/launch_gui.py",
    "gui/requirements.txt",
    "gui/templates/index.html",
    "gui/static/style.css",
    "gui/static/app.js",
    "gui/tests/test_gui_backend.py",
    "scripts/build_release.ps1",
    "docs/USER_AND_CLI_GUIDE.md",
    "docs/ARCHITECTURE_AND_CODE_AUDIT_REPORT.md",
    "docs/EXHAUSTIVE_ENHANCEMENT_PLAN.md",
]

LINK_RE = re.compile(r"\[[^\]]+\]\(([^)#]+)\)")


def main() -> int:
    missing = [rel for rel in REQUIRED_FILES if not (REPO_ROOT / rel).exists()]
    if missing:
        print(f"Missing required files: {missing}")
        return 1

    for md_file in [REPO_ROOT / "README.md", *sorted((REPO_ROOT / "docs").glob("*.md"))]:
        text = md_file.read_text(encoding="utf-8")
        for target in LINK_RE.findall(text):
            if target.startswith(("http://", "https://", "mailto:")):
                continue
            resolved = (md_file.parent / target).resolve()
            if not resolved.exists():
                print(f"Broken markdown link in {md_file.name}: {target}")
                return 1

    print(f"Doc claims check passed ({len(REQUIRED_FILES)} files + links verified).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
