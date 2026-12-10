use music_comp_mt::quartal::{pc_chord_quartal_intervals, render_quartal_chord_dashed};
use music_comp_mt::quintal::{render_chord_dashed, render_pcset_dashed, PcChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let witness = PcChord::new([0, 1, 6, 7])?;
    let fifths = witness.quintal_stack().ok_or("quintal stack missing")?;
    let independent = witness.quartal_stack().ok_or("quartal stack missing")?;
    let paired = witness.quartal_stack_from_quintal().ok_or("dual missing")?;
    assert_eq!(fifths.pitch_classes_in_stack_order(), [0, 6, 1, 7]);
    assert_eq!(independent.pitch_classes_in_stack_order(), [1, 7, 0, 6]);
    assert_eq!(paired.pitch_classes_in_stack_order(), [7, 1, 6, 0]);
    assert_ne!(independent, paired);
    assert_eq!(witness.interval_structure().ok_or("structure missing")?.intervals(), [6, 7, 6]);
    assert_eq!(pc_chord_quartal_intervals(&witness).ok_or("quartal structure missing")?.intervals(), [6, 5, 6]);
    assert_eq!(render_chord_dashed(&witness), "C–F#–C#–G");
    assert_eq!(render_quartal_chord_dashed(&witness), "C#–G–C–F#");
    assert_eq!(render_pcset_dashed(&witness), "C–C#–F#–G");
    Ok(())
}
