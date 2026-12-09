#!/usr/bin/env python3
"""Run one isolated external consumer/process with complete byte receipts."""
from __future__ import annotations

import hashlib
import json
import os
from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys

ARTIFACTS = Path(__file__).resolve().parent
TARGET = Path("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target")


def now() -> str:
    return datetime.now(timezone.utc).isoformat()


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


if len(sys.argv) < 5:
    raise SystemExit("usage: consumer_runner.py NAME EXPECTED_EXIT CWD PROGRAM [ARG ...]")
name = sys.argv[1]
expected = int(sys.argv[2])
cwd = Path(sys.argv[3])
argv = sys.argv[4:]
out_dir = ARTIFACTS / "final-consumers"
out_dir.mkdir(parents=True, exist_ok=True)
stdout_path = out_dir / f"{name}.stdout.log"
stderr_path = out_dir / f"{name}.stderr.log"
receipt_path = out_dir / f"{name}.receipt.json"
env = os.environ.copy()
env["CARGO_TARGET_DIR"] = str(TARGET)
record = {
    "name": name,
    "argv": argv,
    "cwd": str(cwd),
    "CARGO_TARGET_DIR": str(TARGET),
    "expected_exit_code": expected,
    "started_utc": now(),
    "stdout_path": str(stdout_path.relative_to(ARTIFACTS)),
    "stderr_path": str(stderr_path.relative_to(ARTIFACTS)),
}
receipt_path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
    proc = subprocess.run(argv, cwd=cwd, env=env, stdout=stdout, stderr=stderr)
record.update({
    "finished_utc": now(),
    "exit_code": proc.returncode,
    "stdout_bytes": stdout_path.stat().st_size,
    "stderr_bytes": stderr_path.stat().st_size,
    "stdout_sha256": digest(stdout_path),
    "stderr_sha256": digest(stderr_path),
})
receipt_path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
print(json.dumps({k: record[k] for k in ["name", "argv", "started_utc", "finished_utc", "exit_code", "expected_exit_code", "stdout_bytes", "stderr_bytes", "stdout_sha256", "stderr_sha256"]}, sort_keys=True), flush=True)
if proc.returncode != expected:
    raise SystemExit(1)
