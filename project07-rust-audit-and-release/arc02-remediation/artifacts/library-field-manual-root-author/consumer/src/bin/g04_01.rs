use music_comp_mt::{analysis, harmony};
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = Pitch::new(NoteLetter::C, 0);
    let diatonic = harmony::diatonic_triads(c, Mode::Ionian);
    assert_eq!(diatonic.len(), 7);
    assert_eq!(diatonic[4].root, Pitch::new(NoteLetter::G, 0));
    assert_eq!(diatonic[4].quality, Quality::Major);
    assert!(harmony::diatonic_triads(c, Mode::HarmonicMinor).is_empty());
    let c_minor = Chord::new(c, Quality::Minor, Number::Triad);
    assert_eq!(analysis::roman_numeral(c, Mode::Ionian, &c_minor)
        .ok_or("root degree missing")?.label, "i");
    assert!(c_minor.pitch_classes_in_chord_order().contains(&3)); // Eb is outside C Ionian.
    let d_major = Chord::new(Pitch::new(NoteLetter::D, 0), Quality::Major, Number::Triad);
    let secondary = analysis::secondary_dominant(c, Mode::Ionian, &d_major)
        .ok_or("secondary relation missing")?;
    assert_eq!((secondary.label.as_str(), secondary.target_degree), ("V/V", 5));
    Ok(())
}
