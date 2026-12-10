#!/usr/bin/env python3
"""Record every native invocation before starting it; never reuse an attempt path."""
import datetime, json, os, pathlib, subprocess, sys, uuid
ROOT = pathlib.Path('/private/tmp/mt-rs-slice14-forward-01/results')
label, cwd, *argv = sys.argv[1:]
path = ROOT / 'attempts' / (datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ') + '-' + str(uuid.uuid4()) + '-' + label)
path.mkdir(parents=True)
env = os.environ.copy()
env.update(RUSTUP_TOOLCHAIN='1.100.1', CARGO_TARGET_DIR='/private/tmp/mt-rs-slice14-forward-01-target', CARGO_NET_RETRY='0', CARGO_HTTP_TIMEOUT='8', CARGO_TERM_COLOR='never')
metadata = {'label': label, 'argv': argv, 'cwd': cwd, 'env_overrides': {k: env[k] for k in ['RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_RETRY','CARGO_HTTP_TIMEOUT','CARGO_TERM_COLOR']}, 'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat()}
(path/'command.json').write_text(json.dumps(metadata, indent=2)+'\n')
with (path/'stdout.txt').open('wb') as out, (path/'stderr.txt').open('wb') as err:
    try:
        result = subprocess.run(argv, cwd=cwd, env=env, stdout=out, stderr=err, timeout=240)
        status = result.returncode
    except subprocess.TimeoutExpired:
        status = 'timeout-240s'
    except Exception as exc:
        err.write((repr(exc)+'\n').encode()); status = 'launch-failed'
(path/'exit.json').write_text(json.dumps({'exit':status,'finished_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()},indent=2)+'\n')
print(path)
print('exit:', status)
print((path/'stdout.txt').read_text(errors='replace'))
print((path/'stderr.txt').read_text(errors='replace'),file=sys.stderr)
# Recorder success means evidence has been saved; inspect the recorded native exit.
