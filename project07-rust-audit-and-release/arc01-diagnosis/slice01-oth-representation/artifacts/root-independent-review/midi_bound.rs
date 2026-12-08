use music_comp_mt::note::{Note,Pitch};
fn main() {
    for octave in [9,10,11,127] {
        println!("C{octave}: MIDI {}", Note::new(Pitch::from_u8(0),octave).midi_pitch());
    }
}
