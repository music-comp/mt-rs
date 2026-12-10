use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
fn main() {
    let result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
    assert_eq!(result.chords()[0].pitches(), [48, 55, 62, 69]);
    assert_eq!(result.per_step_movements(), &[]);
    assert_eq!(result.total_movement(), 0);
}
