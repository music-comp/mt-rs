use music_comp_mt::note::{Note, NoteLetter, Pitch, parse_midi_pitch};
use music_comp_mt::quintal::{PcChord,PcStack,StackKind,VoicedChord,quintal_root,QuintalError};
use music_comp_mt::quartal::{quartal_root,from_stacked_fourths_voiced};
use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::set_class::PitchClassSet;
use serde_json::json;
fn main()->Result<(),Box<dyn std::error::Error>> {
 let set=PcChord::new([9,7,2,0])?;
 let fifths=PcStack::new(StackKind::Quintal,[0,7,2,9])?;
 assert_eq!(set.pcs(),[0,2,7,9]); assert_ne!(set.pcs(),fifths.pitch_classes_in_stack_order());
 assert_eq!(set.quintal_stack(),Some(fifths));assert_eq!(fifths.to_pc_chord(),set);
 assert_eq!(fifths.dual().pitch_classes_in_stack_order(),[9,2,7,0]);
 assert_eq!(fifths.dual().intervals_upward_mod12(),[5,5,5]);assert_eq!(fifths.dual().to_pc_chord(),set);
 let physical=VoicedChord::new([48,55,62,69])?;
 let descending:Vec<i16>=physical.pitches().into_iter().rev().map(i16::from).collect();
 assert_eq!(descending,[69,62,55,48]);assert_eq!(descending.windows(2).map(|p|p[1]-p[0]).collect::<Vec<_>>(),[-7,-7,-7]);
 assert_eq!(physical.adjacent_intervals_upward(),[7,7,7]);
 let fourths=PcStack::new(StackKind::Quartal,[0,5,10,3])?;
 assert_eq!(fourths.to_pc_chord().pcs(),[0,3,5,10]);assert_ne!(fourths.to_pc_chord(),set);
 assert_eq!(quartal_root(&fourths.to_pc_chord(),4)?.pitches(),[60,65,70,75]);
 for (steps,reverse,dual) in [([6,7,8],[9,1,6,0],[4,5,6]),([7,7,8],[10,2,7,0],[4,5,5])] {
  let st=PcStack::from_intervals(StackKind::Quintal,0,steps)?;
  assert_eq!(st.dual().pitch_classes_in_stack_order(),reverse);assert_eq!(st.dual().intervals_upward_mod12(),dual);assert_eq!(st.dual().dual(),st);
 }
 let ambiguous=PcChord::new([0,1,6,7])?;assert_ne!(ambiguous.quartal_stack(),ambiguous.quartal_stack_from_quintal());
 assert_eq!(quintal_root(&set,4)?.pitches(),[60,67,74,81]);assert_eq!(quintal_root(&set,-1)?.pitches(),[0,7,14,21]);
 assert_eq!(quartal_root(&set,-1)?.pitches(),[9,14,19,24]);assert_eq!(from_stacked_fourths_voiced(57,&[5,5,5])?.pitches(),[57,62,67,72]);
 assert!(matches!(quintal_root(&set,-2),Err(QuintalError::MidiPitchOutOfRange {voice:0,pitch:-12})));
 assert!(matches!(quintal_root(&set,8),Err(QuintalError::MidiPitchOutOfRange {voice:3,pitch:129})));
 assert!(quintal_root(&set,i8::MAX).is_err());assert!(quintal_root(&set,i8::MIN).is_err());
 for (l,a,o,absolute) in [(NoteLetter::C,-1,4,59),(NoteLetter::B,1,4,72),(NoteLetter::C,0,4,60)] {
  let n=Note::new(Pitch::new(l,a),o);assert_eq!(n.absolute_semitones(),absolute);assert_eq!(i16::from(n.midi_pitch()?),absolute);
 }
 assert_eq!(parse_midi_pitch("C-1")?,0);assert_eq!(parse_midi_pitch("C4")?,60);
 assert!(Note::new(Pitch::new(NoteLetter::C,-128),0).midi_pitch().is_err());assert!(Note::new(Pitch::new(NoteLetter::B,127),255).midi_pitch().is_err());
 let class=PitchClassSet::new(&set.pcs()); assert_eq!(class.prime_form(),[0,2,5,7]);assert_ne!(class.prime_form(),set.pcs());
 assert_eq!(PitchClassSet::new(&[0,4,7]).prime_form(),[0,3,7]);
 assert_eq!(serde_json::from_value::<PcStack>(serde_json::to_value(fifths)?)?,fifths);
 assert!(serde_json::from_value::<PcStack>(json!({"kind":"quintal","pitch_classes_in_stack_order":[0,2,7,9]})).is_err());
 assert!(serde_json::from_value::<PcChord>(json!({"pcs":[0,2,7,7]})).is_err());
 assert!(serde_json::from_value::<VoicedChord>(json!({"pitches":[48,55,62,128]})).is_err());
 let a=quintal_root(&set,4)?;let b=quintal_root(&PcChord::new([0,3,7,9])?,4)?;
 let h=Harmonization::new(vec![a,b,a])?;assert_eq!(h.per_step_movements(),[1,1]);assert_eq!(h.total_movement(),2_u64);
 let mut wire=serde_json::to_value(&h)?;assert_eq!(serde_json::from_value::<Harmonization>(wire.clone())?,h);
 wire["per_step_movements"]=json!([2,0]);assert!(serde_json::from_value::<Harmonization>(wire).is_err());
 assert!(Harmonization::new(vec![]).is_err());
 println!("Independent archive consumer: set/stack/physical/dual/asymmetric/scientific/signed/prime/validated-wire controls passed");Ok(())
}
