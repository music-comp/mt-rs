//! Compare public observations from the extracted candidate and registry 0.9.0.
//! Both libraries receive identical musical inputs. No local pitch arithmetic.
use music_comp_mt::note as current;
use released::note as previous;

fn main() {
    for letter in ["C", "D", "E", "F", "G", "A", "B"] {
        let now = current::Pitch::try_parse(letter).unwrap();
        let old = previous::Pitch::try_parse(letter).unwrap();
        for accidental in i8::MIN..=i8::MAX {
            let a = current::Pitch::new(now.letter, accidental);
            let b = previous::Pitch::new(old.letter, accidental);
            assert_eq!(a.as_u8(), b.as_u8(), "{letter} {accidental}");
            for octave in u8::MIN..=u8::MAX {
                let x = current::Note::new(a, octave);
                let y = previous::Note::new(b, octave);
                assert_eq!(x.absolute_semitones(), y.absolute_semitones(), "{x:?}");
                #[cfg(feature = "midi")]
                assert_eq!(
                    format!("{:?}", x.midi_pitch()),
                    format!("{:?}", y.midi_pitch()),
                    "{x:?}"
                );
            }
        }
    }
    println!(
        "Seven letters, every i8 alteration and every u8 written octave. MIDI feature {}",
        cfg!(feature = "midi")
    );
    for pitch in [
        "B", "Cb", "C♭", "B#", "B♯", "c", "Fs", "ES", "Cx", "F𝄪", "Dbb", "Ebb", "E♭♭", "E𝄫", "Eb#",
        "H",
    ] {
        for octave in [
            "-32769", "-32768", "-1", "0", "2", "3", "4", "9", "255", "256", "32767", "32768", "",
        ] {
            let text = format!("{pitch}{octave}");
            assert_eq!(
                format!("{:?}", current::parse_registered_note(&text)),
                format!("{:?}", previous::parse_registered_note(&text)),
                "{text}"
            );
            assert_eq!(
                format!("{:?}", current::parse_midi_pitch(&text)),
                format!("{:?}", previous::parse_midi_pitch(&text)),
                "{text}"
            );
        }
    }
    for n in -1..=128 {
        assert_eq!(
            format!("{:?}", current::midi_name(n)),
            format!("{:?}", previous::midi_name(n)),
            "{n}"
        );
    }
    for n in u8::MIN..=u8::MAX {
        assert_eq!(
            current::Pitch::from_u8(n).to_string(),
            previous::Pitch::from_u8(n).to_string(),
            "{n}"
        );
        assert_eq!(
            current::Pitch::from_u8_with_direction(n, music_comp_mt::scale::Direction::Descending)
                .to_string(),
            previous::Pitch::from_u8_with_direction(n, released::scale::Direction::Descending)
                .to_string(),
            "{n}"
        );
    }
    println!("Registered tokens, range errors, MIDI names and pitch spellings agree with 0.9.0.");
    for text in ["Ebb4", "E♭♭4", "E𝄫4", "D4"] {
        println!("{text} gives {:?}", current::parse_registered_note(text));
    }
}
