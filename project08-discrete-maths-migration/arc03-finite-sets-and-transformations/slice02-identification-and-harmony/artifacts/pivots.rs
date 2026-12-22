//! Compare all ordered tonic/mode pairs using an independent bit-mask join.
use music_comp_mt::{
    analysis::roman_numeral,
    chord::Chord,
    harmony::{diatonic_triads, pivot_chords, PivotChord},
    note::Pitch,
    scale::Mode::*,
};
use std::io::{self, BufWriter, Write};

fn mask(chord: &Chord) -> u16 {
    chord
        .pitch_classes_in_chord_order()
        .into_iter()
        .fold(0, |set, pc| set | (1 << pc))
}
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut contexts = vec![];
    for root in 0..12 {
        let tonic = Pitch::from_u8(root);
        for mode in [
            Ionian,
            Dorian,
            Phrygian,
            Lydian,
            Mixolydian,
            Aeolian,
            Locrian,
            HarmonicMinor,
            MelodicMinor,
            PentatonicMajor,
            PentatonicMinor,
            Blues,
            Chromatic,
            WholeTone,
        ] {
            let chords = diatonic_triads(tonic, mode)
                .into_iter()
                .map(|dc| (mask(&dc.chord), dc.chord))
                .collect::<Vec<_>>();
            contexts.push((tonic, mode, chords));
        }
    }
    assert_eq!(contexts.len(), 168);
    for (a, am, left) in &contexts {
        for (b, bm, right) in &contexts {
            let mut expected = Vec::new();
            for (x, chord) in left {
                for (y, other) in right {
                    if x == y {
                        if let (Some(roman_in_a), Some(roman_in_b)) =
                            (roman_numeral(*a, *am, chord), roman_numeral(*b, *bm, other))
                        {
                            expected.push(PivotChord {
                                chord: chord.clone(),
                                roman_in_a,
                                roman_in_b,
                            });
                        }
                    }
                }
            }
            let found = pivot_chords(*a, *am, *b, *bm);
            assert_eq!(found, expected);
            writeln!(out, "{a:?} {am:?} {b:?} {bm:?} {found:?}")?;
        }
    }
    Ok(())
}
