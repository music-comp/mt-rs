use music_comp_mt::quintal::{PcChord, PcStack, StackKind};
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([9, 0, 7, 2])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    println!(
        "set={}; stack={}",
        serde_json::to_string(&set)?,
        serde_json::to_string(&stack)?
    );
    println!(
        "decoded={:?}",
        serde_json::from_str::<PcStack>(&serde_json::to_string(&stack)?)?
    );
    println!(
        "invalid PC={:?}",
        serde_json::from_str::<PcChord>(r#"{"pcs":[0,2,7,12]}"#)
    );
    Ok(())
}
