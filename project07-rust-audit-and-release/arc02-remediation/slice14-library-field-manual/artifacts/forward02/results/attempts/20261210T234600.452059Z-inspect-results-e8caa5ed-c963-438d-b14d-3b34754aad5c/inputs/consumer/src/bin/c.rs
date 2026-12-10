use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::harmonize::{
    classify_trajectory, harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput,
};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;
type Error = Box<dyn std::error::Error + Send + Sync>;
fn n(l: NoteLetter, a: i8, o: u8) -> Note {
    Note::new(Pitch::new(l, a), o)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure {
        interval,
        accidental,
    }
}
fn main() -> Result<(), Error> {
    use NoteLetter::*;
    let default = harmonize_melody(
        MelodyInput::PitchClasses(vec![0, 4, 7]),
        HarmonizeOptions::default(),
    )?;
    for (rank, h) in default.iter().enumerate() {
        println!(
            "default rank {rank}: chords={:?}; edges={:?}; total={}; trajectory={:?}",
            h.chords().iter().map(|c| c.pitches()).collect::<Vec<_>>(),
            h.per_step_movements(),
            h.total_movement(),
            classify_trajectory(h)
        );
    }
    for scope in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        let result = harmonize_melody(
            MelodyInput::Pitches(vec![14]),
            HarmonizeOptions {
                top_voice_offset: 0,
                duality: scope,
                k: 200,
                ..Default::default()
            },
        );
        match result {
            Ok(hs) => {
                println!("raw14 scope={scope:?}, count={}", hs.len());
                for (rank, h) in hs.iter().enumerate() {
                    println!(
                        "rank{rank} chords={:?}; edges={:?}; total={}",
                        h.chords().iter().map(|c| c.pitches()).collect::<Vec<_>>(),
                        h.per_step_movements(),
                        h.total_movement()
                    );
                }
            }
            Err(e) => println!("raw14 scope={scope:?}: {e:?} ({e})"),
        }
    }
    let key = Pitch::new(C, 0);
    for figures in [vec![f(6, 0), f(4, 0)], vec![f(10, 0)]] {
        let r = realize(&[n(G, 0, 3)], std::slice::from_ref(&figures), key, Mode::Ionian)?;
        println!("G3 figures={figures:?}: {r:?}");
        for item in r {
            println!(
                "upper (spelling,octave,sound)={:?}",
                item.upper_voices
                    .iter()
                    .map(|n| (n.pitch.to_string(), n.octave, n.absolute_semitones()))
                    .collect::<Vec<_>>()
            );
        }
    }
    for delta in [-1, 0, 1] {
        let r = realize(
            &[n(D, 0, 4)],
            &[vec![f(3, delta)]],
            Pitch::new(D, 0),
            Mode::Ionian,
        )?;
        println!(
            "D4 third delta{delta}: {r:?}; sounds={:?}",
            r[0].upper_voices
                .iter()
                .map(Note::absolute_semitones)
                .collect::<Vec<_>>()
        );
    }
    println!(
        "bad zero figure={:?}",
        realize(&[n(G, 0, 3)], &[vec![f(0, 0)]], key, Mode::Ionian).unwrap_err()
    );
    println!(
        "bad figure length={:?}",
        realize(&[n(G, 0, 3)], &[], key, Mode::Ionian).unwrap_err()
    );
    println!(
        "bad raw melody={:?}",
        harmonize_melody(MelodyInput::Pitches(vec![128]), HarmonizeOptions::default()).unwrap_err()
    );
    println!(
        "empty melody={:?}",
        harmonize_melody(
            MelodyInput::PitchClasses(vec![]),
            HarmonizeOptions::default()
        )
        .unwrap_err()
    );
    let cf = [n(C, 0, 4), n(C, 0, 4)];
    let cp = [n(C, 0, 5), n(C, 0, 5)];
    println!("stationary octaves={:#?}", check_first_species(&cf, &cp)?);
    let moving_cf = [n(C, 0, 4), n(D, 0, 4)];
    let moving_cp = [n(C, 0, 5), n(D, 0, 5)];
    println!(
        "moving octaves={:#?}",
        check_first_species(&moving_cf, &moving_cp)?
    );
    let frame = [n(C, 0, 4), n(C, 0, 4), n(D, 0, 4)];
    for middle in [n(E, 0, 4), n(F, -1, 4)] {
        let line = [n(C, 0, 5), middle, n(D, 0, 5)];
        println!(
            "spelling exercise input={line:?}; sounds={:?}; report={:#?}",
            line.iter()
                .map(Note::absolute_semitones)
                .collect::<Vec<_>>(),
            check_first_species(&frame, &line)?
        );
    }
    println!(
        "unequal length={:?}",
        check_first_species(&cf, &cp[..1]).unwrap_err()
    );
    Ok(())
}
