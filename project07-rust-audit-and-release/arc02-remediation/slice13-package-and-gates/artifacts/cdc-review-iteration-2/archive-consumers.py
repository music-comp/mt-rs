from review import *
import shutil,tomllib
arcroot=LEAF.parent/'artifacts/core-composition-consumer'
manifest=(arcroot/'Cargo.toml').read_text();body=(arcroot/'src/main.rs').read_text()
fences=json.loads((HOME/'current-readme-fences.json').read_text());first=fences[0]['body'];assert fences[0]['tag']=='rust'
extra='''
    // Scientific OTH and independent normal-order controls from the actual archive.
    let pc = music_comp_mt::quintal::PcChord::new([0,2,7,9])?;
    assert_eq!(music_comp_mt::quintal::quintal_root(&pc,4)?.pitches(), [60,67,74,81]);
    assert_eq!(music_comp_mt::quintal::quintal_root(&pc,-1)?.pitches(), [0,7,14,21]);
    assert_eq!(music_comp_mt::quintal::quintal_root(&pc,3)?.pitches(), [48,55,62,69]);
    assert_eq!(music_comp_mt::quartal::from_stacked_fourths_voiced(57,&[5,5,5])?.pitches(), [57,62,67,72]);
    assert_eq!(music_comp_mt::set_class::PitchClassSet::new(&[1,4,8,9]).normal_form(), [8,9,1,4]);
    assert_eq!(Note::new(Pitch::new(NoteLetter::C,0),4).midi_pitch()?,60);
'''
newbody=body.replace('    let mut output = std::io::stdout().lock();',extra+'\n    {\n'+first+'\n    }\n    let mut output = std::io::stdout().lock();');assert len(newbody)>len(body)
results=[]
for label,tc in [('correction01-package-msrv','1.91.0'),('correction01-package-stable','1.100.1')]:
 root=Path('/private/tmp/mt-rs-cdc13-correction01-archive-consumers')/label;(root/'src').mkdir(parents=True)
 library=TARGET/'extracted'/label/'music-comp-mt-0.7.0';assert library.is_dir()
 m=manifest.replace(str(SOURCE/'crates/mt'),str(library)).replace('=1.0.154','=1.0.157')
 (root/'Cargo.toml').write_text(m);(root/'src/main.rs').write_text(newbody)
 rec,d=run(label+'-extracted-consumer-lock',['cargo','generate-lockfile','--manifest-path',root/'Cargo.toml','--offline'],cwd=root,toolchain=tc);assert rec['exit']==0
 rec,d=run(label+'-extracted-consumer',['cargo','run','--manifest-path',root/'Cargo.toml','--locked','--no-default-features','--features','midi,serde'],cwd=root,toolchain=tc);assert rec['exit']==0
 assert b'core composition: midi=true serde=true' in (d/'stdout.log').read_bytes()
 transport=HOME/'extracted-consumers'/label
 for name in ['Cargo.toml','Cargo.lock','src/main.rs']:
  dest=transport/name;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(root/name,dest)
 results.append({'toolchain':tc,'actual_extracted_library':str(library),'consumer':str(root),'receipt':str(d/'receipt.json'),'complete_core_template_retained':True,'README_fence':{'one_based_Rust_index':1,'sha256':fences[0]['sha256']},'lock':tomllib.loads((root/'Cargo.lock').read_text())})
(HOME/'extracted-consumer-results.json').write_text(json.dumps(results,indent=2)+'\n')
