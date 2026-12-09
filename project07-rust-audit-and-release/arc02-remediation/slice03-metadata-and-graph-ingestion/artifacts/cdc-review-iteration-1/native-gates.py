import os, subprocess, json, pathlib, datetime
HERE=pathlib.Path(__file__).resolve().parent
SOURCE=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
env=os.environ.copy(); env['CARGO_TARGET_DIR']='/tmp/mt-rs-cdc-review-target'
commands=[('workspace',['cargo','test','--workspace','--all-features','--locked','--offline']),('default',['cargo','test','-p','music-comp-mt','--no-default-features','--locked','--offline']),('midi',['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked','--offline']),('serde',['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked','--offline']),('all',['cargo','test','-p','music-comp-mt','--all-features','--locked','--offline']),('lint',['make','lint']),('docs',['make','docs']),('metadata-debug',['cargo','test','-p','music-comp-mt','--all-features','--locked','--offline','metadata_','--','--nocapture']),('metadata-release',['cargo','test','-p','music-comp-mt','--all-features','--locked','--offline','--release','metadata_','--','--nocapture']),('coverage',['cargo','llvm-cov','--workspace','--all-features','--locked','--offline','--summary-only','--fail-under-lines','90'])]
results=[]
for name,cmd in commands:
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (HERE/(name+'.log')).open('w') as log:
  log.write('CDC independent review; target='+env['CARGO_TARGET_DIR']+'\nCOMMAND '+repr(cmd)+'\n');log.flush()
  result=subprocess.run(cmd,cwd=SOURCE,env=env,stdout=log,stderr=subprocess.STDOUT)
 row=dict(name=name,command=cmd,exit=result.returncode,start_utc=start,end_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),target=env['CARGO_TARGET_DIR'])
 results.append(row);(HERE/'native-results.json').write_text(json.dumps(results,indent=2)+'\n');print(name,result.returncode,flush=True)
 if result.returncode: break
