from pathlib import Path
import json,os,hashlib,subprocess,datetime,shutil,re,tomllib
H=Path(__file__).resolve().parent;A=H.parent.parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T=Path('/private/tmp/mt-rs-release07-cdc-published-target');BEFORE=json.loads((H/'source-before.json').read_text());CARGO=T/'cargo-home';TARGET=T/'target';INSTALL=T/'installed'
def sha(b):return hashlib.sha256(b).hexdigest()
def snap():return [dict(path=r['path'],bytes=len((S/r['path']).read_bytes()),sha256=sha((S/r['path']).read_bytes())) for r in BEFORE]
def run(name,argv,cwd,expected=0,extra=None):
 d=H/'attempts'/name;d.mkdir(parents=True,exist_ok=False);env=os.environ.copy();removed=[]
 for k in list(env):
  if k.startswith('CARGO_'):removed.append(k);del env[k]
 overrides=dict(CARGO_HOME=str(CARGO),CARGO_TARGET_DIR=str(TARGET),CARGO_INSTALL_ROOT=str(INSTALL),RUSTUP_TOOLCHAIN='1.100.1',CARGO_TERM_COLOR='never',CARGO_NET_OFFLINE='false',PATH=str(INSTALL/'bin')+os.pathsep+env['PATH'],RUSTFLAGS='-D warnings')
 if extra:overrides.update(extra)
 env.update(overrides);inputs=[]
 for p in sorted(cwd.rglob('*')):
  if p.is_file():
   rel=p.relative_to(cwd);dest=d/'inputs'/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,dest);inputs.append(dict(path=str(rel),bytes=p.stat().st_size,sha256=sha(p.read_bytes())))
 r=dict(argv=[str(x)for x in argv],cwd=str(cwd),env=overrides,removed_CARGO_env_names=removed,inputs=inputs,expected_exit=expected,source_before=snap(),started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());assert r['source_before']==BEFORE;(d/'command.json').write_text(json.dumps(r,indent=2)+'\n')
 p=subprocess.run(r['argv'],cwd=cwd,env=env,capture_output=True);(d/'stdout').write_bytes(p.stdout);(d/'stderr').write_bytes(p.stderr);r.update(exit=p.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),source_after=snap(),stdout_sha256=sha(p.stdout),stderr_sha256=sha(p.stderr));(d/'command.json').write_text(json.dumps(r,indent=2)+'\n');assert r['source_after']==BEFORE;print(name,p.returncode,flush=True);assert p.returncode==expected,(str(d),p.stderr[-1000:].decode(errors='replace'));return r
if __name__=='__main__':
 assert not T.exists(),'Fresh registry/target root must start absent';T.mkdir();CARGO.mkdir();INSTALL.mkdir();origin=[]
 for parent in [T,*T.parents]:
  for n in ['config','config.toml']:
   p=parent/'.cargo'/n;origin.append(dict(path=str(p),exists=p.exists()));assert not p.exists(),str(p)
 (H/'isolation.json').write_text(json.dumps(dict(new_registry_home=str(CARGO),new_target=str(TARGET),new_install=str(INSTALL),all_initially_empty=True,ancestor_config_presence=origin),indent=2)+'\n')
 for name,features in [('readme',[]),('controls',['midi','serde'])]:
  cwd=T/name;(cwd/'src/bin').mkdir(parents=True);m='[package]\nname="cdc-published-'+name+'"\nversion="0.0.0"\nedition="2021"\npublish=false\n[workspace]\n[dependencies]\nmusic-comp-mt={version="=0.7.0",default-features=false,features='+json.dumps(features)+'}\n'
  if features:m+='serde="1"\nserde_json="=1.0.157"\n'
  (cwd/'Cargo.toml').write_text(m)
  if name=='readme':
   # Received public README itself supplies the complete standalone default-feature program.
   import io,tarfile
   with tarfile.open(fileobj=io.BytesIO((H/'remote/music-comp-mt-archive.body').read_bytes()))as tf:text=tf.extractfile('music-comp-mt-0.7.0/README.md').read().decode()
   first=next(re.finditer(r'```rust\s*\n(.*?)```',text,re.S)).group(1);assert len(first.encode())==1621;(cwd/'src/main.rs').write_text(first)
  else:
   shutil.copyfile(H.parent/'consumer.rs',cwd/'src/main.rs');root=A.parent.parent.parent/'arc02-remediation/artifacts/root-final-composition/consumer';shutil.copyfile(root/'main.rs',cwd/'src/bin/coupled.rs');shutil.copyfile(root/'boundaries.rs',cwd/'src/bin/boundaries.rs')
  run(name+'-lock',['cargo','generate-lockfile','--manifest-path',cwd/'Cargo.toml'],cwd)
  for binary in ['cdc-published-'+name]+(['coupled','boundaries'] if features else []):run(name+'-'+binary,['cargo','run','--manifest-path',cwd/'Cargo.toml','--locked','--bin',binary],cwd,extra={'RUSTFLAGS':''} if name=='readme' else None)
  run(name+'-metadata',['cargo','metadata','--format-version','1','--manifest-path',cwd/'Cargo.toml','--locked'],cwd)
 # This is the exact original G01 script, with all five commands, installed into one fresh owned root.
 ops=T/'operations';ops.mkdir();g01=b'cargo install music-comp-mt-cli --version 0.7.0 --locked\nmt --version\nmt scale C Ionian\nmt chord C Major\nmt oth orbits\n';(ops/'g01.sh').write_bytes(g01)
 run('whole-g01',['/bin/bash','-e',ops/'g01.sh'],ops)
 binary=INSTALL/'bin/mt'
 for name,args,status in [('version',['--version'],0),('export',['oth','export'],0),('geodesic',['oth','geodesic-distribution','--from','C,G,D,A','--format','json'],0),('cb-chord',['chord','Cb','Major'],0),('invalid-orbit',['oth','modes','--orbit','bogus'],1),('invalid-clap',['--nonexistent-cdc-option'],2)]:run(name,[binary,*args],ops,status)
 (ops/'broken.py').write_text('import subprocess,os,sys\nr,w=os.pipe();os.close(r)\np=subprocess.run([sys.argv[1],"oth","export"],stdout=w,stderr=subprocess.PIPE);os.close(w)\nassert p.returncode==0 and not p.stderr,(p.returncode,p.stderr)\nprint("Actual pre-closed receiving pipe: quiet status0")\n')
 run('broken-pipe',['python3',ops/'broken.py',binary],ops)
 run('fresh-client-audit',['cargo','audit','--file',T/'controls/Cargo.lock'],ops)
