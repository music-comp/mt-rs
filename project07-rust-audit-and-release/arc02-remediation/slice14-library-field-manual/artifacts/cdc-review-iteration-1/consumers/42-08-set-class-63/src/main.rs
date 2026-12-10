use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let fifth_set = PitchClassSet::new(&[0, 7, 2, 9]);
    assert_eq!(fifth_set.normal_form(), vec![7, 9, 0, 2]);
    assert_eq!(fifth_set.prime_form(), vec![0, 2, 5, 7]);
    assert_eq!(fifth_set.interval_vector(), [0, 2, 1, 0, 3, 0]);
    assert_eq!(fifth_set.forte_number().as_deref(), Some("4-23"));

    let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
    assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
    assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
    assert_eq!(wrapped.forte_number().as_deref(), Some("4-20"));
    let deeper = PitchClassSet::new(&[0, 1, 5, 6, 8]);
    assert_eq!(deeper.normal_form(), vec![5, 6, 8, 0, 1]);
    assert_eq!(deeper.forte_number(), None); // This table has no pentachord entries.

    let major = PitchClassSet::new(&[0, 4, 7]);
    let minor = PitchClassSet::new(&[0, 3, 7]);
    assert_eq!(major.normal_form(), vec![0, 4, 7]);
    assert_eq!(major.prime_form(), minor.prime_form());
    assert_eq!(major.prime_form(), vec![0, 3, 7]);
    assert_eq!(major.forte_number().as_deref(), Some("3-11"));
}
