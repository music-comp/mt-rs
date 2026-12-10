use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
fn main() {
    let mut result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
    result.chords()[0] = VoicedChord::new([50, 57, 64, 71]).unwrap();
}
