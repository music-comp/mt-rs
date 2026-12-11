from pathlib import Path
import json,subprocess,os,hashlib,datetime,re,shutil
H=Path(__file__).resolve().parent; S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T=Path('/private/tmp/mt-rs-release07-cdc-target'); BEFORE=json.loads((H/'source-before.json').read_text())
def sha(b):return hashlib.sha256(b).hexdigest()
def snap():return [dict(path=r['path'],bytes=len((S/r['path']).read_bytes()),sha256=sha((S/r['path']).read_bytes())) for r in BEFORE]
def run(label,argv,cwd,tc,strict=False):
 d=H/'attempts'/('retry02-'+label);d.mkdir(parents=True,exist_ok=False);inp=[]
 for p in sorted(cwd.rglob('*')) if cwd!=S else []:
  if p.is_file():
   rel=p.relative_to(cwd);dst=d/'inputs'/rel;dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,dst);inp.append(dict(path=str(rel),sha256=sha(p.read_bytes())))
 env={'RUSTUP_TOOLCHAIN':tc,'CARGO_TARGET_DIR':str(T/'targets'/tc),'CARGO_TERM_COLOR':'never','CARGO_NET_OFFLINE':'false','RUSTFLAGS':'-D warnings' if strict else ''}
 r=dict(argv=[str(a) for a in argv],cwd=str(cwd),env=env,inputs=inp,source_before=snap(),started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());assert r['source_before']==BEFORE
 (d/'command.json').write_text(json.dumps(r,indent=2)+'\n')
 p=subprocess.run(r['argv'],cwd=cwd,env={**os.environ,**env},capture_output=True)
 (d/'stdout').write_bytes(p.stdout);(d/'stderr').write_bytes(p.stderr);r.update(exit=p.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),source_after=snap(),stdout_sha256=sha(p.stdout),stderr_sha256=sha(p.stderr))
 (d/'command.json').write_text(json.dumps(r,indent=2)+'\n');assert r['source_after']==BEFORE
 print(label,p.returncode,flush=True)
 if p.returncode:raise RuntimeError(str(d))
 return r
if __name__=='__main__':
 for tc in []:
  run('cargo-version-'+tc,['cargo','--version'],T if T.exists() else S,tc);run('rustc-version-'+tc,['rustc','--version'],S,tc)
 first=next(re.finditer(r'```rust\s*\n(.*?)```',(S/'README.md').read_text(),re.S)).group(1)
 for label,tc in [('stable','1.100.1'),('stable','1.91.0'),('msrv','1.91.0')]:
  lib=T/'extracted'/label/'music-comp-mt-0.7.0'
  for name,features in [('readme',[]),('controls',['midi','serde'])]:
   cwd=T/'consumers-retry02'/(label+'-'+tc+'-'+name);(cwd/'src/bin').mkdir(parents=True)
   m='[package]\nname="cdc07-'+name+'"\nversion="0.0.0"\nedition="2021"\npublish=false\n[workspace]\n[dependencies]\nmusic-comp-mt={path='+json.dumps(str(lib))+',default-features=false,features='+json.dumps(features)+'}\n'
   if features:m+='serde="1"\nserde_json="1.0.157"\n'
   (cwd/'Cargo.toml').write_text(m)
   if name=='readme':(cwd/'src/main.rs').write_text(first)
   else:
    shutil.copyfile(H/'consumer.rs',cwd/'src/main.rs');shutil.copyfile(H.parent.parent.parent.parent/'arc02-remediation/artifacts/root-final-composition/consumer/boundaries.rs',cwd/'src/bin/boundaries.rs')
   stem=label+'-'+tc+'-'+name
   run(stem+'-lock',['cargo','generate-lockfile','--manifest-path',str(cwd/'Cargo.toml')],cwd,tc)
   run(stem+'-run',['cargo','run','--manifest-path',str(cwd/'Cargo.toml'),'--locked','--bin','cdc07-'+name],cwd,tc,name=='controls')
   if features:run(stem+'-boundaries',['cargo','run','--manifest-path',str(cwd/'Cargo.toml'),'--locked','--bin','boundaries'],cwd,tc,True)
