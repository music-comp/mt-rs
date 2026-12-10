#!/usr/bin/env python3
import sys, os, json, pathlib, subprocess, datetime, uuid, shutil, hashlib
root=pathlib.Path('/private/tmp/mt-rs-slice14-forward-02')
out=root/'results'
label,cwd,*argv=sys.argv[1:]
cwd=pathlib.Path(cwd).resolve()
a=out/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+label+'-'+str(uuid.uuid4()))
a.mkdir()
env=os.environ.copy(); env.update(RUSTUP_TOOLCHAIN='1.100.1',CARGO_TARGET_DIR='/private/tmp/mt-rs-slice14-forward-02-target', CARGO_NET_RETRY='0', CARGO_HTTP_TIMEOUT='15')
# Open streams before any child. Each attempt has fresh immutable input copies.
with (a/'stdout.txt').open('xb') as so, (a/'stderr.txt').open('xb') as se:
    snap=a/'inputs'; snap.mkdir()
    shutil.copytree(root/'repo',snap/'product')
    shutil.copy2(root/'tasks.md',snap/'tasks.md'); shutil.copy2(root/'input-manifest.json',snap/'input-manifest.json')
    if cwd.is_relative_to(out) and cwd!=out:
        shutil.copytree(cwd,snap/'consumer')
    shutil.copy2(out/'run.py',snap/'runner.py')
    for i,arg in enumerate(argv):
        f=pathlib.Path(arg)
        if f.is_absolute() and f.is_file():
            dest=snap/'argv_files'/str(i)/f.name; dest.parent.mkdir(parents=True,exist_ok=True); shutil.copy2(f,dest)
    for x in ['Cargo.toml','Cargo.lock','src/lib.rs']:
        f=out/'provided-parent-workspace'/x
        d=snap/'parent'/x; d.parent.mkdir(parents=True,exist_ok=True); shutil.copy2(f,d)
    meta={'argv':argv,'cwd':str(cwd),'selected_environment':{k:env[k] for k in ['RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_RETRY','CARGO_HTTP_TIMEOUT']},'input_snapshots':'inputs/','started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
    (a/'command.json').write_text(json.dumps(meta,indent=2)+'\n')
    try:
        p=subprocess.run(argv,cwd=cwd,env=env,stdout=so,stderr=se,timeout=240)
        code=p.returncode
    except subprocess.TimeoutExpired:
        code=124; se.write(b'\nRunner timeout after 240 seconds; child reaped.\n')
    except Exception as e:
        code=125; se.write(str(e).encode())
    (a/'exit.txt').write_text(str(code)+'\n')
    meta.update(exit=code,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
    (a/'command.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps({'attempt':str(a),'exit':code}))
print((a/'stdout.txt').read_text(errors='replace')[-18000:])
print((a/'stderr.txt').read_text(errors='replace')[-6000:])
sys.exit(0)
