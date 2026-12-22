//! Compare written staff relationships and ranked musical placements.
use music_comp_mt::{
    counterpoint::check_first_species,
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    note::{Note, NoteLetter, Pitch},
};
use std::io::{self, BufWriter, Write};
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut staff = 0;
    for from in 0..7 {
        for to in 0..7 {
            for acc in [-128, -1, 0, 1, 127] {
                for other in [-128, -1, 0, 1, 127] {
                    for (first, second) in [(0, 255), (255, 0), (3, 4), (4, 3), (4, 4)] {
                        let a = Note::new(Pitch::new(NoteLetter::from_index(from), acc), first);
                        let b = Note::new(Pitch::new(NoteLetter::from_index(to), other), second);
                        let result = check_first_species(&[a], &[b]).unwrap();
                        writeln!(out, "{result:?}")?;
                        staff += 1;
                    }
                }
            }
        }
    }
    assert_eq!(staff, 6125);
    for duality in [
        DualityScope::Both,
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
    ] {
        for k in [0, 1, 5] {
            let opts = HarmonizeOptions {
                duality,
                k,
                melody_octave: 4,
                top_voice_offset: 0,
            };
            for pcs in [
                vec![0, 4, 7],
                vec![4, 11, 0, 7],
                vec![0, 0, 0],
                vec![11, 0, 11],
            ] {
                let pitches: Vec<u8> = pcs.iter().map(|p| p + 60).collect();
                let a = harmonize_melody(MelodyInput::PitchClasses(pcs), opts.clone()).unwrap();
                let b =
                    harmonize_melody(MelodyInput::Pitches(pitches.clone()), opts.clone()).unwrap();
                assert_eq!(a, b);
                assert_eq!(a.len(), k);
                assert!(a
                    .windows(2)
                    .all(|w| w[0].total_movement() <= w[1].total_movement()));
                for h in &a {
                    let chords = h.chords();
                    assert_eq!(
                        chords.iter().map(|v| v.pitches()[3]).collect::<Vec<_>>(),
                        pitches
                    );
                    let costs: Vec<u32> = chords
                        .windows(2)
                        .map(|w| {
                            w[0].pitches()
                                .iter()
                                .zip(w[1].pitches().iter())
                                .map(|(x, y)| u32::from(x.abs_diff(*y)))
                                .sum()
                        })
                        .collect();
                    assert_eq!(h.per_step_movements(), costs);
                    assert_eq!(
                        h.total_movement(),
                        costs.iter().copied().map(u64::from).sum::<u64>()
                    );
                }
                writeln!(out, "{duality:?} {k} {a:?}")?;
            }
        }
    }
    out.flush()
}
