from pathlib import Path
import subprocess,datetime,hashlib,json,os,re
R=Path(__file__).resolve().parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');M=json.loads((R.parent/'root-candidate/root-candidate-iteration-1.json').read_text());env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target')
def utc():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def identity():
 bad=[r['path'] for r in M['source_files'] if len((S/r['path']).read_bytes())!=r['bytes'] or hashlib.sha256((S/r['path']).read_bytes()).hexdigest()!=r['sha256']];head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=S,text=True).strip();idx=subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S,text=True).splitlines();lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest();assert not bad and not idx and head==M['baseline_commit'] and lock==M['cargo_lock_sha256'];return dict(utc=utc(),inputs=165,mismatches=bad,head=head,index=idx,lock=lock,tree=M['source_tree_sha256'])
(R/'source-before.json').write_text(json.dumps(identity(),indent=2)+'\n')
a=[['cargo','test','--workspace','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked','assignment_contract'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--release','assignment_contract'],['cargo','test','-p','music-comp-mt-cli','--locked','--test','cli_tests','--release'],['make','lint'],['make','docs'],['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']];results=[]
for i,argv in enumerate(a,1):
 n=f'gate-{i:02}';t=utc();print('START',n,flush=True)
 with (R/(n+'.stdout')).open('wb') as o,(R/(n+'.stderr')).open('wb') as e:c=subprocess.run(argv,cwd=S,env=env,stdout=o,stderr=e)
 q=dict(argv=argv,cwd=str(S),target=env['CARGO_TARGET_DIR'],started_utc=t,ended_utc=utc(),exit=c.returncode,stdout=n+'.stdout',stderr=n+'.stderr');txt=''
 for k in ['stdout','stderr']:
  b=(R/q[k]).read_bytes();q[k+'_sha256']=hashlib.sha256(b).hexdigest();txt+=b.decode()
 q['test_summaries']=re.findall(r'test result:.*',txt);results.append(q);(R/'native-results.json').write_text(json.dumps(results,indent=2)+'\n');print('END',n,c.returncode,flush=True)
(R/'source-after-native.json').write_text(json.dumps(identity(),indent=2)+'\n');print('FINISHED',flush=True)
