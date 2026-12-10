use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::interval::Interval;
use music_comp_mt::neo_riemannian::{NROperation, transform};
use music_comp_mt::note::{Note, NoteLetter, Notes, Pitch, parse_midi_pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use music_comp_mt::{analysis, harmony};
fn p(letter: NoteLetter, accidental: i8) -> Pitch {
    Pitch::new(letter, accidental)
}
fn show(label: &str, notes: &[Note]) {
    println!(
        "{label}: {:?}",
        notes
            .iter()
            .map(|n| (
                format!("{}{}", n.pitch, n.octave),
                n.pitch.as_u8(),
                n.absolute_semitones()
            ))
            .collect::<Vec<_>>()
    );
}
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::*;
    let (c, b, cb, f) = (p(C, 0), p(B, 0), p(C, -1), p(F, 0));
    let (cb4, b3, b4) = (Note::new(cb, 4), Note::new(b, 3), Note::new(b, 4));
    println!(
        "Cb4 == B3: {}; enharmonic pitches: {}",
        cb4 == b3,
        cb.is_enharmonic_to(&b)
    );
    show("spelling/PC/signed sound", &[cb4, b3, b4]);
    println!(
        "F -> B {:?}; F -> Cb {:?}",
        Interval::between(&f, &b)?,
        Interval::between(&f, &cb)?
    );
    println!(
        "unsupported written interval C -> C##: {:?}",
        Interval::between(&c, &p(C, 2))
    );
    let mut chord = Chord::with_inversion(c, Quality::Major, Number::Triad, 1);
    println!(
        "first inversion recipe {:?}; ordered PCs {:?}",
        chord.intervals(),
        chord.pitch_classes_in_chord_order()
    );
    show("C major first inversion", &chord.notes()?);
    let scale = Scale::new(
        ScaleType::Diatonic,
        p(C, 1),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    println!(
        "C# Ionian ordered PCs {:?}",
        scale.pitch_classes_in_traversal_order()
    );
    show("C# Ionian", &scale.notes()?);
    let mut high_scale = scale.clone();
    high_scale.set_octave(255);
    println!("unrepresentable scale notes: {:?}", high_scale.notes());
    for candidate in Chord::identify(&[p(E, 0), p(G, 0), c]) {
        println!(
            "identify E G C: root={} quality={:?} number={:?} inversion={}",
            candidate.root(),
            candidate.quality(),
            candidate.number(),
            candidate.inversion()
        );
    }
    let names = Chord::from_string("C, E, G")?;
    println!(
        "from names: root={} quality={:?} inversion={}",
        names.root(),
        names.quality(),
        names.inversion()
    );
    println!(
        "ordered recognizer E G C: {:?}",
        Chord::from_string("E G C")
    );
    println!(
        "unseparated commas C,E,G: {:?}",
        Chord::from_string("C,E,G")
    );
    println!(
        "invalid notation H minor: {:?}",
        Chord::from_regex("H minor")
    );
    println!(
        "incompatible scale: {:?}",
        Scale::new(
            ScaleType::Diatonic,
            c,
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending
        )
    );
    chord.set_octave(255);
    println!("unrepresentable chord notes: {:?}", chord.notes());
    println!(
        "MIDI parser invalid: {:?}; below boundary: {:?}",
        parse_midi_pitch("H4"),
        parse_midi_pitch("Cb-1")
    );
    for triad in harmony::diatonic_triads(c, Mode::Ionian) {
        println!("diatonic triad: {:?}", triad);
    }
    let major = Chord::new(c, Quality::Major, Number::Triad);
    let minor = Chord::new(c, Quality::Minor, Number::Triad);
    println!(
        "C minor in C Ionian: {:?}; tones={:?}",
        analysis::roman_numeral(c, Mode::Ionian, &minor),
        minor.pitch_classes_in_chord_order()
    );
    let d_major = Chord::new(p(D, 0), Quality::Major, Number::Triad);
    println!(
        "D major in C Ionian: {:?}",
        analysis::secondary_dominant(c, Mode::Ionian, &d_major)
    );
    println!(
        "non-diatonic root Roman: {:?}; minor secondary: {:?}",
        analysis::roman_numeral(
            c,
            Mode::Ionian,
            &Chord::new(p(C, 1), Quality::Major, Number::Triad)
        ),
        analysis::secondary_dominant(c, Mode::Ionian, &minor)
    );
    for op in [NROperation::P, NROperation::R, NROperation::L] {
        let result = transform(&major, op)?;
        println!(
            "{op:?}: {} {:?} {:?}",
            result.root(),
            result.quality(),
            result.pitch_classes_in_chord_order()
        );
        show("registered", &result.notes()?);
    }
    println!(
        "P on seventh: {:?}",
        transform(
            &Chord::new(c, Quality::Major, Number::Seventh),
            NROperation::P
        )
    );
    Ok(())
}
