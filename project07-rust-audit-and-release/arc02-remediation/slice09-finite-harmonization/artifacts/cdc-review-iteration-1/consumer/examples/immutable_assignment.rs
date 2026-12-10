use music_comp_mt::{harmonize::Harmonization,quintal::VoicedChord};
fn main(){let mut r=Harmonization::new(vec![VoicedChord::new([48,55,62,69]).unwrap()]).unwrap();
r.chords()[0]=VoicedChord::new([50,57,64,71]).unwrap();}
