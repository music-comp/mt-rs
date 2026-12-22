//! Deterministic public observations for comparison across the migration.
use music_comp_mt::{
    chord::Chord,
    figured_bass::{realize, Figure},
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    interval::Interval,
    note::{KeySignature, Note, NoteLetter, Pitch},
    scale::{Direction, Mode, Scale, ScaleType},
};
use std::io::{self, BufWriter, Write};
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    use Mode::*;
    let modes = [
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
    ];
    for letter in 0..7 {
        for acc in i8::MIN..=i8::MAX {
            let p = Pitch::new(NoteLetter::from_index(letter), acc);
            let offset = [0, 2, 4, 5, 7, 9, 11][letter as usize] + i32::from(acc);
            assert_eq!(i32::from(p.as_u8()), offset.rem_euclid(12));
            for octave in 0..=255 {
                let sound = Note::new(p, octave).absolute_semitones();
                assert_eq!(i32::from(sound), 12 * (i32::from(octave) + 1) + offset);
            }
        }
    }
    for count in 0..=255 {
        let i = Interval {
            semitone_count: count,
            ..Interval::default()
        };
        let expected = if count == 12 {
            12
        } else {
            (-i32::from(count)).rem_euclid(12) as u8
        };
        assert_eq!(i.invert().unwrap().semitone_count, expected);
        writeln!(out, "{count} {:?} {:?}", i.simple(), i.invert())?;
        for pc in 0..12 {
            let p = Pitch::from_u8(pc);
            let up = p.transpose_up(&i);
            let down = p.transpose_down(&i);
            assert_eq!(
                i32::from(up.as_u8()),
                (i32::from(pc) + i32::from(count)) % 12
            );
            assert_eq!(
                i32::from(down.as_u8()),
                (i32::from(pc) - i32::from(count)).rem_euclid(12)
            );
            assert_eq!(up, Pitch::from_interval(p, i));
            assert_eq!(down, Pitch::from_interval_down(p, i));
            let octave = [0, 1, 4, 255][usize::from(count % 4)];
            let n = Note::new(p, octave);
            writeln!(
                out,
                "{pc} {up:?} {down:?} {:?} {:?}",
                i.second_note_from(n.clone()),
                i.second_note_down_from(n)
            )?;
        }
    }
    for letter in 0..7 {
        for acc in -2..=2 {
            let p = Pitch::new(NoteLetter::from_index(letter), acc);
            for second in 0..7 {
                for delta in -2..=2 {
                    let q = Pitch::new(NoteLetter::from_index(second), delta);
                    writeln!(out, "{p:?} {q:?} {:?}", Interval::between(&p, &q))?;
                }
            }
            for mode in modes {
                let key = KeySignature::new_with_mode(p, Some(mode));
                let names: Vec<_> = (0..12)
                    .map(|n| key.get_preferred_spelling(Pitch::from_u8(n)))
                    .collect();
                writeln!(out, "{mode:?} {names:?}")?;
                for dir in [Direction::Ascending, Direction::Descending] {
                    let s = Scale::new(ScaleType::from_mode(mode), p, 4, Some(mode), dir);
                    writeln!(out, "{:?}", s.map(|v| v.pitch_classes_in_traversal_order()))?;
                }
            }
            for n in [0, 1, 2, 3, 7, 8, 14, 15, 127, 255] {
                for octave in [0, 4, 255] {
                    let result = realize(
                        &[Note::new(p, octave)],
                        &[vec![Figure {
                            interval: n,
                            accidental: 0,
                        }]],
                        p,
                        Ionian,
                    );
                    writeln!(out, "{result:?}")?;
                }
            }
        }
    }
    for a in 0..12 {
        for b in 0..12 {
            for c in 0..12 {
                writeln!(out, "{:?}", Chord::identify(&[a, b, c].map(Pitch::from_u8)))?;
            }
        }
    }
    for duality in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        for value in 0..=255 {
            let options = HarmonizeOptions {
                duality,
                k: 3,
                top_voice_offset: 0,
                ..Default::default()
            };
            let h = harmonize_melody(MelodyInput::Pitches(vec![value]), options);
            writeln!(out, "{duality:?} {value} {h:?}")?;
        }
    }
    out.flush()
}
