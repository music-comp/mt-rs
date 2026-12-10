fn main(){
use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
let mut result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
result.total_movement = 0;
}
