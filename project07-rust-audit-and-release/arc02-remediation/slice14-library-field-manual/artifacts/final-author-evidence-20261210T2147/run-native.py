#!/usr/bin/env python3
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import uuid

ROOT = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET = Path('/private/tmp/mt-rs-slice14-cc-target')
RAW = TARGET / 'raw'
LOG = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual/artifacts/execution.log')
COVBIN = Path('/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin')

def main():
    p = argparse.ArgumentParser()
    p.add_argument('--name', required=True)
    p.add_argument('--cwd', required=True)
    p.add_argument('--toolchain', default='1.100.1')
    p.add_argument('--target', default=str(TARGET / 'cargo-target'))
    p.add_argument('--extra-path', default='')
    p.add_argument('--tmpdir', default='')
    p.add_argument('argv', nargs=argparse.REMAINDER)
    a = p.parse_args()
    argv = a.argv[1:] if a.argv and a.argv[0] == '--' else a.argv
    if not argv:
        raise SystemExit('missing argv')
    RAW.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env['CARGO_TARGET_DIR'] = a.target
    prefixes = [str(COVBIN)] + ([a.extra_path] if a.extra_path else [])
    env['PATH'] = os.pathsep.join(prefixes + [env.get('PATH', '')])
    if a.tmpdir:
        env['TMPDIR'] = a.tmpdir
    env['RUSTUP_TOOLCHAIN'] = a.toolchain
    cwd = str(Path(a.cwd).resolve())
    start = datetime.datetime.now(datetime.timezone.utc).isoformat()
    result = subprocess.run(argv, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat()
    attempt = RAW / f'{a.name}-{datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")}-{uuid.uuid4().hex[:8]}'
    attempt.mkdir()
    outp = attempt / 'stdout'
    errp = attempt / 'stderr'
    outp.write_bytes(result.stdout)
    errp.write_bytes(result.stderr)
    meta = {
        'name': a.name,
        'attempt_dir': str(attempt),
        'started_utc': start,
        'finished_utc': stamp,
        'argv': argv,
        'cwd': cwd,
        'effective_toolchain': a.toolchain,
        'cargo_target_dir': str(Path(a.target).resolve()),
        'path_prefix': prefixes,
        'tmpdir': a.tmpdir or None,
        'selected_llvm_cov': 'cargo-llvm-cov 0.9.4' if 'llvm-cov' in ' '.join(argv) else None,
        'exit_code': result.returncode,
        'stdout_path': str(outp),
        'stdout_bytes': len(result.stdout),
        'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
        'stderr_path': str(errp),
        'stderr_bytes': len(result.stderr),
        'stderr_sha256': hashlib.sha256(result.stderr).hexdigest(),
    }
    mp = attempt / 'metadata.json'
    mp.write_text(json.dumps(meta, indent=2) + '\n')
    with LOG.open('a') as log:
        log.write(f"\n## {stamp} — {a.name}\n\n")
        log.write(f"- argv: `{json.dumps(argv)}`\n- cwd: `{cwd}`\n- effective toolchain: `{a.toolchain}`\n- CARGO_TARGET_DIR: `{Path(a.target).resolve()}`; PATH prefixes: `{json.dumps(prefixes)}`; TMPDIR: `{a.tmpdir or 'inherited'}`\n")
        log.write(f"- full stdout: `{outp}` ({len(result.stdout)} B, SHA-256 {hashlib.sha256(result.stdout).hexdigest()})\n")
        log.write(f"- full stderr: `{errp}` ({len(result.stderr)} B, SHA-256 {hashlib.sha256(result.stderr).hexdigest()})\n")
        log.write(f"- exit: {result.returncode}; metadata: `{mp}`\n")
    print(json.dumps({k: meta[k] for k in ('name','exit_code','stdout_path','stderr_path','stdout_bytes','stderr_bytes')}))
    return result.returncode

if __name__ == '__main__':
    raise SystemExit(main())
