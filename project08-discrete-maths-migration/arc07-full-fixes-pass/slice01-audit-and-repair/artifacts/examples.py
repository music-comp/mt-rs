"""Build every README and guide Rust example against the selected local pair."""
from pathlib import Path
import os, re, subprocess, sys

dm, mt, dest = (Path(x).resolve() for x in sys.argv[1:])
dest.mkdir(parents=True, exist_ok=False)
files = [mt / 'README.md'] + sorted((mt / 'docs').rglob('*.md'))
programs = []
for doc in files:
    for number, body in enumerate(re.findall(r'^```rust[^\n]*\n(.*?)^```', doc.read_text(), re.S | re.M), 1):
        feature = "serde" if 'serde_json' in body else "midi" if ".midi_pitch(" in body else "default"
        name = 'ex%02d' % len(programs)
        if 'fn main(' not in body:
            raise ValueError(f'Missing fn main in {doc} block {number}')
        programs.append((name, feature, str(doc.relative_to(mt)), number, body))
assert len(programs) >= 55
for feature in ['default', 'midi', 'serde']:
    client = dest / feature
    bins = client / 'src/bin'
    bins.mkdir(parents=True)
    dep = f'features = ["{feature}"]' if feature != 'default' else 'default-features = false'
    serde = 'serde_json = "1"' if feature == 'serde' else ''
    (client / 'Cargo.toml').write_text(f"""[package]
name = "consumer-{feature}"
version = "0.0.0"
edition = "2021"
publish = false
[workspace]
[dependencies]
music-comp-mt = {{ path = "{mt / 'crates/mt'}", {dep} }}
{serde}
[patch.crates-io]
music-comp-discrete-maths = {{ path = "{dm}" }}
""")
    for name, kind, file, index, body in programs:
        if kind == feature:
            (bins / f'{name}.rs').write_text(body)
            print(name, file, index, feature, flush=True)
    target = dest / "target"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_PROFILE_DEV_DEBUG="0", RUSTFLAGS="-D warnings")
    subprocess.run(['cargo','generate-lockfile','--offline'], env=env, cwd=client, check=True)
    subprocess.run(['cargo','build','--locked','--offline','--bins'], env=env, cwd=client, check=True)
    for name, kind, file, index, body in programs:
        if kind == feature:
            subprocess.run([str(target/'debug'/name)], cwd=client, check=True)
print('PASS', len(programs), 'programs')
