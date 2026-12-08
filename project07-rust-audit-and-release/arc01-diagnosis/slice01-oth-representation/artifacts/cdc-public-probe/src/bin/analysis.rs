use music_comp_mt::{harmonize::{harmonize_melody,HarmonizeOptions,MelodyInput,DualityScope},quintal::{BaseSpace,quintal_root,inversion_cycle},quartal::{quartal_root,quartal_inversion_cycle},note::{Note,Pitch,NoteLetter},counterpoint::check_first_species,figured_bass::{realize,Figure},scale::Mode,set_class::PitchClassSet};
fn n(pc:u8,oct:u8)->Note {Note::new(Pitch::from_u8(pc),oct)}
fn main(){
 std::panic::set_hook(Box::new(|_|{}));
 let space=BaseSpace::new();
 for (label,d) in [("quintal",DualityScope::QuintalOnly),("quartal",DualityScope::QuartalOnly),("both",DualityScope::Both)]{
  let mut misses=Vec::new();
  for top in 0..=127u8 {
   let mut candidates=Vec::new();
   for pc in space.chords(){
    if !pc.pcs().contains(&(top%12)){continue}
    let mut cycles=Vec::new();
    if label!="quartal" {cycles.extend(inversion_cycle(&quintal_root(pc,4).unwrap()));}
    if label!="quintal" {cycles.extend(quartal_inversion_cycle(&quartal_root(pc,4).unwrap()).iter().map(|c|*c.as_voiced()));}
    for c in cycles {if c.pitches[3]%12==top%12 && (c.pitches[3]-c.pitches[0])<=top {candidates.push(c);}}
   }
   let actual=harmonize_melody(MelodyInput::Pitches(vec![top]),HarmonizeOptions{top_voice_offset:0,duality:d,k:1,..Default::default()});
   if !candidates.is_empty() && actual.is_err(){misses.push((top,candidates.len(),format!("{:?}",actual)));}
  }
  println!("low_candidates_{label}: {:?}",misses);
 }
 println!("invalid_raw_midi_shift: {:?}",harmonize_melody(MelodyInput::Pitches(vec![128]),HarmonizeOptions{k:1,..Default::default()}));
 println!("stationary_perfect: {:?}",check_first_species(&[n(0,4),n(0,4)],&[n(7,4),n(7,5)]));
 println!("unequal_voices: {:?}",check_first_species(&[n(0,4),n(1,4)],&[n(0,5)]));
 for (label,figs) in [("64",vec![Figure{interval:6,accidental:0},Figure{interval:4,accidental:0}]),("10",vec![Figure{interval:10,accidental:0}]),("0",vec![Figure{interval:0,accidental:0}])]{println!("figure_{label}: {:?}",std::panic::catch_unwind(||realize(&[n(7,3)],&[figs],Pitch::new(NoteLetter::C,0),Mode::Ionian)));}
 for (label,v) in [("transpose",std::panic::catch_unwind(||PitchClassSet::new(&[0,7]).transpose(255))),("invert",std::panic::catch_unwind(||PitchClassSet::new(&[0,7]).invert(255))) ]{println!("set_{label}: {:?}",v);}
 let from:Vec<_>=(0..4).map(|pc|n(pc,0)).collect();let to:Vec<_>=(0..4).map(|pc|n(pc,9)).collect();println!("midi_wide_total: {:?}",music_comp_mt::voice_leading::minimal_movement(&from,&to));
 let malformed:PitchClassSet=serde_json::from_str("{\"pcs\":[255]}").unwrap();println!("set_serde_normal: {:?}",std::panic::catch_unwind(||malformed.normal_form()));
 println!("q777prime: {:?}",PitchClassSet::new(&[0,2,7,9]).prime_form());
}
