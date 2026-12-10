from pathlib import Path
import subprocess,os,json,datetime
src=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
ev=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cdc-review-iteration-1')
env=dict(os.environ,CARGO_TARGET_DIR='/private/tmp/mt-rs-cdc09-target')
commands=[('focused-debug',src,['cargo','test','-p','music-comp-mt','--all-features','--locked','harmonization_contract']),('focused-release',src,['cargo','test','-p','music-comp-mt','--all-features','--locked','--release','harmonization_contract']),('consumer-lock',Path('/private/tmp/mt-rs-cdc09-consumer'),['cargo','generate-lockfile','--offline']),('consumer-debug',Path('/private/tmp/mt-rs-cdc09-consumer'),['cargo','test','--locked','--offline']),('consumer-release',Path('/private/tmp/mt-rs-cdc09-consumer'),['cargo','test','--locked','--offline','--release'])]
for name,cwd,argv in commands:
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (ev/(name+'.stdout')).open('wb')as out,(ev/(name+'.stderr')).open('wb')as err: p=subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err)
 record={'name':name,'argv':argv,'cwd':str(cwd),'CARGO_TARGET_DIR':env['CARGO_TARGET_DIR'],'start_utc':start,'end_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':p.returncode}
 (ev/(name+'.receipt.json')).write_text(json.dumps(record,indent=2)+'\n');print(name,p.returncode,flush=True)
 if p.returncode:break
