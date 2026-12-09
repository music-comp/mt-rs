#!/usr/bin/env python3
"""Run one exact native gate, preserving complete raw stdout/stderr and receipt."""
from __future__ import annotations

import hashlib
import json
import os
from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys

ARTIFACTS = Path(__file__).resolve().parent
SOURCE = Path("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x")
TARGET = SOURCE / "target"


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def run(name: str, argv: list[str]) -> None:
    out_dir = ARTIFACTS / "final-gates"
    out_dir.mkdir(parents=True, exist_ok=True)
    stdout_path = out_dir / f"{name}.stdout.log"
    stderr_path = out_dir / f"{name}.stderr.log"
    receipt_path = out_dir / f"{name}.receipt.json"
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(TARGET)
    record = {
        "name": name,
        "argv": argv,
        "cwd": str(SOURCE),
        "CARGO_TARGET_DIR": str(TARGET),
        "started_utc": utc_now(),
        "stdout_path": str(stdout_path.relative_to(ARTIFACTS)),
        "stderr_path": str(stderr_path.relative_to(ARTIFACTS)),
    }
    receipt_path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
    with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
        try:
            proc = subprocess.run(argv, cwd=SOURCE, env=env, stdout=stdout, stderr=stderr)
            exit_code = proc.returncode
            error = None
        except BaseException as exc:
            exit_code = None
            error = f"{type(exc).__name__}: {exc}"
            raise
        finally:
            record["finished_utc"] = utc_now()
            record["exit_code"] = exit_code
            record["runner_error"] = error
            record["stdout_bytes"] = stdout_path.stat().st_size
            record["stderr_bytes"] = stderr_path.stat().st_size
            record["stdout_sha256"] = sha256(stdout_path)
            record["stderr_sha256"] = sha256(stderr_path)
            receipt_path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
    print(json.dumps({k: record[k] for k in ["name", "argv", "started_utc", "finished_utc", "exit_code", "stdout_bytes", "stderr_bytes", "stdout_sha256", "stderr_sha256"]}, sort_keys=True), flush=True)
    if exit_code != 0:
        raise SystemExit(exit_code or 1)


if __name__ == "__main__":
    if len(sys.argv) < 3:
        raise SystemExit("usage: native_runner.py NAME PROGRAM [ARG ...]")
    run(sys.argv[1], sys.argv[2:])
