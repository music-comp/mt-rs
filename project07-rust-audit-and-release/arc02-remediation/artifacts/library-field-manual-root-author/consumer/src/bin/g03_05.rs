use music_comp_mt::chord::Chord;
use music_comp_mt::scale::Scale;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::default();
    let json = serde_json::to_value(&chord)?;
    assert_eq!(serde_json::from_value::<Chord>(json.clone())?, chord);
    let mut forged = json.clone();
    forged["inversion"] = serde_json::json!(255);
    assert!(serde_json::from_value::<Chord>(forged).is_err());
    let mut stale = json;
    stale["intervals"][0]["quality"] = serde_json::json!("Minor");
    assert!(serde_json::from_value::<Chord>(stale).is_err());
    let mut missing = serde_json::to_value(Scale::default())?;
    missing.as_object_mut().ok_or("scale must serialize as object")?.remove("mode");
    assert!(serde_json::from_value::<Scale>(missing).is_err());
    Ok(())
}
