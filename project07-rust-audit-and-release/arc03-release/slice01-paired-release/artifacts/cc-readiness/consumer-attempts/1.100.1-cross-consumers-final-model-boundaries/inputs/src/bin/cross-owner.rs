//! Root current composition consumer, accepted Source b5fc62a80ecf242abe8596e52b31655f44e3589a.
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::harmonize::{
    classify_trajectory, match_functional_pathways, Harmonization, Trajectory,
};
use music_comp_mt::note::{parse_midi_pitch, Note, NoteLetter, Notes, Pitch};
use music_comp_mt::quartal::{quartal_root, render_quartal_chord_dashed};
use music_comp_mt::quintal::{
    distance, inversion_cycle, min_voiced_chord_l1, quintal_root, render_chord_dashed,
    render_pcset_dashed, t1, BaseSpace, Pathway, PcChord, PcStack, StackKind, VoicedChord,
};
use music_comp_mt::scale::Mode;
use music_comp_mt::set_class::PitchClassSet;
use music_comp_mt::voice_leading::minimal_movement;
use serde_json::json;

fn note(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{B, C, D, E, F};
    // Parser -> spelled registered producers -> assignment, MIDI and wire.
    let cb_major = Chord::from_regex("Cb major")?;
    let mut b_major = Chord::new(Pitch::new(B, 0), Quality::Major, Number::Triad);
    b_major.set_octave(3);
    let cb_notes = cb_major.notes()?;
    let b_notes = b_major.notes()?;
    assert_ne!(cb_notes, b_notes);
    assert_eq!(
        cb_notes
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [59, 63, 66]
    );
    assert_eq!(
        cb_notes
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        b_notes
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>()
    );
    let movement = minimal_movement(&cb_notes, &b_notes)?;
    assert_eq!(movement.total_distance, 0_u64);
    assert_eq!(movement.movements[0].from, cb_notes[0]);
    assert_eq!(movement.movements[0].to, b_notes[0]);
    assert_eq!(cb_notes[0].midi_pitch()?, parse_midi_pitch("B3")?);
    assert_eq!(
        serde_json::from_value::<Chord>(serde_json::to_value(&cb_major)?)?,
        cb_major
    );
    let figures = realize(&cb_notes[..1], &[vec![]], Pitch::new(C, -1), Mode::Ionian)?;
    assert_eq!(figures[0].upper_voices.as_slice(), &cb_notes[1..]);
    // Same signed sound is not the same written quality in counterpoint.
    let cf = [note(C, 0, 4), note(C, 0, 4), note(D, 0, 4)];
    let cp = [note(C, 0, 5), note(E, 0, 4), note(D, 0, 5)];
    let mut altered = cp.clone();
    altered[1] = note(F, -1, 4);
    assert_eq!(cp[1].midi_pitch()?, altered[1].midi_pitch()?);
    assert!(check_first_species(&cf, &cp)?.valid);
    let report = check_first_species(&cf, &altered)?;
    assert_eq!(
        report
            .violations
            .iter()
            .map(|v| (v.position, v.rule.as_str()))
            .collect::<Vec<_>>(),
        [(1, "dissonance")]
    );
    let tenth = realize(
        &[note(C, 0, 4)],
        &[vec![Figure {
            interval: 10,
            accidental: 0,
        }]],
        Pitch::new(C, 0),
        Mode::Ionian,
    )?;
    assert_eq!(tenth[0].upper_voices, [note(E, 0, 5)]);

    // Sorted set -> selected stacks -> scientific physical factory -> serde.
    let set = PcChord::new([9, 0, 7, 2])?;
    let stack = set.quintal_stack().ok_or("missing quintal stack")?;
    assert_eq!(set.pcs(), [0, 2, 7, 9]);
    assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(stack.intervals_upward_mod12(), [7, 7, 7]);
    assert_eq!(stack.dual().intervals_upward_mod12(), [5, 5, 5]);
    let mut stack_wire = serde_json::to_value(stack)?;
    assert_eq!(
        serde_json::from_value::<PcStack>(stack_wire.clone())?,
        stack
    );
    stack_wire["pitch_classes_in_stack_order"] = json!([0, 2, 7, 9]);
    assert!(serde_json::from_value::<PcStack>(stack_wire).is_err());
    assert_eq!(render_chord_dashed(&set), "C–G–D–A");
    assert_eq!(render_pcset_dashed(&set), "C–D–G–A");
    let physical = quintal_root(&set, 4)?;
    assert_eq!(physical.pitches(), [60, 67, 74, 81]);
    assert_eq!(physical.to_pc_chord()?, set);
    let graph = BaseSpace::new();
    let u4 = t1(&inversion_cycle(&physical)?[3])?;
    assert_eq!(u4.pitches(), [72, 79, 86, 93]);
    assert_eq!(u4.to_pc_chord()?, set);
    assert_eq!(distance(&graph, &set, &u4.to_pc_chord()?), Some(0));
    assert_eq!(min_voiced_chord_l1(&physical, &u4), 48);
    assert_eq!(Harmonization::new(vec![physical, u4])?.total_movement(), 48);
    let neighbor = PcChord::new([0, 3, 7, 9])?;
    assert_eq!(distance(&graph, &set, &neighbor), Some(1));
    assert_eq!(
        min_voiced_chord_l1(&physical, &quintal_root(&neighbor, 4)?),
        1
    );
    assert_eq!(quartal_root(&set, 4)?.pitches(), [69, 74, 79, 84]);
    assert_eq!(quintal_root(&set, -1)?.pitches(), [0, 7, 14, 21]);
    assert_eq!(quintal_root(&set, 3)?.pitches(), [48, 55, 62, 69]);
    assert!(quintal_root(&set, 21).is_err());
    let witness = PcChord::new([0, 1, 6, 7])?;
    assert_ne!(
        witness.quartal_stack(),
        witness.quartal_stack_from_quintal()
    );
    assert_eq!(render_quartal_chord_dashed(&witness), "C#–G–C–F#");
    assert_eq!(
        PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?
            .dual()
            .intervals_upward_mod12(),
        [4, 5, 6]
    );
    let class = PitchClassSet::new(&set.pcs());
    assert_eq!(class.normal_form(), [7, 9, 0, 2]);
    assert_eq!(class.prime_form(), [0, 2, 5, 7]);
    assert_eq!(class.interval_vector(), [0, 2, 1, 0, 3, 0]);
    assert_eq!(class.forte_number().as_deref(), Some("4-23"));

    // Physical roots -> checked private progression -> functional labels/wire.
    let chords: Vec<VoicedChord> = [[0, 2, 6, 8], [0, 3, 7, 9], [0, 2, 7, 9]]
        .into_iter()
        .map(|pcs| PcChord::new(pcs).and_then(|s| quintal_root(&s, 3)))
        .collect::<Result<_, _>>()?;
    let h = Harmonization::new(chords)?;
    assert_eq!(h.per_step_movements(), [3, 1]);
    assert_eq!(h.total_movement(), 4_u64);
    assert_eq!(classify_trajectory(&h), Trajectory::Mixed);
    let matches = match_functional_pathways(&h);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].pathway, Pathway::Cadence);
    assert_eq!((matches[0].start_position, matches[0].end_position), (0, 2));
    let wire = serde_json::to_value(&h)?;
    assert_eq!(serde_json::from_value::<Harmonization>(wire.clone())?, h);
    let mut forged = wire;
    forged["per_step_movements"] = json!([2, 2]);
    assert!(serde_json::from_value::<Harmonization>(forged).is_err());

    // Independent OTH traversal and scientific-octave boundary checks.
    let quartal_set = PcChord::new([0, 3, 5, 10])?;
    assert_eq!(quartal_set.pcs(), [0, 3, 5, 10]);
    let c_f_bb_eb = quartal_set.quartal_stack().ok_or("missing C-F-Bb-Eb stack")?;
    assert_eq!(c_f_bb_eb.pitch_classes_in_stack_order(), [0, 5, 10, 3]);
    assert_eq!(c_f_bb_eb.intervals_upward_mod12(), [5, 5, 5]);
    assert_eq!(quartal_root(&quartal_set, 4)?.pitches(), [60, 65, 70, 75]);
    assert_eq!(quintal_root(&set, 4)?.pitches()[0], 60);
    assert_eq!(quintal_root(&set, -1)?.pitches(), [0, 7, 14, 21]);
    assert!(quintal_root(&set, 21).is_err());
    let b_sharp = note(B, 1, 4);
    assert_eq!(b_sharp.absolute_semitones(), 72);
    assert_eq!(b_sharp.midi_pitch()?, 72);
    let representative = [0, 2, 7, 9];
    assert_eq!(set.pcs(), representative);
    assert_eq!(class.prime_form(), [0, 2, 5, 7]);
    assert_ne!(class.prime_form(), representative);

    println!("Cross-owner spelling, sound, MIDI, figures, counterpoint, OTH, set class, wire and functional assertions passed");
    Ok(())
}
