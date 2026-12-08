use music_comp_mt::{quartal, quintal};
fn main() {
    let native = quartal::from_stacked_fourths_voiced(57, &[5, 5, 5]).unwrap();
    println!("native fourth stack: {:?}; reported quartal intervals: {:?}", native.pitches(), native.quartal_interval_structure());
    let set = quintal::PcChord::new([0, 2, 6, 8]).unwrap();
    let root = quartal::quartal_root(&set, 4).unwrap();
    println!("saddle set: {:?}; quartal root order: {:?}; rendered order: {}", set.pcs(), root.pitches().map(|p| p % 12), quartal::render_quartal_chord_dashed(&set));
    let chords = quintal::enumerate_all();
    let mut native_reading_mismatches = 0;
    let mut root_render_mismatches = 0;
    for set in &chords {
        let root = quartal::quartal_root(set, 4).unwrap();
        let pitches = root.pitches();
        let physical = [pitches[1] - pitches[0], pitches[2] - pitches[1], pitches[3] - pitches[2]];
        if root.quartal_interval_structure().intervals() != physical {
            native_reading_mismatches += 1;
        }
        let rooted_names = pitches.map(|p| quintal::pc_to_note_name(p % 12)).join("–");
        if rooted_names != quartal::render_quartal_chord_dashed(set) {
            root_render_mismatches += 1;
        }
    }
    println!("enumerated legal sets: {}; native fourth-root physical/reported interval mismatches: {}; root/render order differences: {}", chords.len(), native_reading_mismatches, root_render_mismatches);
}
