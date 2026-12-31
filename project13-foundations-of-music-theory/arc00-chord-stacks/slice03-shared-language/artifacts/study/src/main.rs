//! Which voices follow C when each construction keeps its own intervals?
use music_comp_mt::{
    chord::{Stack, StackStep},
    note::{Note, Pitch},
};

type Voices = [Note; 4];

fn written(voices: &Voices) -> String {
    voices
        .iter()
        .map(|n| format!("{}{}", n.pitch, n.octave))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c: Pitch = "C".parse()?;
    let c_sharp: Pitch = "C#".parse()?;
    let chain = Stack::tetrad(c, [4, 3, 4].map(StackStep::third))?;
    let cg = Stack::dyad(c, StackStep::fifth(7))?;
    let eb = Stack::dyad("E".parse()?, StackStep::fifth(7))?;
    let ce = Stack::dyad(c, StackStep::third(4))?;
    let gb = Stack::dyad("G".parse()?, StackStep::third(4))?;

    // The four slots keep their identities. No pitch sorting or implied link
    // between the two independent generators.
    let play = |anchor: Pitch| -> Result<[Voices; 3], Box<dyn std::error::Error>> {
        let thirds: Voices = chain.on(anchor).notes(4)?.try_into().expect("four members");
        let [one, three]: [Note; 2] = cg.on(anchor).notes(4)?.try_into().expect("one fifth");
        let [two, four]: [Note; 2] = eb.notes(4)?.try_into().expect("one fifth");
        let fifths = [one, two, three, four];
        let [one, two]: [Note; 2] = ce.on(anchor).notes(4)?.try_into().expect("one third");
        let [three, four]: [Note; 2] = gb.notes(4)?.try_into().expect("one third");
        Ok([thirds, fifths, [one, two, three, four]])
    };
    let original = play(c)?;
    let changed = play(c_sharp)?;
    let expected = [
        ("chain of thirds", "C#4 E#4 G#4 B#4"),
        ("two fifths", "C#4 E4 G#4 B4"),
        ("two major thirds", "C#4 E#4 G4 B4"),
    ];
    for ((label, answer), (before, after)) in
        expected.into_iter().zip(original.iter().zip(&changed))
    {
        assert_eq!(before, &original[0]);
        assert_eq!(written(before), "C4 E4 G4 B4");
        assert_eq!(written(after), answer);
        println!("{label:18} {} -> {}", written(before), written(after));
    }
    assert_eq!(play(c)?, original);
    Ok(())
}
