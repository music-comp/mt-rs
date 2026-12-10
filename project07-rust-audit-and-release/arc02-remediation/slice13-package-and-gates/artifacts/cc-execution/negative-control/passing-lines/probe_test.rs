#[test]
fn real_passing_coverage_control() {
    for n in 0..=21 {
        assert_eq!(probe::choose(n), if n < 20 { n } else { 255 });
    }
}
