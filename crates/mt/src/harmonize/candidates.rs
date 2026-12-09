use crate::quartal::{quartal_inversion_cycle, quartal_root};
use crate::quintal::{inversion_cycle, quintal_root, BaseSpace, VoicedChord};

use super::{DualityScope, HarmonizeError};

/// Enumerate all candidate VoicedChords for a given target top MIDI pitch.
///
/// For each PcChord in the base space that contains `target_top_midi % 12`,
/// finds the inversion whose top voice has that PC and shifts it to the
/// exact target MIDI pitch. Candidates come from quintal and/or quartal
/// cycles depending on `duality`. If the first matching inversion cannot be
/// translated to the requested physical register, its range error is returned
/// immediately; the search does not skip it for a later candidate.
pub(crate) fn candidates_for_top(
    target_top_midi: u8,
    duality: DualityScope,
    space: &BaseSpace,
    position: usize,
) -> Result<Vec<VoicedChord>, HarmonizeError> {
    // Build roots at scientific octave 3 so the full inversion cycle stays
    // in valid MIDI range. For a safe root r, T1^4(r) is cumulatively r + [12; 4]; this is
    // distinct from the nonuniform U3 -> U4 transition. The first three steps
    // have aggregate L1 movement 36, not a 36-semitone shift of each voice.
    // The C3 bottom (MIDI 48) gives headroom in both directions. The
    // shift_to_top call afterward moves each candidate to the actual target.
    const BASE_OCTAVE: i8 = 3;

    let target_pc = target_top_midi % 12;
    let mut candidates = Vec::new();

    for pc_chord in space.chords() {
        if !pc_chord.pcs().contains(&target_pc) {
            continue;
        }

        if matches!(duality, DualityScope::QuintalOnly | DualityScope::Both) {
            let q_root = quintal_root(pc_chord, BASE_OCTAVE).map_err(|_| {
                HarmonizeError::TargetMidiOutOfRange {
                    position,
                    target_midi: i16::from(target_top_midi),
                }
            })?;
            for inv in
                inversion_cycle(&q_root).map_err(|_| HarmonizeError::TargetMidiOutOfRange {
                    position,
                    target_midi: i16::from(target_top_midi),
                })?
            {
                if inv.pitches()[3] % 12 == target_pc {
                    candidates.push(shift_to_top(&inv, target_top_midi, position)?);
                    break;
                }
            }
        }

        if matches!(duality, DualityScope::QuartalOnly | DualityScope::Both) {
            let qv_root = quartal_root(pc_chord, BASE_OCTAVE).map_err(|_| {
                HarmonizeError::TargetMidiOutOfRange {
                    position,
                    target_midi: i16::from(target_top_midi),
                }
            })?;
            for inv in quartal_inversion_cycle(&qv_root).map_err(|_| {
                HarmonizeError::TargetMidiOutOfRange {
                    position,
                    target_midi: i16::from(target_top_midi),
                }
            })? {
                if inv.pitches()[3] % 12 == target_pc {
                    candidates.push(shift_to_top(inv.as_voiced(), target_top_midi, position)?);
                    break;
                }
            }
        }
    }

    Ok(candidates)
}

/// Shift a VoicedChord vertically so `pitches[3] == target_midi`.
///
/// Precondition: `target_midi % 12 == chord.pitches[3] % 12` (same PC).
/// Returns `Err(TargetMidiOutOfRange)` if the target or any shifted voice is
/// outside MIDI range [0, 127].
pub(crate) fn shift_to_top(
    chord: &VoicedChord,
    target_midi: u8,
    position: usize,
) -> Result<VoicedChord, HarmonizeError> {
    let pitches = chord.pitches();
    let delta = i16::from(target_midi) - i16::from(pitches[3]);
    debug_assert!(delta % 12 == 0, "shift_to_top: PC mismatch");
    // Validate every shifted voice, including the requested top pitch: `u8`
    // can represent values above the MIDI range.
    let shifted = pitches.map(|pitch| i16::from(pitch) + delta);
    VoicedChord::from_signed(shifted).map_err(|_| HarmonizeError::TargetMidiOutOfRange {
        position,
        target_midi: i16::from(target_midi),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shift_identity() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 69, 0).unwrap();
        eprintln!(
            "identity: input={:?}, target=69, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), c.pitches());
    }

    #[test]
    fn test_shift_octave_up() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 81, 0).unwrap();
        eprintln!(
            "octave_up: input={:?}, target=81, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), [60, 67, 74, 81]);
    }

    #[test]
    fn test_shift_octave_down() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 57, 0).unwrap();
        eprintln!(
            "octave_down: input={:?}, target=57, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), [36, 43, 50, 57]);
    }

    #[test]
    fn test_shift_underflow() {
        // Chord with bottom at 48; shift down so bottom would go to -12
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        // target = 69 - 60 = 9 → delta = 9 - 69 = -60, bottom = 48 - 60 = -12
        let result = shift_to_top(&c, 9, 3);
        eprintln!(
            "underflow: input={:?}, target=9, result={:?}",
            c.pitches(),
            result
        );
        assert!(matches!(
            result,
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 3,
                target_midi: 9
            })
        ));
    }

    #[test]
    fn test_midi_target_117_is_valid_upper_register() {
        // MIDI 117 is a valid upper-register target for this chord.
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        assert!(shift_to_top(&c, 117, 0).is_ok());
    }

    #[test]
    fn test_shift_target_above_midi_range_is_rejected() {
        let c = VoicedChord::new([48, 55, 62, 68]).unwrap();
        assert!(matches!(
            shift_to_top(&c, 128, 3),
            Err(HarmonizeError::TargetMidiOutOfRange {
                position: 3,
                target_midi: 128
            })
        ));
    }

    #[test]
    fn test_shift_result_is_ascending() {
        let c = VoicedChord::new([36, 43, 50, 57]).unwrap();
        let result = shift_to_top(&c, 69, 0).unwrap();
        eprintln!(
            "ascending: input={:?}, target=69, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert!(result.pitches()[0] < result.pitches()[1]);
        assert!(result.pitches()[1] < result.pitches()[2]);
        assert!(result.pitches()[2] < result.pitches()[3]);
        assert_eq!(result.pitches()[3], 69);
    }

    #[test]
    fn test_quintal_only_76_candidates() {
        let space = BaseSpace::new();
        let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &space, 0).unwrap();
        assert_eq!(candidates.len(), 76);
        for c in &candidates {
            assert_eq!(c.pitches()[3], 60);
        }
    }

    #[test]
    fn test_quartal_only_76_candidates() {
        let space = BaseSpace::new();
        let candidates = candidates_for_top(60, DualityScope::QuartalOnly, &space, 0).unwrap();
        assert_eq!(candidates.len(), 76);
        for c in &candidates {
            assert_eq!(c.pitches()[3], 60);
        }
    }

    #[test]
    fn test_both_152_distinct() {
        use std::collections::BTreeSet;
        let space = BaseSpace::new();
        let candidates = candidates_for_top(60, DualityScope::Both, &space, 0).unwrap();
        assert_eq!(candidates.len(), 152);
        let unique: BTreeSet<_> = candidates.iter().map(|c| c.pitches()).collect();
        assert_eq!(unique.len(), 152);
    }

    #[test]
    fn test_specific_chord_cgda() {
        use std::collections::BTreeSet;
        let space = BaseSpace::new();
        let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &space, 0).unwrap();
        let cgda = candidates
            .iter()
            .find(|c| {
                let pcs: BTreeSet<u8> = c.pitches().iter().map(|&p| p % 12).collect();
                pcs == [0, 2, 7, 9].iter().copied().collect()
            })
            .expect("CGDA must be in quintal candidates for top=60");
        assert_eq!(cgda.pitches()[3], 60);
    }
}
