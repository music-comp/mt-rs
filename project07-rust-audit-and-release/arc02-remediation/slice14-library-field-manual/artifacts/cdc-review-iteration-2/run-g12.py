import hashlib,json,os,shutil
from pathlib import Path
from run_native import OUT,SOURCE,TARGET,CARGO,run
parent=TARGET/'g12-owned-parent';consumer=parent/'scratch/consumer';(parent/'src').mkdir(parents=True)
(parent/'Cargo.toml').write_text('[package]\nname="review02-preserved-parent"\nversion="0.0.0"\nedition="2021"\n[workspace]\nmembers=[]\nresolver="2"\n')
(parent/'Cargo.lock').write_text('version = 4\n\n[[package]]\nname = "review02-preserved-parent"\nversion = "0.0.0"\n')
(parent/'src/lib.rs').write_text('pub fn parent_value() -> u8 { 7 }\n')
protected=[parent/'Cargo.toml',parent/'Cargo.lock',parent/'src/lib.rs',SOURCE/'Cargo.lock'];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in protected}
# Extract the entire final shipped block verbatim, replacing only the two placeholders.
text=(SOURCE/'docs/skills/library/guides/12-maintenance-and-release.md').read_text();start=text.index('```sh\nset -e\nsource_root=')+len('```sh\n');end=text.index('\n```',start);body=text[start:end]+'\n';actual=body.replace('source_root=/absolute/path/to/mt-rs-release-checkout','source_root='+str(SOURCE)).replace('consumer=/absolute/path/to/scratch-parent/scratch/consumer','consumer='+str(consumer))
script=OUT/'g12-complete.sh';script.write_text(actual);(OUT/'g12-shipped-block.sh').write_text(body)
shim=OUT/'capture-path';shim.mkdir();wrapper=shim/'cargo';wrapper.write_text('#!/bin/sh\nexec /usr/bin/env python3 '+str(OUT/'run_native.py')+' "$@"\n');wrapper.chmod(0o755)
extra={'PATH':str(shim)+':'+os.environ['PATH'],'MT_REVIEW_PARENT':str(parent),'CARGO_NET_OFFLINE':'true'}
c,a=run('g12-complete-procedure',['/bin/bash',str(script)],parent,[script,*protected],extra=extra);assert c==0
m=consumer/'Cargo.toml';p=consumer/'src/main.rs';good=p.read_bytes();assert len(good)==406
inputs=[m,consumer/'Cargo.lock',p,*protected]
# Unique snapshots and raw streams are taken before each real child, including the intentional failure.
p.write_text('fn main() { let _value: u8 = "reviewer deliberate type error"; }\n')
c,a=run('g12-intended-E0308',[str(CARGO),'check','--offline','--locked','--manifest-path',str(m)],consumer,inputs);assert c==101 and 'E0308' in (a/'stderr').read_text()
p.write_bytes(good);c,a=run('g12-separate-successful-retry',[str(CARGO),'run','--offline','--locked','--manifest-path',str(m)],consumer,inputs);assert c==0
core_manifest=m.read_text();m.write_text(core_manifest.replace('default-features = false','default-features = false, features = ["midi"]'))
p.write_text('''use music_comp_mt::note::{Note, Pitch, PitchSymbol};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let n=Note::new(Pitch::from(PitchSymbol::C),4);
 assert_eq!(n.midi_pitch()?,60);
 println!("dependency MIDI remains enabled under consumer --no-default-features: {}",n.midi_pitch()?);
 Ok(())
}
''')
c,a=run('g12-explicit-dependency-midi',[str(CARGO),'run','--offline','--locked','--no-default-features','--manifest-path',str(m)],consumer,inputs);assert c==0
c,a=run('g12-feature-graph',[str(CARGO),'metadata','--offline','--locked','--no-default-features','--format-version','1','--manifest-path',str(m)],consumer,inputs);assert c==0
metadata=json.loads((a/'stdout').read_text());package=next(x for x in metadata['packages'] if x['name']=='music-comp-mt');node=next(x for x in metadata['resolve']['nodes'] if x['id']==package['id']);assert node['features']==['midi']
assert all(hashlib.sha256(Path(k).read_bytes()).hexdigest()==v for k,v in before.items())
# Preserve final fixtures durably without targets/caches.
for source,label in [(parent/'Cargo.toml','parent-Cargo.toml'),(parent/'Cargo.lock','parent-Cargo.lock'),(parent/'src/lib.rs','parent-lib.rs'),(m,'consumer-Cargo.toml'),(consumer/'Cargo.lock','consumer-Cargo.lock'),(p,'consumer-final-main.rs')]:shutil.copyfile(source,OUT/label)
(OUT/'g12-preservation.json').write_text(json.dumps({'parent':str(parent),'consumer':str(consumer),'script_substitutions':'only two absolute path placeholders','complete_program_bytes':len(good),'parent_source_before':before,'all_unchanged':True,'consumer_workspace_explicit':'[workspace]' in core_manifest,'consumer_lock_exists':(consumer/'Cargo.lock').exists(),'actual_shipped_run_target':str(consumer/'target'),'feature_node':node['features']},indent=2)+'\n')
print('G12 complete procedure and both real nested children/negative+separate retry/actual dependency MIDI+metadata PASS',flush=True)
