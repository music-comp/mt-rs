from pathlib import Path
import subprocess,json,os,hashlib,datetime,shutil,sys
HERE=Path(__file__).resolve().parent
PROJECT=HERE.parents[2]
SOURCE=PROJECT.parents[1]/'release-0.7.x'
OWN=Path('/private/tmp/mt-rs-release07-higher-target')
def sha(b):return hashlib.sha256(b).hexdigest()
def git(*args):
 return subprocess.check_output(['git','-C',str(SOURCE),*args],env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
def source():
 files=git('ls-files','-z').decode().split('\0')[:-1]
 return {'head':git('rev-parse','HEAD').decode().strip(),'status':git('status','--porcelain=v1','--untracked-files=no').decode(),'lock':sha((SOURCE/'Cargo.lock').read_bytes()),'files':[{'path':f,'sha256':sha((SOURCE/f).read_bytes()),'bytes':(SOURCE/f).stat().st_size} for f in files]}
def run(label,argv,cwd,expected=0,extra=None,closed_pipe=False):
 d=HERE/'attempts'/label
 d.mkdir(parents=True,exist_ok=False)
 env={**os.environ,'CARGO_HOME':str(OWN/'cargo-home'),'CARGO_TARGET_DIR':str(OWN/'target'),'CARGO_INSTALL_ROOT':str(OWN/'install'),'RUSTUP_TOOLCHAIN':'1.100.1','RUSTFLAGS':'-D warnings','PATH':str(OWN/'install/bin')+':'+os.environ['PATH']}
 if extra:env.update(extra)
 before=source(); assert before['status']=='' and len(before['files'])==182 and before['head']=='b5fc62a80ecf242abe8596e52b31655f44e3589a'
 inputs=[]
 for f in sorted(Path(cwd).rglob('*')):
  if f.is_file() and (f.name in ['Cargo.toml','Cargo.lock'] or f.suffix=='.rs' or f.name=='g01.sh'):
   rel=f.relative_to(cwd); dest=d/'inputs'/rel; dest.parent.mkdir(parents=True,exist_ok=True); b=f.read_bytes();dest.write_bytes(b);inputs.append({'path':str(rel),'sha256':sha(b)})
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 if closed_pipe:
  rd,wr=os.pipe();os.close(rd)
  with (d/'stderr').open('wb') as e:
   child=subprocess.run(argv,cwd=cwd,env=env,stdout=wr,stderr=e)
  os.close(wr);(d/'stdout').write_bytes(b'')
 else:
  with (d/'stdout').open('wb') as o,(d/'stderr').open('wb') as e:child=subprocess.run(argv,cwd=cwd,env=env,stdout=o,stderr=e)
 after=source();assert after==before
 result={'argv':argv,'cwd':str(cwd),'environment':{k:env[k] for k in ['CARGO_HOME','CARGO_TARGET_DIR','CARGO_INSTALL_ROOT','RUSTUP_TOOLCHAIN','RUSTFLAGS','PATH']},'started':start,'finished':datetime.datetime.now(datetime.timezone.utc).isoformat(),'returncode':child.returncode,'expected':expected,'inputs':inputs,'source_before':before,'source_after':after,'stdout_sha256':sha((d/'stdout').read_bytes()),'stderr_sha256':sha((d/'stderr').read_bytes())}
 (d/'command.json').write_text(json.dumps(result,indent=2)+'\n')
 print(label,child.returncode,flush=True)
 if child.returncode!=expected:
  print((d/'stderr').read_text()[-5000:]);raise SystemExit(1)
if __name__=='__main__':
 label=sys.argv[1];cwd=Path(sys.argv[2]);run(label,sys.argv[3:],cwd)
