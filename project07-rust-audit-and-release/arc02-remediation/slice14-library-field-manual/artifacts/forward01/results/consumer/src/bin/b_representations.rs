use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::quartal::quartal_root;
use music_comp_mt::quintal::{
    BaseSpace, PcChord, PcStack, StackKind, VoicedChord, chord_scale, distance, l1_distance,
    quintal_root, t_minus1, t1,
};
use music_comp_mt::set_class::PitchClassSet;
use music_comp_mt::voice_leading::{min_voiced_chord_l1, minimal_movement};
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([0, 7, 2, 9])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    println!(
        "sorted set {:?}; chosen fifths {:?}; steps {:?}",
        set.pcs(),
        stack.pitch_classes_in_stack_order(),
        stack.intervals_upward_mod12()
    );
    println!(
        "paired fourths {:?}; steps {:?}",
        stack.dual().pitch_classes_in_stack_order(),
        stack.dual().intervals_upward_mod12()
    );
    let root = quintal_root(&set, 3)?;
    println!(
        "C3 fifth realization {:?}; A3 fourth realization {:?}",
        root.pitches(),
        quartal_root(&set, 3)?.pitches()
    );
    println!(
        "physical reverse {:?}; signed gaps {:?}",
        root.pitches_descending(),
        root.signed_intervals_descending()
    );
    let scale = chord_scale(&root)?;
    println!(
        "cyclic scale PCs {:?}; four gaps {:?}",
        scale.pcs(),
        scale.steps()
    );
    let graph = BaseSpace::new();
    let mut current = root;
    for step in 1..=4 {
        let next = t1(&current)?;
        println!(
            "U{step}={:?}; edge physical L1={}; assignment={}; graph distance from seed={:?}",
            next.pitches(),
            l1_distance(&current, &next),
            min_voiced_chord_l1(&current, &next),
            distance(&graph, &set, &next.to_pc_chord()?)
        );
        current = next;
    }
    let sc = PitchClassSet::new(&set.pcs());
    println!(
        "set class normal={:?}; prime={:?}; vector={:?}; Forte={:?}",
        sc.normal_form(),
        sc.prime_form(),
        sc.interval_vector(),
        sc.forte_number()
    );
    let c_fourths = PcStack::from_intervals(StackKind::Quartal, 0, [5, 5, 5])?;
    println!(
        "C-rooted fourths {:?}; different set {:?}",
        c_fourths.pitch_classes_in_stack_order(),
        c_fourths.to_pc_chord().pcs()
    );
    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    println!(
        "altered fifths {:?}; dual {:?}; dual steps {:?}",
        altered.pitch_classes_in_stack_order(),
        altered.dual().pitch_classes_in_stack_order(),
        altered.dual().intervals_upward_mod12()
    );
    let witness = PcChord::new([0, 1, 6, 7])?;
    println!(
        "selection witness fifth={:?}; independent fourth={:?}; paired fourth={:?}",
        witness.quintal_stack(),
        witness.quartal_stack(),
        witness.quartal_stack_from_quintal()
    );
    let other = PcChord::new([0, 2, 6, 8])?;
    println!(
        "graph seed to saddle {:?}; selected-root physical movement {}",
        distance(&graph, &set, &other),
        l1_distance(&root, &quintal_root(&other, 3)?)
    );
    let note = |l| Note::new(Pitch::new(l, 0), 4);
    let from = [
        note(NoteLetter::G),
        note(NoteLetter::C),
        note(NoteLetter::E),
    ];
    let to = [
        note(NoteLetter::F),
        note(NoteLetter::A),
        note(NoteLetter::C),
    ];
    println!("generic assignment {:?}", minimal_movement(&from, &to)?);
    println!(
        "finite predecessor failure {:?}",
        t_minus1(&VoicedChord::new([0, 7, 14, 21])?)
    );
    println!(
        "raw step 19 failure {:?}",
        PcStack::from_intervals(StackKind::Quintal, 0, [19, 7, 7])
    );
    Ok(())
}
