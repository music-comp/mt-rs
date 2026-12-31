//! Reference calculation from McClimon [1.7–1.8, 2.4]. Only ordinary,
//! root-position ii7, V7 and Imaj7 enter this experiment.
use music_comp_mt::{
    chord::{Chord, Number, Quality},
    note::{parse_registered_note, Pitch},
};

type Roles = [u8; 3];

fn roles(root: u8, quality: Quality, number: Number) -> Roles {
    let chord = Chord::new(Pitch::from_u8(root % 12), quality, number);
    let pcs = chord.pitch_classes_in_chord_order();
    assert_eq!(pcs.len(), 4);
    [pcs[0], pcs[1], pcs[3]]
}

fn tf([r, t, s]: Roles) -> Roles {
    [(r + 5) % 12, (s + 11) % 12, t]
}
fn tf_t([r, t, s]: Roles) -> Roles {
    [(r + 11) % 12, (s + 5) % 12, (t + 6) % 12]
}

fn motions(middle: [&str; 4]) -> [u32; 4] {
    let sounds = |row: [&str; 4]| row.map(|s| parse_registered_note(s).unwrap().absolute_semitones);
    let start = sounds(["D3", "A3", "C4", "F4"]);
    let mid = sounds(middle);
    let end = sounds(["C3", "G3", "B3", "E4"]);
    std::array::from_fn(|i| start[i].abs_diff(mid[i]) + mid[i].abs_diff(end[i]))
}

pub(super) fn check() {
    use Number::{MajorSeventh, Seventh};
    use Quality::{Dominant, Major, Minor};
    println!("E. McClimon reference calculation, not a shipped transformation API");
    let mut paths = 0;
    for tonic in 0..12 {
        let goal = roles(tonic, Major, MajorSeventh);
        for ii_shift in [0, 6] {
            let ii = roles(tonic + 2 + ii_shift, Minor, Seventh);
            for v_shift in [0, 6] {
                let v = roles(tonic + 7 + v_shift, Dominant, Seventh);
                assert_eq!(
                    if ii_shift == v_shift {
                        tf(ii)
                    } else {
                        tf_t(ii)
                    },
                    v
                );
                assert_eq!(if v_shift == 0 { tf(v) } else { tf_t(v) }, goal);
                if tonic == 0 {
                    println!("{ii:?} -> {v:?} -> {goal:?}");
                }
                paths += 1;
            }
        }
    }
    assert_eq!(paths, 48);
    println!("{paths} paths reach the requested major-seventh target");
    let original = motions(["G2", "G3", "B3", "F4"]);
    let alternative = motions(["Db3", "Ab3", "Cb4", "F4"]);
    assert_eq!(original, [12, 2, 1, 1]);
    assert_eq!(alternative, [2, 2, 1, 1]);
    println!("Absolute motion by fixed part: {original:?} vs {alternative:?}");
}
