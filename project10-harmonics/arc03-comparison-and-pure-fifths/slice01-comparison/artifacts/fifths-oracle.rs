//! Independent exact-ratio witness for the selected registers, using only std.
fn main() {
    let c3 = 440.0 * 2f64.powf(-21.0 / 12.);
    let mut prev: Option<f64> = None;
    let mut rows = Vec::new();
    for (s, name) in ["C3", "G3", "D4", "A4"].iter().enumerate() {
        let n = 3u32.pow(s as u32);
        let d = 1u32 << s;
        let ratio = n as f64 / d as f64;
        let f = c3 * ratio;
        let equal = 440. * 2f64.powf((7 * s as i32 - 21) as f64 / 12.);
        let cents = 1200. * (f / equal).log2();
        assert!((cents - (1200. * 1.5_f64.log2() - 700.) * s as f64).abs() < 1e-10);
        if let Some(p) = prev {
            assert!((f / p - 1.5).abs() < 1e-14);
        }
        let reduced = 1u32 << n.ilog2();
        assert!(n >= reduced && n < 2 * reduced);
        rows.push((n, d, reduced, f, equal, cents));
        println!("{name}  n={n:2}  down={s}  chosen={n}/{d}  reduced={n}/{reduced}  physical={f:.9} Hz  12-EDO={equal:.9} Hz  cents={cents:+.6}");
        prev = Some(f);
    }
    assert_eq!(rows[3].1, 8);
    assert_eq!(rows[3].2, 16);
    assert!((rows[3].3 - 441.493141).abs() < 1e-6);
}
