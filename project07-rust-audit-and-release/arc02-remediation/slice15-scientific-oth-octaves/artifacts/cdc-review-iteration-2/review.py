from pathlib import Path
import os,subprocess,json,hashlib,datetime,re
R=Path(__file__).resolve().parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');M=json.loads((R.parent/'root-candidate/root-candidate-iteration-2.json').read_text());env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target')
def utc():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def check():
 bad=[r['path'] for r in M['source_files'] if hashlib.sha256((S/r['path']).read_bytes()).hexdigest()!=r['sha256'] or len((S/r['path']).read_bytes())!=r['bytes']];lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest();idx=subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S,text=True).splitlines();assert not bad and not idx and lock==M['cargo_lock_sha256'];return dict(utc=utc(),inputs=165,mismatches=bad,lock_sha256=lock,index=idx,tree=M['source_tree_sha256'])
(R/'source-before.json').write_text(json.dumps(check(),indent=2)+'\n');commands=[]
for n in ['orbit_progression','geodesic','oth_ridge_verify']:
 for release in [False,True]:commands.append(['cargo','test','-p','music-comp-mt','--locked']+(['--release'] if release else [])+['--example',n,'scientific_octave_contract'])
commands.append(['make','lint']);results=[]
for i,a in enumerate(commands,1):
 name=f'gate-{i:02}';t=utc()
 with (R/(name+'.stdout')).open('wb') as out,(R/(name+'.stderr')).open('wb') as err:c=subprocess.run(a,cwd=S,env=env,stdout=out,stderr=err)
 q=dict(argv=a,cwd=str(S),target=env['CARGO_TARGET_DIR'],started_utc=t,ended_utc=utc(),exit=c.returncode,stdout=name+'.stdout',stderr=name+'.stderr');text=''
 for k in ['stdout','stderr']:
  b=(R/q[k]).read_bytes();q[k+'_sha256']=hashlib.sha256(b).hexdigest();text+=b.decode()
 q['test_summaries']=re.findall('test result:.*',text);(R/(name+'.json')).write_text(json.dumps(q,indent=2)+'\n');results.append(q);(R/'native-results.json').write_text(json.dumps(results,indent=2)+'\n');print(name,c.returncode,q['test_summaries'],flush=True)
(R/'source-after.json').write_text(json.dumps(check(),indent=2)+'\n');print('FINISHED',flush=True)
