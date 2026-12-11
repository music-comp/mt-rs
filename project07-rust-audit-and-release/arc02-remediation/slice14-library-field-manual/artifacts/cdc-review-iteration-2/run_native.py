import datetime,hashlib,json,os,subprocess,sys,uuid
from pathlib import Path
OUT=Path(__file__).resolve().parent
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET=Path('/private/tmp/mt-rs-slice14-cdc02-target')
CARGO=Path('/Users/oubiwann/.cargo/bin/cargo')
def run(label,argv,cwd,inputs=(),extra=None,target=None):
 cwd=Path(cwd).resolve();env=os.environ.copy();env.update(RUSTUP_TOOLCHAIN='1.100.1',CARGO_TARGET_DIR=str(target or TARGET));env.update(extra or {})
 assert env['RUSTUP_TOOLCHAIN']=='1.100.1';assert Path(env['CARGO_TARGET_DIR']).is_absolute();assert Path(env['CARGO_TARGET_DIR']).is_relative_to(TARGET)
 d=OUT/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ')+'-'+uuid.uuid4().hex+'-'+label);(d/'inputs').mkdir(parents=True)
 entries=[]
 for n,p in enumerate([SOURCE/'Cargo.lock',*map(Path,inputs)]):
  p=p.resolve();entry={'path':str(p),'exists':p.exists()}
  if p.exists():
   b=p.read_bytes();dest=d/'inputs'/f'{n:03}-{p.name}';dest.write_bytes(b);entry.update(bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),snapshot=str(dest))
  entries.append(entry)
 meta={'label':label,'argv':list(map(str,argv)),'cwd':str(cwd),'env':{k:env[k] for k in ['RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','PATH']},'inputs':entries,'started':datetime.datetime.now(datetime.timezone.utc).isoformat(),'status':'prepared'}
 for k in (extra or {}):meta['env'][k]=env[k]
 (d/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
 with (d/'stdout').open('xb') as out,(d/'stderr').open('xb') as err:
  try:r=subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err);code=r.returncode
  except Exception as e:err.write(repr(e).encode());code=127
 meta.update(exit=code,finished=datetime.datetime.now(datetime.timezone.utc).isoformat(),status='finished')
 for s in ['stdout','stderr']:
  b=(d/s).read_bytes();meta[s]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 meta['input_after']=[{'path':e['path'],'sha256':hashlib.sha256(Path(e['path']).read_bytes()).hexdigest() if Path(e['path']).exists() else None} for e in entries]
 (d/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n');print(json.dumps({'label':label,'exit':code,'attempt':str(d)}),flush=True);return code,d
if __name__=='__main__':
 # Private transparent capture shim; preserves Cargo argv and its actual cwd/env.
 cwd=Path.cwd();inputs=[cwd/'Cargo.toml',cwd/'Cargo.lock',*sorted((cwd/'src').glob('*.rs'))]
 if os.environ.get('MT_REVIEW_PARENT'):
  parent=Path(os.environ['MT_REVIEW_PARENT']);inputs += [parent/'Cargo.toml',parent/'Cargo.lock',parent/'src/lib.rs']
 import contextlib,io
 with contextlib.redirect_stdout(io.StringIO()):
  c,d=run('g12-child-cargo',[str(CARGO),*sys.argv[1:]],cwd,inputs,target=Path(os.environ['CARGO_TARGET_DIR']))
 sys.stdout.buffer.write((d/'stdout').read_bytes());sys.stderr.buffer.write((d/'stderr').read_bytes());raise SystemExit(c)
