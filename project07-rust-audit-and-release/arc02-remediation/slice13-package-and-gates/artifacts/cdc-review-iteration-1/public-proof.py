from review import *
import sys,shutil
assert (HOME/'control-results.json').exists()
for profile in ['debug','release']:
 args=['cargo','build','--workspace','--all-features','--all-targets','--locked']+(['--release'] if profile=='release' else [])
 rec,d=run('public-build-'+profile,args,extra={'RUSTFLAGS':'-D warnings'});assert rec['exit']==0
 rec,d=run('process-'+profile,[sys.executable,HOME/('process-'+profile)/'process_proof.py',profile]);assert rec['exit']==0
 for label,args in [('normal-verify',['oth','verify']),('version',['--version']),('scale',['scale','C','Ionian']),('chord',['chord','G','dominant seventh'])]:
  rec,d=run(profile+'-'+label,[TARGET/profile/'mt']+args);assert rec['exit']==0
  if label=='version':assert (d/'stdout.log').read_bytes()==b'mt 0.7.0\n' and not (d/'stderr.log').read_bytes()
  if label=='normal-verify':
   text=(d/'stdout.log').read_text();assert 'PASS' in text and 'FAIL' not in text
 rec,d=run('cli-tests-'+profile,['cargo','test','-p','music-comp-mt-cli','--all-features','--locked']+(['--release'] if profile=='release' else []),extra={'RUSTFLAGS':'-D warnings'});assert rec['exit']==0
rec,d=run('readme-standalone',[sys.executable,HOME/'readme/readme_programs.py'],target=TARGET/'readme');assert rec['exit']==0
# Preserve actual external source/manifest/lock inputs after execution; no binary caches.
origin=Path('/private/tmp/mt-rs-cdc13-readme');transport=HOME/'readme/external-inputs'
for p in origin.rglob('*'):
 if p.is_file() and p.name in ['Cargo.toml','Cargo.lock','main.rs','fence.original.rs']:
  dst=transport/p.relative_to(origin);dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,dst)
(HOME/'public-phase-complete.json').write_text(json.dumps({'utc':now(),'source':guard()},indent=2)+'\n')
