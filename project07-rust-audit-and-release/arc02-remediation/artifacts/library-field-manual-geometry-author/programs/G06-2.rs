use music_comp_mt::quartal::{
    pc_chord_quartal_intervals, quartal_root, quintal_to_quartal_structure,
    QuartalIntervalStructure, QuartalOrbit,
};
use music_comp_mt::quintal::{
    classify_all, classify_orbit, invert, invert_transpose, orbit, reverse_interval_structure,
    transpose, BaseSpace, IntervalStructure, Orbit, PcChord, PcStack, StackKind,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([0, 2, 7, 9])?;
    assert_eq!(transpose(&set, 7).pcs(), [2, 4, 7, 9]);
    assert_eq!(transpose(&set, 255), transpose(&set, 3));
    assert_eq!(invert(&set).pcs(), [0, 3, 5, 10]);
    assert_eq!(invert(&invert(&set)), set);
    assert_eq!(invert_transpose(&set, 7), transpose(&invert(&set), 7));
    assert_eq!(orbit(&set).len(), 12);
    assert_eq!(classify_orbit(&set), Some(Orbit::Q777));
    assert_eq!(classify_all(BaseSpace::new().chords()).len(), 14);
    assert_eq!(QuartalOrbit::from_quintal(&Orbit::Q777), QuartalOrbit::Q555);

    let witness = PcChord::new([0, 1, 6, 7])?;
    let selected = witness.quintal_stack().ok_or("no quintal stack")?;
    let independent = witness.quartal_stack().ok_or("no quartal stack")?;
    let paired = witness.quartal_stack_from_quintal().ok_or("no paired stack")?;
    assert_eq!(selected.pitch_classes_in_stack_order(), [0, 6, 1, 7]);
    assert_eq!(independent.pitch_classes_in_stack_order(), [1, 7, 0, 6]);
    assert_eq!(paired.pitch_classes_in_stack_order(), [7, 1, 6, 0]);
    assert_eq!(paired, selected.dual());
    assert_eq!(paired.dual(), selected);
    assert_ne!(independent, paired);
    assert_eq!(witness.interval_structure(), Some(IntervalStructure(6, 7, 6)));
    assert_eq!(pc_chord_quartal_intervals(&witness),
        Some(QuartalIntervalStructure(6, 5, 6)));
    assert_eq!(quartal_root(&witness, 3)?.pitches(), [55, 61, 66, 72]);

    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    assert_eq!(altered.dual().intervals_upward_mod12(), [4, 5, 6]);
    assert_eq!(quintal_to_quartal_structure(&IntervalStructure(7, 7, 8)),
        QuartalIntervalStructure(4, 5, 5));
    assert_eq!(reverse_interval_structure(&IntervalStructure(7, 7, 8)),
        IntervalStructure(8, 7, 7));
    Ok(())
}
