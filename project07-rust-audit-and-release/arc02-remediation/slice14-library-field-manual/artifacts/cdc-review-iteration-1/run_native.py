#!/usr/bin/env python3
import datetime,hashlib,json,os,subprocess,sys,uuid
from pathlib import Path
OUT=Path(__file__).resolve().parent
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
TARGET='/private/tmp/mt-rs-slice14-cdc-target'
def run(label,argv,cwd=SOURCE,toolchain='1.100.1',extra=None):
 d=OUT/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ')+'-'+str(uuid.uuid4())+'-'+label)
 d.mkdir(parents=True)
 env=os.environ.copy();env.update(RUSTUP_TOOLCHAIN=toolchain,CARGO_TARGET_DIR=TARGET)
 if extra: env.update(extra)
 meta={'label':label,'argv':list(map(str,argv)),'cwd':str(cwd),'started':datetime.datetime.now(datetime.timezone.utc).isoformat(),'env':{k:env[k] for k in ['RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','PATH']},'status':'prepared'}
 for k in (extra or {}):meta['env'][k]=env[k]
 (d/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
 with (d/'stdout').open('xb') as out,(d/'stderr').open('xb') as err:
  try:r=subprocess.run(argv,cwd=cwd,env=env,stdout=out,stderr=err);code=r.returncode
  except Exception as e:err.write(repr(e).encode());code=127
 meta.update(exit=code,status='finished',finished=datetime.datetime.now(datetime.timezone.utc).isoformat())
 for stream in ['stdout','stderr']:
  b=(d/stream).read_bytes();meta[stream]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 (d/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
 print(json.dumps({'label':label,'exit':code,'attempt':str(d)}),flush=True)
 return code,d
if __name__=='__main__':
 import argparse
 p=argparse.ArgumentParser();p.add_argument('--label',required=True);p.add_argument('--cwd',default=str(SOURCE));p.add_argument('--toolchain',default='1.100.1');p.add_argument('argv',nargs=argparse.REMAINDER);a=p.parse_args();sys.exit(run(a.label,a.argv[1:] if a.argv[0]=='--' else a.argv,Path(a.cwd),a.toolchain)[0])
