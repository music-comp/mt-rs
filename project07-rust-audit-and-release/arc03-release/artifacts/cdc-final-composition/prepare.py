from pathlib import Path
import re,json
from native import HERE,OWN,source
OWN.mkdir(parents=True,exist_ok=False)
(OWN/'cargo-home').mkdir()
(HERE/'source-before.json').write_text(json.dumps(source(),indent=2)+'\n')
consumer=OWN/'consumer';(consumer/'src').mkdir(parents=True)
(consumer/'Cargo.toml').write_text('''[package]
name="mt-rs-independent-higher-consumer"
version="0.0.0"
edition="2021"
publish=false
[workspace]
[dependencies]
music-comp-mt={version="=0.7.0",default-features=false,features=["midi","serde"]}
serde_json="1"
''')
(consumer/'src/main.rs').write_text('''use music_comp_mt::chord::{Chord,Number,Quality};
use music_comp_mt::note::{Note,NoteLetter,Pitch,Notes,parse_midi_pitch,NoteError};
use music_comp_mt::voice_leading::minimal_movement;
use music_comp_mt::figured_bass::realize;
use music_comp_mt::scale::Mode;
use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::quintal::{PcChord,PcStack,StackKind,StackError,VoicedChord,quintal_root,QuintalError};
use music_comp_mt::quartal::from_stacked_fourths_voiced;
use music_comp_mt::set_class::PitchClassSet;
use serde_json::json;
fn n(l:NoteLetter,a:i8,o:u8)->Note {Note::new(Pitch::new(l,a),o)}
fn main()->Result<(),Box<dyn std::error::Error+Send+Sync>> {
 use NoteLetter::{B,C,D,E,F};
 let parsed=Chord::from_regex("Cb major")?;
 let notes=parsed.notes()?;
 let mut sounding=Chord::new(Pitch::new(B,0),Quality::Major,Number::Triad);sounding.set_octave(3);
 let targets=sounding.notes()?;
 assert_ne!(notes,targets);
 let sound=notes.iter().map(Note::absolute_semitones).collect::<Vec<_>>();assert_eq!(sound,[59,63,66]);
 assert_eq!(notes.iter().map(Note::midi_pitch).collect::<Result<Vec<_>,_>>()?,[59,63,66]);
 assert_ne!(n(C,-1,4),n(B,0,3));assert_eq!(n(C,-1,4).absolute_semitones(),n(B,0,3).absolute_semitones());
 assert_eq!(parse_midi_pitch("C4")?,60);assert_eq!(parse_midi_pitch("B#3")?,60);
 assert!(matches!(parse_midi_pitch("Cb-1"),Err(NoteError::MidiPitchOutOfRange{absolute_semitones:-1})));
 let mut reversed=targets.clone();reversed.reverse();let assignment=minimal_movement(&notes,&reversed)?;
 assert_eq!(assignment.total_distance,0u64);assert!(assignment.movements.iter().all(|m|m.semitones==0));
 assert_eq!(assignment.movements[0].to,targets[0]);
 assert!(minimal_movement(&notes,&targets[..2]).is_err());
 let figured=realize(&notes[..1],&[vec![]],Pitch::new(C,-1),Mode::Ionian)?;assert_eq!(figured[0].upper_voices.as_slice(),&notes[1..]);
 let cf=[n(C,0,4),n(C,0,4),n(D,0,4)];let cp=[n(C,0,5),n(E,0,4),n(D,0,5)];let mut enh=cp.clone();enh[1]=n(F,-1,4);
 assert_eq!(cp[1].midi_pitch()?,enh[1].midi_pitch()?);assert!(check_first_species(&cf,&cp)?.valid);
 assert_eq!(check_first_species(&cf,&enh)?.violations.iter().map(|v|(v.position,v.rule.as_str())).collect::<Vec<_>>(),[(1,"dissonance")]);
 let stack=PcStack::new(StackKind::Quintal,[0,7,2,9])?;let set=stack.to_pc_chord();assert_eq!(set.pcs(),[0,2,7,9]);
 let physical=quintal_root(&set,4)?;assert_eq!(physical.pitches(),[60,67,74,81]);assert_eq!(physical.to_pc_chord()?,set);
 assert_eq!(physical.signed_intervals_descending(),[-7,-7,-7]);assert_eq!(stack.dual().intervals_upward_mod12(),[5,5,5]);
 assert_eq!(stack.dual().pitch_classes_in_stack_order(),[9,2,7,0]);assert_eq!(stack.dual().to_pc_chord(),set);
 let fourths=PcStack::new(StackKind::Quartal,[0,5,10,3])?;assert_ne!(fourths.to_pc_chord(),set);
 let altered=PcStack::from_intervals(StackKind::Quintal,2,[8,6,7])?;
 assert_eq!(altered.pitch_classes_in_stack_order(),[2,10,4,11]);assert_eq!(altered.dual().intervals_upward_mod12(),[5,6,4]);
 assert!(matches!(PcStack::from_intervals(StackKind::Quintal,0,[19,7,7]),Err(StackError::IllegalStep{index:0,semitones:19,..})));
 assert_eq!(quintal_root(&set,-1)?.pitches(),[0,7,14,21]);
 assert_eq!(quintal_root(&set,-2),Err(QuintalError::MidiPitchOutOfRange{voice:0,pitch:-12}));
 assert_eq!(quintal_root(&set,9),Err(QuintalError::MidiPitchOutOfRange{voice:2,pitch:134}));
 assert_eq!(from_stacked_fourths_voiced(57,&[5,5,5])?.pitches(),[57,62,67,72]);
 let wire=serde_json::to_value(stack)?;assert_eq!(serde_json::from_value::<PcStack>(wire.clone())?,stack);
 let mut bad=wire;bad["pitch_classes_in_stack_order"]=json!([0,2,7,9]);assert!(serde_json::from_value::<PcStack>(bad).is_err());
 let carrier=VoicedChord::new([0,12,24,36])?;assert_eq!(carrier.to_pc_chord(),Err(QuintalError::DuplicatePitchClasses));
 let ambiguous=PcChord::new([0,1,6,7])?;assert_ne!(ambiguous.quartal_stack(),ambiguous.quartal_stack_from_quintal());
 let class=PitchClassSet::new(&set.pcs());assert_eq!(class.prime_form(),[0,2,5,7]);assert_eq!(class.normal_form(),[7,9,0,2]);assert_eq!(class.forte_number().as_deref(),Some("4-23"));
 println!("{}",json!({"sound":sound,"pc_set":set.pcs(),"pc_stack":stack.pitch_classes_in_stack_order(),"midi":physical.pitches(),"prime":class.prime_form(),"forte":class.forte_number(),"altered_dual":altered.dual().intervals_upward_mod12(),"all_assertions":"passed"}));Ok(())
}
''')
print('prepared private consumer',consumer)
