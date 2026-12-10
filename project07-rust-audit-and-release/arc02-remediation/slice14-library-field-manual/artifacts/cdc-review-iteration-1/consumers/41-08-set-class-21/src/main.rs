use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let input = PitchClassSet::new(&[0, 4, 7, 12, 16, 19]);
    assert_eq!(input.len(), 3);
    assert_eq!(input, PitchClassSet::new(&[0, 4, 7]));
    assert!(input.contains(19));
    assert_eq!(PitchClassSet::new(&[255]), PitchClassSet::new(&[3]));

    // These are set operations: T_n(x) = x+n, I_n(x) = n-x (mod 12).
    assert_eq!(input.transpose(2), PitchClassSet::new(&[2, 6, 9]));
    assert_eq!(input.invert(0), PitchClassSet::new(&[0, 5, 8]));
    let edge = PitchClassSet::new(&[0, 11]);
    assert_eq!(edge.transpose(255), PitchClassSet::new(&[2, 3]));
    assert_eq!(edge.invert(255), PitchClassSet::new(&[3, 4]));

    let empty = PitchClassSet::new(&[]);
    assert!(empty.is_empty());
    assert_eq!(empty.normal_form(), Vec::<u8>::new());
    assert_eq!(empty.prime_form(), Vec::<u8>::new());
    assert_eq!(empty.interval_vector(), [0; 6]);
    assert_eq!(empty.forte_number(), None);
}
