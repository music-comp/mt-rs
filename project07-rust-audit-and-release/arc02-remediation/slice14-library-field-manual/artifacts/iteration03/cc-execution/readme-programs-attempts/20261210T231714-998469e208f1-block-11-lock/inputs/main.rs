use std::error::Error;
use music_comp_mt::analysis;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::harmony;
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn Error>> {
// Diatonic chords in C major
let chords = harmony::diatonic_triads(Pitch::from(C), Mode::Ionian);
// I=C maj, ii=D min, iii=E min, IV=F maj, V=G maj, vi=A min, vii°=B dim

// Roman numeral analysis
let g7 = Chord::new(Pitch::from(G), Quality::Dominant, Number::Seventh);
let rn = analysis::roman_numeral(Pitch::from(C), Mode::Ionian, &g7)
    .ok_or("G7 should have a Roman-numeral label in C Ionian")?;
assert_eq!(rn.label, "V7");

// Secondary dominant detection
let d_major = Chord::new(Pitch::from(D), Quality::Major, Number::Triad);
let sd = analysis::secondary_dominant(Pitch::from(C), Mode::Ionian, &d_major)
    .ok_or("D major should be recognized as V/V in C Ionian")?;
assert_eq!(sd.label, "V/V");

// Pivot chords between C major and G major
let pivots = harmony::pivot_chords(
    Pitch::from(C), Mode::Ionian,
    Pitch::from(G), Mode::Ionian,
);
// G major is V in C, I in G; C major is I in C, IV in G; etc.
Ok(())
}
