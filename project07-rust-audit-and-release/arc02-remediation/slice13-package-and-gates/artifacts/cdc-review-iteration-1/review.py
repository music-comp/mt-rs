from pathlib import Path
import os,sys,json,hashlib,subprocess,datetime,uuid
SOURCE=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
HOME=Path(__file__).resolve().parent
LEAF=HOME.parent.parent
TARGET=Path('/private/tmp/mt-rs-slice13-cdc-target')
TOOLS='/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin'
PIN=json.loads((LEAF/'artifacts/root-candidate-iteration-1.json').read_text())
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
if __name__=='__main__':
 (HOME/'source-before.json').write_text(json.dumps(guard(),indent=2)+'\n')
 planning=SOURCE.parent/'planning';fr=json.loads((LEAF/'artifacts/reviewer-input-freeze.json').read_text());bad=[]
 for x in fr['input_files']:
  p=planning/x['path'];b=p.read_bytes()
  if (len(b),sha(b))!=(x['bytes'],x['sha256']):bad.append(x['path'])
 assert not bad,bad
 (HOME/'input-freeze-check.json').write_text(json.dumps({'utc':now(),'files':len(fr['input_files']),'mismatches':bad,'first_five':fr['first_five']},indent=2)+'\n')
 assert sha(Path(TOOLS,'cargo-llvm-cov').read_bytes())=='dcf12e7b48829e0e803582429599681efe0d875f0525fca820da0caa346ab191'
 cmds=[('rustc-stable',['rustc','-vV'],'1.100.1',{}),('cargo-stable',['cargo','--version'],'1.100.1',{}),('rustc-msrv',['rustc','+1.91.0','-vV'],'1.91.0',{}),('cargo-msrv',['cargo','+1.91.0','--version'],'1.91.0',{}),('llvm-version',['cargo','llvm-cov','--version'],'1.100.1',{}),('audit-version',['cargo','audit','--version'],'1.100.1',{})]
 tests=[]
 for tc in ['1.100.1','1.91.0']:
  prefix=['cargo'] if tc=='1.100.1' else ['cargo','+1.91.0']
  tests.append((tc+'-workspace',prefix+['test','--workspace','--all-features','--locked'],tc,{'RUSTFLAGS':'-D warnings'}))
  if tc=='1.100.1':tests.append((tc+'-workspace-release',prefix+['test','--workspace','--all-features','--locked','--release'],tc,{'RUSTFLAGS':'-D warnings'}))
  for label,args in [('default',[]),('midi',['--no-default-features','--features','midi']),('serde',['--no-default-features','--features','serde']),('both',['--no-default-features','--features','midi,serde'])]:
   tests.append((tc+'-library-'+label,prefix+['test','-p','music-comp-mt']+args+['--locked'],tc,{'RUSTFLAGS':'-D warnings'}))
 cmds+=tests+[('fmt',['cargo','fmt','--all','--','--check'],'1.100.1',{}),('lint',['make','lint'],'1.100.1',{}),('docs',['make','docs'],'1.100.1',{}),('build-debug',['make','build'],'1.100.1',{}),('build-release',['make','build-release'],'1.100.1',{}),('coverage',['make','coverage-check'],'1.100.1',{})]
 for label,argv,tc,extra in cmds:
  rec,d=run(label,argv,toolchain=tc,extra=extra)
  if rec['exit']:print('STOP failed',label,flush=True);sys.exit(rec['exit'])
 (HOME/'native-phase-complete.json').write_text(json.dumps({'utc':now(),'commands':len(cmds),'source':guard()},indent=2)+'\n')
