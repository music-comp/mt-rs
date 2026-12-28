fn main() {
    for (name, hz) in [
        ("A2", 110.),
        ("C2", 440. * 2f64.powf(-33. / 12.)),
        ("raw", 256.),
        ("415", 415.),
    ] {
        for n in [1, 3, 7, 11, 13] {
            let f = hz * n as f64;
            let j = (12. * (f / 440.).log2()).round();
            let reference = 440. * 2f64.powf(j / 12.);
            let cents = 1200. * (f / reference).log2();
            println!(
                "{name} {n}: {f:.12} {reference:.12} {} {cents:+.12}",
                69. + j
            );
        }
    }
    assert_eq!(415_f64 * 2f64.powi(-2), 103.75);
    assert_eq!(415_f64 * 2f64.powi(-1), 207.5);
}
