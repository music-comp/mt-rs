//! Characterise the published API. Observations are not desired behaviour.
use music_comp_mt::{
    analysis::{roman_numeral, secondary_dominant},
    chord::{Chord, Number::*, Quality::*},
    harmony::{diatonic_sevenths, diatonic_triads},
    interval::Interval,
    note::{Notes, Pitch},
    oth::OthSymbol,
    scale::Mode::*,
};
use std::collections::BTreeSet;

mod fiore;
mod modulation;
mod routes;

fn pitch(s: &str) -> Pitch {
    s.parse().expect("literal pitch")
}

fn pitches(ch: &Chord) -> Vec<Pitch> {
    ch.notes()
        .expect("middle register")
        .into_iter()
        .map(|n| n.pitch)
        .collect()
}

fn show(name: &str, ch: &Chord) {
    let roman = roman_numeral(pitch("C"), Ionian, ch).map(|r| r.label);
    let applied = secondary_dominant(pitch("C"), Ionian, ch)
        .map(|s| format!("{} ({:?})", s.label, s.target_chord.quality));
    let tones = pitches(ch)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    println!(
        "{name} -> {} {:?}/{:?} inv{} [{tones}] roman={} applied={}",
        ch.root(),
        ch.quality(),
        ch.number(),
        ch.inversion(),
        roman.as_deref().unwrap_or("-"),
        applied.as_deref().unwrap_or("-")
    );
}

fn main() {
    let c = pitch("C");
    println!("A. Prefix parsing and C Ionian analysis");
    for s in [
        "Dm7",
        "G7",
        "Cmaj7",
        "D minor seventh",
        "G dominant seventh",
        "C major seventh",
        "C/E",
        "C/D",
        "C6/9",
        "G7(b9)",
        "F#m7b5",
        "C nonsense",
        "D major seventh",
        "D dominant seventh",
        "F# major",
        "F# dominant seventh",
        "B half diminished seventh",
        "Csus2",
        "C sus2",
        "C sus4",
    ] {
        show(s, &Chord::from_regex(s).unwrap());
    }
    let symbol = "C<5>".parse::<OthSymbol>().unwrap().jazz();
    show(
        &format!("C<5> via {symbol}"),
        &Chord::from_regex(&symbol).unwrap(),
    );
    show("I from scale", &diatonic_sevenths(c, Ionian)[0].chord);
    show(
        "I from ordered tones",
        &Chord::from_string("C E G B").unwrap(),
    );
    show(
        "D major/major seventh",
        &Chord::new(pitch("D"), Major, MajorSeventh),
    );
    show(
        "Db dominant seventh",
        &Chord::new(pitch("Db"), Dominant, Seventh),
    );
    show("G# major", &Chord::new(pitch("G#"), Major, Triad));
    show("C suspended ninth", &Chord::new(c, Suspended4, Ninth));
    for mode in [Ionian, Aeolian, HarmonicMinor, MelodicMinor] {
        let v = Chord::new(pitch("G"), Dominant, Seventh);
        println!(
            "C {mode:?}: triads={} sevenths={} G7={:?}",
            diatonic_triads(c, mode).len(),
            diatonic_sevenths(c, mode).len(),
            roman_numeral(c, mode, &v).map(|r| r.label)
        );
    }
    println!("B. Ordered recognition versus bass-first identification");
    for s in [
        "C E G",
        "E G C",
        "C E G C",
        "C E G B",
        "C Eb G Bb D",
        "C E G Bb D",
        "C E G B D",
        "C E G Bb D F A",
        // Tymoczko and Newman, Fig. 1C and §VI. Compare bass and root evidence.
        "B D F",
        "G B D F",
        "F A C D",
        "D F A C",
    ] {
        let ps: Vec<_> = s.split_whitespace().map(pitch).collect();
        let describe = |ch: Chord| {
            format!(
                "{} {:?}/{:?} inv{}",
                ch.root(),
                ch.quality(),
                ch.number(),
                ch.inversion()
            )
        };
        println!(
            "{s}: ordered={:?} identify={:?}",
            Chord::from_string(s).ok().map(describe),
            Chord::identify(&ps)
                .into_iter()
                .map(describe)
                .collect::<Vec<_>>()
        );
    }
    println!("C. Each C recipe, deduplicated by realised ordered pitch classes");
    let mut seen = BTreeSet::new();
    let (mut ordered, mut identified) = (0, 0);
    let (mut cases, mut hits, mut extended, mut extended_hits) = (0, 0, 0, 0);
    for q in [
        Major,
        Minor,
        Dominant,
        Augmented,
        Diminished,
        HalfDiminished,
        Suspended2,
        Suspended4,
    ] {
        for n in [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth] {
            let ch = Chord::new(c, q, n);
            let pcs = ch.pitch_classes_in_chord_order();
            if !seen.insert(pcs.clone()) {
                continue;
            }
            let matches = |x: &Chord| x.root() == c && x.pitch_classes_in_chord_order() == pcs;
            let steps: Vec<_> = ch.intervals().iter().map(|i| i.semitone_count).collect();
            let o = Chord::from_interval(c, &steps).as_ref().is_ok_and(matches);
            let i = Chord::identify(&pitches(&ch)).iter().any(matches);
            ordered += usize::from(o);
            identified += usize::from(i);
            for root in (0..12).map(Pitch::from_u8) {
                for bass in 0..pcs.len() {
                    let trial = Chord::with_inversion(root, q, n, bass as u8);
                    let hit = Chord::identify(&pitches(&trial)).iter().any(|found| {
                        found.root() == root
                            && found.pitch_classes_in_chord_order()
                                == trial.pitch_classes_in_chord_order()
                    });
                    cases += 1;
                    hits += usize::from(hit);
                    if pcs.len() >= 5 {
                        extended += 1;
                        extended_hits += usize::from(hit);
                    }
                }
            }
            if !(o && i) {
                println!("{q:?}/{n:?} {pcs:?}: ordered={o} identify={i}");
            }
        }
    }
    println!(
        "48 inputs, {} distinct recipes, {ordered} ordered, {identified} identified",
        seen.len()
    );
    println!("12 canonical roots x every inversion per distinct recipe: {hits}/{cases}, including {extended_hits}/{extended} with at least five entries");
    println!("D. Written intervals");
    for to in ["F#", "Gb", "G", "D#", "Eb"] {
        let x = Interval::between(&c, &pitch(to)).unwrap();
        let y = x.invert().unwrap();
        let z = Interval::between(&pitch(to), &c).unwrap();
        println!(
            "C-{to} {:?} {:?}: inverted={:?} {:?}, reversed={:?} {:?}",
            x.quality, x.number, y.quality, y.number, z.quality, z.number
        );
    }
    routes::check();
    fiore::check();
    modulation::check();
}
