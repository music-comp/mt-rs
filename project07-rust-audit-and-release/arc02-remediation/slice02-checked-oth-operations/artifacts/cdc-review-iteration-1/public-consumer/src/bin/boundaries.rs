use music_comp_mt::{quintal::*, quartal, harmonize::{harmonize_melody,MelodyInput,HarmonizeOptions,DualityScope}};
fn main() {
 for pitches in [[10,17,24,31],[96,103,110,117]] {
  let root=VoicedChord::new(pitches).unwrap();
  let up=inversion_cycle(&root).unwrap(); let mut down=[root;4];
  for k in 1..4 { down[k]=t_minus1(&down[k-1]).unwrap(); }
  for k in 1..4 { assert_eq!(down[k].pitches().map(i16::from),up[4-k].pitches().map(|p|i16::from(p)-12)); }
  println!("SEED {pitches:?} U={:?} D={:?} relation=true checker={:?} quartal_checker={:?}",up.map(|x|x.pitches()),down.map(|x|x.pitches()),t1_reversal_equivalence(&root),quartal::t_quartal_reversal_equivalence(&quartal::QuartalVoicedChord::from_voiced(root)));
 }
 for scope in [DualityScope::QuintalOnly,DualityScope::QuartalOnly,DualityScope::Both] {
 let result=harmonize_melody(MelodyInput::Pitches(vec![14]),HarmonizeOptions{top_voice_offset:0,k:1,duality:scope,..Default::default()});
 println!("TOP14 {scope:?} {:?}",result.map(|r|r.iter().map(|x|x.chords.iter().map(|c|c.pitches()).collect::<Vec<_>>()).collect::<Vec<_>>()));
 }
 for n in 0..=255u8 { let expected=(-i16::from(n)).rem_euclid(12) as u8;assert_eq!(quartal::quintal_to_quartal_interval(n),expected);assert_eq!(quartal::quartal_to_quintal_interval(n),expected); }
 println!("Independent signed complement oracle: all 256 inputs passed");
}
