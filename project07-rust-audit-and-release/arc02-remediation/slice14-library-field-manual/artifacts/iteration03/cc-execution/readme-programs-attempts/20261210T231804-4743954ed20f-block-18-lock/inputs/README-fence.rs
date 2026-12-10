use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};

fn main() -> Result<(), Box<dyn std::error::Error>> {
// Harmonize a C–E–G melody with default options (K=10, both dualities).
let results = harmonize_melody(
    MelodyInput::PitchClasses(vec![0, 4, 7]),
    HarmonizeOptions::default(),
)?;

// Results sorted by ascending total voice-leading cost.
let best = results.first().ok_or("no progression returned for the C-E-G melody")?;
println!("Best progression: {} semitones total movement", best.total_movement());
for chord in best.chords() {
    println!("  {:?}", chord.pitches());
}
Ok(())
}
