use std::error::Error;
use music_comp_mt::quartal::{
    QuartalVoicedChord, QuartalOrbit, QuartalIntervalStructure,
    pure_quartal_stack, quartal_l1_distances, pc_chord_quartal_intervals,
    BaseSpace,
};
use music_comp_mt::quintal::{Orbit, VoicedChord};

fn main() -> Result<(), Box<dyn Error>> {
// Same 228 chords, dual vocabulary
let space = BaseSpace::new();  // re-exported from quintal
assert_eq!(space.len(), 228);

// Build a stack with ordered PCs [9,2,7,0] (sorted set [0,2,7,9])
let quartal_a = pure_quartal_stack(9);  // {0, 2, 7, 9}
// Same pitch-class set as quintal C-G-D-A, with a different root/order.
assert_eq!(quartal_a.pcs(), [0, 2, 7, 9]);

// Upward modular steps of the selected quintal-stack dual: (5,5,5)
let qis = pc_chord_quartal_intervals(&quartal_a)
    .ok_or("selected quartal stack should have a quartal interval structure")?;
assert_eq!(qis, QuartalIntervalStructure(5, 5, 5));

// Quartal orbits biject with quintal orbits
assert_eq!(QuartalOrbit::Q555.to_quintal(), Orbit::Q777);  // major analogue

// Quartal cycle has the reverse pitch-class projections
let root = VoicedChord::new([48, 55, 62, 69])?;
let qvc = QuartalVoicedChord::from_voiced(root);
let q_dists = quartal_l1_distances(&qvc)?;
assert_eq!(q_dists, [12, 12, 12, 36]);  // Universal L1 Law, both directions
Ok(())
}
