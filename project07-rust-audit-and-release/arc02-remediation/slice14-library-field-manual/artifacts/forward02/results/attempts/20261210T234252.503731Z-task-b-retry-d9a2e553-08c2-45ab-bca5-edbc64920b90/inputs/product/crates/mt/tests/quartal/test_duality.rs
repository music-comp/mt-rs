extern crate music_comp_mt as theory;

use theory::quartal::{
    base_space, orbit_self_duality, reverse_interval_structure, t_quartal_reversal_equivalence,
    verify_all_orbits_self_dual, QuartalVoicedChord,
};
use theory::quintal::{IntervalStructure, Orbit, VoicedChord};

#[test]
fn quartal_wrapper_preserves_physical_gaps() {
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let quartal = QuartalVoicedChord::from_voiced(chord);
    assert_eq!(quartal.adjacent_intervals_upward(), [7, 7, 7]);
}

#[test]
fn quartal_wrapper_accepts_fiber_inversion_gaps_outside_stack_domain() {
    let chord = QuartalVoicedChord::new([48, 54, 61, 69]).unwrap();
    assert_eq!(chord.adjacent_intervals_upward(), [6, 7, 8]);
}

#[test]
fn test_t_quartal_reversal_equivalence_holds() {
    // Sample one chord per orbit class; mirrors the spec §7.1 intent.
    let test_pitches: [[u8; 4]; 4] = [
        [48, 55, 62, 69], // Q777
        [48, 54, 62, 68], // Q686 saddle
        [48, 55, 62, 68], // Q776
        [48, 56, 63, 70], // Q877
    ];
    for pitches in &test_pitches {
        let qvc = QuartalVoicedChord::from_voiced(VoicedChord::new(*pitches).unwrap());
        assert!(
            t_quartal_reversal_equivalence(&qvc).unwrap(),
            "t_quartal reversal failed for {:?}",
            pitches
        );
    }
}

#[test]
fn test_self_duality_re_export() {
    // verify_all_orbits_self_dual must be reachable via crate::quartal::* and
    // return true on the canonical base space.
    let space = base_space();
    assert!(verify_all_orbits_self_dual(&space));
}

#[test]
fn test_orbit_self_duality_re_export() {
    let space = base_space();
    assert!(orbit_self_duality(&Orbit::Q777, &space));
}

#[test]
fn test_reverse_interval_structure_re_export() {
    let is = IntervalStructure(7, 7, 6);
    assert_eq!(reverse_interval_structure(&is), IntervalStructure(6, 7, 7));
}
