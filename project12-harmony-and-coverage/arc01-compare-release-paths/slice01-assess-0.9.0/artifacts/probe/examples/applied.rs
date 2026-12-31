//! Which distinctions survive from a recognised chord into its analysis?
use music_comp_mt::{
    analysis::{roman_numeral, secondary_dominant},
    chord::Chord,
    note::Pitch,
    scale::Mode::Ionian,
};

fn pitch(name: &str) -> Pitch {
    name.parse().unwrap()
}

fn main() {
    for input in ["D F# A C", "F# A C D", "F# A C# D"] {
        let notes = input.split_whitespace().map(pitch).collect::<Vec<_>>();
        let readings = Chord::identify(&notes);
        assert!(!readings.is_empty(), "{input}");
        for chord in readings {
            println!(
                "{input} -> {} {:?} {:?} inv{}",
                chord.root(),
                chord.quality(),
                chord.number(),
                chord.inversion()
            );
            for key in ["G", "C"] {
                let numeral = roman_numeral(pitch(key), Ionian, &chord).map(|n| n.label);
                let applied = secondary_dominant(pitch(key), Ionian, &chord).map(|n| n.label);
                println!("  {key} major: numeral={numeral:?} applied={applied:?}");
            }
        }
    }
}
