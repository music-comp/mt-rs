#!/usr/bin/env python3
"""Build and execute every current README Rust-class fence independently."""
import hashlib
import json
import os
import re
import subprocess
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).parent
SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
README = SOURCE / 'README.md'
TARGET = Path('/private/tmp/mt-rs-cdc12-target')
PROJECT = Path('/private/tmp/mt-rs-cdc12-readme-candidate3')
FEATURES = ['midi', 'serde']
SOURCE_FREEZE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice12-cli-examples/artifacts/iteration02/source-freeze.json')
SOURCE_FREEZE_SHA256 = hashlib.sha256(SOURCE_FREEZE.read_bytes()).hexdigest()


def record(command, cwd, name, *, expected=0):
    started_utc = datetime.now(timezone.utc).isoformat()
    command = [command[0], command[1], '--manifest-path', str(Path(cwd) / 'Cargo.toml'), *command[2:]]
    env = dict(os.environ)
    env['CARGO_TARGET_DIR'] = str(TARGET)
    result = subprocess.run(command, cwd=cwd, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=300)
    (ROOT / f'{name}.stdout').write_bytes(result.stdout)
    (ROOT / f'{name}.stderr').write_bytes(result.stderr)
    row = {'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'name': name, 'argv': command, 'cwd': str(cwd),
           'CARGO_TARGET_DIR': str(TARGET), 'exit': result.returncode,
           'expected_exit': expected,
           'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
           'stderr_sha256': hashlib.sha256(result.stderr).hexdigest(),
           'stdout_bytes': len(result.stdout), 'stderr_bytes': len(result.stderr)}
    with (ROOT / 'readme-program-attempts.jsonl').open('a') as stream:
        stream.write(json.dumps(row, sort_keys=True) + '\n')
    assert result.returncode == expected, (name, result.returncode,
                                           result.stdout.decode('utf-8', 'replace'),
                                           result.stderr.decode('utf-8', 'replace'))
    return result


def rustdoc_body(body):
    lines = []
    for line in body.splitlines():
        if line.startswith('# '):
            lines.append(line[2:])
        elif line == '#':
            lines.append('')
        else:
            lines.append(line)
    return '\n'.join(lines) + '\n'


def main():
    ROOT.mkdir(parents=True, exist_ok=True)
    PROJECT.mkdir(parents=True, exist_ok=True)
    (PROJECT / 'src/bin').mkdir(parents=True, exist_ok=True)
    text = README.read_text()
    fences = []
    inside = False
    tag = body = None
    for line in text.splitlines(keepends=True):
        if not inside:
            match = re.match(r'^```([^\n]*)\n$', line)
            if match:
                inside, tag, body = True, match.group(1), []
        elif line.startswith('```'):
            if tag in ('rust', 'compile_fail'):
                raw = ''.join(body)
                fences.append({'tag': tag, 'body': raw,
                               'sha256': hashlib.sha256(raw.encode()).hexdigest(),
                               'bytes': len(raw.encode())})
            inside, tag, body = False, None, None
        else:
            body.append(line)
    assert not inside
    assert len(fences) == 18
    runnable = [row for row in fences if row['tag'] == 'rust']
    failures = [row for row in fences if row['tag'] == 'compile_fail']
    assert len(runnable) == 16 and len(failures) == 2

    expected_manifest = json.loads((SOURCE.parent / 'planning/project07-rust-audit-and-release/arc02-remediation/slice12-cli-examples/artifacts/consumer-proof/readme/current-readme-manifest.json').read_text())
    expected_pairs = [(row['tag'], row['body_sha256'], row['body_bytes'])
                      for row in expected_manifest['rust_class_fences']]
    observed_pairs = [(row['tag'], row['sha256'], row['bytes']) for row in fences]
    assert observed_pairs == expected_pairs, 'current README fence identities differ from the frozen original 18'

    manifest = '''[package]\nname = "mt_rs_readme_programs"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n\n[dependencies]\nmusic-comp-mt = {{ path = "{lib}", features = ["midi", "serde"] }}\n'''.format(lib=SOURCE / 'crates/mt')
    (PROJECT / 'Cargo.toml').write_text(manifest)
    manifest_rows = []
    for index, row in enumerate(runnable, 1):
        name = f'readme_{index:02}'
        original = row['body']
        (PROJECT / f'{name}.original.rs').write_text(original)
        body_text = rustdoc_body(original)
        if re.search(r'^\s*fn\s+main\s*\(', body_text, re.M):
            program = body_text
            wrapper = 'complete explicit main retained; Rustdoc-hidden lines made visible'
        else:
            program = ('fn main() -> Result<(), Box<dyn std::error::Error>> {\n'
                       + body_text + '\nOk(())\n}\n')
            wrapper = 'statements wrapped in minimal Result main; all imports/assertions retained'
        (PROJECT / f'src/bin/{name}.rs').write_text(program)
        manifest_rows.append({'bin': name, 'fence_index': index,
                              'body_sha256': row['sha256'], 'body_bytes': row['bytes'],
                              'source_path': str(PROJECT / f'{name}.original.rs'),
                              'generated_path': str(PROJECT / f'src/bin/{name}.rs'),
                              'wrapper': wrapper})

    controls = r'''use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let root: Pitch = chord.root();
    assert_eq!(root, Pitch::from(C));
    let scale = Scale::new(ScaleType::Diatonic, Pitch::from(C), 4,
        Some(Mode::Ionian), Direction::Ascending).unwrap();
    let intervals: &[music_comp_mt::interval::Interval] = scale.intervals();
    assert_eq!(intervals.len(), 7);
}
'''
    (PROJECT / 'src/bin/public_getters.rs').write_text(controls)
    manifest_rows.append({'bin': 'public_getters', 'kind': 'positive public getter control',
                          'expected': ['Chord::root() -> Pitch',
                                       'Scale::intervals() -> &[Interval]',
                                       'C4 Ionian ascending has 7 intervals']})
    (ROOT / 'readme-fences-final.json').write_text(json.dumps({
        'source_readme': str(README), 'source_readme_sha256': hashlib.sha256(README.read_bytes()).hexdigest(),
        'source_readme_bytes': len(README.read_bytes()), 'fences': fences,
        'runnable_count': len(runnable), 'compile_fail_count': len(failures),
        'standalone_programs': manifest_rows}, indent=2) + '\n')

    record(['cargo', 'generate-lockfile', '--offline'], PROJECT, 'readme-lock-generation')
    lock_sha = hashlib.sha256((PROJECT / 'Cargo.lock').read_bytes()).hexdigest()
    bins = [f'readme_{i:02}' for i in range(1, 17)] + ['public_getters']
    command = ['cargo', 'build', '--locked']
    for name in bins:
        command += ['--bin', name]
    record(command, PROJECT, 'readme-positive-build')
    binary_root = TARGET / 'debug'
    executions = []
    for name in bins:
        binary = binary_root / name
        started_utc = datetime.now(timezone.utc).isoformat()
        result = subprocess.run([str(binary)], cwd=PROJECT, env=dict(os.environ, CARGO_TARGET_DIR=str(TARGET)),
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
        (ROOT / f'{name}.stdout').write_bytes(result.stdout)
        (ROOT / f'{name}.stderr').write_bytes(result.stderr)
        assert result.returncode == 0, (name, result.returncode, result.stderr.decode('utf-8', 'replace'))
        executions.append({'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'bin': name, 'argv': [str(binary)], 'cwd': str(PROJECT),
                           'CARGO_TARGET_DIR': str(TARGET), 'exit': result.returncode,
                           'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
                           'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
                           'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})

    failure_runs = []
    for index, row in enumerate(failures, 1):
        fail_project = ROOT / f'compile-fail-{index}'
        (fail_project / 'src').mkdir(parents=True, exist_ok=True)
        (fail_project / 'Cargo.toml').write_text(manifest.replace('mt_rs_readme_programs', f'mt_rs_readme_fail{index}'))
        fail_body = rustdoc_body(row['body'])
        if not re.search(r'^\s*fn\s+main\s*\(', fail_body, re.M):
            fail_body = 'fn main() {\n' + fail_body + '\n}\n'
        (fail_project / 'src/main.rs').write_text(fail_body)
        record(['cargo', 'generate-lockfile', '--offline'], fail_project, f'compile-fail-{index}-lock')
        result = record(['cargo', 'check', '--locked'], fail_project,
                        f'compile-fail-{index}-check', expected=101)
        diagnostic = result.stderr.decode('utf-8', 'replace')
        assert 'error[E0616]' in diagnostic
        assert ('field `root` of struct `Chord` is private' in diagnostic
                if index == 1 else 'field `intervals` of struct `Scale` is private' in diagnostic)
        failure_runs.append({'fence_index': 8 + index, 'body_sha256': row['sha256'],
                             'expected_diagnostic': 'E0616', 'stderr_sha256': hashlib.sha256(result.stderr).hexdigest()})

    summary = {'source_readme_sha256': hashlib.sha256(README.read_bytes()).hexdigest(),
               'accepted_source11_baseline_commit': 'c0c8784fbb5de15980475a73842ee1c1017f0e1d',
               'source_freeze': str(SOURCE_FREEZE),
               'source_freeze_sha256': SOURCE_FREEZE_SHA256,
               'consumer_cwd': str(PROJECT), 'consumer_manifest': str(PROJECT / 'Cargo.toml'),
               'consumer_lock_sha256': lock_sha, 'features': FEATURES, 'target': str(TARGET),
               'fence_count': len(fences), 'standalone_runnable_programs': len(runnable),
               'positive_getter_controls': 1, 'compile_fail_e0616': failure_runs,
               'executions': executions}
    (ROOT / 'readme-program-results.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(f'PASS: {len(runnable)} README Rust bodies and public getter control built and ran as separate binaries; both intended private-field bodies failed with E0616. Manifest SHA-256 {lock_sha}.')


if __name__ == '__main__':
    main()
