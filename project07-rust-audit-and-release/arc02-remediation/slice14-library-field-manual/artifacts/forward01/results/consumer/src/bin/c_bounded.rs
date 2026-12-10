use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::figured_bass::{Figure, realize};
use music_comp_mt::harmonize::{DualityScope, HarmonizeOptions, MelodyInput, harmonize_melody};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;
fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure {
        interval,
        accidental,
    }
}
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let options = HarmonizeOptions::default();
    println!("default options {options:?}");
    let results = harmonize_melody(MelodyInput::PitchClasses(vec![0, 4, 7]), options)?;
    for (rank, path) in results.iter().enumerate() {
        println!(
            "default path {rank}: chords={:?} edges={:?} total={}",
            path.chords()
                .iter()
                .map(|c| c.pitches())
                .collect::<Vec<_>>(),
            path.per_step_movements(),
            path.total_movement()
        );
    }
    for duality in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        let result = harmonize_melody(
            MelodyInput::Pitches(vec![14]),
            HarmonizeOptions {
                top_voice_offset: 0,
                duality,
                k: 200,
                ..Default::default()
            },
        );
        match result {
            Ok(paths) => {
                println!("scope {duality:?}: count={}", paths.len());
                for (i, path) in paths.iter().enumerate() {
                    println!(
                        "scope path {i}: {:?} edges={:?} total={}",
                        path.chords()
                            .iter()
                            .map(|c| c.pitches())
                            .collect::<Vec<_>>(),
                        path.per_step_movements(),
                        path.total_movement()
                    );
                }
            }
            Err(error) => println!("scope {duality:?}: {error:?}; {error}"),
        }
    }
    println!(
        "bad raw MIDI {:?}",
        harmonize_melody(MelodyInput::Pitches(vec![128]), Default::default())
    );
    let key = Pitch::new(NoteLetter::C, 0);
    let bass = [n(NoteLetter::G, 0, 3)];
    for figures in [vec![f(6, 0), f(4, 0)], vec![f(10, 0)]] {
        let r = realize(&bass, &[figures.clone()], key, Mode::Ionian)?;
        println!(
            "G3 figures {figures:?}: {r:?}; sounds={:?}",
            r[0].upper_voices
                .iter()
                .map(Note::absolute_semitones)
                .collect::<Vec<_>>()
        );
    }
    for delta in [-1, 0, 1] {
        let r = realize(
            &[n(NoteLetter::D, 0, 4)],
            &[vec![f(3, delta)]],
            Pitch::new(NoteLetter::D, 0),
            Mode::Ionian,
        )?;
        println!(
            "D major third delta {delta}: {r:?}; sounds={:?}",
            r[0].upper_voices
                .iter()
                .map(Note::absolute_semitones)
                .collect::<Vec<_>>()
        );
    }
    println!(
        "figured-bass zero {:?}",
        realize(&bass, &[vec![f(0, 0)]], key, Mode::Ionian)
    );
    println!(
        "figured-bass length {:?}",
        realize(&bass, &[], key, Mode::Ionian)
    );
    let stationary = check_first_species(
        &[n(NoteLetter::C, 0, 4), n(NoteLetter::C, 0, 4)],
        &[n(NoteLetter::C, 0, 5), n(NoteLetter::C, 0, 5)],
    )?;
    println!("stationary octaves {stationary:?}");
    let cf = [
        n(NoteLetter::C, 0, 4),
        n(NoteLetter::C, 0, 4),
        n(NoteLetter::D, 0, 4),
    ];
    for mid in [n(NoteLetter::E, 0, 4), n(NoteLetter::F, -1, 4)] {
        let cp = [n(NoteLetter::C, 0, 5), mid, n(NoteLetter::D, 0, 5)];
        println!(
            "counterpoint middle {}{} (sound={}): {:?}",
            cp[1].pitch,
            cp[1].octave,
            cp[1].absolute_semitones(),
            check_first_species(&cf, &cp)?
        );
    }
    println!(
        "counterpoint lengths {:?}",
        check_first_species(&cf, &[n(NoteLetter::C, 0, 5)])
    );
    Ok(())
}
