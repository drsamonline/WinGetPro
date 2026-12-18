from __future__ import annotations

import json
import time

from flask import Flask, Response, jsonify, render_template, request

from winget_service import (
    DeeperOptions,
    JobRegistry,
    SubprocessRunner,
    ValidationError,
    build_batch_commands,
    build_export_bundle_payload,
    clean_optional_token,
    clean_token,
    parse_rows_or_json,
    parse_winget_table,
    resolve_wgpro_binary,
)


def create_app(runner=None, wgpro_exe: str | None = None) -> Flask:
    app = Flask(__name__)
    active_runner = runner or SubprocessRunner()
    wgpro_path = wgpro_exe or resolve_wgpro_binary()
    jobs = JobRegistry(active_runner)

    @app.get("/")
    def index():
        return render_template("index.html", wgpro_path=wgpro_path)

    @app.get("/api/doctor")
    def api_doctor():
        code, stdout, stderr = active_runner.run_captured([wgpro_path, "doctor"])
        return jsonify({"exit_code": code, "output": (stdout or stderr).strip(), "wgpro_path": wgpro_path})

    @app.get("/api/search")
    def api_search():
        try:
            query = clean_token(request.args.get("q", ""), "query")
            source = clean_optional_token(request.args.get("source", ""), "source").lower()
            exact = request.args.get("exact", "0") in {"1", "true", "yes"}
            count = min(max(int(request.args.get("count", "25")), 1), 100)
        except (ValueError, ValidationError) as exc:
            return jsonify({"error": str(exc)}), 400
        cmd = [wgpro_path, "search", query, "--count", str(count)]
        if exact:
            cmd.append("--exact")
        if source in {"winget", "msstore", "winget-font"}:
            cmd.extend(["--source", source])
        code, stdout, stderr = active_runner.run_captured(cmd)
        return jsonify({
            "exit_code": code,
            "command": " ".join(cmd),
            "rows": parse_winget_table(stdout),
            "raw": (stdout or stderr).strip(),
        })

    @app.get("/api/upgrades")
    def api_upgrades():
        include_unknown = request.args.get("unknown", "1") in {"1", "true", "yes"}
        cmd = [wgpro_path, "upgrades", "--json"] if include_unknown else ["winget.exe", "upgrade", "--accept-source-agreements"]
        code, stdout, stderr = active_runner.run_captured(cmd)
        return jsonify({
            "exit_code": code,
            "command": " ".join(cmd),
            "rows": parse_rows_or_json(stdout),
            "raw": (stdout or stderr).strip(),
        })

    @app.get("/api/pins")
    def api_pins():
        cmd = [wgpro_path, "pin", "list"]
        code, stdout, stderr = active_runner.run_captured(cmd)
        return jsonify({
            "exit_code": code,
            "command": " ".join(cmd),
            "rows": parse_winget_table(stdout),
            "raw": (stdout or stderr).strip(),
        })

    @app.post("/api/export-bundle")
    def api_export_bundle():
        payload = request.get_json(silent=True) or {}
        pkgs = payload.get("packages") or []
        if not isinstance(pkgs, list):
            return jsonify({"error": "packages must be a list"}), 400
        try:
            bundle = build_export_bundle_payload(pkgs)
        except ValidationError as exc:
            return jsonify({"error": str(exc)}), 400
        return jsonify(bundle)

    @app.get("/api/installed")
    def api_installed():
        try:
            query = clean_optional_token(request.args.get("q", ""), "query")
        except ValidationError as exc:
            return jsonify({"error": str(exc)}), 400
        cmd = [wgpro_path, "list"]
        if query:
            cmd.append(query)
        code, stdout, stderr = active_runner.run_captured(cmd)
        return jsonify({
            "exit_code": code,
            "command": " ".join(cmd),
            "rows": parse_winget_table(stdout),
            "raw": (stdout or stderr).strip(),
        })

    @app.get("/api/show")
    def api_show():
        try:
            pkg = clean_token(request.args.get("id", ""), "id")
        except ValidationError as exc:
            return jsonify({"error": str(exc)}), 400
        code, stdout, stderr = active_runner.run_captured([wgpro_path, "show", pkg])
        return jsonify({"exit_code": code, "output": (stdout or stderr).strip()})

    @app.post("/api/preview")
    def api_preview():
        commands, err = _parse_action_payload(request.get_json(silent=True), wgpro_path)
        if err is not None:
            return jsonify({"error": err}), 400
        return jsonify({"commands": [" ".join(c) for c in commands]})

    @app.post("/api/execute")
    def api_execute():
        commands, err = _parse_action_payload(request.get_json(silent=True), wgpro_path)
        if err is not None:
            return jsonify({"error": err}), 400
        job = jobs.start_job(commands)
        return jsonify({
            "job_id": job.job_id,
            "total": job.total,
            "commands": [" ".join(c) for c in commands],
        })

    @app.get("/api/job/<job_id>")
    def api_job_status(job_id: str):
        job = jobs.get_job(job_id)
        if job is None:
            return jsonify({"error": "Job not found"}), 404
        try:
            offset = max(int(request.args.get("offset", "0")), 0)
        except ValueError:
            return jsonify({"error": "offset must be a non-negative integer"}), 400
        with job.lock:
            return jsonify({
                "job_id": job.job_id,
                "status": job.status,
                "completed": job.completed,
                "total": job.total,
                "exit_code": job.exit_code,
                "next_offset": len(job.lines),
                "lines": job.lines[offset:],
            })

    @app.get("/api/job/<job_id>/stream")
    def api_job_stream(job_id: str):
        job = jobs.get_job(job_id)
        if job is None:
            return jsonify({"error": "Job not found"}), 404

        def event_stream():
            sent = 0
            while True:
                with job.lock:
                    new_lines = job.lines[sent:]
                    sent = len(job.lines)
                    snapshot = {
                        "status": job.status,
                        "completed": job.completed,
                        "total": job.total,
                        "exit_code": job.exit_code,
                    }
                for line in new_lines:
                    yield f"data: {json.dumps({'line': line, **snapshot})}\n\n"
                if snapshot["status"] != "running":
                    yield f"event: done\ndata: {json.dumps(snapshot)}\n\n"
                    return
                time.sleep(0.08)

        return Response(event_stream(), mimetype="text/event-stream")

    @app.post("/api/job/<job_id>/stop")
    def api_job_stop(job_id: str):
        if not jobs.stop_job(job_id):
            return jsonify({"error": "Job not found"}), 404
        return jsonify({"status": "stopped"})

    return app


def _parse_action_payload(payload: dict | None, wgpro_path: str) -> tuple[list[list[str]], str | None]:
    data = payload or {}
    try:
        action = clean_token(str(data.get("action", "")), "action")
        raw_pkgs = data.get("packages") or []
        if not isinstance(raw_pkgs, list):
            raise ValidationError("packages must be a list")
        opts = DeeperOptions.from_dict(data.get("options"))
        cmds = build_batch_commands(action, raw_pkgs, opts, wgpro_path)
        return cmds, None
    except ValidationError as exc:
        return [], str(exc)


if __name__ == "__main__":
    create_app().run(host="127.0.0.1", port=5055, debug=False)
