from pathlib import Path
import subprocess,hashlib,json,os,datetime,time
R=Path(__file__).resolve().parent; S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');P=R.parent/'root-candidate/root-candidate-iteration-1.json';M=json.loads(P.read_text());env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target')
def utc():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def identity():
 bad=[]
 for r in M['source_files']:
  b=(S/r['path']).read_bytes()
  if len(b)!=r['bytes'] or hashlib.sha256(b).hexdigest()!=r['sha256']:bad.append(r['path'])
 lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest();head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=S,text=True).strip();index=subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S,text=True)
 return dict(utc=utc(),source_count=len(M['source_files']),mismatches=bad,lock_sha256=lock,head=head,index_paths=index.splitlines(),root_tree=M['source_tree_sha256'])
before=identity();(R/'source-before.json').write_text(json.dumps(before,indent=2)+'\n');assert not before['mismatches'] and not before['index_paths'] and before['lock_sha256']==M['cargo_lock_sha256'] and before['head']==M['baseline_commit']
cmds=[['cargo','test','--workspace','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','scientific_octave_contract'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','--release','scientific_octave_contract'],['make','lint'],['make','docs'],['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']]
for name in ['orbit_progression','geodesic','harmonize_melody','oth_ridge_verify']:
 for profile in ['debug','release']:
  a=['cargo','test','-p','music-comp-mt','--locked','--example',name,'scientific_octave_contract'];cmds.append(a+(['--release'] if profile=='release' else []))
receipts=[]
for i,a in enumerate(cmds,1):
 name=f'gate-{i:02}';start=utc();t=time.monotonic();print('START',name,' '.join(a),flush=True)
 with (R/(name+'.stdout')).open('wb') as out,(R/(name+'.stderr')).open('wb') as err:
  c=subprocess.run(a,cwd=S,env=env,stdout=out,stderr=err)
 q=dict(argv=a,cwd=str(S),target=env['CARGO_TARGET_DIR'],started_utc=start,ended_utc=utc(),elapsed_seconds=time.monotonic()-t,exit=c.returncode,stdout=name+'.stdout',stderr=name+'.stderr')
 for stream in ['stdout','stderr']:q[stream+'_sha256']=hashlib.sha256((R/q[stream]).read_bytes()).hexdigest()
 (R/(name+'.json')).write_text(json.dumps(q,indent=2)+'\n');receipts.append(q);(R/'native-results.json').write_text(json.dumps(receipts,indent=2)+'\n');print('END',name,c.returncode,flush=True)
after=identity();(R/'source-after-native.json').write_text(json.dumps(after,indent=2)+'\n');assert not after['mismatches'] and not after['index_paths'] and after['lock_sha256']==before['lock_sha256'];print('FINISHED',len(receipts),flush=True)
