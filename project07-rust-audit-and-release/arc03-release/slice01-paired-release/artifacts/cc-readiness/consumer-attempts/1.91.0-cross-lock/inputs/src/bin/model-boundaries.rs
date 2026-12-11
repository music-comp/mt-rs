//! Root current composition consumer, accepted Source b5fc62a80ecf242abe8596e52b31655f44e3589a.
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::harmonize::Harmonization;
use music_comp_mt::note::{NoteLetter, Pitch};
use music_comp_mt::quintal::{
    orbit_modes, quintal_root, BaseSpace, ChordScale, Orbit, OrbitModes, OthMode, ParentScale,
    PcChord, PcStack, StackKind, VoicedChord,
};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
use music_comp_mt::set_class::PitchClassSet;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
fn roundtrip<T: Serialize + DeserializeOwned>(
    value: &T,
) -> Result<Value, Box<dyn std::error::Error>> {
    let wire = serde_json::to_value(value)?;
    let decoded: T = serde_json::from_value(wire.clone())?;
    assert_eq!(serde_json::to_value(decoded)?, wire);
    Ok(wire)
}
fn reject<T: DeserializeOwned>(wire: Value) {
    assert!(serde_json::from_value::<T>(wire).is_err());
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pc = PcChord::new([9, 0, 7, 2])?;
    let pc_wire = roundtrip(&pc)?;
    assert_eq!(pc_wire, json!({"pcs":[0,2,7,9]}));
    assert!(PcChord::new([0, 0, 7, 9]).is_err());
    reject::<PcChord>(json!({"pcs":[0,2,7,12]}));
    reject::<PcChord>(json!({"pcs":[0,2,7,7]}));
    let stack = PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 7])?;
    let mut stack_wire = roundtrip(&stack)?;
    assert!(PcStack::from_intervals(StackKind::Quintal, 0, [5, 7, 7]).is_err());
    stack_wire["pitch_classes_in_stack_order"] = json!([0, 2, 7, 9]);
    reject::<PcStack>(stack_wire);
    let voiced = quintal_root(&pc, 4)?;
    roundtrip(&voiced)?;
    assert!(VoicedChord::new([60, 60, 74, 81]).is_err());
    reject::<VoicedChord>(json!({"pitches":[60,67,74,128]}));
    // This carrier intentionally permits octave-doubled PCs; projection checks separately.
    let doubled = VoicedChord::new([60, 67, 72, 79])?;
    roundtrip(&doubled)?;
    assert!(doubled.to_pc_chord().is_err());
    let chord_scale = ChordScale::new(pc.pcs())?;
    let mut chord_scale_wire = roundtrip(&chord_scale)?;
    chord_scale_wire["steps"] = json!([2, 5, 3, 2]); // same sum, wrong indexed gaps
    reject::<ChordScale>(chord_scale_wire);
    let graph = BaseSpace::new();
    let mut graph_wire = roundtrip(&graph)?;
    assert_eq!(graph.len(), 228);
    graph_wire["adjacency"][0] = json!([]);
    reject::<BaseSpace>(graph_wire);
    let mode = OthMode::new(Orbit::Q777, 0)?;
    let mut mode_wire = roundtrip(&mode)?;
    assert!(OthMode::new(Orbit::Q777, 4).is_err());
    mode_wire["steps"] = json!([5, 2, 3, 2]);
    reject::<OthMode>(mode_wire);
    let parent = ParentScale::new(ScaleType::Diatonic, 0, vec![0, 2, 4, 5, 7, 9, 11])?;
    let mut parent_wire = roundtrip(&parent)?;
    assert!(ParentScale::new(ScaleType::Diatonic, 0, vec![0, 2, 4, 5, 7, 9, 10]).is_err());
    parent_wire["coverage_den"] = json!(8);
    reject::<ParentScale>(parent_wire);
    let modes = orbit_modes(&Orbit::Q777);
    let mut modes_wire = roundtrip(&modes)?;
    assert!(modes_wire["modes"]
        .as_array_mut()
        .ok_or("modes wire array")?
        .pop()
        .is_some());
    reject::<OrbitModes>(modes_wire);
    let chord = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
    let mut chord_wire = roundtrip(&chord)?;
    chord_wire["intervals"][0]["quality"] = json!("Minor");
    reject::<Chord>(chord_wire);
    let scale = Scale::new(
        ScaleType::Diatonic,
        Pitch::new(NoteLetter::C, 0),
        4,
        None,
        Direction::Ascending,
    )?;
    let mut scale_wire = roundtrip(&scale)?;
    assert!(Scale::new(
        ScaleType::Diatonic,
        Pitch::new(NoteLetter::C, 0),
        4,
        Some(Mode::PentatonicMajor),
        Direction::Ascending
    )
    .is_err());
    scale_wire["mode"] = json!("PentatonicMajor");
    reject::<Scale>(scale_wire);
    let set = PitchClassSet::new(&[0, 4, 7]);
    roundtrip(&set)?;
    reject::<PitchClassSet>(json!({"pcs":[0,4,12]}));
    // Set serde deliberately normalizes duplicates and accepts extra fields.
    let normalized: PitchClassSet = serde_json::from_value(json!({"pcs":[7,0,4,4],"extra":true}))?;
    assert_eq!(
        serde_json::to_value(normalized)?,
        serde_json::to_value(set)?
    );
    let next = quintal_root(&PcChord::new([0, 3, 7, 9])?, 4)?;
    let progression = Harmonization::new(vec![voiced, next, voiced])?;
    let mut progression_wire = roundtrip(&progression)?;
    assert_eq!(progression.per_step_movements(), [1, 1]);
    assert!(Harmonization::new(Vec::new()).is_err());
    progression_wire["per_step_movements"] = json!([0, 2]); // equal total is insufficient
    reject::<Harmonization>(progression_wire);
    println!("12 checked-model families roundtrip; discriminating constructor/wire negatives and intentional carrier/set policies passed");
    Ok(())
}
