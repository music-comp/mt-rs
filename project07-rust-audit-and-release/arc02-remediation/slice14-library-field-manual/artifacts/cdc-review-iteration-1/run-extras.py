import json,os
from pathlib import Path
from run_native import OUT,SOURCE,run
run('tool-llvm-cov-corrected',['cargo','llvm-cov','--version'],extra={'PATH':'/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin:'+os.environ['PATH']})
d=OUT/'supplemental-spelling';(d/'src').mkdir(parents=True);m=d/'Cargo.toml';m.write_text(f'[workspace]\n[package]\nname="review-spelling-counterexample"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nmusic-comp-mt={{path="{SOURCE}/crates/mt",default-features=false}}\n')
(d/'src/main.rs').write_text('''use music_comp_mt::{chord::{Chord,Quality,Number},note::{Pitch,NoteLetter,Notes}};
fn main()->Result<(),Box<dyn std::error::Error>> {
 let c=Chord::new(Pitch::new(NoteLetter::D,1),Quality::Major,Number::Triad);
 let names:Vec<_>=c.notes()?.iter().map(|n|n.pitch.to_string()).collect();
 assert_eq!(names,["D#","G","A#"]);
 println!("D# major selected spellings: {:?}; middle tone falls back from F## to canonical G",names);
 Ok(())
}
''')
run('spelling-lock',['cargo','generate-lockfile','--offline','--manifest-path',str(m)],d)
run('spelling-counterexample',['cargo','run','--offline','--locked','--manifest-path',str(m)],d)
