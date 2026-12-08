use music_comp_mt::{chord::{Chord,Number,Quality}, note::{Notes,Pitch}};
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let valid = Chord::new(Pitch::from_u8(0),Quality::Major,Number::Triad);
    let mut input = serde_json::to_value(valid).unwrap();
    input["inversion"] = 255.into();
    let decoded = serde_json::from_value::<Chord>(input);
    match decoded {
        Ok(chord) => println!("invalid serialized inversion: accepted; notes={:?}",std::panic::catch_unwind(||chord.notes())),
        Err(error) => println!("invalid serialized inversion: rejected: {error}"),
    }
}
