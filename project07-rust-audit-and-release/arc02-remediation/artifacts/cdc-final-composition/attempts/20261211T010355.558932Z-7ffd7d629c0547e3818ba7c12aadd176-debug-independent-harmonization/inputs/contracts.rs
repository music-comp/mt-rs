//! Independent A10 contract composition: written quality, key defaults and parser boundaries.
use music_comp_mt::{
    chord::Chord,
    counterpoint::check_first_species,
    figured_bass::{realize, Figure},
    interval::{Interval, Number, Quality},
    note::{
        parse_midi_pitch, Note,
        NoteLetter::{self, *},
        Notes, Pitch,
    },
    scale::Mode,
    voice_leading::minimal_movement,
};
use serde_json::json;
fn n(l: NoteLetter, a: i8, o: u8) -> Note {
    Note::new(Pitch::new(l, a), o)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = n(C, 0, 4);
    let cases = vec![
        ("empty", vec![], vec![]),
        ("fifth_upper", vec![c.clone()], vec![n(G, 0, 4)]),
        ("fifth_lower", vec![n(C, 0, 5)], vec![n(F, 0, 4)]),
        (
            "compound_octave_endpoint",
            vec![c.clone()],
            vec![n(C, 0, 6)],
        ),
        ("altered_unison", vec![c.clone()], vec![n(B, 1, 3)]),
        (
            "compound_third",
            vec![c.clone(); 3],
            vec![c.clone(), n(E, 0, 5), c.clone()],
        ),
        (
            "same_sound_fourth",
            vec![c.clone(); 3],
            vec![c.clone(), n(F, -1, 4), c.clone()],
        ),
        (
            "reversed_sound",
            vec![c.clone(); 3],
            vec![c.clone(), n(E, -8, 4), c.clone()],
        ),
        (
            "out_of_midi",
            vec![n(C, 0, 0); 3],
            vec![n(C, 0, 0), n(E, 0, 255), n(C, 0, 0)],
        ),
        (
            "parallel_displaced_fifth",
            vec![c.clone(), n(D, 0, 4)],
            vec![n(G, 0, 4), n(A, 0, 5)],
        ),
        (
            "oblique",
            vec![c.clone(), c.clone()],
            vec![n(G, 0, 4), n(G, 0, 5)],
        ),
        (
            "contrary",
            vec![c.clone(), n(D, 0, 4)],
            vec![n(C, 0, 5), n(D, 0, 4)],
        ),
        (
            "crossing_after_touch",
            vec![c.clone(); 4],
            vec![n(C, 0, 5), c.clone(), n(C, 0, 3), n(C, 0, 5)],
        ),
        (
            "ordered_all",
            vec![c.clone(), n(D, 0, 4), n(E, 0, 4)],
            vec![n(G, 0, 4), n(A, 0, 4), n(D, 0, 4)],
        ),
    ];
    let mut reports = vec![];
    for (label, cf, cp) in cases {
        let report = check_first_species(&cf, &cp)?;
        reports.push(json!({"label":label,"cf":cf,"cp":cp,"report":report}));
    }
    assert!(check_first_species(std::slice::from_ref(&c), &[]).is_err());
    let figures = vec![vec![
        Figure {
            interval: 10,
            accidental: 0,
        },
        Figure {
            interval: 3,
            accidental: 0,
        },
    ]];
    let f = realize(
        &[n(D, 1, 4)],
        &figures,
        Pitch::new(G, 1),
        Mode::HarmonicMinor,
    )?;
    assert_eq!(f[0].upper_voices, [n(F, 2, 4), n(F, 2, 5)]);
    assert_eq!(
        f[0].upper_voices
            .iter()
            .map(Note::absolute_semitones)
            .collect::<Vec<_>>(),
        [67, 79]
    );
    let delta = realize(
        &[n(D, 1, 4)],
        &[vec![
            Figure {
                interval: 3,
                accidental: -1,
            },
            Figure {
                interval: 10,
                accidental: 0,
            },
        ]],
        Pitch::new(G, 1),
        Mode::HarmonicMinor,
    )?;
    assert_eq!(delta[0].upper_voices, [n(F, 1, 4), n(F, 2, 5)]);
    assert!(realize(
        std::slice::from_ref(&c),
        &[],
        Pitch::new(C, 0),
        Mode::Ionian
    )
    .is_err());
    assert!(realize(
        std::slice::from_ref(&c),
        &[vec![Figure {
            interval: 0,
            accidental: 0
        }]],
        Pitch::new(C, 0),
        Mode::Ionian
    )
    .is_err());
    assert!(realize(
        std::slice::from_ref(&c),
        &[vec![Figure {
            interval: 3,
            accidental: 0
        }]],
        Pitch::new(C, 0),
        Mode::Chromatic
    )
    .is_err());
    let text = " C♯ minor major seventh ";
    let chord = Chord::from_regex(text)?;
    let notes = chord.notes()?;
    assert_eq!(
        notes
            .iter()
            .map(|x| x.pitch.to_string())
            .collect::<Vec<_>>(),
        ["C#", "E", "G#", "B#"]
    );
    let (p, m) = Pitch::from_regex("C♯ rest")?;
    assert_eq!(p, Pitch::new(C, 1));
    assert_eq!(&"C♯ rest"[m.start()..m.end()], "C♯");
    assert_eq!(m.end(), 4);
    assert!("C♯ rest".parse::<Pitch>().is_err());
    assert!(Pitch::from_regex(" C").is_err());
    assert_eq!(parse_midi_pitch("B#3")?, 60);
    assert_eq!(parse_midi_pitch("Cb4")?, 59);
    assert!(parse_midi_pitch("B#9").is_err());
    assert!(n(C, -128, 0).midi_pitch().is_err());
    for semitones in 0..=255 {
        let interval = Interval::new(semitones, Quality::Perfect, Number::Unison, None);
        let p = Pitch::new(B, 127);
        assert_eq!(
            i16::from(p.transpose_up(&interval).as_u8()),
            (138 + i16::from(semitones)).rem_euclid(12)
        );
        assert_eq!(
            i16::from(p.transpose_down(&interval).as_u8()),
            (138 - i16::from(semitones)).rem_euclid(12)
        );
    }
    let from = [n(C, -128, 0), n(B, 127, 255), n(C, 0, 4)];
    let to = [n(C, 0, 5), n(D, -128, 0), n(A, 127, 255)];
    let assignment = minimal_movement(&from, &to)?;
    assert_eq!(assignment.movements.len(), 3);
    assert_eq!(assignment.total_distance, 16);
    assert!(minimal_movement(&from, &to[..2]).is_err());
    // Passive diagnostic/report DTOs intentionally permit caller-authored values.
    let passive: music_comp_mt::counterpoint::CounterpointResult = serde_json::from_value(
        json!({"valid":true,"violations":[{"position":999,"rule":"custom","description":"caller value"}]}),
    )?;
    assert!(passive.valid && !passive.violations.is_empty());
    println!(
        "{}",
        json!({"counterpoint":reports,"figured_double_accidentals":f,"figured_delta":delta,"assignment":assignment,"parser_and_256_interval_arithmetic":true,"passive_dto_exception":true})
    );
    Ok(())
}
