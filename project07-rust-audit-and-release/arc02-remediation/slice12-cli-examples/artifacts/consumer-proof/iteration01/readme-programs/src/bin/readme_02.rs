fn main() -> Result<(), Box<dyn std::error::Error>> {
    use music_comp_mt::counterpoint::check_first_species;
    use music_comp_mt::note::{Note, NoteLetter, Pitch};

    let note = |letter, octave| Note::new(Pitch::new(letter, 0), octave);
    let cantus = [
        note(NoteLetter::C, 4),
        note(NoteLetter::D, 4),
        note(NoteLetter::E, 4),
        note(NoteLetter::D, 4),
        note(NoteLetter::C, 4),
    ];
    let counterpoint = [
        note(NoteLetter::C, 5),
        note(NoteLetter::B, 4),
        note(NoteLetter::C, 5),
        note(NoteLetter::B, 4),
        note(NoteLetter::C, 5),
    ];
    let result = check_first_species(&cantus, &counterpoint)?;
    assert!(result.valid);
    assert!(result.violations.is_empty());
    Ok(())
}
