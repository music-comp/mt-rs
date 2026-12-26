use crate::note::transpose_pitch_class;
use crate::quartal::{quartal_inversion_cycle, quartal_root};
use crate::quintal::{inversion_cycle, quintal_root, BaseSpace, VoicedChord};
use music_comp_discrete_maths::choice::IncidenceIndex;

use super::{DualityScope, HarmonizeError};

// Keep the canonical base positions, including distinct recipes with equal
// pitch-class membership. Build once for the entire melody.
pub(crate) struct CandidateIndex<'a> {
    space: &'a BaseSpace,
    by_pitch_class: IncidenceIndex<u8>,
}

impl<'a> CandidateIndex<'a> {
    pub(crate) fn new(space: &'a BaseSpace) -> Self {
        let index = Self {
            space,
            by_pitch_class: IncidenceIndex::new(space.chords().iter().map(|c| c.pcs())),
        };
        debug_assert_eq!(index.by_pitch_class.row_count(), space.len());
        index
    }
}

// Project a validated MIDI coordinate from canonical pitch-class zero.
// Physical voice shifts remain signed and are checked separately.
fn midi_pitch_class(midi: u8) -> u8 {
    transpose_pitch_class(0, i64::from(midi))
}

/// Enumerate all candidate VoicedChords for a given target top MIDI pitch.
///
/// For each PcChord in the base space that contains `target_top_midi % 12`,
/// finds the selected inversion whose top voice has that PC and shifts it to
/// the exact target MIDI pitch. Candidates come from quintal and/or quartal
/// cycles depending on `duality`. A selected recipe with no finite MIDI
/// placement is skipped; checked root, cycle, mismatch, and carrier errors
/// remain recoverable errors.
pub(crate) fn candidates_for_top(
    target_top_midi: u8,
    duality: DualityScope,
    index: &CandidateIndex<'_>,
    position: usize,
) -> Result<Vec<VoicedChord>, HarmonizeError> {
    if target_top_midi > 127 {
        return Err(HarmonizeError::TargetMidiOutOfRange {
            position,
            target_midi: i16::from(target_top_midi),
        });
    }

    // Build roots at scientific octave 3 so the full inversion cycle stays
    // in valid MIDI range. For a safe root r, T1^4(r) is cumulatively r + [12; 4]; this is
    // distinct from the nonuniform U3 -> U4 transition. The first three steps
    // have aggregate L1 movement 36, not a 36-semitone shift of each voice.
    // The C3 bottom (MIDI 48) gives headroom in both directions. The
    // shift_to_top call afterward moves each candidate to the actual target.
    const BASE_OCTAVE: i8 = 3;

    let target_pc = midi_pitch_class(target_top_midi);
    let mut candidates = Vec::new();

    for &source in index.by_pitch_class.positions(&target_pc) {
        let pc_chord = &index.space.chords()[source];

        if matches!(duality, DualityScope::QuintalOnly | DualityScope::Both) {
            let q_root = quintal_root(pc_chord, BASE_OCTAVE)
                .map_err(|source| HarmonizeError::QuintalOperation { position, source })?;
            for inv in inversion_cycle(&q_root)
                .map_err(|source| HarmonizeError::QuintalOperation { position, source })?
            {
                if midi_pitch_class(inv.pitches()[3]) == target_pc {
                    if let Some(candidate) = shift_to_top(&inv, target_top_midi, position)? {
                        candidates.push(candidate);
                    }
                    break;
                }
            }
        }

        if matches!(duality, DualityScope::QuartalOnly | DualityScope::Both) {
            let qv_root = quartal_root(pc_chord, BASE_OCTAVE)
                .map_err(|source| HarmonizeError::QuartalOperation { position, source })?;
            for inv in quartal_inversion_cycle(&qv_root)
                .map_err(|source| HarmonizeError::QuartalOperation { position, source })?
            {
                if midi_pitch_class(inv.pitches()[3]) == target_pc {
                    if let Some(candidate) =
                        shift_to_top(inv.as_voiced(), target_top_midi, position)?
                    {
                        candidates.push(candidate);
                    }
                    break;
                }
            }
        }
    }

    Ok(candidates)
}

/// Shift a VoicedChord vertically so `pitches[3] == target_midi`.
///
/// Invalid targets or top-PC mismatches are errors. A valid matching target
/// whose translated chord leaves `0..=127` is an expected absent placement.
pub(crate) fn shift_to_top(
    chord: &VoicedChord,
    target_midi: u8,
    position: usize,
) -> Result<Option<VoicedChord>, HarmonizeError> {
    if target_midi > 127 {
        return Err(HarmonizeError::TargetMidiOutOfRange {
            position,
            target_midi: i16::from(target_midi),
        });
    }

    let pitches = chord.pitches();
    let actual_top_pitch_class = midi_pitch_class(pitches[3]);
    if midi_pitch_class(target_midi) != actual_top_pitch_class {
        return Err(HarmonizeError::CandidatePitchClassMismatch {
            position,
            target_midi,
            actual_top_pitch_class,
        });
    }

    let shifted = match music_comp_discrete_maths::geometry::align(
        pitches.map(i64::from),
        3,
        i64::from(target_midi),
        0..=127,
    ) {
        Ok(shifted) => shifted.map(|pitch| pitch as i16),
        Err(music_comp_discrete_maths::geometry::GeometryError::OutOfBounds { .. }) => {
            return Ok(None)
        }
        Err(error) => {
            return Err(HarmonizeError::QuintalOperation {
                position,
                source: crate::quintal::geometry_error(error),
            })
        }
    };

    VoicedChord::from_signed(shifted)
        .map(Some)
        .map_err(|source| HarmonizeError::QuintalOperation { position, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Direct scan of the historical base-space order, independent of the index.
    fn scan_candidates(
        target: u8,
        scope: DualityScope,
        space: &BaseSpace,
        position: usize,
    ) -> Result<Vec<VoicedChord>, HarmonizeError> {
        if target > 127 {
            return Err(HarmonizeError::TargetMidiOutOfRange {
                position,
                target_midi: i16::from(target),
            });
        }
        let pc = target % 12;
        let mut result = Vec::new();
        for chord in space
            .chords()
            .iter()
            .filter(|chord| chord.pcs().contains(&pc))
        {
            if matches!(scope, DualityScope::QuintalOnly | DualityScope::Both) {
                let root = quintal_root(chord, 3)
                    .map_err(|source| HarmonizeError::QuintalOperation { position, source })?;
                for inv in inversion_cycle(&root)
                    .map_err(|source| HarmonizeError::QuintalOperation { position, source })?
                {
                    if inv.pitches()[3] % 12 == pc {
                        if let Some(placed) = shift_to_top(&inv, target, position)? {
                            result.push(placed);
                        }
                        break;
                    }
                }
            }
            if matches!(scope, DualityScope::QuartalOnly | DualityScope::Both) {
                let root = quartal_root(chord, 3)
                    .map_err(|source| HarmonizeError::QuartalOperation { position, source })?;
                for inv in quartal_inversion_cycle(&root)
                    .map_err(|source| HarmonizeError::QuartalOperation { position, source })?
                {
                    if inv.pitches()[3] % 12 == pc {
                        if let Some(placed) = shift_to_top(inv.as_voiced(), target, position)? {
                            result.push(placed);
                        }
                        break;
                    }
                }
            }
        }
        Ok(result)
    }

    #[test]
    fn indexed_candidates_match_complete_direct_scan() {
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        for scope in [
            DualityScope::QuintalOnly,
            DualityScope::QuartalOnly,
            DualityScope::Both,
        ] {
            for target in 0..=127 {
                let actual = candidates_for_top(target, scope, &index, 7).unwrap();
                let expected = scan_candidates(target, scope, &space, 7).unwrap();
                assert_eq!(
                    actual.iter().map(VoicedChord::pitches).collect::<Vec<_>>(),
                    expected
                        .iter()
                        .map(VoicedChord::pitches)
                        .collect::<Vec<_>>(),
                    "target {target}"
                );
            }
            for target in 128..=u8::MAX {
                for result in [
                    candidates_for_top(target, scope, &index, 7),
                    scan_candidates(target, scope, &space, 7),
                ] {
                    assert!(
                        matches!(result, Err(HarmonizeError::TargetMidiOutOfRange { position: 7, target_midi }) if target_midi == i16::from(target))
                    );
                }
            }
        }
    }

    #[test]
    fn harmonization_contract_test_shift_identity() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 69, 0).unwrap().unwrap();
        eprintln!(
            "identity: input={:?}, target=69, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), c.pitches());
    }

    #[test]
    fn harmonization_contract_test_shift_octave_up() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 81, 0).unwrap().unwrap();
        eprintln!(
            "octave_up: input={:?}, target=81, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), [60, 67, 74, 81]);
    }

    #[test]
    fn harmonization_contract_test_shift_octave_down() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 57, 0).unwrap().unwrap();
        eprintln!(
            "octave_down: input={:?}, target=57, output={:?}",
            c.pitches(),
            result.pitches()
        );
        assert_eq!(result.pitches(), [36, 43, 50, 57]);
    }

    #[test]
    fn harmonization_contract_test_shift_underflow() {
        // Chord with bottom at 48; shift down so bottom would go below zero.
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let result = shift_to_top(&c, 9, 3);
        eprintln!(
            "underflow: input={:?}, target=9, result={:?}",
            c.pitches(),
            result
        );
        assert_eq!(result.unwrap(), None);
    }

    #[test]
    fn harmonization_contract_test_midi_target_117_is_valid_upper_register() {
        // MIDI 117 is a valid upper-register target for this chord.
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        assert_eq!(
            shift_to_top(&c, 117, 0).unwrap().unwrap().pitches(),
            [96, 103, 110, 117]
        );
    }

    #[test]
    fn harmonization_contract_test_shift_target_above_midi_range_is_rejected() {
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
    fn harmonization_contract_test_shift_result_is_ascending() {
        let c = VoicedChord::new([36, 43, 50, 57]).unwrap();
        let result = shift_to_top(&c, 69, 0).unwrap().unwrap();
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
    fn harmonization_contract_shift_rejects_top_pitch_class_mismatch() {
        let chord = VoicedChord::new([48, 55, 62, 68]).unwrap();
        assert!(matches!(
            shift_to_top(&chord, 69, 3),
            Err(HarmonizeError::CandidatePitchClassMismatch {
                position: 3,
                target_midi: 69,
                actual_top_pitch_class: 8
            })
        ));
    }

    #[test]
    fn harmonization_contract_shift_allows_valid_high_target_when_all_voices_fit() {
        let chord = VoicedChord::new([46, 53, 60, 67]).unwrap();
        assert_eq!(
            shift_to_top(&chord, 127, 0).unwrap().unwrap().pitches(),
            [106, 113, 120, 127]
        );
    }

    #[test]
    fn harmonization_contract_test_quintal_only_76_candidates() {
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &index, 0).unwrap();
        assert_eq!(candidates.len(), 76);
        for c in &candidates {
            assert_eq!(c.pitches()[3], 60);
        }
    }

    #[test]
    fn harmonization_contract_test_quartal_only_76_candidates() {
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        let candidates = candidates_for_top(60, DualityScope::QuartalOnly, &index, 0).unwrap();
        assert_eq!(candidates.len(), 76);
        for c in &candidates {
            assert_eq!(c.pitches()[3], 60);
        }
    }

    #[test]
    fn harmonization_contract_test_both_152_distinct() {
        use std::collections::BTreeSet;
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        let candidates = candidates_for_top(60, DualityScope::Both, &index, 0).unwrap();
        assert_eq!(candidates.len(), 152);
        let unique: BTreeSet<_> = candidates.iter().map(|c| c.pitches()).collect();
        assert_eq!(unique.len(), 152);
    }

    #[test]
    fn harmonization_contract_test_specific_chord_cgda() {
        use std::collections::BTreeSet;
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &index, 0).unwrap();
        let cgda = candidates
            .iter()
            .find(|c| {
                let pcs: BTreeSet<u8> = c.pitches().iter().map(|&p| p % 12).collect();
                pcs == [0, 2, 7, 9].iter().copied().collect()
            })
            .expect("CGDA must be in quintal candidates for top=60");
        assert_eq!(cgda.pitches()[3], 60);
    }

    #[test]
    fn harmonization_contract_low_target_layer_filters_only_finite_placement() {
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        let quintal = candidates_for_top(14, DualityScope::QuintalOnly, &index, 0).unwrap();
        let quartal = candidates_for_top(14, DualityScope::QuartalOnly, &index, 0).unwrap();
        let both = candidates_for_top(14, DualityScope::Both, &index, 0).unwrap();
        assert!(quintal.is_empty());
        assert_eq!(quartal.len(), 31);
        assert_eq!(quartal[0].pitches(), [0, 4, 6, 14]);
        assert_eq!(both.len(), 31);
        assert_eq!(both[0].pitches(), [0, 4, 6, 14]);
    }

    #[test]
    fn projection_and_signed_placement_match_integer_oracle() {
        // A quintal and a quartal example, including a valid sounding MIDI zero.
        for pitches in [
            [48, 55, 62, 69],
            [0, 4, 6, 14],
            [0, 4, 7, 12],
            [0, 4, 7, 19],
        ] {
            let chord = VoicedChord::new(pitches).unwrap();
            for target in 0..=127_u8 {
                assert_eq!(midi_pitch_class(target), target % 12);
                let actual_pc = pitches[3] % 12;
                let result = shift_to_top(&chord, target, 7);
                if target % 12 != actual_pc {
                    assert!(
                        matches!(result, Err(HarmonizeError::CandidatePitchClassMismatch {
                        position: 7, target_midi, actual_top_pitch_class
                    }) if target_midi == target && actual_top_pitch_class == actual_pc)
                    );
                } else {
                    let delta = i16::from(target) - i16::from(pitches[3]);
                    let shifted = pitches.map(|p| i16::from(p) + delta);
                    let expected = if shifted.iter().all(|p| (0..=127).contains(p)) {
                        Some(shifted.map(|p| p as u8))
                    } else {
                        None
                    };
                    assert_eq!(result.unwrap().map(|c| c.pitches()), expected);
                }
            }
        }
        let chord = VoicedChord::new([0, 4, 7, 12]).unwrap();
        assert_eq!(
            shift_to_top(&chord, 12, 0).unwrap().unwrap().pitches(),
            [0, 4, 7, 12]
        );
        let high = VoicedChord::new([0, 4, 7, 19]).unwrap();
        assert_eq!(
            shift_to_top(&high, 127, 0).unwrap().unwrap().pitches(),
            [108, 112, 115, 127]
        );
    }

    #[test]
    fn invalid_targets_precede_projection_and_placement() {
        let chord = VoicedChord::new([0, 4, 6, 14]).unwrap();
        let space = BaseSpace::new();
        let index = CandidateIndex::new(&space);
        for target in 128..=u8::MAX {
            for result in [
                shift_to_top(&chord, target, 9).map(|_| ()),
                candidates_for_top(target, DualityScope::Both, &index, 9).map(|_| ()),
            ] {
                assert!(matches!(result, Err(HarmonizeError::TargetMidiOutOfRange {
                    position: 9, target_midi
                }) if target_midi == i16::from(target)));
            }
        }
    }

    #[test]
    fn public_melody_forms_preserve_ranked_motion() {
        use crate::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
        for duality in [
            DualityScope::QuintalOnly,
            DualityScope::QuartalOnly,
            DualityScope::Both,
        ] {
            let options = HarmonizeOptions {
                top_voice_offset: 0,
                melody_octave: 4,
                duality,
                k: 4,
            };
            let midi =
                harmonize_melody(MelodyInput::Pitches(vec![60, 64, 67]), options.clone()).unwrap();
            let pcs = harmonize_melody(MelodyInput::PitchClasses(vec![0, 4, 7]), options.clone())
                .unwrap();
            let rows = |paths: &[crate::harmonize::Harmonization]| {
                paths
                    .iter()
                    .map(|path| {
                        (
                            path.total_movement(),
                            path.chords()
                                .iter()
                                .map(|c| c.pitches())
                                .collect::<Vec<_>>(),
                        )
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(rows(&midi), rows(&pcs));
            assert_eq!(midi.len(), 4);
            assert!(midi
                .windows(2)
                .all(|pair| pair[0].total_movement() <= pair[1].total_movement()));
            for path in &midi {
                assert_eq!(
                    path.chords()
                        .iter()
                        .map(|c| c.pitches()[3])
                        .collect::<Vec<_>>(),
                    [60, 64, 67]
                );
                let motion: u64 = path
                    .chords()
                    .windows(2)
                    .map(|pair| {
                        crate::voice_leading::min_voiced_chord_l1(&pair[0], &pair[1]) as u64
                    })
                    .sum();
                assert_eq!(path.total_movement(), motion);
            }
            let none = harmonize_melody(
                MelodyInput::Pitches(vec![60]),
                HarmonizeOptions { k: 0, ..options },
            )
            .unwrap();
            assert!(none.is_empty());
        }
    }
}
