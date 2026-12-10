fn main() -> Result<(), Box<dyn std::error::Error>> {
use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};

// Harmonize a C–E–G melody with default options (K=10, both dualities).
let results = harmonize_melody(
    MelodyInput::PitchClasses(vec![0, 4, 7]),
    HarmonizeOptions::default(),
).unwrap();

// Results sorted by ascending total voice-leading cost.
println!("Best progression: {} semitones total movement", results[0].total_movement());
for chord in results[0].chords() {
    println!("  {:?}", chord.pitches());
}
    Ok(())
}
