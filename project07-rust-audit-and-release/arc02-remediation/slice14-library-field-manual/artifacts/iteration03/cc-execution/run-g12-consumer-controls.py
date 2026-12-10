from __future__ import annotations
import datetime as dt, hashlib, json, os, subprocess
from pathlib import Path
BASE=Path('/Users/oubiwann/lab/music-comp/mt-rs'); SOURCE=BASE/'.worktrees/release-0.7.x'; EVID=BASE/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual/artifacts/iteration03/cc-execution'
PROC=EVID/'g12-procedure'; CONSUMER=Path('/private/tmp/mt-rs-slice14-cc03-target/g12-parent-workspace/scratch/consumer'); TARGET=CONSUMER/'target'; MANIFEST=CONSUMER/'Cargo.toml'; MAIN=CONSUMER/'src/main.rs'; LOCK=CONSUMER/'Cargo.lock'
ATT=PROC/'attempts'; assert CONSUMER.is_dir() and LOCK.is_file()

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
parent=CONSUMER.parents[1]
protected={'parent_Cargo.toml':parent/'Cargo.toml','parent_Cargo.lock':parent/'Cargo.lock','source_Cargo.lock':SOURCE/'Cargo.lock'}
before={k:{'path':str(p),'bytes':p.stat().st_size,'sha256':sha(p)} for k,p in protected.items()}
original_manifest=MANIFEST.read_bytes(); original_main=MAIN.read_bytes(); original_lock=LOCK.read_bytes()
results=[]
def run(label,argv,expected,diagnostic=None,metadata_check=None):
 now=dt.datetime.now(dt.timezone.utc); d=ATT/(now.strftime('%Y%m%dT%H%M%S')+'-'+os.urandom(6).hex()+'-'+label); d.mkdir(); ins=d/'inputs'; ins.mkdir()
 inputs=[MANIFEST,MAIN,LOCK,SOURCE/'Cargo.lock']
 for p in inputs:(ins/(p.name if p.parent==CONSUMER else 'source-Cargo.lock')).write_bytes(p.read_bytes())
 env=os.environ.copy(); env.update(RUSTUP_TOOLCHAIN='1.100.1',CARGO_TARGET_DIR=str(TARGET),CARGO_NET_OFFLINE='true',CARGO_TERM_COLOR='never')
 meta={'started_utc':now.isoformat(),'argv':argv,'cwd':str(CONSUMER),'manifest':str(MANIFEST),'target':str(TARGET),'environment':{k:env[k]for k in ('RUSTUP_TOOLCHAIN','CARGO_TARGET_DIR','CARGO_NET_OFFLINE','CARGO_TERM_COLOR')},'inputs':{str(p):{'bytes':p.stat().st_size,'sha256':sha(p)}for p in inputs}}
 (d/'command.json').write_text(json.dumps(meta,indent=2)+'\n')
 with(d/'stdout').open('wb')as out,(d/'stderr').open('wb')as err:r=subprocess.run(argv,cwd=CONSUMER,env=env,stdout=out,stderr=err)
 stdout=(d/'stdout').read_text(errors='replace'); stderr=(d/'stderr').read_text(errors='replace')
 extra={}
 if metadata_check:
  data=json.loads(stdout); pkg=next(x for x in data['packages'] if x['name']=='music-comp-mt'); node=next(x for x in data['resolve']['nodes'] if x['id']==pkg['id']); extra={'music_comp_mt_features':node['features'],'midi_present':'midi' in node['features']}; assert extra['midi_present']
 record={'finished_utc':dt.datetime.now(dt.timezone.utc).isoformat(),'observed_exit':r.returncode,'expected_exit':expected,'stdout_bytes':(d/'stdout').stat().st_size,'stdout_sha256':sha(d/'stdout'),'stderr_bytes':(d/'stderr').stat().st_size,'stderr_sha256':sha(d/'stderr'),'expected_diagnostic_present':diagnostic is None or diagnostic in stderr,**extra}
 (d/'exit.json').write_text(json.dumps(record,indent=2)+'\n'); assert r.returncode==expected and record['expected_diagnostic_present'], d
 results.append({'label':label,'exit':r.returncode,'attempt':str(d),**extra}); print(json.dumps(results[-1]))

# Reproduce the documented lock and successful run as distinct, fully captured Cargo children.
run('documented-lock',['cargo','+1.100.1','generate-lockfile','--offline','--manifest-path',str(MANIFEST)],0)
run('documented-run',['cargo','+1.100.1','run','--offline','--locked','--manifest-path',str(MANIFEST)],0)
# One real compile failure; snapshot the intentional source, then use a unique retry directory.
MAIN.write_text('fn main() { let _value: u8 = "intentional negative fixture"; }\n')
run('intentional-E0308',['cargo','+1.100.1','check','--offline','--locked','--manifest-path',str(MANIFEST)],101,'E0308')
MAIN.write_bytes(original_main)
run('success-after-failure',['cargo','+1.100.1','run','--offline','--locked','--manifest-path',str(MANIFEST)],0)
# Explicitly enable MIDI on the dependency; the consumer CLI flag cannot remove it.
text=original_manifest.decode(); old='default-features = false'; assert text.count(old)==1
MANIFEST.write_text(text.replace(old,'default-features = false, features = ["midi"]'))
run('dependency-midi-with-consumer-no-defaults',['cargo','+1.100.1','metadata','--offline','--locked','--no-default-features','--manifest-path',str(MANIFEST),'--format-version','1'],0,metadata_check=True)
MANIFEST.write_bytes(original_manifest); MAIN.write_bytes(original_main)
after={k:{'path':str(p),'bytes':p.stat().st_size,'sha256':sha(p)}for k,p in protected.items()}
assert before==after
assert sha(LOCK)==hashlib.sha256(original_lock).hexdigest()
record={'captured_utc':dt.datetime.now(dt.timezone.utc).isoformat(),'source':str(SOURCE),'source_lock_sha256':sha(SOURCE/'Cargo.lock'),'consumer':str(CONSUMER),'manifest_sha256':sha(MANIFEST),'lock_sha256':sha(LOCK),'program_sha256':sha(MAIN),'consumer_workspace_explicit': '[workspace]' in MANIFEST.read_text(),'parent_and_source_unchanged':before==after,'parent_before_after':before,'parent_after':after,'midi_feature_survives_consumer_no_default_features':True,'attempts':results}
(EVID/'g12-consumer-controls.json').write_text(json.dumps(record,indent=2)+'\n'); print(json.dumps({'parent_and_source_unchanged':True,'midi_feature_survives_consumer_no_default_features':True,'attempt_count':len(results)},indent=2))
