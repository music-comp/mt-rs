from pathlib import Path
import subprocess,tempfile,tarfile,io,json,hashlib,re,os,datetime
repo=Path('/Users/oubiwann/lab/music-comp/mt-rs');planning=repo/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation';author=planning/'artifacts/library-field-manual-static-author';out=Path(tempfile.mkdtemp(prefix='mt-rs-manual-root-author-'));source=out/'source';source.mkdir();consumer=out/'consumer';(consumer/'src/bin').mkdir(parents=True)
commit='38f2d98039edd5362077fc587abf95a450f6406b';raw=subprocess.check_output(['git','archive',commit],cwd=repo)
with tarfile.open(fileobj=io.BytesIO(raw)) as archive:archive.extractall(source,filter='data')
pin=json.loads((planning/'slice07-exact-voice-assignment/artifacts/iteration02-root-promotion/root-candidate-iteration-1.json').read_text())
def guard():
 for r in pin['source_files']:
  b=(source/r['path']).read_bytes();assert len(b)==r['bytes'] and hashlib.sha256(b).hexdigest()==r['sha256'],r['path']
guard();cases=[]
for guide in sorted((author/'specimens/guides').glob('*.md')):
 for i,m in enumerate(re.finditer(r'^```rust\n(.*?)^```\s*$',guide.read_text(),re.M|re.S),1):
  name='g'+guide.name[:2]+'_'+str(i).zfill(2);body=m.group(1);assert 'fn main' in body;(consumer/'src/bin'/f'{name}.rs').write_text(body)
  feature='midi' if guide.name.startswith('02-') and i==2 else ('serde' if guide.name.startswith('03-') and i==5 else '')
  cases.append({'guide':guide.name,'fence':i,'bin':name,'features':feature,'body_sha256':hashlib.sha256(body.encode()).hexdigest()})
assert len(cases)==16
(consumer/'Cargo.toml').write_text('[package]\nname="mt-rs-manual-author-proof"\nversion="0.0.0"\nedition="2021"\n\n[workspace]\nresolver="2"\n\n[features]\ndefault=[]\nmidi=["music-comp-mt/midi"]\nserde=["music-comp-mt/serde","dep:serde_json"]\n\n[dependencies]\nmusic-comp-mt={path='+json.dumps(str(source/'crates/mt'))+',default-features=false}\nserde_json={version="=1.0.154",optional=true}\n')
env=os.environ.copy();env['CARGO_TARGET_DIR']=str(out/'target');env['RUSTFLAGS']='-D warnings';record={'role':'Root author QA only; no final14/independent acceptance','source_commit':commit,'source_tree_sha256':pin['source_tree_sha256'],'archive_all166_before_exact':True,'output':str(out),'environment_overrides':{k:env[k] for k in ['CARGO_TARGET_DIR','RUSTFLAGS']},'cases':cases,'commands':[]}
def run(name,argv):
 print('START',name,flush=True);start=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run(argv,cwd=consumer,env=env,capture_output=True);(out/(name+'.stdout')).write_bytes(r.stdout);(out/(name+'.stderr')).write_bytes(r.stderr);record['commands'].append({'name':name,'argv':argv,'cwd':str(consumer),'started_utc':start,'ended_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':r.returncode,'stdout':name+'.stdout','stderr':name+'.stderr'});(out/'record.json').write_text(json.dumps(record,indent=2)+'\n');print('END',name,r.returncode,flush=True)
 if r.returncode:print(r.stderr.decode(errors='replace')[-3200:],flush=True)
 return r.returncode
print('ARTIFACTS',out,flush=True)
try:
 assert run('rustc-identity',['rustc','-Vv'])==0;assert run('cargo-identity',['cargo','-V'])==0;assert run('generate-own-lock',['cargo','generate-lockfile','--offline'])==0
 for c in cases:
  argv=['cargo','run','--bin',c['bin'],'--locked','--offline','--no-default-features']
  if c['features']:argv+=['--features',c['features']]
  c['exit']=run(c['bin'],argv)
 record['passed']=sum(c['exit']==0 for c in cases);record['failed']=sum(c['exit']!=0 for c in cases)
finally:
 guard();record['archive_all166_after_exact']=True;record['live_release_source_or_target_accessed']=False;(out/'record.json').write_text(json.dumps(record,indent=2)+'\n')
print('RESULT',record.get('passed'),record.get('failed'),flush=True)
