//! Replay the Rust side of the Tonal comparison against the locked release.
use music_comp_mt::{
    chord::Chord,
    harmony::{diatonic_sevenths, pivot_chords},
    interval::Interval,
    note::{midi_name, parse_midi_pitch, Notes, Pitch},
    scale::Mode::{Dorian, Ionian},
};

fn pitch(s: &str) -> Pitch {
    s.parse().unwrap()
}

fn tones(chord: &Chord) -> String {
    chord
        .notes()
        .unwrap()
        .iter()
        .map(|n| n.pitch.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    for name in ["C4", "C", "B3", "Cb4", "C-1", "G9", "G#9"] {
        println!("{name} -> {:?}", parse_midi_pitch(name));
    }
    println!("61 -> {}", midi_name(61).unwrap());
    for lower in ["B", "Cb"] {
        let i = Interval::between(&pitch(lower), &pitch("F")).unwrap();
        let inv = i.invert().unwrap();
        println!(
            "{lower}–F {}{} -> {}{}",
            i.number, i.quality, inv.number, inv.quality
        );
    }
    for c in diatonic_sevenths(pitch("D"), Dorian) {
        println!("D Dorian degree {} -> {}", c.degree, tones(&c.chord));
    }
    for c in pivot_chords(pitch("C"), Ionian, pitch("G"), Ionian) {
        println!(
            "C/G major pivot {} -> {} {}",
            tones(&c.chord),
            c.roman_in_a.label,
            c.roman_in_b.label
        );
    }
    for name in [
        "Dm7",
        "D minor seventh",
        "G7",
        "Cmaj7",
        "Db7",
        "C/D",
        "C nonsense",
    ] {
        println!("{name} -> {}", tones(&Chord::from_regex(name).unwrap()));
    }
    for notes in ["D F A C", "E G C", "C E G C", "C E G Bb D"] {
        let pitches = notes.split_whitespace().map(pitch).collect::<Vec<_>>();
        let readings = Chord::identify(&pitches)
            .into_iter()
            .map(|c| {
                format!(
                    "{} {:?} {:?} inv{}",
                    c.root(),
                    c.quality(),
                    c.number(),
                    c.inversion()
                )
            })
            .collect::<Vec<_>>();
        println!("{notes} -> {readings:?}");
    }
}
