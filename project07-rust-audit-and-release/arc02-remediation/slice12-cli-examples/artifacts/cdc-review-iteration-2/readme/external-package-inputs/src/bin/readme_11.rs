fn main() -> Result<(), Box<dyn std::error::Error>> {
use music_comp_mt::set_class::PitchClassSet;

let major_triad = PitchClassSet::new(&[0, 4, 7]);
assert_eq!(major_triad.normal_form(), vec![0, 4, 7]);
assert_eq!(major_triad.prime_form(), vec![0, 3, 7]);
assert_eq!(major_triad.forte_number(), Some("3-11".to_string()));
assert_eq!(major_triad.interval_vector(), [0, 0, 1, 1, 1, 0]);

let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
assert_eq!(wrapped.forte_number(), Some("4-20".to_string()));

let deeper_tie = PitchClassSet::new(&[0, 1, 5, 6, 8]);
assert_eq!(deeper_tie.normal_form(), vec![5, 6, 8, 0, 1]);

// Transpose and invert
let transposed = major_triad.transpose(5);  // T_5
let inverted = major_triad.invert(0);       // I_0

Ok(())
}
