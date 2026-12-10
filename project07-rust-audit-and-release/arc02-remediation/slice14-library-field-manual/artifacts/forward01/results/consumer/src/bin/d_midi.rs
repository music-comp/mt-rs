use music_comp_mt::note::{Note, NoteLetter, Pitch};
fn main() {
    for octave in [4, 10] {
        let note = Note::new(Pitch::new(NoteLetter::C, 0), octave);
        println!(
            "C{octave}: signed={} midi={:?}",
            note.absolute_semitones(),
            note.midi_pitch()
        );
    }
}
