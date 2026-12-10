pub fn choose(x: u8) -> u8 {
    match x {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        10 => 10,
        11 => 11,
        12 => 12,
        13 => 13,
        14 => 14,
        15 => 15,
        16 => 16,
        17 => 17,
        18 => 18,
        19 => 19,
        _ => 255,
    }
}

#[cfg(test)]
mod gate_control {
    use super::choose;
    #[test]
    fn real_passing_coverage_control() {
        for n in 0..=21 {
            assert_eq!(probe::choose(n), if n < 20 { n } else { 255 });
        }
    }
}
