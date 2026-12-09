from pathlib import Path
import subprocess,json,os,datetime,time
OUT=Path(__file__).resolve().parent
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
env=os.environ.copy();env['CARGO_TARGET_DIR']='/tmp/mt-rs-cdc-review-target';env['CARGO_NET_OFFLINE']='true'
commands=[('workspace',['cargo','test','--workspace','--all-features','--locked']),('default',['cargo','test','-p','music-comp-mt','--no-default-features','--locked']),('midi',['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked']),('serde',['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked']),('all-features',['cargo','test','-p','music-comp-mt','--all-features','--locked']),('lint',['make','lint']),('docs',['make','docs']),('coverage',['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']),('centrality-debug',['cargo','test','-p','music-comp-mt','--all-features','--locked','centrality','--','--nocapture']),('centrality-release',['cargo','test','-p','music-comp-mt','--all-features','--locked','--release','centrality','--','--nocapture']),('farthest',['cargo','run','-p','music-comp-mt','--example','farthest','--locked']),('ridge',['cargo','run','--release','-p','music-comp-mt','--example','oth_ridge_verify','--locked'])]
results=[]
versions={k:subprocess.run(v,cwd=SOURCE,env=env,text=True,capture_output=True).stdout.strip() for k,v in [('rustc',['rustc','--version']),('cargo',['cargo','--version']),('llvm-cov',['cargo','llvm-cov','--version'])]}
(OUT/'versions.json').write_text(json.dumps(versions,indent=2)+'\n')
for name,cmd in commands:
 print('START',name,flush=True);start=time.time();now=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (OUT/(name+'.log')).open('w') as f:r=subprocess.run(cmd,cwd=SOURCE,env=env,stdout=f,stderr=subprocess.STDOUT)
 results.append({'name':name,'argv':cmd,'cwd':str(SOURCE),'target':env['CARGO_TARGET_DIR'],'offline':True,'started_utc':now,'elapsed_seconds':round(time.time()-start,3),'exit':r.returncode,'log':name+'.log'})
 (OUT/'checks.json').write_text(json.dumps(results,indent=2)+'\n');print('DONE',name,r.returncode,flush=True)
