from pathlib import Path
import datetime,hashlib,json,os,shutil,subprocess,uuid
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');src=base/'.worktrees/release-0.7.x';arc=base/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation';out=arc/'artifacts/root-final-composition';assert not out.exists();out.mkdir();consumer=out/'consumer';consumer.mkdir();target=Path('/private/tmp/mt-rs-a10-root-target');pin=json.loads((arc/'slice14-library-field-manual/artifacts/root-candidate-iteration-3.json').read_text());sha=subprocess.check_output(['git','rev-parse','HEAD'],cwd=src).decode().strip();assert sha=='b5fc62a80ecf242abe8596e52b31655f44e3589a';h=lambda b:hashlib.sha256(b).hexdigest()
for r in pin['source_files']:assert h((src/r['path']).read_bytes())==r['sha256']
for n in ('Cargo.toml','main.rs','boundaries.rs'):
 s=(Path('/tmp/mt-rs-root-final-composition-draft')/n).read_text()
 if n.endswith('.rs'):s='//! Root current composition consumer, accepted Source '+sha+'.\n'+s.split('\n',1)[1]
 (consumer/n).write_text(s)
(out/'accepted-source-pin.json').write_text(json.dumps(pin,indent=2)+'\n');shutil.copy2(__file__,out/'run-compositions.py');attempts=[]
def run(label,argv):
 a=out/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+uuid.uuid4().hex+'-'+label);(a/'inputs').mkdir(parents=True)
 inputs={}
 for n in ('Cargo.toml','Cargo.lock','main.rs','boundaries.rs'):
  p=consumer/n
  if p.exists():b=p.read_bytes();(a/'inputs'/n).write_bytes(b);inputs[n]={'bytes':len(b),'sha256':h(b)}
 env=os.environ.copy();env.update(RUSTUP_TOOLCHAIN='1.100.1',CARGO_TARGET_DIR=str(target),CARGO_NET_OFFLINE='true',CARGO_TERM_COLOR='never',RUSTFLAGS='-D warnings')
 d={'label':label,'argv':argv,'cwd':str(consumer),'manifest':str(consumer/'Cargo.toml'),'env':{k:env[k]for k in ('RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_TERM_COLOR','RUSTFLAGS')},'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'inputs':inputs,'source_commit':sha};(a/'command.json').write_text(json.dumps(d,indent=2)+'\n')
 with(a/'stdout').open('xb')as so,(a/'stderr').open('xb')as se:r=subprocess.run(argv,cwd=consumer,env=env,stdout=so,stderr=se)
 d.update(exit=r.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
 for s in ('stdout','stderr'):
  b=(a/s).read_bytes();d[s]={'bytes':len(b),'sha256':h(b)}
 (a/'command.json').write_text(json.dumps(d,indent=2)+'\n');attempts.append({'path':str(a.relative_to(out)),**d});print(json.dumps({'label':label,'exit':r.returncode,'attempt':str(a)}),flush=True)
 assert r.returncode==0,(label,(a/'stderr').read_text()[-3000:])
manifest=str(consumer/'Cargo.toml')
run('rustc-version',['rustc','--version','--verbose']);run('cargo-version',['cargo','--version','--verbose']);run('format-owned-consumers',['cargo','fmt','--manifest-path',manifest,'--all']);run('own-offline-lock',['cargo','generate-lockfile','--offline','--manifest-path',manifest])
for profile in ('debug','release'):
 for binary in ('cross-owner','model-boundaries'):
  run(profile+'-'+binary,['cargo','run','--offline','--locked','--manifest-path',manifest,*(['--release']if profile=='release'else[]),'--bin',binary])
run('consumer-clippy',['cargo','clippy','--offline','--locked','--manifest-path',manifest,'--bins','--','-D','warnings'])
for r in pin['source_files']:assert h((src/r['path']).read_bytes())==r['sha256']
assert not subprocess.check_output(['git','status','--porcelain','--untracked-files=all'],cwd=src)
(out/'results.json').write_text(json.dumps({'observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actor':'Root doer/arc assembler; not independent A10 acceptance','source_commit':sha,'source_tree_sha256':pin['source_tree_sha256'],'all182_source_inputs_unchanged':True,'source_git_index_clean':True,'attempts':attempts,'scope':'Actual cross-owner and12 model-family consumers in both debug/release plus own Clippy; full native/CI/README/guide/SMF/full16 disposition independently required by A10, final clean packages/registry/paired publication remain Arc03'},indent=2)+'\n')
print('Root two consumers both profiles and Clippy complete; native custody stays Root',flush=True)
