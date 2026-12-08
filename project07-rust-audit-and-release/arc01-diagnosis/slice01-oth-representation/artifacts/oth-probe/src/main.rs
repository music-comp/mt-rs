use music_comp_mt::{quartal, quintal};
fn main() {
    let native = quartal::from_stacked_fourths_voiced(57, &[5, 5, 5]).unwrap();
    println!("native fourth stack: {:?}; reported quartal intervals: {:?}", native.pitches(), native.quartal_interval_structure());
    let set = quintal::PcChord::new([0, 2, 6, 8]).unwrap();
    let root = quartal::quartal_root(&set, 4).unwrap();
    println!("saddle set: {:?}; quartal root order: {:?}; rendered order: {}", set.pcs(), root.pitches().map(|p| p % 12), quartal::render_quartal_chord_dashed(&set));
}
