extern crate music_comp_mt as theory;

use theory::quintal::{
    inversion_cycle, l1_distance, orbit_self_duality, reverse_interval_structure,
    t1_reversal_equivalence, t_minus1, verify_all_orbits_self_dual, BaseSpace, IntervalStructure,
    Orbit, VoicedChord,
};

// Physical ascending MIDI gaps are exposed without stack interpretation.
#[test]
fn physical_interval_direction_is_distinct_from_set_stack() {
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(chord.adjacent_intervals_upward(), [7, 7, 7]);
    assert_eq!(
        chord
            .to_pc_chord()
            .unwrap()
            .quintal_stack()
            .unwrap()
            .intervals_upward_mod12(),
        [7, 7, 7]
    );
    assert_eq!(
        chord
            .to_pc_chord()
            .unwrap()
            .quintal_stack()
            .unwrap()
            .dual()
            .intervals_upward_mod12(),
        [5, 5, 5]
    );
}

// --- reverse_interval_structure ---

#[test]
fn test_reverse_palindromic() {
    let is = IntervalStructure(7, 7, 7);
    assert_eq!(reverse_interval_structure(&is), is);
}

#[test]
fn test_reverse_asymmetric() {
    let is = IntervalStructure(7, 7, 6);
    assert_eq!(reverse_interval_structure(&is), IntervalStructure(6, 7, 7));
}

#[test]
fn test_reverse_is_involution() {
    let is = IntervalStructure(8, 6, 7);
    assert_eq!(
        reverse_interval_structure(&reverse_interval_structure(&is)),
        is
    );
}

// --- t1_reversal_equivalence ---

#[test]
fn test_t1_reversal_cgda() {
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert!(t1_reversal_equivalence(&chord).unwrap());
}

#[test]
fn test_t1_reversal_saddle() {
    let chord = VoicedChord::new([48, 54, 62, 68]).unwrap();
    assert!(t1_reversal_equivalence(&chord).unwrap());
}

#[test]
fn test_t1_reversal_various_chords() {
    // Test with a few different legal voiced chords
    let chords = [
        [48, 55, 62, 69], // Q777
        [48, 54, 62, 68], // Q686
        [48, 55, 62, 68], // Q776
        [48, 56, 63, 70], // Q877
    ];
    for pitches in &chords {
        let chord = VoicedChord::new(*pitches).unwrap();
        assert!(
            t1_reversal_equivalence(&chord).unwrap(),
            "t1 reversal failed for {:?}",
            pitches
        );
    }
}

#[test]
fn reversal_checkers_compare_only_the_required_finite_cycles() {
    let cases = [
        (
            [11, 15, 17, 19],
            [
                [11, 15, 17, 19],
                [15, 17, 19, 23],
                [17, 19, 23, 27],
                [19, 23, 27, 29],
            ],
            [
                [11, 15, 17, 19],
                [7, 11, 15, 17],
                [5, 7, 11, 15],
                [3, 5, 7, 11],
            ],
        ),
        (
            [108, 110, 113, 116],
            [
                [108, 110, 113, 116],
                [110, 113, 116, 120],
                [113, 116, 120, 122],
                [116, 120, 122, 125],
            ],
            [
                [108, 110, 113, 116],
                [104, 108, 110, 113],
                [101, 104, 108, 110],
                [98, 101, 104, 108],
            ],
        ),
    ];

    for (pitches, expected_up, expected_down) in cases {
        let root = VoicedChord::new(pitches).unwrap();
        let up = inversion_cycle(&root).unwrap().map(|chord| chord.pitches());
        let mut down = [root; 4];
        for k in 1..4 {
            down[k] = t_minus1(&down[k - 1]).unwrap();
        }
        let down = down.map(|chord| chord.pitches());
        assert_eq!(up, expected_up);
        assert_eq!(down, expected_down);
        assert_eq!(t1_reversal_equivalence(&root), Ok(true));

        let quartal = theory::quartal::QuartalVoicedChord::from_voiced(root);
        assert_eq!(
            theory::quartal::t_quartal_reversal_equivalence(&quartal),
            Ok(true)
        );
    }
}

#[test]
fn reversal_checker_propagates_required_step_range_failure() {
    let root = VoicedChord::new([0, 7, 14, 21]).unwrap();
    assert_eq!(
        t1_reversal_equivalence(&root),
        Err(theory::quintal::QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: -3,
        })
    );

    let quartal = theory::quartal::QuartalVoicedChord::from_voiced(root);
    assert_eq!(
        theory::quartal::t_quartal_reversal_equivalence(&quartal),
        Err(theory::quartal::QuartalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: -3,
        })
    );
}

// --- orbit_self_duality ---

#[test]
fn test_orbit_self_duality_q777() {
    let space = BaseSpace::new();
    assert!(orbit_self_duality(&Orbit::Q777, &space));
}

#[test]
fn test_orbit_self_duality_q776() {
    // (7,7,6) reversed is (6,7,7) — different T-orbit but same T/I orbit
    let space = BaseSpace::new();
    assert!(orbit_self_duality(&Orbit::Q776, &space));
}

#[test]
fn test_all_orbits_self_dual() {
    let space = BaseSpace::new();
    assert!(verify_all_orbits_self_dual(&space));
}

// --- L1 same in both directions ---

#[test]
fn test_l1_pattern_same_both_directions() {
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let t1_cycle = inversion_cycle(&chord).unwrap();

    // Forward (t1) consecutive L1 distances
    let fwd = [
        l1_distance(&t1_cycle[0], &t1_cycle[1]),
        l1_distance(&t1_cycle[1], &t1_cycle[2]),
        l1_distance(&t1_cycle[2], &t1_cycle[3]),
        l1_distance(&t1_cycle[3], &t1_cycle[0]),
    ];

    // Backward (t_minus1) consecutive L1 distances
    let tm1 = t_minus1(&chord).unwrap();
    let tm2 = t_minus1(&tm1).unwrap();
    let tm3 = t_minus1(&tm2).unwrap();
    let bwd = [
        l1_distance(&t1_cycle[0], &tm1),
        l1_distance(&tm1, &tm2),
        l1_distance(&tm2, &tm3),
        l1_distance(&tm3, &t1_cycle[0]),
    ];

    // Both should follow [12, 12, 12, 36]
    assert_eq!(fwd, [12, 12, 12, 36]);
    assert_eq!(bwd, [12, 12, 12, 36]);
}

#[test]
fn test_physical_interval_compatibility_accessor_matches_upward_gaps() {
    // The legacy interval_structure accessor and the explicit upward-gap API
    // expose the same physical MIDI values on VoicedChord.
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let q5 = chord.interval_structure();
    let q4 = chord.adjacent_intervals_upward();
    // Their sums equal the total physical span.
    assert_eq!(q5.0 + q5.1 + q5.2, q4[0] + q4[1] + q4[2]);
}
