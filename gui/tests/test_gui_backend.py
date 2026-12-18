import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import pytest

from app import create_app
from winget_service import (
    DeeperOptions,
    ValidationError,
    build_batch_commands,
    parse_winget_table,
)


class FakeCommandRunner:
    def __init__(self, search_stdout="", upgrade_stdout="", installed_stdout="", exit_code=0):
        self.search_stdout = search_stdout
        self.upgrade_stdout = upgrade_stdout
        self.installed_stdout = installed_stdout
        self.exit_code = exit_code
        self.executed = []

    def run_captured(self, argv):
        joined = " ".join(argv)
        self.executed.append(list(argv))
        if "upgrade" in joined:
            return 0, self.upgrade_stdout, ""
        if "search" in joined:
            return 0, self.search_stdout, ""
        if "list" in joined:
            return 0, self.installed_stdout, ""
        if "doctor" in joined:
            return 0, "wgpro 1.0.0\nwinget v1.30.310", ""
        return 0, "Name: DemoApp\nPublisher: Demo", ""

    def stream_command(self, argv, on_line, register_proc):
        self.executed.append(list(argv))
        on_line(f"> {' '.join(argv)}")
        on_line("Completed step")
        return self.exit_code


SAMPLE_SEARCH = (
    "- \r"
    "Name           Id             Version Match         Source\n"
    "----------------------------------------------------------\n"
    "7-Zip          7zip.7zip      26.06   Moniker: 7zip winget\n"
    "NanaZip        M2Team.NanaZip 7.0.1   Tag: 7zip     winget\n"
)

SAMPLE_UPGRADES = (
    "Name                               Id                Version Available Source\n"
    "-----------------------------------------------------------------------------\n"
    "DiskGenius V6.2.0                  Eassos.DiskGenius Unknown 6.3.0     winget\n"
)


def test_parse_winget_table_handles_search_and_upgrade_columns():
    search_rows = parse_winget_table(SAMPLE_SEARCH)
    assert len(search_rows) == 2
    assert search_rows[0]["id"] == "7zip.7zip"
    assert search_rows[0]["source"] == "winget"

    up_rows = parse_winget_table(SAMPLE_UPGRADES)
    assert len(up_rows) == 1
    assert up_rows[0]["id"] == "Eassos.DiskGenius"
    assert up_rows[0]["available"] == "6.3.0"


def test_build_batch_commands_routes_wgpro_and_deeper_winget_flags():
    std_opts = DeeperOptions(force=True, silent=True, scope="machine", exact=True)
    cmds = build_batch_commands("force-install", ["7zip.7zip", "Git.Git"], std_opts, wgpro_exe="wgpro.exe")
    assert len(cmds) == 2
    assert cmds[0][0] == "wgpro.exe"
    assert cmds[0][1] == "force-install"
    assert "--scope" in cmds[0] and "machine" in cmds[0]

    # Deeper winget-only flags escalate cleanly to winget.exe with all options preserved
    deep_opts = DeeperOptions(
        force=True,
        silent=True,
        scope="machine",
        architecture="x64",
        location=r"D:\Apps\7Zip",
        override="/S",
        disable_interactivity=True,
    )
    deep_cmds = build_batch_commands("force-install", ["7zip.7zip"], deep_opts, wgpro_exe="wgpro.exe")
    assert deep_cmds[0][0] == "winget.exe"
    assert "--location" in deep_cmds[0] and r"D:\Apps\7Zip" in deep_cmds[0]
    assert "--architecture" in deep_cmds[0] and "x64" in deep_cmds[0]
    assert "--override" in deep_cmds[0] and "/S" in deep_cmds[0]
    assert "--disable-interactivity" in deep_cmds[0]


def test_build_commands_rejects_control_chars_and_bad_enums():
    with pytest.raises(ValidationError):
        build_batch_commands("install", ["foo\nbar"], DeeperOptions(), wgpro_exe="wgpro.exe")
    with pytest.raises(ValidationError):
        build_batch_commands("install", [], DeeperOptions(), wgpro_exe="wgpro.exe")
    with pytest.raises(ValidationError):
        DeeperOptions.from_dict({"scope": "global"})
    with pytest.raises(ValidationError):
        DeeperOptions.from_dict({"architecture": "mips64"})


def test_flask_endpoints_search_upgrades_preview_and_batch_execute():
    fake = FakeCommandRunner(search_stdout=SAMPLE_SEARCH, upgrade_stdout=SAMPLE_UPGRADES)
    app = create_app(runner=fake, wgpro_exe="wgpro.exe")
    client = app.test_client()

    home = client.get("/")
    assert home.status_code == 200
    assert b"WinGetPro" in home.data

    s_res = client.get("/api/search?q=7zip&count=10")
    assert s_res.status_code == 200
    assert s_res.get_json()["rows"][0]["id"] == "7zip.7zip"

    u_res = client.get("/api/upgrades")
    assert u_res.status_code == 200
    assert u_res.get_json()["rows"][0]["id"] == "Eassos.DiskGenius"

    prev = client.post(
        "/api/preview",
        json={
            "action": "force-uninstall",
            "packages": ["7zip.7zip", "BrokenApp"],
            "options": {"force": True, "purge": True, "all_versions": True, "silent": True},
        },
    )
    assert prev.status_code == 200
    assert len(prev.get_json()["commands"]) == 2

    ex = client.post(
        "/api/execute",
        json={
            "action": "force-update",
            "packages": [],
            "options": {"force": True, "include_unknown": True, "silent": True},
        },
    )
    assert ex.status_code == 200
    job_id = ex.get_json()["job_id"]

    for _ in range(20):
        status = client.get(f"/api/job/{job_id}?offset=0").get_json()
        if status["status"] != "running":
            break
        time.sleep(0.05)

    assert status["status"] == "done"
    assert status["completed"] == 1
    assert any("force-update" in line for line in status["lines"])


def test_source_filter_agreements_and_bad_job_offset_are_handled():
    opts = DeeperOptions.from_dict({
        "source": "msstore",
        "accept_agreements": False,
        "include_unknown": False,
    })
    assert opts.needs_direct_winget() is True
    cmds = build_batch_commands("install", ["9WZDNCRFJ3TJ"], opts, wgpro_exe="wgpro.exe")
    assert cmds[0][0] == "winget.exe"
    assert "--source" in cmds[0] and "msstore" in cmds[0]
    assert "--accept-package-agreements" not in cmds[0]

    fake = FakeCommandRunner()
    app = create_app(runner=fake, wgpro_exe="wgpro.exe")
    client = app.test_client()
    ex = client.post("/api/execute", json={"action": "update-all", "packages": [], "options": {}})
    job_id = ex.get_json()["job_id"]
    bad = client.get(f"/api/job/{job_id}?offset=notanumber")
    assert bad.status_code == 400


def test_pin_source_repair_bundle_export_and_sse_stream():
    opts = DeeperOptions()
    pin_cmds = build_batch_commands("pin-blocking", ["Microsoft.Office"], opts, wgpro_exe="wgpro.exe")
    assert pin_cmds[0] == ["wgpro.exe", "pin", "add", "Microsoft.Office", "--blocking"]

    unpin_cmds = build_batch_commands("pin-remove", ["Microsoft.Office"], opts, wgpro_exe="wgpro.exe")
    assert unpin_cmds[0] == ["wgpro.exe", "pin", "remove", "Microsoft.Office"]

    rep_cmds = build_batch_commands("source-repair", [], opts, wgpro_exe="wgpro.exe")
    assert rep_cmds[0] == ["wgpro.exe", "source-repair"]

    fake = FakeCommandRunner(
        upgrade_stdout='[{"name":"DiskGenius","id":"Eassos.DiskGenius","version":"Unknown","available":"6.3.0","source":"winget"}]'
    )
    app = create_app(runner=fake, wgpro_exe="wgpro.exe")
    client = app.test_client()

    up = client.get("/api/upgrades?unknown=1")
    assert up.status_code == 200
    assert up.get_json()["rows"][0]["id"] == "Eassos.DiskGenius"

    exp = client.post("/api/export-bundle", json={"packages": ["7zip.7zip", "Git.Git"]})
    assert exp.status_code == 200
    bundle = exp.get_json()
    assert bundle["Sources"][0]["Packages"] == [
        {"PackageIdentifier": "7zip.7zip"},
        {"PackageIdentifier": "Git.Git"},
    ]

    ex = client.post("/api/execute", json={"action": "source-repair", "packages": [], "options": {}})
    job_id = ex.get_json()["job_id"]
    sse = client.get(f"/api/job/{job_id}/stream")
    assert sse.status_code == 200
    assert b"event: done" in sse.data
    assert b"source-repair" in sse.data


def test_missing_executable_handles_capture_and_stream_without_hanging():
    from winget_service import SubprocessRunner

    runner = SubprocessRunner()
    code, _, err = runner.run_captured(["nonexistent_wgpro_binary_xyz.exe", "--version"])
    assert code == 127
    assert "not found" in err.lower()

    class BrokenSpawnRunner(FakeCommandRunner):
        def stream_command(self, argv, on_line, register_proc):
            raise FileNotFoundError(f"missing {argv[0]}")

    app = create_app(runner=BrokenSpawnRunner(), wgpro_exe="missing.exe")
    client = app.test_client()
    ex = client.post("/api/execute", json={"action": "source-repair", "packages": [], "options": {}})
    job_id = ex.get_json()["job_id"]

    for _ in range(20):
        status = client.get(f"/api/job/{job_id}?offset=0").get_json()
        if status["status"] != "running":
            break
        time.sleep(0.05)

    assert status["status"] == "failed"
    assert status["exit_code"] == 1
    assert any("missing" in line.lower() for line in status["lines"])
