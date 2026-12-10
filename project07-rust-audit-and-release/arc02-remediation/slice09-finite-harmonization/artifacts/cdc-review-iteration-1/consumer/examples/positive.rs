use music_comp_mt::{harmonize::Harmonization,quintal::VoicedChord};
fn main(){let mut r=Harmonization::new(vec![VoicedChord::new([48,55,62,69]).unwrap()]).unwrap();
assert_eq!(r.chords()[0].pitches(),[48,55,62,69]);assert_eq!(r.total_movement(),0);assert!(r.per_step_movements().is_empty());}
