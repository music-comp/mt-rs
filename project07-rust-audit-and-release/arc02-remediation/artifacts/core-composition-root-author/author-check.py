from pathlib import Path
import datetime,hashlib,json,os,shutil,subprocess,tempfile
root=Path('/Users/oubiwann/lab/music-comp/mt-rs')
src=root/'.worktrees/release-0.7.x'
plan=root/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation'
pin=json.loads((plan/'slice08-canonical-normal-order/artifacts/root-candidate/root-candidate-iteration-1.json').read_text())
out=Path(tempfile.mkdtemp(prefix='mt-rs-core-root-author-'))
consumer=out/'consumer';consumer.mkdir();(consumer/'src').mkdir()
for name in ['Cargo.toml','src/main.rs']:shutil.copyfile(plan/'artifacts/core-composition-consumer'/name,consumer/name)
env=os.environ.copy();env['CARGO_TARGET_DIR']=str(out/'target');env['RUSTFLAGS']='-D warnings'
record={'role':'Root author QA only; no independent acceptance','source_tree_sha256':pin['source_tree_sha256'],'output':str(out),'environment_overrides':{k:env[k] for k in ['CARGO_TARGET_DIR','RUSTFLAGS']},'commands':[]}
def guard():
 names=sorted(set(x for x in subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z'],cwd=src).decode().split('\0') if x))
 assert names==[r['path'] for r in pin['source_files']]
 for r in pin['source_files']:
  d=(src/r['path']).read_bytes();assert len(d)==r['bytes'] and hashlib.sha256(d).hexdigest()==r['sha256'],r['path']
 assert hashlib.sha256((src/'Cargo.lock').read_bytes()).hexdigest()==pin['cargo_lock_sha256']
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=src).decode().strip()==pin['baseline_commit']
 assert not subprocess.check_output(['git','diff','--cached','--name-only'],cwd=src)
def run(name,argv,expect=None):
 print('START',name,flush=True);start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 p=subprocess.run(argv,cwd=consumer,env=env,capture_output=True)
 (out/(name+'.stdout')).write_bytes(p.stdout);(out/(name+'.stderr')).write_bytes(p.stderr)
 row={'name':name,'argv':argv,'cwd':str(consumer),'started_utc':start,'exit':p.returncode,'stdout':name+'.stdout','stderr':name+'.stderr'};record['commands'].append(row)
 (out/'record.json').write_text(json.dumps(record,indent=2)+'\n');print('END',name,p.returncode,p.stdout.decode(errors='replace')[:250],flush=True)
 assert p.returncode==0,(name,p.stderr.decode(errors='replace')[-4000:])
 if expect is not None:assert p.stdout==expect.encode(),(name,p.stdout)
print('ARTIFACTS',out,flush=True);guard()
try:
 run('rustc-identity',['rustc','-Vv']);run('cargo-identity',['cargo','-V']);run('generate-own-lock',['cargo','generate-lockfile','--offline'])
 for label,features,profile in [('default','',False),('midi','midi',False),('serde','serde',False),('both','midi,serde',False),('both-release','midi,serde',True)]:
  argv=['cargo','run','--locked','--offline','--no-default-features']
  if features:argv+=['--features',features]
  if profile:argv+=['--release']
  run(label,argv,'core composition: midi='+str('midi' in features).lower()+' serde='+str('serde' in features).lower()+'\n')
 record['author_result']='passed all five runs; not independent acceptance'
finally:
 guard();record['source_before_after']='all166 tuples, lock, HEAD and empty index unchanged';(out/'record.json').write_text(json.dumps(record,indent=2)+'\n')
