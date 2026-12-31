//! Compare legacy operations against the released library on identical inputs.
use music_comp_mt::{interval as new, note::Pitch};
use released::{interval as old, note::Pitch as OldPitch};

fn main() {
    for n in u8::MIN..=u8::MAX {
        let a = new::Interval::new(n, new::Quality::Major, new::Number::Second, None);
        let b = old::Interval::new(n, old::Quality::Major, old::Number::Second, None);
        assert_eq!(a.is_compound(), b.is_compound(), "{n}");
        assert_eq!(
            format!("{:?}", a.simple()),
            format!("{:?}", b.simple()),
            "{n}"
        );
        assert_eq!(
            format!("{:?}", a.invert()),
            format!("{:?}", b.invert()),
            "{n}"
        );
        assert_eq!(
            format!("{:?}", new::Interval::from_semitone(n)),
            format!("{:?}", old::Interval::from_semitone(n)),
            "{n}"
        );
    }
    println!("Legacy constructors, compound status, simplification and inversion agree for every u8 count.");

    let mut pitches = Vec::new();
    for name in ["A", "B", "C", "D", "E", "F", "G"] {
        let a = Pitch::try_parse(name).unwrap();
        let b = OldPitch::try_parse(name).unwrap();
        for alteration in i8::MIN..=i8::MAX {
            pitches.push((
                Pitch::new(a.letter, alteration),
                OldPitch::new(b.letter, alteration),
            ));
        }
    }
    for (a, b) in &pitches {
        if matches!(a.accidental, i8::MIN | -2..=2 | i8::MAX) {
            for octave in [0, 1, 4, 254, 255] {
                let x = music_comp_mt::note::Note::new(*a, octave);
                let y = released::note::Note::new(*b, octave);
                for n in u8::MIN..=u8::MAX {
                    let i = new::Interval::new(n, new::Quality::Major, new::Number::Second, None);
                    let j = old::Interval::new(n, old::Quality::Major, old::Number::Second, None);
                    assert_eq!(
                        format!("{:?}", i.second_note_from(x.clone())),
                        format!("{:?}", j.second_note_from(y.clone())),
                        "{x:?} up by {n}"
                    );
                    assert_eq!(
                        format!("{:?}", i.second_note_down_from(x.clone())),
                        format!("{:?}", j.second_note_down_from(y.clone())),
                        "{x:?} down by {n}"
                    );
                }
            }
        }
        for (c, d) in &pitches {
            assert_eq!(
                format!("{:?}", new::Interval::between(a, c)),
                format!("{:?}", old::Interval::between(b, d)),
                "{a:?} to {c:?}"
            );
        }
    }
    println!(
        "Legacy pitch-only measurement agrees for all ordered pairs of the {} spellings.",
        pitches.len()
    );
    println!(
        "Ascending and descending moves agree for sampled spellings and octaves at every u8 count."
    );
}
