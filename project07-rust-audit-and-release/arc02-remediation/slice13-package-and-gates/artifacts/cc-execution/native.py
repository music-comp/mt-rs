#!/usr/bin/env python3
"""Slice13 native-child launcher: exact assigned toolchain/target and append-only raw attempts."""
import argparse, datetime, hashlib, json, os, pathlib, subprocess, sys, uuid
ROOT = pathlib.Path(__file__).resolve().parent
TARGET_ROOT = pathlib.Path('/private/tmp/mt-rs-slice13-cc-target')
def run(name, argv, cwd, toolchain, extra=None, expected=None, timeout=3600):
    target = pathlib.Path(os.environ.get('SLICE13_TARGET', TARGET_ROOT))
    assert target.is_absolute() and target == TARGET_ROOT or target.is_relative_to(TARGET_ROOT)
    env = dict(os.environ)
    env['CARGO_TARGET_DIR'] = str(target)
    env['RUSTUP_TOOLCHAIN'] = toolchain
    if extra: env.update(extra)
    # The assertions happen on the exact child environment before Popen.
    assert env['CARGO_TARGET_DIR'] == str(target) and pathlib.Path(env['CARGO_TARGET_DIR']).is_absolute()
    assert env['RUSTUP_TOOLCHAIN'] == toolchain
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')
    attempt = ROOT / 'attempts' / f'{stamp}-{name}-{uuid.uuid4().hex[:8]}'
    attempt.mkdir(parents=True)
    started = datetime.datetime.now(datetime.timezone.utc).isoformat()
    with (attempt/'stdout.bin').open('wb') as out, (attempt/'stderr.bin').open('wb') as err:
        p = subprocess.run(argv, cwd=cwd, env=env, stdout=out, stderr=err, timeout=timeout)
    ended = datetime.datetime.now(datetime.timezone.utc).isoformat()
    stdout=(attempt/'stdout.bin').read_bytes(); stderr=(attempt/'stderr.bin').read_bytes()
    row = {'name':name,'argv':argv,'cwd':str(pathlib.Path(cwd).resolve()),'start_utc':started,'end_utc':ended,'exit':p.returncode,'expected_exit':expected,'toolchain':toolchain,'CARGO_TARGET_DIR':str(target),'env':{k:env[k] for k in ('RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','RUSTFLAGS','RUSTDOCFLAGS','CARGO_NET_OFFLINE','CARGO_TERM_COLOR') if k in env},'inherited_env_keys_redacted':True,'stdout_file':str(attempt/'stdout.bin'),'stderr_file':str(attempt/'stderr.bin'),'stdout_bytes':len(stdout),'stderr_bytes':len(stderr),'stdout_sha256':hashlib.sha256(stdout).hexdigest(),'stderr_sha256':hashlib.sha256(stderr).hexdigest()}
    (attempt/'attempt.json').write_text(json.dumps(row,indent=2)+'\n')
    with (ROOT/'attempts.jsonl').open('a') as f: f.write(json.dumps(row,sort_keys=True)+'\n')
    print(json.dumps(row,sort_keys=True),flush=True)
    if expected is not None and p.returncode != expected: raise SystemExit(p.returncode or 1)
    return row
if __name__ == '__main__':
    ap=argparse.ArgumentParser(); ap.add_argument('--name',required=True); ap.add_argument('--cwd',required=True); ap.add_argument('--toolchain',required=True); ap.add_argument('--expected',type=int,default=None); ap.add_argument('--target',default=None); ap.add_argument('--timeout',type=int,default=3600); ap.add_argument('--rustflags'); ap.add_argument('--incremental'); ap.add_argument('argv',nargs=argparse.REMAINDER)
    a=ap.parse_args(); argv=a.argv[1:] if a.argv and a.argv[0]=='--' else a.argv
    if not argv: ap.error('native child argv required')
    os.environ['SLICE13_TARGET']=str(pathlib.Path(a.target).resolve()) if a.target else str(TARGET_ROOT)
    extra={}
    if a.rustflags is not None: extra['RUSTFLAGS']=a.rustflags
    if a.incremental is not None: extra['CARGO_INCREMENTAL']=a.incremental
    run(a.name,argv,a.cwd,a.toolchain,extra,a.expected,a.timeout)
