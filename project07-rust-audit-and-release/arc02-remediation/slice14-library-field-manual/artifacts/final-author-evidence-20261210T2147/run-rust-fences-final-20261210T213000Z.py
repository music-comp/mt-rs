#!/usr/bin/env python3
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET = Path('/private/tmp/mt-rs-slice14-cc-target')
RUNNER = TARGET / 'run-native.py'
CONSUMERS = TARGET / 'consumers-final-rust-fences-20261210T213000Z'


def rust_fences(path):
    lines = path.read_text().splitlines()
    i = 0
    while i < len(lines):
        if lines[i].startswith('```') and 'rust' in lines[i]:
            start = i + 1
            j = start
            while j < len(lines) and not lines[j].startswith('```'):
                j += 1
            yield i + 1, '\n'.join(lines[start:j])
            i = j
        i += 1


def main():
    docs = [ROOT / 'README.md'] + sorted((ROOT / 'docs/skills/library').rglob('*.md'))
    programs = []
    for doc in docs:
        for line, body in rust_fences(doc):
            if not body.strip():
                continue
            programs.append((doc, line, body))
    print(f'found {len(programs)} rust fences: README {sum(1 for x in programs if x[0] == ROOT / "README.md")}, manual {sum(1 for x in programs if x[0] != ROOT / "README.md")}')
    failures = 0
    for n, (doc, line, body) in enumerate(programs, 1):
        label = 'readme' if doc == ROOT / 'README.md' else doc.stem
        name = f'{n:02d}-{label}-{line}'
        consumer = CONSUMERS / name
        (consumer / 'src').mkdir(parents=True, exist_ok=True)
        code = body
        if 'fn main' not in body:
            returns_result = '?' in body
            ret = ' -> Result<(), Box<dyn std::error::Error>>' if returns_result else ''
            tail = '    Ok(())\n' if returns_result else ''
            code = f'fn main(){ret} {{\n{body}\n{tail}}}\n'
        (consumer / 'src/main.rs').write_text(code)
        feature_set = []
        deps = [f'music-comp-mt = {{ path = "{ROOT / "crates/mt"}"' + (f', features = {feature_set!r}' if feature_set else '') + ' }']
        # Convert Python repr's single quotes to TOML-compatible double quotes.
        if 'serde_json' in body:
            deps[0] = f'music-comp-mt = {{ path = "{ROOT / "crates/mt"}", features = ["serde"] }}'
            deps.append('serde_json = "1"')
        if 'midi_pitch(' in body or 'features = ["midi"]' in body:
            deps[0] = f'music-comp-mt = {{ path = "{ROOT / "crates/mt"}", features = ["midi"] }}'
        if 'serde_json' in body and 'midi_pitch(' in body:
            deps[0] = f'music-comp-mt = {{ path = "{ROOT / "crates/mt"}", features = ["midi", "serde"] }}'
        if 'midly::' in body:
            deps.append('midly = "0.5"')
        manifest = '[package]\nname = "manual-example-' + re.sub(r'[^a-z0-9-]', '-', name.lower()) + '"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n' + '\n'.join(deps) + '\n'
        manifest_path = consumer / 'Cargo.toml'
        manifest_path.write_text(manifest)
        prefix = ['python3', str(RUNNER), '--name', name + '-lock', '--cwd', str(consumer), '--target', str(TARGET / 'cargo-target/final-rust-fences-20261210T213000Z'), '--', 'cargo', '+1.100.1', 'generate-lockfile', '--offline', '--manifest-path', str(manifest_path)]
        r = subprocess.run(prefix)
        if r.returncode:
            print(f'LOCK FAILED {name} {doc}:{line}')
            failures += 1
            continue
        cmd = ['python3', str(RUNNER), '--name', name + '-run', '--cwd', str(consumer), '--target', str(TARGET / 'cargo-target/final-rust-fences-20261210T213000Z'), '--', 'cargo', '+1.100.1', 'run', '--offline', '--manifest-path', str(manifest_path), '--locked']
        r = subprocess.run(cmd)
        print(f'{name}: {"PASS" if r.returncode == 0 else "FAIL"} {doc}:{line}')
        if r.returncode:
            failures += 1
    print(f'finished {len(programs)} complete Rust fences; failed={failures}')
    return 1 if failures else 0

if __name__ == '__main__':
    raise SystemExit(main())
