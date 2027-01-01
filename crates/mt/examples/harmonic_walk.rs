use music_comp_mt::{
    harmony::{CommonPracticeSpace, DiatonicRelation, HarmonicWalk},
    scale::Mode,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space =
        CommonPracticeSpace::sevenths("C".parse()?, Mode::Ionian, DiatonicRelation::OneClassApart)?;
    let mut walk = HarmonicWalk::new(space, 1)?;
    println!(
        "Start: {} (index {})",
        walk.current().root,
        walk.current_index()
    );
    println!("Choices: {:?}", walk.choices());
    for destination in [3, 5, 3] {
        let step = walk.advance_to(destination)?;
        println!("{} -> {}: {}", step.from, step.to, walk.current().root);
    }
    let hold = walk.hold();
    println!("Hold: {} -> {}", hold.from, hold.to);
    println!("Indices: {:?}", walk.indices());
    println!("Steps: {:?}", walk.steps());
    println!("Relation: {:?}", walk.space().relation());
    Ok(())
}
