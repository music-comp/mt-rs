"""Root operational evidence capture. Run only after explicit native custody return."""
from pathlib import Path
import os,sys,json,hashlib,datetime,subprocess,uuid,shutil
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');source=base/'.worktrees/release-0.7.x';sha='b5fc62a80ecf242abe8596e52b31655f44e3589a';out=base/'.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release/artifacts/root-publication'
h=lambda b:hashlib.sha256(b).hexdigest()
def external_inputs(cwd, destination=None):
 if cwd.resolve()==source.resolve():return []
 assert str(cwd.resolve()).startswith('/private/tmp/mt-rs-release07-root-')
 rows=[]
 for item in sorted(cwd.rglob('*')):
  if item.is_file() and not item.is_symlink():
   rel=item.relative_to(cwd);body=item.read_bytes();rows.append({'path':str(rel),'bytes':len(body),'sha256':h(body)})
   if destination is not None:
    target=destination/rel;target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(item,target)
 return rows
def git(*args):return subprocess.check_output(['git','-C',str(source),*args],text=True).strip()
def guard():
 assert git('rev-parse','HEAD')==sha and git('status','--porcelain')==''
 paths=subprocess.check_output(['git','-C',str(source),'ls-files','-z']).decode().split('\0')[:-1];assert len(paths)==182
 for p in paths:
  actual=(source/p).read_bytes();committed=subprocess.check_output(['git','-C',str(source),'show',sha+':'+p]);assert actual==committed,p
 return {'commit':sha,'files':182,'lock_sha256':h((source/'Cargo.lock').read_bytes()),'index_status':'clean'}
spec=json.loads(Path(sys.argv[1]).read_text());assert all('--token'not in x for x in spec['argv']);folder=out/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+uuid.uuid4().hex+'-'+spec['label']);folder.mkdir(parents=True);before=guard();env=os.environ.copy();removed=[]
if spec.get('isolated_registry'):
 for key in list(env):
  if key.startswith('CARGO_'):removed.append(key);del env[key]
env.update(spec.get('env',{}));assert Path(env['CARGO_TARGET_DIR']).is_absolute();assert str(Path(env['CARGO_TARGET_DIR'])).startswith('/private/tmp/mt-rs-release07-root-')
meta={'argv':spec['argv'],'cwd':spec['cwd'],'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_before':before,'env':{k:env.get(k)for k in ['CARGO_TARGET_DIR','CARGO_HOME','RUSTUP_HOME','RUSTUP_TOOLCHAIN','CARGO_INSTALL_ROOT','RUSTFLAGS','RUSTDOCFLAGS','PATH']},'isolated_registry':bool(spec.get('isolated_registry')),'removed_CARGO_env_names':removed,'authority':'Root actual release operation after independent readiness; no credential value exported','expected_exit':spec.get('expected_exit',0)};meta['external_inputs_before']=external_inputs(Path(spec['cwd']),folder/'inputs');(folder/'command.json').write_text(json.dumps(meta,indent=2)+'\n')
with (folder/'stdout').open('xb')as so,(folder/'stderr').open('xb')as se:r=subprocess.run(spec['argv'],cwd=spec['cwd'],env=env,stdout=so,stderr=se)
meta.update(exit=r.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),external_inputs_after=external_inputs(Path(spec['cwd'])))
try:meta['source_after']=guard()
except Exception as exc:meta['source_after_guard_error']=repr(exc)
for name in ['stdout','stderr']:
 b=(folder/name).read_bytes();meta[name]={'bytes':len(b),'sha256':h(b)}
(folder/'command.json').write_text(json.dumps(meta,indent=2)+'\n');print(json.dumps({'path':str(folder),'exit':r.returncode,'stderr_tail':(folder/'stderr').read_text(errors='replace')[-3500:],'stdout_tail':(folder/'stdout').read_text(errors='replace')[-1600:]},indent=2));sys.exit(0 if r.returncode==spec.get('expected_exit',0) and 'source_after_guard_error'not in meta else r.returncode or 1)
