use music_comp_mt::counterpoint::{check_first_species, CounterpointError, CounterpointResult};
use music_comp_mt::note::{Note, NoteLetter, Pitch};

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn sequence(report: &CounterpointResult) -> Vec<(usize, &str)> {
    report.violations.iter().map(|v| (v.position, v.rule.as_str())).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{A, B, C, D, E, F, G};
    let cf = [n(C, 0, 4), n(D, 0, 4), n(E, 0, 4), n(D, 0, 4), n(C, 0, 4)];
    let cp = [n(C, 0, 5), n(B, 0, 4), n(C, 0, 5), n(B, 0, 4), n(C, 0, 5)];
    let clean = check_first_species(&cf, &cp)?;
    assert!(clean.valid);
    assert!(clean.violations.is_empty());
    assert!(check_first_species(&cp, &cf)?.valid);
    assert!(check_first_species(&[], &[])?.valid);

    let category_cf = [n(C, 0, 4), n(D, 0, 4), n(E, 0, 4)];
    let category_cp = [n(G, 0, 4), n(A, 0, 4), n(D, 0, 4)];
    let report = check_first_species(&category_cf, &category_cp)?;
    assert!(!report.valid);
    assert_eq!(sequence(&report), vec![
        (2, "dissonance"), (2, "voice_crossing"),
        (2, "closing"), (1, "parallel_perfect"),
    ]);
    assert!(report.violations.iter().all(|v| !v.description.is_empty()));

    let frame_cf = [n(C, 0, 4), n(C, 0, 4), n(D, 0, 4)];
    let third = [n(C, 0, 5), n(E, 0, 4), n(D, 0, 5)];
    let fourth = [n(C, 0, 5), n(F, -1, 4), n(D, 0, 5)];
    assert_eq!(third[1].absolute_semitones(), fourth[1].absolute_semitones());
    assert!(check_first_species(&frame_cf, &third)?.valid);
    assert_eq!(sequence(&check_first_species(&frame_cf, &fourth)?), vec![(1, "dissonance")]);

    let singleton = check_first_species(&[n(C, 0, 4)], &[n(G, 0, 4)])?;
    assert_eq!(sequence(&singleton), vec![(0, "closing")]);
    let touching = check_first_species(
        &[n(C, -1, 4), n(C, 0, 4)], &[n(B, 0, 3), n(G, 0, 4)],
    )?;
    assert_eq!(sequence(&touching), vec![(0, "dissonance"), (0, "opening"), (1, "closing")]);
    let leading_touch = check_first_species(
        &[n(C, 0, 4), n(C, 0, 4), n(C, 0, 4), n(C, 0, 4)],
        &[n(C, 0, 4), n(E, 0, 4), n(C, 0, 4), n(A, 0, 3)],
    )?;
    assert_eq!(sequence(&leading_touch), vec![(3, "voice_crossing"), (3, "closing")]);

    match check_first_species(&[n(C, 0, 4)], &[]) {
        Err(error @ CounterpointError::LengthMismatch { cantus_firmus: 1, counterpoint: 0 }) => {
            assert_eq!(error.to_string(), "counterpoint length mismatch: cantus firmus has 1 notes, counterpoint has 0 notes");
        }
        Err(other) => return Err(other.into()), // Future non_exhaustive variants.
        Ok(_) => return Err("expected a length mismatch".into()),
    }
    Ok(())
}
