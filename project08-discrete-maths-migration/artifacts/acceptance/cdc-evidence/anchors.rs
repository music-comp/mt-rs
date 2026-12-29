use std::{fs, path::PathBuf};
fn main() {
    let root = PathBuf::from(
        std::env::var_os("CDC_REPLAY_ROOT")
            .unwrap_or_else(|| "/private/tmp/cdc-paired-acceptance-0MGTLX".into()),
    )
    .join("mt09");
    for (p, items) in [
        ("crates/mt/src/quintal/types.rs", vec![(35, 38), (100, 103)]),
        ("crates/mt/examples/oth_ridge_verify.rs", vec![(132, 131)]),
        (
            "crates/mt/src/quintal/modes.rs",
            vec![
                (278, 279),
                (378, 382),
                (473, 477),
                (550, 554),
                (557, 561),
                (616, 620),
                (646, 650),
                (662, 666),
                (689, 693),
                (747, 751),
                (810, 812),
            ],
        ),
    ] {
        let text = fs::read_to_string(root.join(p)).unwrap();
        let lines: Vec<_> = text.lines().collect();
        for (old, new) in items {
            println!("{p}:{old} {} => {new} {}", lines[old - 1], lines[new - 1]);
        }
    }
}
