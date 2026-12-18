from __future__ import annotations

import os
import shutil
import socket
import subprocess
import threading
import time
import urllib.request
import webbrowser
from pathlib import Path

from app import create_app


def find_free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def wait_for_server(url: str, timeout_s: float = 8.0) -> None:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=0.5) as resp:
                if resp.status == 200:
                    return
        except OSError:
            time.sleep(0.1)


def find_chromium_browser() -> str | None:
    candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        shutil.which("msedge.exe") or "",
        shutil.which("chrome.exe") or "",
    ]
    for exe in candidates:
        if exe and Path(exe).is_file():
            return exe
    return None


def launch_desktop_window(url: str) -> None:
    wait_for_server(url)
    exe = find_chromium_browser()
    if exe:
        profile_dir = Path(os.environ.get("LOCALAPPDATA", os.path.expanduser("~"))) / "WinGetPro_GUI_Profile"
        profile_dir.mkdir(parents=True, exist_ok=True)
        proc = subprocess.Popen([
            exe,
            f"--app={url}",
            f"--user-data-dir={profile_dir}",
            "--window-size=1360,920",
            "--no-first-run",
            "--no-default-browser-check",
        ])
        proc.wait()
        os._exit(0)
    webbrowser.open(url)


def main() -> None:
    port = find_free_port()
    url = f"http://127.0.0.1:{port}"
    if not os.environ.get("WGPRO_NO_BROWSER"):
        threading.Thread(target=launch_desktop_window, args=(url,), daemon=True).start()
    create_app().run(host="127.0.0.1", port=port, debug=False, use_reloader=False)


if __name__ == "__main__":
    main()
