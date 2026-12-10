from pathlib import Path
import subprocess,os,json,datetime,hashlib
src=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');ev=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cdc-review-iteration-2/native');ev.mkdir(exist_ok=True)
env=dict(os.environ,CARGO_TARGET_DIR='/private/tmp/mt-rs-cdc09-target')
commands=[['cargo','test','--workspace','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked','harmonization_contract'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--release','harmonization_contract'],['cargo','test','-p','music-comp-mt-cli','--locked','--test','cli_tests','--release'],['make','lint'],['make','docs'],['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']]
for n,argv in enumerate(commands,1):
 name=f'{n:02d}';start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (ev/(name+'.stdout')).open('wb')as out,(ev/(name+'.stderr')).open('wb')as err:p=subprocess.run(argv,cwd=src,env=env,stdout=out,stderr=err)
 d={'argv':argv,'cwd':str(src),'target':env['CARGO_TARGET_DIR'],'start_utc':start,'end_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':p.returncode}
 for stream in ['stdout','stderr']:
  b=(ev/(name+'.'+stream)).read_bytes();d[stream]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 (ev/(name+'.receipt.json')).write_text(json.dumps(d,indent=2)+'\n');print(name,p.returncode,flush=True)
 if p.returncode:break
