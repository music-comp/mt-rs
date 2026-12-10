use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::interval::Interval;
use music_comp_mt::neo_riemannian::{transform, NROperation};
use music_comp_mt::note::{parse_midi_pitch, Note, NoteLetter::*, Notes, Pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use music_comp_mt::{analysis, harmony};
type Error = Box<dyn std::error::Error + Send + Sync>;
fn show(label: &str, notes: &[Note]) {
    println!(
        "{label}: {:?}",
        notes
            .iter()
            .map(|n| (n.pitch.to_string(), n.octave, n.absolute_semitones()))
            .collect::<Vec<_>>()
    );
}
fn main() -> Result<(), Error> {
    let c = Pitch::new(C, 0);
    let cb = Note::new(Pitch::new(C, -1), 4);
    let b3 = Note::new(Pitch::new(B, 0), 3);
    let b4 = Note::new(Pitch::new(B, 0), 4);
    show(
        "Cb4 B3 B4 (spelling, octave, signed sound)",
        &[cb.clone(), b3.clone(), b4],
    );
    println!(
        "Cb4==B3 structurally: {}; equal sound: {}",
        cb == b3,
        cb.absolute_semitones() == b3.absolute_semitones()
    );
    for to in [Pitch::new(B, 0), cb.pitch] {
        println!(
            "F -> {to}: {:?}",
            Interval::between(&Pitch::new(F, 0), &to)?
        );
    }
    let inv = Chord::with_inversion(c, Quality::Major, Number::Triad, 1);
    println!(
        "first inversion recipe={:?} ordered PCs={:?}",
        inv.intervals(),
        inv.pitch_classes_in_chord_order()
    );
    show("first inversion C major", &inv.notes()?);
    let cs = Scale::new(
        ScaleType::Diatonic,
        Pitch::new(C, 1),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    println!(
        "C# Ionian ordered PCs={:?}",
        cs.pitch_classes_in_traversal_order()
    );
    show("C# Ionian", &cs.notes()?);
    println!(
        "identify E G C: {:?}",
        Chord::identify(&[Pitch::new(E, 0), Pitch::new(G, 0), c])
    );
    let names = Chord::from_string("C, E, G")?;
    println!("from names: {names:?}");
    show("names realized", &names.notes()?);
    let ds = Chord::new(Pitch::new(D, 1), Quality::Major, Number::Triad);
    let ds_notes = ds.notes()?;
    println!("D# major PCs={:?}", ds.pitch_classes_in_chord_order());
    show("D# major actual tones", &ds_notes);
    println!(
        "D# -> returned G written interval={:?}",
        Interval::between(&ds_notes[0].pitch, &ds_notes[1].pitch)?
    );
    println!(
        "D# -> theoretical F## written interval={:?}",
        Interval::between(&Pitch::new(D, 1), &Pitch::new(F, 2))?
    );
    println!(
        "C Ionian diatonic triads={:?}",
        harmony::diatonic_triads(c, Mode::Ionian)
    );
    let cm = Chord::new(c, Quality::Minor, Number::Triad);
    println!(
        "C minor in C Ionian roman={:?}; chord PCs={:?}",
        analysis::roman_numeral(c, Mode::Ionian, &cm),
        cm.pitch_classes_in_chord_order()
    );
    let dm = Chord::new(Pitch::new(D, 0), Quality::Major, Number::Triad);
    println!(
        "D major in C Ionian={:?}",
        analysis::secondary_dominant(c, Mode::Ionian, &dm)
    );
    let major = Chord::new(c, Quality::Major, Number::Triad);
    for op in [NROperation::P, NROperation::R, NROperation::L] {
        let result = transform(&major, op)?;
        println!("{op:?}: {result:?}");
        show("transformed", &result.notes()?);
    }
    // Expected failures remain visible and are required to actually fail.
    println!(
        "bad MIDI H4={:?}; Cb-1={:?}",
        parse_midi_pitch("H4").unwrap_err(),
        parse_midi_pitch("Cb-1").unwrap_err()
    );
    println!(
        "unsupported written interval C -> D####={:?}",
        Interval::between(&c, &Pitch::new(D, 4)).unwrap_err()
    );
    println!(
        "ordered names E G C={:?}",
        Chord::from_string("E G C").unwrap_err()
    );
    println!(
        "unseparated commas={:?}",
        Chord::from_string("C,E,G").unwrap_err()
    );
    println!(
        "bad scale pattern={:?}",
        Scale::new(
            ScaleType::Diatonic,
            c,
            4,
            Some(Mode::PentatonicMajor),
            Direction::Ascending
        )
        .unwrap_err()
    );
    let mut high = major.clone();
    high.set_octave(255);
    high.set_inversion(1);
    println!("unrepresentable notes={:?}", high.notes().unwrap_err());
    let mut high_scale = cs.clone();
    high_scale.set_octave(255);
    println!(
        "unrepresentable scale notes={:?}",
        high_scale.notes().unwrap_err()
    );
    println!(
        "P on major seventh={:?}",
        transform(
            &Chord::new(c, Quality::Major, Number::Seventh),
            NROperation::P
        )
        .unwrap_err()
    );
    println!(
        "non-diatonic root roman={:?}",
        analysis::roman_numeral(c, Mode::Ionian, &ds)
    );
    println!(
        "C minor secondary relation={:?}",
        analysis::secondary_dominant(c, Mode::Ionian, &cm)
    );
    println!(
        "harmonic-minor helper collection={:?}",
        harmony::diatonic_triads(c, Mode::HarmonicMinor)
    );
    Ok(())
}
