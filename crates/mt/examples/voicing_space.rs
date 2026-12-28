//! Choose a zero, compare finite coordinates and retain the sounding register.

use music_comp_mt::{
    oth::VoicingSpace,
    quintal::{PcChord, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = VoicingSpace::new();
    let chord = PcChord::new([0, 2, 7, 9])?;
    let quintal = space.states(chord, StackKind::Quintal)?;
    let quartal = space.states(chord, StackKind::Quartal)?;
    for state in quartal {
        println!(
            "Quartal native {}, successor {}: {:?}",
            state.rank(),
            state.successor_rank(),
            state.normalized()
        );
    }

    let opening = space.place(quintal[0], 48)?;
    let zero = space.apply(quintal[0], 1)?;
    let sounding_zero = space.recover(&opening, StackKind::Quintal, 1)?;
    let distance = space.relative(zero, quintal[0])?;
    let returned = space.place(space.apply(zero, i64::from(distance))?, 48)?;
    let down = space.recover(&sounding_zero, StackKind::Quintal, -1)?;
    let up = space.recover(&sounding_zero, StackKind::Quintal, i64::from(distance))?;
    assert_eq!(returned, opening);
    assert_eq!(down, opening);
    println!("Opening {:?}", opening.pitches());
    println!("New zero {:?}", sounding_zero.pitches());
    println!(
        "Finite distance {distance}, placed return {:?}",
        returned.pitches()
    );
    println!(
        "Signed -1 {:?}, signed +{distance} {:?}",
        down.pitches(),
        up.pitches()
    );

    let other_chord = PcChord::new([0, 2, 6, 10])?;
    let dual = other_chord
        .quartal_stack_from_quintal()
        .expect("legal dual");
    let independent = other_chord.quartal_stack().expect("legal quartal stack");
    let origin = space.origin_from_stack(independent, 4)?;
    assert_eq!(origin.state().rank(), 3);
    println!(
        "Selected dual traversal {:?}",
        dual.pitch_classes_in_stack_order()
    );
    println!(
        "Independent quartal traversal {:?}, selected native rank {}",
        origin.stack().pitch_classes_in_stack_order(),
        origin.state().rank()
    );
    Ok(())
}
