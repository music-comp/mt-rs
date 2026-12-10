from __future__ import annotations
import datetime as dt
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

BASE = Path('/Users/oubiwann/lab/music-comp/mt-rs')
SOURCE = BASE / '.worktrees/release-0.7.x'
README = SOURCE / 'README.md'
EVIDENCE = BASE / '.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual/artifacts/iteration03/cc-execution'
TARGET_ROOT = Path('/private/tmp/mt-rs-slice14-cc03-target')
assert SOURCE.is_dir() and EVIDENCE.is_dir()
TARGET_ROOT.mkdir(parents=True, exist_ok=True)
RUN_ROOT = TARGET_ROOT / 'readme-programs'
RUN_ROOT.mkdir(exist_ok=True)
ATTEMPTS = EVIDENCE / 'readme-programs-attempts'
ATTEMPTS.mkdir(exist_ok=True)
START_INDEX = int(os.environ.get('START_INDEX', '1'))

text = README.read_text()
blocks = []
for match in re.finditer(r'^```(rust|compile_fail)\n(.*?)^```\s*$', text, flags=re.M | re.S):
    tag, body = match.group(1), match.group(2)
    blocks.append((tag, body))
runnable = [(i, body) for i, (tag, body) in enumerate(blocks, 1) if tag == 'rust']
negative = [(i, body) for i, (tag, body) in enumerate(blocks, 1) if tag == 'compile_fail']
assert len(runnable) == 16 and len(negative) == 2, (len(runnable), len(negative))

def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def run_attempt(label: str, argv: list[str], cwd: Path, target: Path, inputs: list[Path], expected: int, required_stderr: str | None = None):
    now = dt.datetime.now(dt.timezone.utc)
    stamp = now.strftime('%Y%m%dT%H%M%S')
    directory = ATTEMPTS / f'{stamp}-{os.urandom(6).hex()}-{label}'
    directory.mkdir()
    snapshot = directory / 'inputs'
    snapshot.mkdir()
    for source in inputs:
        dest = snapshot / source.name
        dest.write_bytes(source.read_bytes())
    env = os.environ.copy()
    env.update({
        'RUSTUP_TOOLCHAIN': '1.100.1',
        'CARGO_TARGET_DIR': str(target),
        'CARGO_NET_OFFLINE': 'true',
        'CARGO_TERM_COLOR': 'never',
    })
    meta = {
        'started_utc': now.isoformat(), 'argv': argv, 'cwd': str(cwd),
        'environment': {k: env[k] for k in ('RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_TERM_COLOR')},
        'expected_exit': expected,
        'input_hashes': {str(p): {'bytes': p.stat().st_size, 'sha256': sha(p)} for p in inputs},
        'input_snapshot_hashes': {p.name: {'bytes': (snapshot/p.name).stat().st_size, 'sha256': sha(snapshot/p.name)} for p in inputs},
    }
    (directory/'command.json').write_text(json.dumps(meta, indent=2)+'\n')
    with (directory/'stdout').open('wb') as out, (directory/'stderr').open('wb') as err:
        result = subprocess.run(argv, cwd=cwd, env=env, stdout=out, stderr=err)
    finished = dt.datetime.now(dt.timezone.utc)
    stderr = (directory/'stderr').read_text(errors='replace')
    exit_record = {'finished_utc':finished.isoformat(),'observed_exit':result.returncode,'expected_exit':expected,
                   'stdout_bytes':(directory/'stdout').stat().st_size,'stdout_sha256':sha(directory/'stdout'),
                   'stderr_bytes':(directory/'stderr').stat().st_size,'stderr_sha256':sha(directory/'stderr'),
                   'expected_diagnostic_present':required_stderr is None or required_stderr in stderr}
    (directory/'exit.json').write_text(json.dumps(exit_record,indent=2)+'\n')
    if result.returncode != expected or not exit_record['expected_diagnostic_present']:
        raise RuntimeError(f'{label}: failed expected result, see {directory}')
    print(json.dumps({'label':label,'exit':result.returncode,'attempt':str(directory)}))

common_target = TARGET_ROOT / 'readme-shared-build'
for index, code in runnable:
    if index < START_INDEX:
        continue
    block_dir = RUN_ROOT / f'block-{index:02d}'
    block_dir.mkdir(exist_ok=True)
    (block_dir/'src').mkdir(exist_ok=True)
    package = f'readme-block-{index:02d}'
    uses_serde = 'serde_json' in code or 'music_comp_mt::serde' in code
    deps = f'music-comp-mt = {{ path = "{SOURCE}/crates/mt", default-features = false'
    if uses_serde:
        deps += ', features = ["serde"]'
    deps += ' }'
    if 'serde_json' in code:
        deps += '\nserde_json = "1.0.157"'
    manifest = f'''[package]\nname = "{package}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[workspace]\n\n[dependencies]\n{deps}\n'''
    (block_dir/'Cargo.toml').write_text(manifest)
    if re.search(r'\bfn\s+main\s*\(', code):
        program = code
    else:
        program = 'fn main() -> Result<(), Box<dyn std::error::Error>> {\n' + code + '\nOk(())\n}\n'
    (block_dir/'src/main.rs').write_text(program)
    (block_dir/'README-fence.rs').write_text(code)
    files = [block_dir/'Cargo.toml', block_dir/'src/main.rs', block_dir/'README-fence.rs']
    manifest_path = str(block_dir/'Cargo.toml')
    run_attempt(f'block-{index:02d}-lock', ['cargo','+1.100.1','generate-lockfile','--offline','--manifest-path',manifest_path], block_dir, common_target, files, 0)
    lock = block_dir/'Cargo.lock'
    assert lock.is_file(), f'no own Cargo.lock for block {index}'
    run_attempt(f'block-{index:02d}-run', ['cargo','+1.100.1','run','--offline','--locked','--manifest-path',manifest_path], block_dir, common_target, [*files,lock], 0)

for index, code in negative:
    if index < START_INDEX:
        continue
    block_dir = RUN_ROOT / f'compile-fail-{index:02d}'
    block_dir.mkdir(exist_ok=True)
    (block_dir/'src').mkdir(exist_ok=True)
    package = f'readme-negative-{index:02d}'
    manifest = f'''[package]\nname = "{package}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[workspace]\n\n[dependencies]\nmusic-comp-mt = {{ path = "{SOURCE}/crates/mt", default-features = false }}\n'''
    (block_dir/'Cargo.toml').write_text(manifest)
    if re.search(r'\bfn\s+main\s*\(', code):
        program = code
    else:
        program = code
    (block_dir/'src/main.rs').write_text(program)
    (block_dir/'README-fence.rs').write_text(code)
    files = [block_dir/'Cargo.toml',block_dir/'src/main.rs',block_dir/'README-fence.rs']
    manifest_path = str(block_dir/'Cargo.toml')
    run_attempt(f'negative-{index:02d}-lock',['cargo','+1.100.1','generate-lockfile','--offline','--manifest-path',manifest_path],block_dir,common_target,files,0)
    lock = block_dir/'Cargo.lock'
    run_attempt(f'negative-{index:02d}-E0616',['cargo','+1.100.1','check','--offline','--locked','--manifest-path',manifest_path],block_dir,common_target,[*files,lock],101,'E0616')

record = {
    'captured_utc': dt.datetime.now(dt.timezone.utc).isoformat(),
    'source': str(SOURCE), 'source_lock_sha256': sha(SOURCE/'Cargo.lock'),
    'readme_sha256': sha(README), 'rust_class_fences': len(blocks),
    'runnable_fences': len(runnable), 'intended_compile_fail_fences': len(negative),
    'features': 'default-features=false for all consumer crates; serde explicitly only when the fence uses serde_json',
    'toolchain': 'cargo +1.100.1 / rustup-selected Rust 1.100.1',
    'attempts': str(ATTEMPTS),
    'target': str(common_target),
    'all_expected_results': True,
}
(EVIDENCE/'readme-program-results.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(record,indent=2))
