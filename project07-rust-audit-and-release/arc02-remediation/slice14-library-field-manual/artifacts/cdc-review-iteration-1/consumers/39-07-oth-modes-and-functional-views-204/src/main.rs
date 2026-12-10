use music_comp_mt::quintal::{orbit_modes, Orbit, OrbitModes, OthMode, ParentScale};
use music_comp_mt::scale::ScaleType;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mode = OthMode::new(Orbit::Q777, 0)?;
    let mut mode_wire = serde_json::to_value(mode)?;
    assert_eq!(serde_json::from_value::<OthMode>(mode_wire.clone())?, mode);
    mode_wire["steps"] = json!([1, 2, 3, 6]);
    assert!(serde_json::from_value::<OthMode>(mode_wire).is_err());

    let parent = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 0, 7, 2, 4])?;
    let mut parent_wire = serde_json::to_value(&parent)?;
    assert_eq!(serde_json::from_value::<ParentScale>(parent_wire.clone())?, parent);
    parent_wire["coverage_num"] = json!(8);
    parent_wire["coverage_den"] = json!(10);
    assert!(serde_json::from_value::<ParentScale>(parent_wire).is_err());

    let mut snapshot = serde_json::to_value(orbit_modes(&Orbit::Q777))?;
    snapshot["parent_scales"] = json!([serde_json::to_value(&parent)?]);
    let restored: OrbitModes = serde_json::from_value(snapshot.clone())?;
    assert_eq!(restored.parent_scales(), &[parent]);
    assert_eq!(restored.modes().len(), 4);
    let valid_parent = snapshot["parent_scales"][0].clone();
    snapshot["parent_scales"] = json!([valid_parent.clone(), valid_parent]);
    assert!(serde_json::from_value::<OrbitModes>(snapshot).is_err());
    Ok(())
}
