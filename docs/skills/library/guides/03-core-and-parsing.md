# Chords, scales, production and recognition

Construct a known kind with typed constructors. Use recognition when the program has notation or pitches whose interpretation is genuinely unknown. A recognizer's returned candidate is bounded by its table/grammar; it does not prove unique naming or reconstruct information absent from the input.

Chord and Scale keep dependent caches private. Read state through getters, and use setters which rebuild related state. Their `Notes` implementation produces `Result<Vec<Note>, Error>`; `format_notes` propagates generation failure, and `print_notes` separately exposes production or I/O error. Generation is symbolic and may exceed MIDI; a later MIDI conversion is a separate check.

Chord spelling follows a bounded core policy: the supplied root spelling is retained. For each generated non-root tone, the intended note letter is retained when its needed accidental is natural, a single sharp, or a single flat; otherwise the pitch class uses its canonical spelling. D-sharp major therefore produces D-sharp/G/A-sharp rather than the theoretical F-double-sharp. The sound is preserved, but every theoretical letter spelling is not promised. Raw `Pitch` and `Note` still store wider accidentals.

## Chord recipe, inversion and physical result

The stored interval recipe describes root-position adjacent steps for the kind. An inversion rotates tone order and anchors the bass's written octave. It does not mutate that root-position recipe into the physical gaps of the inversion.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{NoteLetter, Notes, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut chord = Chord::with_inversion(
        Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad, 1);
    assert_eq!(chord.intervals().iter().map(|i| i.semitone_count).collect::<Vec<_>>(), [4, 3]);
    assert_eq!(chord.pitch_classes_in_chord_order(), [4, 7, 0]);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|n| n.pitch.to_string()).collect::<Vec<_>>(), ["E", "G", "C"]);
    assert_eq!(notes.iter().map(|n| n.octave).collect::<Vec<_>>(), [4, 4, 5]);
    assert_eq!(notes.iter().map(|n| n.absolute_semitones()).collect::<Vec<_>>(), [64, 67, 72]);
    chord.set_kind(Quality::Minor, Number::Triad);
    assert_eq!(chord.intervals().iter().map(|i| i.semitone_count).collect::<Vec<_>>(), [3, 4]);
    assert_eq!(chord.pitch_classes_in_chord_order(), [3, 7, 0]);
    Ok(())
}
```

Chord construction normalizes inversion modulo realized tone count. `set_kind` rebuilds intervals and renormalizes inversion. `set_root` and `set_octave` change symbolic inputs. Extensions may retain repeated PCs. Count distinct pitch classes for cardinality.

`Number::Triad` is the parser's historical token for an unextended chord. It covers both tertian triads and suspended chords. Suspended extensions outside the explicit seventh cases fall back to the unextended suspended chord. Factory coverage and recognition table coverage also differ, so do not promise a complete round trip through every naming route.

## Ordered recognition is not an unordered or registered input

`identify` tries supplied Pitch roots and uses the first supplied Pitch as bass for inversion. It cannot discover a physical bass from unregistered pitches. `from_string` is a different route: remove commas, split whitespace, fully parse each Pitch token, and recognize ordered adjacent upward modular intervals. This is not generalCSV parsing.

```rust
use music_comp_mt::chord::{Chord, ChordError, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = Pitch::new(NoteLetter::C, 0);
    let e = Pitch::new(NoteLetter::E, 0);
    let g = Pitch::new(NoteLetter::G, 0);
    let found = Chord::identify(&[e, g, c]);
    let c_major = found.iter().find(|chord|
        chord.root() == c && chord.quality() == Quality::Major && chord.number() == Number::Triad)
        .ok_or("C-major candidate missing")?;
    assert_eq!(c_major.inversion(), 1);
    let from_names = Chord::from_string("C, E, G")?;
    assert_eq!((from_names.root(), from_names.quality()), (c, Quality::Major));
    assert!(matches!(Chord::from_string("E G C"),
        Err(ChordError::UnknownIntervalPattern(steps)) if steps == [3, 5]));
    assert!(matches!(Chord::from_string("C,E,G"), Err(ChordError::InvalidNote(_))));
    Ok(())
}
```

## Scale pattern and register are separate

There are 9 ScaleTypes and 14 Mode variants. Only the seven diatonic modes are rotations of Diatonic. Each named non-diatonic type accepts its corresponding named mode or None; Octatonic has no named Mode and uses None. Both directions are supported. Descending MelodicMinor uses natural-minor intervals; `absolute_intervals` still describes ascending-prefix distances of its stored recipe, rather than directed physical traversal.

`set_pattern` validates all dependent inputs before replacement. Failure leaves the previous Scale intact. Ordered scale PCs include the terminal tonic. Recognition searches mode-backed scale patterns by pitch-class containment and orders by size; it does not include Octatonic/None or establish a musical suitability judgment.

```rust
use music_comp_mt::note::{Note, NoteLetter, Notes, Pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleError, ScaleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scale = Scale::new(ScaleType::Diatonic, Pitch::new(NoteLetter::C, 1), 4,
        Some(Mode::Ionian), Direction::Ascending)?;
    let before = scale.clone();
    assert!(matches!(scale.set_pattern(ScaleType::Diatonic,
        Some(Mode::PentatonicMajor), Direction::Descending),
        Err(ScaleError::IncompatibleMode { .. })));
    assert_eq!(scale, before);
    let notes = scale.notes()?;
    assert_eq!(notes[6], Note::new(Pitch::new(NoteLetter::B, 1), 4));
    assert_eq!(notes[6].absolute_semitones(), 72);
    assert_eq!(scale.pitch_classes_in_traversal_order(), [1, 3, 5, 6, 8, 10, 0, 1]);
    scale.set_octave(u8::MAX);
    assert!(scale.notes().is_err());
    assert_eq!(scale.pitch_classes_in_traversal_order().len(), 8);
    Ok(())
}
```

## Recognizer grammar and borrowed ranges

Pitch `try_parse`/FromStr validate a complete token. `from_regex` recognizes one maximal anchored prefix; it returns a regex Match borrowing from the exact argument, with UTF-8 byte offsets into that argument. It does not trim leading whitespace. Top-level chord/scale parsers trim once and pass suffixes to their helpers. Never use a helper Match range to slice a different origin string.

Quality and mode helpers retain their specific anchored or unanchored searches. An unknown chord quality uses Major/Triad; an unrecognized extension uses Triad. Chord extension search begins after the recognized quality, within text before the first slash. The slash suffix accepts a u8 inversion reduced modulo cardinality, or a recognized spelled member bass; otherwise it falls back to root position. Trailing text after a recognized bass prefix is tolerated. These APIs are recognizers, not strict validators of every character.

Because `s` is an accidental alias, `Csus2` consumes C-sharp and defaults the kind; `C sus2` selects suspended 2. `C Major Seventh` consumes Major as quality and Seventh as extension, whereas `C minor major seventh` selects Minor/MajorSeventh. Preserve these actual rules when explaining existing behavior.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::Pitch;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "C♯minor";
    let (prefix, matched) = Pitch::from_regex(input)?;
    assert_eq!(prefix, Pitch::from_str("C#")?);
    assert_eq!((matched.start(), matched.end()), (0, 4));
    assert_eq!(&input[matched.end()..], "minor");
    assert!(Pitch::try_parse(input).is_none());
    assert!(Pitch::from_regex("C#b").is_err());
    let chord = Chord::from_regex(" C♯ minor major seventh ")?;
    assert_eq!((chord.quality(), chord.number()), (Quality::Minor, Number::MajorSeventh));
    let separated = Chord::from_regex("C sus2")?;
    let joined = Chord::from_regex("Csus2")?;
    assert_eq!(separated.quality(), Quality::Suspended2);
    assert_eq!((joined.root(), joined.quality()), (Pitch::from_str("C#")?, Quality::Major));
    Ok(())
}
```

## Validated caches on the wire

With optional serde, Chord/Scale deserialization requires their existing keys, rejects unknown/duplicate fields and validates complete cached intervals against the supplied kind/pattern. Chord wire inversion rejects an out-of-range value rather than applying the programmatic constructor's modulo policy. Scale requires mode even when its value is null. Constructor validation does not require physical note production.

The following external program requires library feature serde and a direct serde_json dependency. It checks a real semantic boundary, not merely round-trip formatting.

```rust
use music_comp_mt::chord::Chord;
use music_comp_mt::scale::Scale;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::default();
    let json = serde_json::to_value(&chord)?;
    assert_eq!(serde_json::from_value::<Chord>(json.clone())?, chord);
    let mut forged = json.clone();
    forged["inversion"] = serde_json::json!(255);
    assert!(serde_json::from_value::<Chord>(forged).is_err());
    let mut stale = json;
    stale["intervals"][0]["quality"] = serde_json::json!("Minor");
    assert!(serde_json::from_value::<Chord>(stale).is_err());
    let mut missing = serde_json::to_value(Scale::default())?;
    missing.as_object_mut().ok_or("scale must serialize as object")?.remove("mode");
    assert!(serde_json::from_value::<Scale>(missing).is_err());
    Ok(())
}
```

Raw Pitch/Note/Interval and passive report records have different contracts. A derived Deserialize on a report does not rerun its calculation or certify related totals. Do not extrapolate cache/unknown-field rules from Chord to every public type.

Owners: [Chord](../../../../crates/mt/src/chord/mod.rs), [Scale](../../../../crates/mt/src/scale/mod.rs), [Mode vocabulary/search](../../../../crates/mt/src/scale/mode.rs), [Notes](../../../../crates/mt/src/note/mod.rs). Tests: [Chord identification](../../../../crates/mt/tests/chord/test_identify.rs), [Chord regex](../../../../crates/mt/tests/chord/test_regex.rs), [Scale patterns](../../../../crates/mt/tests/scale/test_scale.rs), [Scale identification](../../../../crates/mt/tests/scale/test_identify.rs), [Notes consumers](../../../../crates/mt/tests/note/test_notes_trait.rs). Inline core_sound_contract tests in the Chord/Scale owners exercise cache/ordering/atomic invariants.
