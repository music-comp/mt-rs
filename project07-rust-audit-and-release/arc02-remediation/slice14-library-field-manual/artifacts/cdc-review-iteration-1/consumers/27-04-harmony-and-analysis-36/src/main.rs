use music_comp_mt::harmony::common_tones;
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() {
    let cb = Pitch::new(NoteLetter::C, -1);
    let b = Pitch::new(NoteLetter::B, 0);
    let a = Pitch::new(NoteLetter::A, 0);
    let retained = common_tones(&[cb, a, b, cb], &[b]);
    assert_eq!(retained, [cb, b, cb]);
    assert_eq!(retained.iter().map(|p| p.to_string()).collect::<Vec<_>>(), ["Cb", "B", "Cb"]);
}
