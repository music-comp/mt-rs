//! Which fields change when B3 is written C♭4?
//! Run with `cargo run --locked -p music-comp-mt --example one_key_two_names`.
//! No extra features are required.

use music_comp_mt::note::{midi_name, parse_midi_pitch, parse_registered_note, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hold F4. Play B3 below it. Now read the lower note as C♭4.");
    println!("Does your finger move? Does the written octave change?\n");

    println!(
        "{:<5} {:<6} {:<7} {:>6} {:>6} {:>5} {:>5} {:>5}",
        "input", "token", "letter", "alter", "octave", "class", "sound", "MIDI"
    );
    for input in ["B3", "Cb4", "C♭4", "F4", "B#3", "B♯3", "C4"] {
        let registered = parse_registered_note(input)?;
        let pitch: Pitch = registered.name.parse()?;
        let midi = parse_midi_pitch(input)?;
        println!(
            "{input:<5} {:<6} {:<7} {:>6} {:>6} {:>5} {:>5} {midi:>5}",
            registered.name,
            pitch.letter.to_string(),
            pitch.accidental,
            registered.octave,
            pitch.as_u8(),
            registered.absolute_semitones,
        );
    }

    let b = parse_registered_note("B3")?;
    let ascii = parse_registered_note("Cb4")?;
    let unicode = parse_registered_note("C♭4")?;
    let ascii_pitch: Pitch = ascii.name.parse()?;
    let unicode_pitch: Pitch = unicode.name.parse()?;
    assert_eq!(b.absolute_semitones, unicode.absolute_semitones);
    assert_ne!(ascii.name, unicode.name);
    assert_eq!(ascii_pitch, unicode_pitch);
    assert!("B".parse::<Pitch>()?.is_enharmonic_to(&unicode_pitch));
    println!(
        "\nYour finger stays on MIDI key {}. The octave follows the written letter.",
        b.absolute_semitones
    );
    println!("C♭4 lowers C4 to the sound of B3. B♯3 raises B3 to the sound of C4.");
    println!("Replacing Cb4 with C♭4 changes only the typed accidental. Both spell C flat.");
    println!(
        "Given just MIDI 59, the library prints {}. Can you recover the original spelling?",
        midi_name(59)?
    );
    assert!(Pitch::try_parse("C").is_some());
    assert!(parse_registered_note("C").is_err());
    assert!(parse_registered_note("H4").is_err());
    println!("C is a valid pitch. Add an octave to locate the key. H4 has no valid letter.");
    Ok(())
}
