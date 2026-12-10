use music_comp_mt::note::{Note, NoteLetter::*, Pitch};
use music_comp_mt::quartal::quartal_root;
use music_comp_mt::quintal::{
    chord_scale, distance, l1_distance, quintal_root, t1, t_minus1, BaseSpace, PcChord, PcStack,
    StackKind,
};
use music_comp_mt::set_class::PitchClassSet;
use music_comp_mt::voice_leading::{min_voiced_chord_l1, minimal_movement};
type Error = Box<dyn std::error::Error + Send + Sync>;
fn n(l: music_comp_mt::note::NoteLetter, o: u8) -> Note {
    Note::new(Pitch::new(l, 0), o)
}
fn main() -> Result<(), Error> {
    let set = PcChord::new([0, 7, 2, 9])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    println!(
        "unordered set={:?}; selected fifth={:?}; steps={:?}",
        set.pcs(),
        stack.pitch_classes_in_stack_order(),
        stack.intervals_upward_mod12()
    );
    println!(
        "fourth dual={:?} steps={:?}",
        stack.dual().pitch_classes_in_stack_order(),
        stack.dual().intervals_upward_mod12()
    );
    let root = quintal_root(&set, 3)?;
    println!(
        "C3 fifth realization={:?}; A3 fourth realization={:?}",
        root.pitches(),
        quartal_root(&set, 3)?.pitches()
    );
    println!(
        "reverse physical={:?} signed gaps={:?}",
        root.pitches_descending(),
        root.signed_intervals_descending()
    );
    let scale = chord_scale(&root)?;
    println!(
        "cyclic scale PCs={:?} steps={:?}",
        scale.pcs(),
        scale.steps()
    );
    let mut v = root;
    for step in 1..=4 {
        let next = t1(&v)?;
        println!(
            "successor {step}: {:?}; per voice={:?}; L1={}; graph distance from original={:?}",
            next.pitches(),
            next.pitches()
                .iter()
                .zip(v.pitches())
                .map(|(a, b)| i16::from(*a) - i16::from(b))
                .collect::<Vec<_>>(),
            l1_distance(&v, &next),
            distance(&BaseSpace::new(), &set, &next.to_pc_chord()?)
        );
        v = next;
    }
    println!(
        "four-step whole displacement={:?}",
        v.pitches()
            .iter()
            .zip(root.pitches())
            .map(|(a, b)| i16::from(*a) - i16::from(b))
            .collect::<Vec<_>>()
    );
    let sc = PitchClassSet::new(&set.pcs());
    println!(
        "set class normal={:?} prime={:?} vector={:?} Forte={:?}",
        sc.normal_form(),
        sc.prime_form(),
        sc.interval_vector(),
        sc.forte_number()
    );
    let fourth = PcStack::from_intervals(StackKind::Quartal, 0, [5, 5, 5])?;
    println!(
        "C-rooted fourth={:?} set={:?}",
        fourth.pitch_classes_in_stack_order(),
        fourth.to_pc_chord().pcs()
    );
    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    println!(
        "altered fifth={:?}; dual={:?}; dual steps={:?}",
        altered.pitch_classes_in_stack_order(),
        altered.dual().pitch_classes_in_stack_order(),
        altered.dual().intervals_upward_mod12()
    );
    let witness = PcChord::new([0, 1, 6, 7])?;
    println!(
        "selection witness fifth={:?}; independent fourth={:?}; selected fifth dual={:?}",
        witness.quintal_stack(),
        witness.quartal_stack(),
        witness.quartal_stack_from_quintal()
    );
    let adjacent = PcChord::new([0, 2, 7, 8])?;
    println!(
        "graph neighbor {:?}: distance={:?}",
        adjacent.pcs(),
        distance(&BaseSpace::new(), &set, &adjacent)
    );
    let up = t1(&root)?;
    println!(
        "same set successor physical L1={} assignment L1={}",
        l1_distance(&root, &up),
        min_voiced_chord_l1(&root, &up)
    );
    let from = [n(G, 4), n(C, 4), n(E, 4)];
    let to = [n(F, 4), n(A, 4), n(C, 4)];
    println!(
        "generic original-index assignment={:#?}",
        minimal_movement(&from, &to)?
    );
    println!(
        "finite lower boundary={:?}",
        t_minus1(&quintal_root(&set, -1)?).unwrap_err()
    );
    println!(
        "bad raw stack step={:?}",
        PcStack::from_intervals(StackKind::Quintal, 0, [19, 7, 7]).unwrap_err()
    );
    Ok(())
}
