fn main(){
use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::quintal::VoicedChord;
let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
let _ = Harmonization {
    chords: vec![chord],
    per_step_movements: vec![],
    total_movement: 0,
};
}
