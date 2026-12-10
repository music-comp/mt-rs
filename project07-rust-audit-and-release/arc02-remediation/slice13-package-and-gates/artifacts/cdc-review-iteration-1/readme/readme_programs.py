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
TARGET = Path('/private/tmp/mt-rs-slice13-cdc-target/readme')
PROJECT = Path('/private/tmp/mt-rs-cdc13-readme')
FEATURES = ['midi', 'serde']
SOURCE_FREEZE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice13-package-and-gates/artifacts/cdc-review-iteration-1/source-before.json')
SOURCE_FREEZE_SHA256 = hashlib.sha256(SOURCE_FREEZE.read_bytes()).hexdigest()


def record(command, cwd, name, *, expected=0):
    started_utc = datetime.now(timezone.utc).isoformat()
    command = [command[0], command[1], '--manifest-path', str(Path(cwd) / 'Cargo.toml'), *command[2:]]
    env = dict(os.environ)
    env['CARGO_TARGET_DIR'] = str(TARGET)
    env['RUSTUP_TOOLCHAIN'] = '1.100.1'
    assert env['CARGO_TARGET_DIR'] == str(TARGET) and env['RUSTUP_TOOLCHAIN'] == '1.100.1'
    result = subprocess.run(command, cwd=cwd, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=300)
    stamp = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')
    attempt = ROOT / 'attempts' / f'{stamp}-{name}'
    attempt.mkdir(parents=True, exist_ok=False)
    stdout_path, stderr_path = attempt/'stdout.bin', attempt/'stderr.bin'
    stdout_path.write_bytes(result.stdout); stderr_path.write_bytes(result.stderr)
    row = {'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(),
           'name': name, 'argv': command, 'cwd': str(cwd), 'toolchain':'1.100.1',
           'CARGO_TARGET_DIR': str(TARGET), 'exit': result.returncode,
           'expected_exit': expected, 'stdout_file':str(stdout_path),'stderr_file':str(stderr_path),
           'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
           'stderr_sha256': hashlib.sha256(result.stderr).hexdigest(),
           'stdout_bytes': len(result.stdout), 'stderr_bytes': len(result.stderr)}
    with (ROOT / 'readme-program-attempts.jsonl').open('a') as stream:
        stream.write(json.dumps(row, sort_keys=True) + '\n')
    result.attempt_stderr = str(stderr_path)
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
    assert os.environ.get('CARGO_TARGET_DIR') == str(TARGET), os.environ.get('CARGO_TARGET_DIR')
    assert os.environ.get('RUSTUP_TOOLCHAIN') == '1.100.1', os.environ.get('RUSTUP_TOOLCHAIN')
    ROOT.mkdir(parents=True, exist_ok=True)
    PROJECT.mkdir(parents=True, exist_ok=True)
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
    assert observed_pairs == expected_pairs, 'current README fence bodies differ from accepted12 mapping'

    def create_project(name, source, features=()):
        project = PROJECT / name
        (project / 'src').mkdir(parents=True, exist_ok=True)
        pkg = name.replace('-', '_')
        feature_text = ', '.join(json.dumps(f) for f in features)
        manifest = (f'[package]\nname = "{pkg}"\nversion = "0.1.0"\nedition = "2021"\n\n'
                    f'[workspace]\n\n[dependencies]\nmusic-comp-mt = {{ path = "{SOURCE / "crates/mt"}", features = [{feature_text}] }}\n')
        (project / 'Cargo.toml').write_text(manifest)
        (project / 'src/main.rs').write_text(source)
        return project, pkg

    def program_body(original):
        body_text = rustdoc_body(original)
        if re.search(r'^\s*fn\s+main\s*\(', body_text, re.M):
            return body_text, 'complete explicit main retained; Rustdoc-hidden lines made visible'
        return ('fn main() -> Result<(), Box<dyn std::error::Error>> {\n'
                + body_text + '\nOk(())\n}\n',
                'statements wrapped in minimal Result main; all imports/assertions retained')

    manifest_rows = []
    execution_rows = []
    # Isolate each fence's dependency feature state. The scientific MIDI/C4
    # fence uses midi; all other current runnable fences use default features.
    for index, row in enumerate(runnable, 1):
        name = f'readme_{index:02}'
        features = ['midi'] if index == 3 else []
        program, wrapper = program_body(row['body'])
        project, pkg = create_project(name, program, features)
        original_path = project / 'fence.original.rs'
        original_path.write_text(row['body'])
        record(['cargo', 'generate-lockfile', '--offline'], project, f'{name}-lock')
        record(['cargo', 'build', '--locked'], project, f'{name}-build')
        binary = TARGET / 'debug' / pkg
        started = datetime.now(timezone.utc).isoformat()
        env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET), RUSTUP_TOOLCHAIN='1.100.1')
        assert env['CARGO_TARGET_DIR'] == str(TARGET) and env['RUSTUP_TOOLCHAIN'] == '1.100.1'
        result = subprocess.run([str(binary)], cwd=project, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, timeout=120)
        exec_root = ROOT / 'execution-attempts' / f'{datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")}-{name}'
        exec_root.mkdir(parents=True, exist_ok=False)
        (exec_root/'stdout.bin').write_bytes(result.stdout)
        (exec_root/'stderr.bin').write_bytes(result.stderr)
        assert result.returncode == 0, (name, result.returncode, result.stderr.decode('utf-8', 'replace'))
        execution_rows.append({'fence_index': next(i for i, f in enumerate(fences, 1) if f['sha256'] == row['sha256']), 'body_sha256': row['sha256'],
            'features': features, 'argv': [str(binary)], 'cwd': str(project), 'target': str(TARGET),
            'toolchain': '1.100.1', 'exit': result.returncode,
            'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
            'stdout_sha256': hashlib.sha256(result.stdout).hexdigest(),
            'stderr_sha256': hashlib.sha256(result.stderr).hexdigest(),
            'stdout_file':str(exec_root/'stdout.bin'),'stderr_file':str(exec_root/'stderr.bin')})
        manifest_rows.append({'bin': pkg, 'fence_index': next(i for i, f in enumerate(fences, 1) if f['sha256'] == row['sha256']), 'body_sha256': row['sha256'],
            'body_bytes': row['bytes'], 'source_path': str(original_path),
            'generated_path': str(project/'src/main.rs'), 'features': features, 'wrapper': wrapper,
            'lock_sha256': hashlib.sha256((project/'Cargo.lock').read_bytes()).hexdigest()})

    controls = r'''use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
fn main() {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    assert_eq!(chord.root(), Pitch::from(C));
    let scale = Scale::new(ScaleType::Diatonic, Pitch::from(C), 4,
        Some(Mode::Ionian), Direction::Ascending).unwrap();
    let intervals: &[music_comp_mt::interval::Interval] = scale.intervals();
    assert_eq!(intervals.len(), 7);
}
'''
    project, pkg = create_project('public_getters', controls, [])
    record(['cargo', 'generate-lockfile', '--offline'], project, 'public-getters-lock')
    record(['cargo', 'build', '--locked'], project, 'public-getters-build')
    binary = TARGET / 'debug' / pkg
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET), RUSTUP_TOOLCHAIN='1.100.1')
    assert env['CARGO_TARGET_DIR'] == str(TARGET) and env['RUSTUP_TOOLCHAIN'] == '1.100.1'
    result = subprocess.run([str(binary)], cwd=project, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=120)
    getter_root=ROOT/'execution-attempts'/f'{datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")}-public_getters'
    getter_root.mkdir(parents=True,exist_ok=False)
    (getter_root/'stdout.bin').write_bytes(result.stdout); (getter_root/'stderr.bin').write_bytes(result.stderr)
    assert result.returncode == 0, ('public_getters',result.returncode,result.stderr.decode('utf-8','replace'))
    execution_rows.append({'kind':'positive public getter control','argv':[str(binary)],'cwd':str(project),
        'target':str(TARGET),'toolchain':'1.100.1','exit':result.returncode,
        'stdout_sha256':hashlib.sha256(result.stdout).hexdigest(),'stderr_sha256':hashlib.sha256(result.stderr).hexdigest(),
        'stdout_file':str(getter_root/'stdout.bin'),'stderr_file':str(getter_root/'stderr.bin')})

    failure_runs = []
    for index, row in enumerate(failures, 1):
        fail_project, pkg = create_project(f'compile-fail-{index}',
            'fn main() {\n'+rustdoc_body(row['body'])+'\n}\n', [])
        record(['cargo', 'generate-lockfile', '--offline'], fail_project, f'compile-fail-{index}-lock')
        result = record(['cargo', 'check', '--locked'], fail_project,
                        f'compile-fail-{index}-check', expected=101)
        diagnostic = result.stderr.decode('utf-8', 'replace')
        assert 'error[E0616]' in diagnostic
        assert ('field `root` of struct `Chord` is private' in diagnostic
                if index == 1 else 'field `intervals` of struct `Scale` is private' in diagnostic)
        failure_runs.append({'fence_index':next(i for i, f in enumerate(fences, 1) if f['sha256'] == row['sha256']),'body_sha256':row['sha256'],
            'features':[],'expected_diagnostic':'E0616','stderr_sha256':hashlib.sha256(result.stderr).hexdigest(),
            'stderr_file':result.attempt_stderr})

    (ROOT/'readme-fences-final.json').write_text(json.dumps({
        'source_readme':str(README),'source_readme_sha256':hashlib.sha256(README.read_bytes()).hexdigest(),
        'source_readme_bytes':len(README.read_bytes()),'source_freeze':str(SOURCE_FREEZE),
        'source_freeze_sha256':SOURCE_FREEZE_SHA256,'fences':fences,'runnable_count':len(runnable),
        'compile_fail_count':len(failures),'standalone_programs':manifest_rows},indent=2)+'\n')
    summary={'source_readme_sha256':hashlib.sha256(README.read_bytes()).hexdigest(),
        'accepted12_source_commit':'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit':'383296ead8aba1260c23f68dc2bfe9bfc11681da',
        'source_freeze':str(SOURCE_FREEZE),'source_freeze_sha256':SOURCE_FREEZE_SHA256,
        'consumer_root':str(PROJECT),'features_by_fence':'default except fence3 midi','target':str(TARGET),
        'toolchain':'1.100.1','fence_count':len(fences),'standalone_runnable_programs':len(runnable),
        'positive_getter_controls':1,'compile_fail_e0616':failure_runs,'executions':execution_rows}
    (ROOT/'readme-program-results.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(f'PASS: {len(runnable)} standalone README programs and public getter ran; both privacy bodies failed with intended E0616.')


if __name__ == '__main__':
    main()
