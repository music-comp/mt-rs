from pathlib import Path
import os,sys,json,hashlib,subprocess,datetime,uuid
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
HOME=Path(__file__).resolve().parent
LEAF=HOME.parent.parent
TARGET=Path('/private/tmp/mt-rs-slice13-cdc-target')
TOOLS='/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin'
PIN=json.loads((LEAF/'artifacts/root-candidate-iteration-2.json').read_text())
def sha(b):return hashlib.sha256(b).hexdigest()
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def guard():
 rows=[]
 for x in PIN['source_files']:
  p=SOURCE/x['path'];b=p.read_bytes();r={'path':x['path'],'bytes':len(b),'sha256':sha(b)};assert (r['bytes'],r['sha256'])==(x['bytes'],x['sha256']),r;rows.append(r)
 assert not (SOURCE/'odm.toml').exists()
 return {'utc':now(),'source_files':rows,'tree':PIN['source_tree_sha256'],'lock':sha((SOURCE/'Cargo.lock').read_bytes()),'Git_facts':'Attributed to Root local candidate commit/pin; no direct review Git operation.'}
def run(label,argv,cwd=SOURCE,toolchain='1.100.1',extra=None,target=TARGET):
 assert Path(target).is_absolute() and (Path(target)==TARGET or TARGET in Path(target).parents)
 env=os.environ.copy();env.update({'CARGO_TARGET_DIR':str(target),'RUSTUP_TOOLCHAIN':toolchain,'PATH':TOOLS+os.pathsep+os.environ['PATH'],'CARGO_TERM_COLOR':'never'})
 for k in ['CARGO_ENCODED_RUSTFLAGS','RUSTFLAGS','RUSTDOCFLAGS','CARGO_BUILD_TARGET']:env.pop(k,None)
 if extra:env.update(extra)
 assert env['CARGO_TARGET_DIR']==str(target) and env['RUSTUP_TOOLCHAIN']==toolchain
 d=HOME/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+label+'-'+uuid.uuid4().hex[:6]);d.mkdir(parents=True)
 rec={'label':label,'argv':list(map(str,argv)),'cwd':str(cwd),'env':{k:env[k] for k in ['CARGO_TARGET_DIR','RUSTUP_TOOLCHAIN','PATH','CARGO_TERM_COLOR']},'extra':extra or {},'start_utc':now(),'pin_before':guard()['lock']}
 (d/'receipt.json').write_text(json.dumps(rec,indent=2)+'\n');print('START',label,flush=True)
 with (d/'stdout.log').open('wb') as out,(d/'stderr.log').open('wb') as err:
  cp=subprocess.run(rec['argv'],cwd=cwd,env=env,stdout=out,stderr=err)
 rec.update({'end_utc':now(),'exit':cp.returncode,'pin_after':guard()['lock'],'stdout_sha256':sha((d/'stdout.log').read_bytes()),'stderr_sha256':sha((d/'stderr.log').read_bytes())})
 (d/'receipt.json').write_text(json.dumps(rec,indent=2)+'\n');print('END',label,cp.returncode,str(d),flush=True)
 return rec,d
