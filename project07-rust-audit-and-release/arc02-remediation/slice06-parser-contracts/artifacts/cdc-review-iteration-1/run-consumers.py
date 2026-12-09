import os,json,subprocess,datetime,hashlib
from pathlib import Path
H=Path(__file__).resolve().parent
S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
P=json.loads((H.parent/'root-candidate/root-candidate-iteration-1.json').read_text())
T='/tmp/mt-rs-cdc-review-target'
def state():
 bad=[r['path'] for r in P['source_files'] if hashlib.sha256((S/r['path']).read_bytes()).hexdigest()!=r['sha256']]
 lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest();assert not bad and lock==P['cargo_lock_sha256'];return {'root_tree':P['source_tree_sha256'],'mismatches':bad,'lock':lock}
manifest=str(H/'public-consumer/Cargo.toml');commands=[['cargo','test','--manifest-path',manifest,'--offline','--test','public','--','--nocapture'],['cargo','test','--manifest-path',manifest,'--offline','--release','--test','public','--','--nocapture'],['cargo','test','--manifest-path',manifest,'--offline','--doc','--','--nocapture'],['python3',str(H/'run-cli.py')]]
results=[]
for n,cmd in enumerate(commands,1):
 stem=f'consumer-{n:02d}';before=state();start=datetime.datetime.now(datetime.timezone.utc).isoformat();print('START',stem,flush=True)
 with(H/(stem+'.stdout')).open('wb')as o,(H/(stem+'.stderr')).open('wb')as e:r=subprocess.run(cmd,cwd=S,env=dict(os.environ,CARGO_TARGET_DIR=T),stdout=o,stderr=e)
 end=datetime.datetime.now(datetime.timezone.utc).isoformat();after=state();x={'argv':cmd,'cwd':str(S),'target':T,'start_utc':start,'end_utc':end,'exit':r.returncode,'before':before,'after':after,'stdout_sha256':hashlib.sha256((H/(stem+'.stdout')).read_bytes()).hexdigest(),'stderr_sha256':hashlib.sha256((H/(stem+'.stderr')).read_bytes()).hexdigest()};(H/(stem+'.json')).write_text(json.dumps(x,indent=2)+'\n');results.append(x);print('END',stem,'exit',r.returncode,flush=True)
 (H/'consumer-summary.json').write_text(json.dumps(results,indent=2)+'\n')
print('ALL_CONSUMERS_STOPPED',flush=True)
