from pathlib import Path
import subprocess,os,json,hashlib,datetime,uuid,shutil
ROOT=Path(__file__).resolve().parent
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
PIN=json.loads((ROOT.parent/'root-final-composition/accepted-source-pin.json').read_text())['source_files']
TARGET='/private/tmp/mt-rs-a10-independent-target'
def guard():
 bad=[]
 for x in PIN:
  p=SOURCE/x['path'];b=p.read_bytes()
  if len(b)!=x['bytes'] or hashlib.sha256(b).hexdigest()!=x['sha256']:bad.append(x['path'])
 assert not bad,bad
 return {'all182_match':True,'lock':hashlib.sha256((SOURCE/'Cargo.lock').read_bytes()).hexdigest()}
def run(label,argv,cwd,tool='1.100.1',extra=None,expected=0):
 cwd=Path(cwd);d=ROOT/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+uuid.uuid4().hex+'-'+label);d.mkdir(parents=True)
 env=os.environ.copy();local={'RUSTUP_TOOLCHAIN':tool,'CARGO_TARGET_DIR':TARGET,'CARGO_NET_OFFLINE':'true','CARGO_TERM_COLOR':'never','RUSTFLAGS':'-D warnings'}
 if extra:local.update(extra)
 env.update(local);before=guard();inputs={}
 for p in sorted(cwd.glob('*')):
  if p.is_file() and p.suffix in ['.rs','.toml','.lock','.py']:
   dest=d/'inputs'/p.name;dest.parent.mkdir(exist_ok=True);shutil.copyfile(p,dest);b=p.read_bytes();inputs[p.name]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 rec={'label':label,'argv':argv,'cwd':str(cwd),'env':local,'source_commit':'b5fc62a80ecf242abe8596e52b31655f44e3589a','before':before,'inputs':inputs,'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'expected_exit':expected}
 (d/'command.json').write_text(json.dumps(rec,indent=2)+'\n')
 with (d/'stdout').open('wb') as out,(d/'stderr').open('wb') as err:result=subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err)
 rec.update(exit=result.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),after=guard())
 for n in ['stdout','stderr']:
  b=(d/n).read_bytes();rec[n]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 (d/'command.json').write_text(json.dumps(rec,indent=2)+'\n');print(label,result.returncode,str(d),flush=True)
 return d,result.returncode
if __name__=='__main__':
 c=ROOT/'consumer';mf=str(c/'Cargo.toml')
 tasks=[('rustc',['rustc','--version','--verbose']),('cargo',['cargo','--version','--verbose']),('own-lock',['cargo','generate-lockfile','--offline','--manifest-path',mf])]
 tasks += [(profile+'-'+binary,['cargo','run','--offline','--locked','--manifest-path',mf]+(['--release'] if profile=='release' else [])+['--bin',binary]) for profile in ['debug','release'] for binary in ['cross-owner','model-boundaries']]
 for label,args in tasks:
  d,code=run(label,args,c)
  if code:raise SystemExit(code)
