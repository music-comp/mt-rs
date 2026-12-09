import os,json,subprocess,datetime,hashlib
from pathlib import Path
H=Path(__file__).resolve().parent
L=H.parent.parent
S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
T='/tmp/mt-rs-cdc-review-target'
P=json.loads((L/'artifacts/iteration01-root-candidate/root-candidate-iteration-2.json').read_text())
def state():
 bad=[]
 for r in P['source_files']:
  b=(S/r['path']).read_bytes()
  if len(b)!=r['bytes'] or hashlib.sha256(b).hexdigest()!=r['sha256']:bad.append(r['path'])
 lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest();idx=subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S,text=True);head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=S,text=True).strip();assert not bad and lock==P['cargo_lock_sha256'] and not idx and head==P['baseline_commit'];return {'tree':P['source_tree_sha256'],'inputs':165,'mismatches':bad,'lock':lock,'index':idx,'head':head}
env=dict(os.environ,CARGO_TARGET_DIR=T)
versions=[]
for cmd in [['cargo','--version'],['rustc','--version']]:
 r=subprocess.run(cmd,cwd=S,env=env,capture_output=True);versions.append({'argv':cmd,'exit':r.returncode,'stdout':r.stdout.decode(),'stderr':r.stderr.decode()})
(H/'versions.json').write_text(json.dumps(versions,indent=2)+'\n')
manifest=str(L/'artifacts/cdc-review-iteration-1/public-consumer/Cargo.toml')
commands=[['make','lint'],['make','docs'],['cargo','test','--manifest-path',manifest,'--locked','--offline','--doc','--','--nocapture']]
results=[]
for n,cmd in enumerate(commands,1):
 stem=f'fresh-{n:02d}';before=state();start=datetime.datetime.now(datetime.timezone.utc).isoformat();print('START',stem,flush=True)
 with(H/(stem+'.stdout')).open('wb')as o,(H/(stem+'.stderr')).open('wb')as e:r=subprocess.run(cmd,cwd=S,env=env,stdout=o,stderr=e)
 end=datetime.datetime.now(datetime.timezone.utc).isoformat();after=state();x={'argv':cmd,'cwd':str(S),'target':T,'start_utc':start,'end_utc':end,'exit':r.returncode,'before':before,'after':after,'stdout_sha256':hashlib.sha256((H/(stem+'.stdout')).read_bytes()).hexdigest(),'stderr_sha256':hashlib.sha256((H/(stem+'.stderr')).read_bytes()).hexdigest()};(H/(stem+'.json')).write_text(json.dumps(x,indent=2)+'\n');results.append(x);(H/'fresh-summary.json').write_text(json.dumps(results,indent=2)+'\n');print('END',stem,r.returncode,flush=True)
print('ALL_CORRECTION_NATIVE_STOPPED',flush=True)
