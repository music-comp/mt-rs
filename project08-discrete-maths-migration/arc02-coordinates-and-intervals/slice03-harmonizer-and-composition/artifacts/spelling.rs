//! Exact written output including extensions, compound offsets and error payloads.
use music_comp_mt::{
    chord::{Chord, Number::*, Quality::*},
    note::{NoteLetter, Notes, Pitch},
    scale::{Direction::*, Mode::*, Scale, ScaleType},
};
use std::io::{self, BufWriter, Write};
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut counts = [0; 2];
    for l in 0..7 {
        for acc in [-128, -2, -1, 0, 1, 2, 127] {
            let root = Pitch::new(NoteLetter::from_index(l), acc);
            for octave in [0, 4, 255] {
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
                    for dir in [Ascending, Descending] {
                        let scale =
                            Scale::new(ScaleType::from_mode(mode), root, octave, Some(mode), dir)
                                .unwrap();
                        let ns = scale.notes();
                        if let Ok(notes) = &ns {
                            assert_eq!(notes.len(), scale.intervals().len() + 1);
                            let first = notes.first().unwrap().absolute_semitones();
                            let last = notes.last().unwrap().absolute_semitones();
                            assert_eq!(
                                last - first,
                                if matches!(dir, Ascending) { 12 } else { -12 }
                            );
                        }
                        writeln!(
                            out,
                            "{root:?} {octave} {mode:?} {dir:?} {ns:?} {:?}",
                            scale.absolute_intervals()
                        )?;
                        counts[0] += 1;
                    }
                }
                for q in [
                    Major,
                    Minor,
                    Diminished,
                    Augmented,
                    HalfDiminished,
                    Dominant,
                    Suspended2,
                    Suspended4,
                ] {
                    for num in [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth] {
                        let mut c = Chord::new(root, q, num);
                        c.set_octave(octave);
                        for inversion in 0..=c.intervals().len() {
                            c.set_inversion(inversion as u8);
                            let notes = c.notes();
                            if let Ok(ns) = &notes {
                                assert_eq!(ns.len(), c.intervals().len() + 1);
                                assert!(
                                    ns.windows(2)
                                        .all(|w| w[0].absolute_semitones()
                                            < w[1].absolute_semitones())
                                );
                            }
                            writeln!(
                                out,
                                "{root:?} {octave} {q:?} {num:?} {inversion} {notes:?} {:?}",
                                c.pitch_classes_in_chord_order()
                            )?;
                            counts[1] += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!("Scales and chords: {counts:?}");
    out.flush()
}
