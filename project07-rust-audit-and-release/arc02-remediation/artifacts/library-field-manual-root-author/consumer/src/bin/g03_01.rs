use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{NoteLetter, Notes, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut chord = Chord::with_inversion(
        Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad, 1);
    assert_eq!(chord.intervals().iter().map(|i| i.semitone_count).collect::<Vec<_>>(), [4, 3]);
    assert_eq!(chord.pitch_classes_in_chord_order(), [4, 7, 0]);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|n| n.pitch.to_string()).collect::<Vec<_>>(), ["E", "G", "C"]);
    assert_eq!(notes.iter().map(|n| n.octave).collect::<Vec<_>>(), [4, 4, 5]);
    assert_eq!(notes.iter().map(|n| n.absolute_semitones()).collect::<Vec<_>>(), [64, 67, 72]);
    chord.set_kind(Quality::Minor, Number::Triad);
    assert_eq!(chord.intervals().iter().map(|i| i.semitone_count).collect::<Vec<_>>(), [3, 4]);
    assert_eq!(chord.pitch_classes_in_chord_order(), [3, 7, 0]);
    Ok(())
}
