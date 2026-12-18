from __future__ import annotations

import json
import shutil
import subprocess
import threading
import uuid
from dataclasses import dataclass, field
from pathlib import Path

ALLOWED_SCOPES = {"", "user", "machine"}
ALLOWED_ARCHS = {"", "x64", "x86", "arm64"}
ALLOWED_SOURCES = {"", "winget", "msstore", "winget-font"}
VALID_ACTIONS = {
    "install",
    "force-install",
    "uninstall",
    "force-uninstall",
    "update",
    "update-all",
    "force-update",
    "pin-add",
    "pin-blocking",
    "pin-remove",
    "pin-reset",
    "source-repair",
}
HEADER_COLUMNS = ("Name", "Id", "Version", "Available", "Match", "Source")


class ValidationError(ValueError):
    """Raised when user or HTTP payload fails boundary validation."""


def clean_token(raw: str, field_name: str) -> str:
    if not isinstance(raw, str):
        raise ValidationError(f"{field_name} must be a string")
    val = raw.strip()
    if not val or any(ch in val for ch in ("\0", "\r", "\n")):
        raise ValidationError(f"Invalid {field_name}: empty or control characters")
    if len(val) > 260:
        raise ValidationError(f"{field_name} exceeds max length")
    return val


def clean_optional_token(raw: str | None, field_name: str) -> str:
    if raw is None:
        return ""
    if not isinstance(raw, str):
        raise ValidationError(f"{field_name} must be a string")
    val = raw.strip()
    if any(ch in val for ch in ("\0", "\r", "\n")):
        raise ValidationError(f"Invalid {field_name}: control characters")
    return val[:260]


def resolve_wgpro_binary() -> str:
    repo_root = Path(__file__).resolve().parents[1]
    candidates = [
        repo_root / "CLI" / "wgpro.exe",
        repo_root / "cli" / "wgpro.exe",
        repo_root / "cli" / "target" / "release" / "wgpro.exe",
        repo_root / "cli" / "target" / "x86_64-pc-windows-msvc" / "release" / "wgpro.exe",
        repo_root / "cli" / "target" / "x86_64-pc-windows-gnullvm" / "release" / "wgpro.exe",
        Path.home() / ".local" / "bin" / "wgpro.exe",
    ]
    for path in candidates:
        if path.is_file():
            return str(path)
    return shutil.which("wgpro") or "wgpro.exe"


@dataclass
class DeeperOptions:
    force: bool = False
    silent: bool = True
    exact: bool = True
    accept_agreements: bool = True
    allow_reboot: bool = False
    include_unknown: bool = True
    purge: bool = False
    all_versions: bool = False
    disable_interactivity: bool = False
    scope: str = ""
    architecture: str = ""
    source: str = ""
    version: str = ""
    location: str = ""
    override: str = ""

    @classmethod
    def from_dict(cls, payload: dict | None) -> DeeperOptions:
        raw = payload or {}
        scope = clean_optional_token(raw.get("scope", ""), "scope").lower()
        if scope not in ALLOWED_SCOPES:
            raise ValidationError(f"Unsupported scope: {scope}")
        arch = clean_optional_token(raw.get("architecture", ""), "architecture").lower()
        if arch not in ALLOWED_ARCHS:
            raise ValidationError(f"Unsupported architecture: {arch}")
        source = clean_optional_token(raw.get("source", ""), "source").lower()
        if source not in ALLOWED_SOURCES:
            raise ValidationError(f"Unsupported source: {source}")
        return cls(
            force=bool(raw.get("force", False)),
            silent=bool(raw.get("silent", True)),
            exact=bool(raw.get("exact", True)),
            accept_agreements=bool(raw.get("accept_agreements", True)),
            allow_reboot=bool(raw.get("allow_reboot", False)),
            include_unknown=bool(raw.get("include_unknown", True)),
            purge=bool(raw.get("purge", False)),
            all_versions=bool(raw.get("all_versions", False)),
            disable_interactivity=bool(raw.get("disable_interactivity", False)),
            scope=scope,
            architecture=arch,
            source=source,
            version=clean_optional_token(raw.get("version", ""), "version"),
            location=clean_optional_token(raw.get("location", ""), "location"),
            override=clean_optional_token(raw.get("override", ""), "override"),
        )

    def needs_direct_winget(self) -> bool:
        return any(
            (
                self.architecture,
                self.location,
                self.override,
                self.source,
                self.disable_interactivity,
                not self.accept_agreements,
                not self.include_unknown,
            )
        )


def parse_winget_table(stdout: str) -> list[dict[str, str]]:
    lines = [line.split("\r")[-1].rstrip() for line in stdout.splitlines()]
    div_idx = _find_divider_line(lines)
    if div_idx is None or div_idx == 0:
        return []
    offsets = _column_offsets(lines[div_idx - 1])
    if len(offsets) < 2:
        return []
    rows = []
    for line in lines[div_idx + 1 :]:
        row = _parse_row(line, offsets)
        if row is not None:
            rows.append(row)
    return rows


def parse_rows_or_json(stdout: str) -> list[dict[str, str]]:
    stripped = stdout.lstrip()
    if stripped.startswith("["):
        try:
            parsed = json.loads(stripped)
            if isinstance(parsed, list):
                return [
                    {
                        "name": str(r.get("name", "")),
                        "id": str(r.get("id", "")),
                        "version": str(r.get("version", "")),
                        "available": str(r.get("available", "")),
                        "match": str(r.get("match", "")),
                        "source": str(r.get("source", "")),
                    }
                    for r in parsed
                    if isinstance(r, dict) and r.get("id")
                ]
        except ValueError:
            pass
    return parse_winget_table(stdout)


def build_export_bundle_payload(packages: list[str]) -> dict:
    cleaned = [clean_token(pkg, "package") for pkg in packages]
    if not cleaned:
        raise ValidationError("Select at least one package to export")
    if len(cleaned) > 128:
        raise ValidationError("Export capped at 128 packages")
    return {
        "$schema": "https://aka.ms/winget-packages.schema.2.0.0.json",
        "CreationDate": "2026-12-14",
        "Sources": [
            {
                "Packages": [{"PackageIdentifier": pkg} for pkg in cleaned],
                "SourceDetails": {
                    "Name": "winget",
                    "Type": "Microsoft.PreIndexed.Package",
                },
            }
        ],
        "WinGetVersion": "1.30.310",
    }


def _find_divider_line(lines: list[str]) -> int | None:
    for idx, line in enumerate(lines):
        stripped = line.strip()
        if len(stripped) >= 10 and all(ch == "-" for ch in stripped):
            return idx
    return None


def _column_offsets(header: str) -> list[tuple[str, int]]:
    found = []
    for col in HEADER_COLUMNS:
        pos = _find_word_start(header, col)
        if pos is not None:
            found.append((col, pos))
    found.sort(key=lambda pair: pair[1])
    return found


def _find_word_start(haystack: str, word: str) -> int | None:
    idx = haystack.find(word)
    while idx != -1:
        left_ok = idx == 0 or haystack[idx - 1] == " "
        right_pos = idx + len(word)
        right_ok = right_pos == len(haystack) or haystack[right_pos] == " "
        if left_ok and right_ok:
            return idx
        idx = haystack.find(word, idx + 1)
    return None


def _parse_row(line: str, offsets: list[tuple[str, int]]) -> dict[str, str] | None:
    stripped = line.strip()
    if not stripped or stripped.endswith("available.") or stripped.startswith(("<", "The following")):
        return None
    record = {"name": "", "id": "", "version": "", "available": "", "match": "", "source": ""}
    for idx, (col, start) in enumerate(offsets):
        end = offsets[idx + 1][1] if idx + 1 < len(offsets) else None
        record[col.lower()] = line[start:end].strip()
    if not record["id"] or " " in record["id"]:
        return None
    return record


def build_batch_commands(
    action: str,
    packages: list[str],
    opts: DeeperOptions,
    wgpro_exe: str,
) -> list[list[str]]:
    if action not in VALID_ACTIONS:
        raise ValidationError(f"Unsupported action: {action}")
    cleaned = [clean_token(pkg, "package") for pkg in packages]
    if len(cleaned) > 64:
        raise ValidationError("Batch selection capped at 64 packages")
    if action in {"install", "force-install", "uninstall", "force-uninstall", "pin-add", "pin-blocking", "pin-remove"} and not cleaned:
        raise ValidationError(f"Select at least one package for {action}")
    if action in {"update-all", "force-update", "pin-reset", "source-repair"} and not cleaned:
        return [_build_single_command(action, None, opts, wgpro_exe)]
    return [_build_single_command(action, pkg, opts, wgpro_exe) for pkg in cleaned]


def _build_single_command(
    action: str,
    package: str | None,
    opts: DeeperOptions,
    wgpro_exe: str,
) -> list[str]:
    if action in {"pin-add", "pin-blocking", "pin-remove", "pin-reset"}:
        return _build_pin_command(action, package, wgpro_exe)
    if action == "source-repair":
        return [wgpro_exe, "source-repair"]
    if action in {"install", "force-install"} and opts.needs_direct_winget():
        return _build_direct_winget_install(action, package or "", opts)
    if action in {"update", "update-all", "force-update"} and opts.needs_direct_winget():
        return _build_direct_winget_upgrade(action, package, opts)
    return _build_wgpro_command(action, package, opts, wgpro_exe)


def _build_pin_command(action: str, package: str | None, wgpro_exe: str) -> list[str]:
    if action == "pin-reset":
        return [wgpro_exe, "pin", "reset"]
    if action == "pin-remove":
        return [wgpro_exe, "pin", "remove", package or ""]
    cmd = [wgpro_exe, "pin", "add", package or ""]
    if action == "pin-blocking":
        cmd.append("--blocking")
    return cmd


def _build_wgpro_command(
    action: str,
    package: str | None,
    opts: DeeperOptions,
    wgpro_exe: str,
) -> list[str]:
    cmd = [wgpro_exe, action]
    if package:
        cmd.append(package)
    if opts.force and not action.startswith("force-"):
        cmd.append("--force")
    if opts.silent:
        cmd.append("--silent")
    if opts.exact and action not in {"update-all", "force-update"}:
        cmd.append("--exact")
    if action in {"install", "force-install"}:
        if opts.scope:
            cmd.extend(["--scope", opts.scope])
        if opts.version:
            cmd.extend(["--version", opts.version])
    if action in {"uninstall", "force-uninstall"}:
        if opts.purge:
            cmd.append("--purge")
        if opts.all_versions:
            cmd.append("--all-versions")
    if action in {"update", "update-all", "force-update"} and opts.allow_reboot:
        cmd.append("--allow-reboot")
    return cmd


def _append_common_winget_flags(cmd: list[str], opts: DeeperOptions) -> None:
    if opts.location:
        cmd.extend(["--location", opts.location])
    if opts.override:
        cmd.extend(["--override", opts.override])
    if opts.disable_interactivity:
        cmd.append("--disable-interactivity")
    if opts.accept_agreements:
        cmd.extend(["--accept-package-agreements", "--accept-source-agreements"])


def _build_direct_winget_install(action: str, package: str, opts: DeeperOptions) -> list[str]:
    cmd = ["winget.exe", "install", "--id", package] if "." in package else ["winget.exe", "install", package]
    if opts.exact or "." in package:
        cmd.append("--exact")
    if opts.force or action == "force-install":
        cmd.append("--force")
    if opts.silent:
        cmd.append("--silent")
    if opts.scope:
        cmd.extend(["--scope", opts.scope])
    if opts.architecture:
        cmd.extend(["--architecture", opts.architecture])
    if opts.source:
        cmd.extend(["--source", opts.source])
    if opts.version:
        cmd.extend(["--version", opts.version])
    _append_common_winget_flags(cmd, opts)
    return cmd


def _build_direct_winget_upgrade(
    action: str,
    package: str | None,
    opts: DeeperOptions,
) -> list[str]:
    cmd = ["winget.exe", "upgrade"]
    cmd.extend(["--id", package, "--exact"] if package else ["--all"])
    if opts.include_unknown:
        cmd.append("--include-unknown")
    if opts.force or action == "force-update":
        cmd.append("--force")
    if opts.silent:
        cmd.append("--silent")
    if opts.allow_reboot:
        cmd.append("--allow-reboot")
    if opts.source:
        cmd.extend(["--source", opts.source])
    _append_common_winget_flags(cmd, opts)
    return cmd


class SubprocessRunner:
    def run_captured(self, argv: list[str], timeout_s: int = 90) -> tuple[int, str, str]:
        try:
            proc = subprocess.run(
                argv,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=timeout_s,
                check=False,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
            return proc.returncode, proc.stdout, proc.stderr
        except subprocess.TimeoutExpired:
            return 124, "", f"Command timed out after {timeout_s}s: {argv[0]}"
        except FileNotFoundError:
            return 127, "", f"Executable not found: {argv[0]}"
        except OSError as exc:
            return 126, "", f"Failed to run {argv[0]}: {exc}"

    def stream_command(self, argv: list[str], on_line, register_proc) -> int:
        try:
            proc = subprocess.Popen(
                argv,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                encoding="utf-8",
                errors="replace",
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
        except OSError as exc:
            on_line(f"[ERROR] Cannot start {argv[0]}: {exc}")
            return 127
        register_proc(proc)
        try:
            assert proc.stdout is not None
            for raw in proc.stdout:
                cleaned = raw.split("\r")[-1].rstrip()
                if cleaned and cleaned not in {"-", "\\", "|", "/"}:
                    on_line(cleaned)
        finally:
            register_proc(None)
        return proc.wait()


@dataclass
class BatchJob:
    job_id: str
    commands: list[list[str]]
    status: str = "running"
    completed: int = 0
    total: int = 0
    exit_code: int = 0
    lines: list[str] = field(default_factory=list)
    active_proc: subprocess.Popen | None = None
    lock: threading.Lock = field(default_factory=threading.Lock)


class JobRegistry:
    def __init__(self, runner):
        self._runner = runner
        self._jobs: dict[str, BatchJob] = {}
        self._guard = threading.Lock()

    def start_job(self, commands: list[list[str]]) -> BatchJob:
        job = BatchJob(job_id=uuid.uuid4().hex[:12], commands=commands, total=len(commands))
        with self._guard:
            if len(self._jobs) >= 25:
                for stale_id in [k for k, v in self._jobs.items() if v.status != "running"]:
                    del self._jobs[stale_id]
            self._jobs[job.job_id] = job
        thread = threading.Thread(target=self._run_job, args=(job,), daemon=True)
        thread.start()
        return job

    def get_job(self, job_id: str) -> BatchJob | None:
        with self._guard:
            return self._jobs.get(job_id)

    def stop_job(self, job_id: str) -> bool:
        job = self.get_job(job_id)
        if not job:
            return False
        with job.lock:
            job.status = "stopped"
            if job.active_proc is not None:
                job.active_proc.terminate()
        return True

    def _run_job(self, job: BatchJob) -> None:
        final_code = 0
        try:
            for idx, cmd in enumerate(job.commands, start=1):
                with job.lock:
                    if job.status == "stopped":
                        return
                    job.lines.append(f"[{idx}/{job.total}] > {' '.join(cmd)}")
                code = self._runner.stream_command(
                    cmd,
                    lambda line: self._append_line(job, line),
                    lambda proc: self._set_proc(job, proc),
                )
                with job.lock:
                    job.completed = idx
                    if code != 0:
                        final_code = code
                        job.lines.append(f"[{idx}/{job.total}] exited with code {code}")
        except Exception as exc:  # noqa: BLE001 - worker thread must never die mid-batch
            final_code = 1
            self._append_line(job, f"[ERROR] Execution aborted: {exc}")
        with job.lock:
            if job.status != "stopped":
                job.exit_code = final_code
                job.status = "done" if final_code == 0 else "failed"

    @staticmethod
    def _append_line(job: BatchJob, line: str) -> None:
        with job.lock:
            job.lines.append(line)

    @staticmethod
    def _set_proc(job: BatchJob, proc: subprocess.Popen | None) -> None:
        with job.lock:
            job.active_proc = proc
