use music_comp_mt::counterpoint::check_first_species;
use music_comp_mt::note::{Note, NoteLetter, Pitch};
fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn main() {
    use NoteLetter::*;
    let cases = [
        ("closing_perfect_fifth_contrary", vec![n(C,0,4),n(D,0,4)], vec![n(C,0,5),n(A,0,4)]),
        ("closing_octave_control", vec![n(C,0,4),n(D,0,4)], vec![n(C,0,5),n(D,0,5)]),
        ("enharmonic_diminished_fourth_middle", vec![n(C,0,4),n(C,0,4),n(D,0,4)], vec![n(C,0,5),n(F,-1,4),n(D,0,5)]),
        ("enharmonic_major_third_middle_control", vec![n(C,0,4),n(C,0,4),n(D,0,4)], vec![n(C,0,5),n(E,0,4),n(D,0,5)]),
    ];
    for (label, cf, cp) in cases {
        let result = check_first_species(&cf,&cp);
        println!("{label}: valid={}, violations={:?}", result.valid, result.violations);
    }
}
