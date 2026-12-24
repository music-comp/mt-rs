extern crate music_comp_mt as theory;

use theory::note::{Note, Pitch};
use theory::quintal::{l1_distance, VoicedChord};
use theory::voice_leading::{min_voiced_chord_l1, minimal_movement};

fn note_from_midi(midi: u8) -> Note {
    assert!(
        (12..=127).contains(&midi),
        "scientific-octave Note fixture supports MIDI 12..=127"
    );
    let pc = midi % 12;
    let octave = midi / 12 - 1;
    Note::new(Pitch::from_u8(pc), octave)
}

#[test]
fn assignment_contract_note_fixture_maps_all_representable_midi_sounds() {
    for midi in 12u8..=127 {
        let note = note_from_midi(midi);
        assert_eq!(note.absolute_semitones(), i16::from(midi));
        #[cfg(feature = "midi")]
        assert_eq!(note.midi_pitch(), Ok(midi));
    }
}

#[test]
fn test_min_l1_same_chord_is_zero() {
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(min_voiced_chord_l1(&a, &a), 0);
}

#[test]
fn test_min_l1_is_symmetric() {
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let b = VoicedChord::new([50, 56, 63, 70]).unwrap();
    assert_eq!(min_voiced_chord_l1(&a, &b), min_voiced_chord_l1(&b, &a));
}

#[test]
fn test_min_l1_identity_assignment_when_optimal() {
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let b = VoicedChord::new([49, 56, 63, 70]).unwrap();
    // Each voice moves +1, identity assignment is optimal.
    assert_eq!(min_voiced_chord_l1(&a, &b), 4);
}

#[test]
fn assignment_contract_fixed_matcher_equals_positional_literals() {
    let cases = [
        ([0, 11, 70, 127], [5, 64, 65, 126], 64),
        ([0, 1, 126, 127], [2, 3, 124, 125], 8),
        ([48, 55, 62, 69], [50, 57, 64, 69], 6),
    ];

    for (source, target, expected) in cases {
        let a = VoicedChord::new(source).unwrap();
        let b = VoicedChord::new(target).unwrap();
        assert_eq!(min_voiced_chord_l1(&a, &b), expected);
        assert_eq!(l1_distance(&a, &b), expected);
    }
}

#[test]
fn assignment_contract_fixed_matcher_equals_generic_for_ascending_midi() {
    let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let b = VoicedChord::new([50, 57, 64, 69]).unwrap();
    let a_notes: Vec<Note> = a.pitches().iter().map(|&p| note_from_midi(p)).collect();
    let b_notes: Vec<Note> = b.pitches().iter().map(|&p| note_from_midi(p)).collect();
    let result = minimal_movement(&a_notes, &b_notes).expect("equal voice counts");

    assert_eq!(
        u64::from(min_voiced_chord_l1(&a, &b)),
        result.total_distance
    );
    assert_eq!(u64::from(l1_distance(&a, &b)), result.total_distance);
}

#[test]
fn assignment_contract_fixed_matcher_agrees_with_generic_examples() {
    let cases: Vec<([u8; 4], [u8; 4])> = vec![
        ([48, 55, 62, 69], [50, 57, 64, 71]),
        ([36, 43, 50, 57], [37, 44, 51, 58]),
        ([48, 54, 62, 68], [50, 56, 64, 70]),
        ([24, 30, 37, 44], [25, 32, 39, 45]),
        ([48, 55, 62, 69], [48, 55, 62, 69]),
    ];

    for (a_p, b_p) in &cases {
        let a = VoicedChord::new(*a_p).unwrap();
        let b = VoicedChord::new(*b_p).unwrap();
        let l1 = min_voiced_chord_l1(&a, &b);
        let a_notes: Vec<Note> = a.pitches().iter().map(|&p| note_from_midi(p)).collect();
        let b_notes: Vec<Note> = b.pitches().iter().map(|&p| note_from_midi(p)).collect();
        let result = minimal_movement(&a_notes, &b_notes).expect("equal voice counts");

        assert_eq!(
            u64::from(l1),
            result.total_distance,
            "mismatch for {:?} → {:?}: min_l1={}, minimal_movement={}",
            a_p,
            b_p,
            l1,
            result.total_distance
        );
        assert_eq!(u64::from(l1_distance(&a, &b)), result.total_distance);
    }
}

#[test]
fn assignment_contract_all_permutations_are_an_independent_minimum() {
    let samples: [[u8; 4]; 6] = [
        [0, 1, 126, 127],
        [0, 11, 70, 127],
        [24, 30, 37, 44],
        [48, 55, 62, 69],
        [50, 57, 64, 71],
        [61, 62, 63, 64],
    ];
    for a in samples {
        for b in samples {
            let mut best = u32::MAX;
            let mut permutations = 0;
            for i in 0..4 {
                for j in 0..4 {
                    for k in 0..4 {
                        for l in 0..4 {
                            let p = [i, j, k, l];
                            if (0..4).any(|x| (x + 1..4).any(|y| p[x] == p[y])) {
                                continue;
                            }
                            permutations += 1;
                            let cost: u32 = (0..4).map(|x| u32::from(a[x].abs_diff(b[p[x]]))).sum();
                            best = best.min(cost);
                        }
                    }
                }
            }
            assert_eq!(permutations, 24);
            let a = VoicedChord::new(a).unwrap();
            let b = VoicedChord::new(b).unwrap();
            assert_eq!(min_voiced_chord_l1(&a, &b), best);
            assert_eq!(l1_distance(&a, &b), best);
        }
    }
}
