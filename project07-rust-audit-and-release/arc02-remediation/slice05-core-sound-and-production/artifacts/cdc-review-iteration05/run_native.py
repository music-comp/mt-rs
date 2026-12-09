"""CDC's fixed-command capture for the independently reviewed Slice05 pin."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SLICE = HERE.parent.parent
SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET = '/tmp/mt-rs-cdc-review-target'
PIN = SLICE / 'artifacts/stage-b/iteration05/root-return-pin/root-candidate-iteration-1.json'
IDENTITY = json.loads(PIN.read_text())
COMMANDS = [
 ('01-workspace', ['cargo','test','--workspace','--all-features','--locked']),
 ('02-no-default', ['cargo','test','-p','music-comp-mt','--no-default-features','--locked']),
 ('03-midi', ['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked']),
 ('04-serde', ['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked']),
 ('05-all-features', ['cargo','test','-p','music-comp-mt','--all-features','--locked']),
 ('06-lint', ['make','lint']),
 ('07-docs', ['make','docs']),
 ('08-coverage', ['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']),
 ('09-core-debug', ['cargo','test','-p','music-comp-mt','--all-features','--locked','core_sound_contract','--','--nocapture']),
 ('10-core-release', ['cargo','test','-p','music-comp-mt','--all-features','--locked','--release','core_sound_contract','--','--nocapture']),
 ('11-cli-release', ['cargo','test','-p','music-comp-mt-cli','--all-features','--locked','--release','--test','cli_tests']),
]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def source_check():
    mismatches = [x['path'] for x in IDENTITY['source_files']
                  if len((SOURCE/x['path']).read_bytes()) != x['bytes']
                  or sha(SOURCE/x['path']) != x['sha256']]
    if sha(SOURCE/'Cargo.lock') != IDENTITY['cargo_lock_sha256']:
        mismatches.append('Cargo.lock')
    if mismatches:
        raise RuntimeError(f'Frozen source drift: {mismatches}')
    return {'root_tree': IDENTITY['source_tree_sha256'], 'inputs_matched':165,
            'lock_sha256':IDENTITY['cargo_lock_sha256'], 'mismatches':[]}

def run(name, argv, cwd=SOURCE, extra=None):
    before = source_check()
    stdout = HERE / (name+'.stdout.log')
    stderr = HERE / (name+'.stderr.log')
    receipt = HERE / (name+'.receipt.json')
    if any(p.exists() for p in [stdout,stderr,receipt]):
        raise RuntimeError(f'Attempt would overwrite evidence: {name}')
    env = os.environ.copy()
    env['CARGO_TARGET_DIR'] = TARGET
    start = datetime.datetime.now(datetime.timezone.utc)
    with stdout.open('wb') as out, stderr.open('wb') as err:
        result = subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err)
    end = datetime.datetime.now(datetime.timezone.utc)
    text = stdout.read_text(errors='replace')
    data = {'actor':'/root/cdc','argv':argv,'cwd':str(cwd),'CARGO_TARGET_DIR':TARGET,
            'started_utc':start.isoformat(),'ended_utc':end.isoformat(),
            'exit_code':result.returncode,'before':before,'after':source_check(),
            'stdout':{'path':stdout.name,'bytes':stdout.stat().st_size,'sha256':sha(stdout)},
            'stderr':{'path':stderr.name,'bytes':stderr.stat().st_size,'sha256':sha(stderr)},
            'harness_results':re.findall(r'^test result:.*$',text,re.M),
            'core_case_lines':re.findall(r'^test .*core_sound_contract.*$',text,re.M),
            'coverage_rows':[x for x in text.splitlines() if x.startswith('TOTAL')]}
    if extra:
        data.update(extra)
    receipt.write_text(json.dumps(data,indent=2)+'\n')
    print(json.dumps({'name':name,'exit':result.returncode,'results':data['harness_results'],
                      'coverage':data['coverage_rows']}),flush=True)
    return data

if __name__ == '__main__':
    for name, argv in COMMANDS:
        if run(name,argv)['exit_code'] != 0:
            sys.exit(1)
