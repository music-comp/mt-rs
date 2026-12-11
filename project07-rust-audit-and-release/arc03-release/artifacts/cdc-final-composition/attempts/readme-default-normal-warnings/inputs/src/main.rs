use std::error::Error;
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::NoteLetter;
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use music_comp_mt::interval::Interval;

fn main() -> Result<(), Box<dyn Error>> {
// Notes and chords
let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
assert_eq!(chord.format_notes()?, "Notes:\n  1: C\n  2: E\n  3: G\n");

// The supplied root spelling is retained.
let gm = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
let notes = gm.notes()?;
assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["G", "Bb", "D"]);

// Non-root spellings use the intended letter only through single accidentals.
let d_sharp_major = Chord::new(Pitch::new(NoteLetter::D, 1), Quality::Major, Number::Triad);
let d_sharp_notes = d_sharp_major.notes()?;
assert_eq!(d_sharp_notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["D#", "G", "A#"]);

// Identify chords from notes
let matches = Chord::identify(&[Pitch::from(E), Pitch::from(G), Pitch::from(C)]);
// Finds: C major, first inversion

// Calculate intervals between pitches (letter-aware)
let interval = Interval::between(
    &Pitch::from(F),
    &Pitch::from(B),
)?;
// Augmented 4th (not diminished 5th — letters matter)

// Find scales containing a set of notes
let scales = Scale::identify(&[
    Pitch::from(C), Pitch::from(D), Pitch::from(E),
    Pitch::from(Fs), Pitch::from(G), Pitch::from(A), Pitch::from(B),
]);
// Matches: C Lydian, G Ionian, ...
Ok(())
}
