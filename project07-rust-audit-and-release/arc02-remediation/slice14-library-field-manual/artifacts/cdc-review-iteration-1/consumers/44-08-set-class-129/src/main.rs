use music_comp_mt::set_class::PitchClassSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let decoded: PitchClassSet =
        serde_json::from_str(r#"{"pcs":[7,0,7,2],"ignored":true}"#)?;
    assert_eq!(decoded, PitchClassSet::new(&[0, 2, 7]));
    assert_eq!(serde_json::to_string(&decoded)?, r#"{"pcs":[0,2,7]}"#);
    assert!(serde_json::from_str::<PitchClassSet>(r#"{"pcs":[255]}"#).is_err());
    assert!(serde_json::from_str::<PitchClassSet>(r#"{}"#).is_err());
    assert!(serde_json::from_str::<PitchClassSet>(r#"{"pcs":[],"pcs":[0]}"#).is_err());
    Ok(())
}
