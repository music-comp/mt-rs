use music_comp_mt::quintal::{
    orbit_modes, orbit_step_sequence, step_vocabulary_cluster,
    all_modes, parent_scales, verify_fiber_mode_connection,
    Orbit, StepVocabularyCluster,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {

// Step sequence: chromatic intervals between sorted PCs of orbit representative
let summit_steps = orbit_step_sequence(&Orbit::Q777);
assert_eq!(summit_steps, [2, 5, 2, 3]);  // from {C, D, G, A}

// Modes: cyclic rotations of the step sequence
let om = orbit_modes(&Orbit::Q777);
assert_eq!(om.distinct_count(), 4);   // 4 distinct rotations
assert_eq!(om.modes()[0].steps(), [2, 5, 2, 3]);  // M1
assert_eq!(om.modes()[1].steps(), [5, 2, 3, 2]);  // M2

// Step-vocabulary clusters (provisional grouping by step-size membership)
assert_eq!(
    step_vocabulary_cluster(&Orbit::Q777),
    StepVocabularyCluster::NoSemitoneNoTritone
);

// 52 total distinct modes across all 14 orbits
// (2 T₆-symmetric orbits have 2 modes each, rest have 4)
let total: usize = all_modes().iter().map(|om| om.modes().len()).sum();
assert_eq!(total, 52);

// Parent-scale analysis: which traditional scales contain the orbit's PC set?
let scales = parent_scales(&[0, 2, 7, 9])?;  // Summit PCs; malformed sets return ParentScaleError
let pentatonic = scales.iter().find(|s| {
    s.scale_type() == music_comp_mt::scale::ScaleType::PentatonicMajor && s.root() == 0
});
assert!(pentatonic.is_some());
let coverage = pentatonic.ok_or("C-G-D-A should be contained in C major pentatonic")?.coverage_ratio();
assert_eq!(coverage, (4, 5));  // 4 of 5 notes

// Fiber-mode connection: mode rotation = projection of t₁ fiber action
verify_fiber_mode_connection()?;
Ok(())
}
