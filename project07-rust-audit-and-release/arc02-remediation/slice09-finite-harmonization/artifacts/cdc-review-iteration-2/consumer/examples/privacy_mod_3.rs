fn main(){
use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
let mut result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
let replacement = VoicedChord::new([50, 57, 64, 71]).unwrap();
result.chords()[0] = replacement;
}
