// Independent oracle: bounded exhaustive search, not an index rounding formula.
use std::cmp::Ordering;

fn parts(x: f64) -> (u128, i32) {
    assert!(x.is_finite() && x > 0.0);
    let bits = x.to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    if raw == 0 { (fraction as u128, -1074) }
    else { (((1_u64 << 52) | fraction) as u128, raw - 1075) }
}

fn positive_product_cmp(a: f64, b: f64, c: f64, d: f64) -> Ordering {
    let (am, ae) = parts(a);
    let (bm, be) = parts(b);
    let (cm, ce) = parts(c);
    let (dm, de) = parts(d);
    let (left, right) = (am * bm, cm * dm);
    let (le, re) = (ae + be, ce + de);
    let (lb, rb) = (128 - left.leading_zeros(), 128 - right.leading_zeros());
    let rank = (le + lb as i32).cmp(&(re + rb as i32));
    if rank != Ordering::Equal { return rank; }
    if lb < rb { (left << (rb - lb)).cmp(&right) }
    else { left.cmp(&(right << (lb - rb))) }
}

fn signed_distance(x: f64, y: f64) -> f64 {
    // Normalized mantissas prevent extreme ratio overflow and preserve close inputs.
    let (xm, xe) = parts(x);
    let (ym, ye) = parts(y);
    let shift = xm.ilog2() as i32 - ym.ilog2() as i32;
    let xs = (xm as f64) / 2.0_f64.powi(xm.ilog2() as i32);
    let ys = (ym as f64) / 2.0_f64.powi(ym.ilog2() as i32);
    (xe - ye + shift) as f64 + ((xs - ys) / ys).ln_1p() / std::f64::consts::LN_2
}

fn degree(anchor: f64, period: f64, divisions: u32, j: i64) -> f64 {
    anchor * period.powf(j as f64 / divisions as f64)
}

fn nearest_bounded(anchor: f64, period: f64, divisions: u32, x: f64, lo: i64, hi: i64) -> (i64, f64, f64) {
    let mut points = Vec::new();
    for j in lo..=hi {
        let y = degree(anchor, period, divisions, j);
        assert!(y.is_finite() && y > 0.0);
        points.push((j, y));
    }
    assert!(points.first().unwrap().1 < x && points.last().unwrap().1 > x);
    for pair in points.windows(2) {
        let (lower, upper) = (pair[0], pair[1]);
        if x >= lower.1 && x <= upper.1 {
            let chosen = if positive_product_cmp(x, x, lower.1, upper.1) == Ordering::Greater { upper } else { lower };
            return (chosen.0, chosen.1, signed_distance(x, chosen.1));
        }
    }
    panic!("target not bracketed");
}

fn next_up(x: f64) -> f64 { assert!(x > 0.0); f64::from_bits(x.to_bits() + 1) }
fn next_down(x: f64) -> f64 { assert!(x > 0.0); f64::from_bits(x.to_bits() - 1) }
fn close(actual: f64, expected: f64, relative: f64, absolute: f64) {
    assert!(actual.is_finite() && expected.is_finite());
    assert!((actual - expected).abs() <= absolute.max(relative * expected.abs()), "{actual:.17e} != {expected:.17e}");
}
