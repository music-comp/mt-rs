use std::error::Error;
use music_comp_mt::quartal::{from_stacked_fourths_voiced, quartal_root};
use music_comp_mt::quintal::{quintal_root, PcChord};

fn main() -> Result<(), Box<dyn Error>> {
let cgda = PcChord::new([0, 2, 7, 9])?;
assert_eq!(quintal_root(&cgda, 4)?.pitches(), [60, 67, 74, 81]);
assert_eq!(quartal_root(&cgda, 4)?.pitches(), [69, 74, 79, 84]);
assert_eq!(quintal_root(&cgda, -1)?.pitches(), [0, 7, 14, 21]);

// C–F–Bb–Eb is a different set with a C-rooted selected quartal stack.
let c_f_bb_eb = PcChord::new([0, 3, 5, 10])?;
assert_eq!(quartal_root(&c_f_bb_eb, 4)?.pitches(), [60, 65, 70, 75]);

// This constructor's root is absolute MIDI and remains unchanged.
assert_eq!(
    from_stacked_fourths_voiced(57, &[5, 5, 5])?.pitches(),
    [57, 62, 67, 72]
);
Ok(())
}
