#!/usr/bin/env python3
"""Build the standalone CLI binaries required by real process consumers."""
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).parent
SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET = Path('/private/tmp/mt-rs-cc12-target')
FREEZE = ROOT.parents[1] / 'iteration02/source-freeze.json'
FREEZE_SHA256 = hashlib.sha256(FREEZE.read_bytes()).hexdigest()
RAW = ROOT / 'attempts' / 'standalone-cli-builds'
RAW.mkdir(parents=True, exist_ok=True)

COMMANDS = [
    ['cargo', 'build', '-p', 'music-comp-mt-cli', '--locked'],
    ['cargo', 'build', '-p', 'music-comp-mt-cli', '--release', '--locked'],
]
records = []
for index, argv in enumerate(COMMANDS, 1):
    label = f'build{index:02d}'
    stdout_path, stderr_path = RAW / f'{label}.stdout', RAW / f'{label}.stderr'
    env = os.environ.copy()
    env['CARGO_TARGET_DIR'] = str(TARGET)
    started = datetime.now(timezone.utc).isoformat()
    before = time.monotonic()
    with stdout_path.open('wb') as stdout, stderr_path.open('wb') as stderr:
        result = subprocess.run(argv, cwd=SOURCE, env=env, stdout=stdout,
                                stderr=stderr, check=False)
    record = {
        'argv': argv, 'cwd': str(SOURCE), 'CARGO_TARGET_DIR': str(TARGET),
        'started_utc': started, 'ended_utc': datetime.now(timezone.utc).isoformat(),
        'elapsed_seconds': round(time.monotonic() - before, 3),
        'exit': result.returncode,
        'accepted_source11_baseline_commit': 'c0c8784fbb5de15980475a73842ee1c1017f0e1d',
        'source_freeze': str(FREEZE), 'source_freeze_sha256': FREEZE_SHA256,
        'stdout_path': str(stdout_path), 'stdout_bytes': stdout_path.stat().st_size,
        'stdout_sha256': hashlib.sha256(stdout_path.read_bytes()).hexdigest(),
        'stderr_path': str(stderr_path), 'stderr_bytes': stderr_path.stat().st_size,
        'stderr_sha256': hashlib.sha256(stderr_path.read_bytes()).hexdigest(),
    }
    profile = 'release' if '--release' in argv else 'debug'
    binary = TARGET / profile / 'mt'
    record['binary_path'] = str(binary)
    record['binary_sha256'] = hashlib.sha256(binary.read_bytes()).hexdigest()
    records.append(record)
    (ROOT / 'standalone-cli-builds.json').write_text(json.dumps(records, indent=2) + '\n')
    with (ROOT / 'standalone-cli-builds.log').open('a') as log:
        log.write(json.dumps(record, sort_keys=True) + '\n')
    if result.returncode:
        break
    print(json.dumps({'profile': profile, 'exit': result.returncode,
                      'binary_sha256': record['binary_sha256']}), flush=True)

print(json.dumps({'completed': len(records), 'failed': [r['argv'] for r in records if r['exit']]}))
