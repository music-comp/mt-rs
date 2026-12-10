use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
fn main() {
    let result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
    let _ = result.chords;
}
