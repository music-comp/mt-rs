#!/usr/bin/env python3
"""Run the original Slice12 native gates serially with complete owned streams."""
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET = Path('/private/tmp/mt-rs-cc12-target')
ARTIFACTS = Path(__file__).parent
RAW = ARTIFACTS / 'native-iteration02'
RAW.mkdir(parents=True, exist_ok=True)

COMMANDS = [
    ['cargo', 'test', '--workspace', '--all-features', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--no-default-features', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--no-default-features', '--features', 'midi', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--no-default-features', '--features', 'serde', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--no-default-features', '--features', 'midi serde', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt-cli', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt-cli', '--release', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--examples', '--all-features', '--locked'],
    ['cargo', 'test', '-p', 'music-comp-mt', '--examples', '--all-features', '--release', '--locked'],
    ['cargo', 'build', '-p', 'music-comp-mt', '--examples', '--all-features', '--locked'],
    ['cargo', 'build', '-p', 'music-comp-mt', '--examples', '--all-features', '--release', '--locked'],
    ['cargo', 'fmt', '--all', '--', '--check'],
    ['make', 'lint'],
    ['make', 'docs'],
    ['cargo', 'llvm-cov', '--workspace', '--all-features', '--locked', '--summary-only', '--fail-under-lines', '90'],
]

records = []
for index, argv in enumerate(COMMANDS, 1):
    label = f'gate{index:02d}'
    stdout_path = RAW / f'{label}.stdout'
    stderr_path = RAW / f'{label}.stderr'
    env = os.environ.copy()
    env['CARGO_TARGET_DIR'] = str(TARGET)
    started = datetime.now(timezone.utc).isoformat()
    before = time.monotonic()
    with stdout_path.open('wb') as stdout, stderr_path.open('wb') as stderr:
        completed = subprocess.run(argv, cwd=SOURCE, env=env, stdout=stdout,
                                   stderr=stderr, check=False)
    elapsed = time.monotonic() - before
    ended = datetime.now(timezone.utc).isoformat()
    record = {
        'gate': index,
        'argv': argv,
        'cwd': str(SOURCE),
        'CARGO_TARGET_DIR': str(TARGET),
        'started_utc': started,
        'ended_utc': ended,
        'elapsed_seconds': round(elapsed, 3),
        'exit': completed.returncode,
        'stdout_path': str(stdout_path),
        'stdout_bytes': stdout_path.stat().st_size,
        'stdout_sha256': hashlib.sha256(stdout_path.read_bytes()).hexdigest(),
        'stderr_path': str(stderr_path),
        'stderr_bytes': stderr_path.stat().st_size,
        'stderr_sha256': hashlib.sha256(stderr_path.read_bytes()).hexdigest(),
    }
    records.append(record)
    (ARTIFACTS / 'native-iteration02.json').write_text(json.dumps(records, indent=2) + '\n')
    with (ARTIFACTS / 'native-iteration02.log').open('a') as log:
        log.write(json.dumps(record, sort_keys=True) + '\n')
    print(json.dumps({'gate': index, 'exit': completed.returncode,
                      'elapsed_seconds': record['elapsed_seconds'],
                      'stdout_bytes': record['stdout_bytes'],
                      'stderr_bytes': record['stderr_bytes']}), flush=True)

print(json.dumps({'complete': len(records) == len(COMMANDS),
                  'passed': sum(row['exit'] == 0 for row in records),
                  'failed': [row['gate'] for row in records if row['exit'] != 0]}, indent=2))
