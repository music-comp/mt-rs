from __future__ import annotations
import datetime as dt, hashlib, json, os, re, subprocess
from pathlib import Path
BASE=Path('/Users/oubiwann/lab/music-comp/mt-rs')
SOURCE=BASE/'.worktrees/release-0.7.x'
EVID=BASE/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual/artifacts/iteration03/cc-execution'
TARGET=Path('/private/tmp/mt-rs-slice14-cc03-target/readme-privacy-build')
RUN=Path('/private/tmp/mt-rs-slice14-cc03-target/readme-privacy')
ATT=EVID/'readme-privacy-attempts'
RUN.mkdir(parents=True, exist_ok=True); ATT.mkdir(exist_ok=True)
text=(SOURCE/'README.md').read_text()
blocks=[(m.group(1),m.group(2))for m in re.finditer(r'^```(rust|compile_fail)\n(.*?)^```\s*$',text,re.M|re.S)]
neg=[(i,b)for i,(tag,b)in enumerate(blocks,1)if tag=='compile_fail']
assert len(neg)==2

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
results=[]
for idx,body in neg:
 d=RUN/f'negative-{idx:02d}';(d/'src').mkdir(parents=True,exist_ok=True)
 (d/'Cargo.toml').write_text(f'''[package]\nname = "readme-privacy-{idx:02d}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[workspace]\n\n[dependencies]\nmusic-comp-mt = {{ path = "{SOURCE}/crates/mt", default-features = false }}\n''')
 program=body if re.search(r'\bfn\s+main\s*\(',body) else 'fn main() {\n'+body+'\n}\n'
 (d/'src/main.rs').write_text(program)
 (d/'README-fence.rs').write_text(body)
 mf=str(d/'Cargo.toml'); files=[d/'Cargo.toml',d/'src/main.rs',d/'README-fence.rs']
 for label,args,expect,diagnostic in [('lock',['cargo','+1.100.1','generate-lockfile','--offline','--manifest-path',mf],0,None),('compile-fail',['cargo','+1.100.1','check','--offline','--locked','--manifest-path',mf],101,'E0616')]:
  now=dt.datetime.now(dt.timezone.utc); attempt=ATT/(now.strftime('%Y%m%dT%H%M%S')+'-'+os.urandom(6).hex()+f'-negative-{idx:02d}-{label}');attempt.mkdir(); ins=attempt/'inputs';ins.mkdir()
  for p in files+([d/'Cargo.lock'] if (d/'Cargo.lock').exists() and label!='lock' else []): (ins/p.name).write_bytes(p.read_bytes())
  env=os.environ.copy();env.update(RUSTUP_TOOLCHAIN='1.100.1',CARGO_TARGET_DIR=str(TARGET),CARGO_NET_OFFLINE='true',CARGO_TERM_COLOR='never')
  meta={'started_utc':now.isoformat(),'argv':args,'cwd':str(d),'manifest':mf,'environment':{k:env[k]for k in ('RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_TERM_COLOR')},'inputs':{str(p):{'bytes':p.stat().st_size,'sha256':sha(p)}for p in files+([d/'Cargo.lock']if(d/'Cargo.lock').exists()and label!='lock'else[])}}
  (attempt/'command.json').write_text(json.dumps(meta,indent=2)+'\n')
  with(attempt/'stdout').open('wb')as out,(attempt/'stderr').open('wb')as err:r=subprocess.run(args,cwd=d,env=env,stdout=out,stderr=err)
  stderr=(attempt/'stderr').read_text(errors='replace'); result={'finished_utc':dt.datetime.now(dt.timezone.utc).isoformat(),'observed_exit':r.returncode,'expected_exit':expect,'stdout_bytes':(attempt/'stdout').stat().st_size,'stdout_sha256':sha(attempt/'stdout'),'stderr_bytes':(attempt/'stderr').stat().st_size,'stderr_sha256':sha(attempt/'stderr'),'expected_diagnostic_present':diagnostic is None or diagnostic in stderr}
  (attempt/'exit.json').write_text(json.dumps(result,indent=2)+'\n'); assert r.returncode==expect and result['expected_diagnostic_present'],attempt
  results.append({'block':idx,'kind':label,'exit':r.returncode,'attempt':str(attempt)})
record={'captured_utc':dt.datetime.now(dt.timezone.utc).isoformat(),'source':str(SOURCE),'readme_sha256':sha(SOURCE/'README.md'),'negative_fences':len(neg),'results':results,'positive_getter_control':'README block04 external consumer run exit0 at readme-programs-attempts; exact source identity in its command.json'}
(EVID/'readme-privacy-controls.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record,indent=2))
