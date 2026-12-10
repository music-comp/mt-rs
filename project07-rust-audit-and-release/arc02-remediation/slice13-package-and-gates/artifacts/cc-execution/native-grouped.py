#!/usr/bin/env python3
"""Run one real native child with exact Source13 tool/target selection and append canonical log metadata."""
import argparse,datetime,hashlib,os,pathlib,shutil,subprocess,uuid
ART=pathlib.Path(__file__).resolve().parent
LOG=ART.parent/'execution.log'
TOOL_DIR=pathlib.Path('/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin')
TOOL=TOOL_DIR/'cargo-llvm-cov'
TOOL_SHA='dcf12e7b48829e0e803582429599681efe0d875f0525fca820da0caa346ab191'
TARGET_ROOT=pathlib.Path('/private/tmp/mt-rs-slice13-cc-target')
def run(name,argv,cwd,target,extra=None):
    target=pathlib.Path(target).resolve()
    assert target.is_absolute() and target!=TARGET_ROOT and target.is_relative_to(TARGET_ROOT)
    env=dict(os.environ)
    env['PATH']=str(TOOL_DIR)+os.pathsep+env.get('PATH','')
    env['CARGO_TARGET_DIR']=str(target)
    env['RUSTUP_TOOLCHAIN']='1.100.1'
    if extra: env.update(extra)
    assert env['PATH'].split(os.pathsep,1)[0]==str(TOOL_DIR)
    assert env['CARGO_TARGET_DIR']==str(target) and env['RUSTUP_TOOLCHAIN']=='1.100.1'
    assert shutil.which('cargo-llvm-cov',path=env['PATH'])==str(TOOL)
    actual_tool_sha=hashlib.sha256(TOOL.read_bytes()).hexdigest()
    assert actual_tool_sha==TOOL_SHA
    attempt=ART/'grouped-attempts-0.9.4'/f'{datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")}-{name}-{uuid.uuid4().hex[:8]}'
    attempt.mkdir(parents=True,exist_ok=False)
    started=datetime.datetime.now(datetime.timezone.utc).isoformat()
    with (attempt/'stdout.bin').open('wb') as out,(attempt/'stderr.bin').open('wb') as err:
        p=subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err,timeout=3600)
    ended=datetime.datetime.now(datetime.timezone.utc).isoformat()
    outb=(attempt/'stdout.bin').read_bytes(); errb=(attempt/'stderr.bin').read_bytes()
    block=(f"\n### {name}\n\n- UTC: {started} → {ended}\n- argv: `{argv!r}`\n- cwd: `{pathlib.Path(cwd).resolve()}`\n- exit: `{p.returncode}`\n- RUSTUP_TOOLCHAIN: `1.100.1`\n- CARGO_TARGET_DIR: `{target}`\n- PATH prefix / selected tool: `{TOOL}` (SHA-256 `{actual_tool_sha}`; Cargo dispatch reports `cargo-llvm-cov 0.9.4`)\n- additional effective env: `{ {k:env[k] for k in ('RUSTFLAGS','RUSTDOCFLAGS','CARGO_INCREMENTAL','CARGO_NET_OFFLINE') if k in env} }`\n- raw stdout: `{attempt/'stdout.bin'}` ({len(outb)} B, SHA-256 `{hashlib.sha256(outb).hexdigest()}`)\n- raw stderr: `{attempt/'stderr.bin'}` ({len(errb)} B, SHA-256 `{hashlib.sha256(errb).hexdigest()}`)\n")
    with LOG.open('a') as f:f.write(block)
    print(f'{name}: exit {p.returncode}; stdout={attempt/"stdout.bin"}; stderr={attempt/"stderr.bin"}',flush=True)
    return p.returncode
if __name__=='__main__':
    ap=argparse.ArgumentParser(); ap.add_argument('--name',required=True); ap.add_argument('--cwd',required=True); ap.add_argument('--target',required=True); ap.add_argument('--rustflags'); ap.add_argument('--incremental'); ap.add_argument('argv',nargs=argparse.REMAINDER)
    a=ap.parse_args(); argv=a.argv[1:] if a.argv and a.argv[0]=='--' else a.argv
    if not argv: ap.error('native child argv required')
    extra={}
    if a.rustflags is not None:extra['RUSTFLAGS']=a.rustflags
    if a.incremental is not None:extra['CARGO_INCREMENTAL']=a.incremental
    raise SystemExit(run(a.name,argv,a.cwd,a.target,extra))
