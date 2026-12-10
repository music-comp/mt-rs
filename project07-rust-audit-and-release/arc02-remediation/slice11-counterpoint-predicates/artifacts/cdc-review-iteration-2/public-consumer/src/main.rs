use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::note::{Note, NoteLetter::C, Pitch};
fn main() {
    let note = |accidental, octave| Note::new(Pitch::new(C, accidental), octave);
    let cases = [
        ("reversed_sound_written_octave", note(0, 4), note(-24, 5), vec![(0, "dissonance"), (0, "opening"), (0, "closing")]),
        ("reversed_sound_written_octave_swapped", note(-24, 5), note(0, 4), vec![(0, "dissonance"), (0, "opening"), (0, "closing")]),
        ("ordinary_upper_octave", note(0, 4), note(0, 5), vec![]),
        ("ordinary_lower_octave", note(0, 5), note(0, 4), vec![]),
    ];
    let mut mismatches = 0;
    for (label, cf_note, cp_note, expected) in cases {
        let cf = [cf_note];
        let cp = [cp_note];
        let cf_before = cf.clone();
        let cp_before = cp.clone();
        let report = check_first_species(&cf, &cp).expect("equal symbolic inputs must be analyzable");
        let actual: Vec<_> = report.violations.iter().map(|v| (v.position, v.rule.as_str())).collect();
        println!("{label}: sounds={:?}, valid={}, actual={actual:?}, required={expected:?}", [cf[0].absolute_semitones(), cp[0].absolute_semitones()], report.valid);
        assert_eq!(report.valid, actual.is_empty());
        assert_eq!(cf, cf_before);
        assert_eq!(cp, cp_before);
        if actual != expected { mismatches += 1; }
    }
    assert_eq!(mismatches, 0, "public exact endpoint contract mismatches");
}
