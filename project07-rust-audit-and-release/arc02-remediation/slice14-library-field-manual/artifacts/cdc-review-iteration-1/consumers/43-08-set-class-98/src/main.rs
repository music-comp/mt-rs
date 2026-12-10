use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let a = PitchClassSet::new(&[0, 1, 4, 6]);
    let b = PitchClassSet::new(&[0, 1, 3, 7]);
    assert_eq!(a.interval_vector(), [1, 1, 1, 1, 1, 1]);
    assert_eq!(a.interval_vector(), b.interval_vector());
    assert_ne!(a.prime_form(), b.prime_form());
    for n in 0..12 {
        assert_ne!(a.transpose(n), b);
        assert_ne!(a.invert(n), b);
    }
    assert_eq!(a.forte_number().as_deref(), Some("4-z15"));
    assert_eq!(b.forte_number().as_deref(), Some("4-z29"));

    let triad = PitchClassSet::new(&[0, 4, 7]);
    assert_eq!(triad.interval_vector(), [0, 0, 1, 1, 1, 0]);
    assert_eq!(triad.interval_vector().iter().map(|&x| usize::from(x)).sum::<usize>(),
               triad.len() * (triad.len() - 1) / 2);
}
