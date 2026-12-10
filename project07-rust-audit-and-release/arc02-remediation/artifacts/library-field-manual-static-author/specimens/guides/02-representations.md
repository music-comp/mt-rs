# Spelling, sound, pitch classes and MIDI

Static specimen at source4871c6b; complete programs below have not compiled or run in this preparation. Revalidate at accepted13 before integrating. Links target this guide's intended repository location under docs/skills/library/guides.

Start by deciding which information the task needs. A spelling answers “which written note?” A pitch class forgets register and enharmonic spelling. A signed sound coordinate keeps register while allowing values outside MIDI. A physical MIDI value adds the finite0..127 requirement.

| Value | Preserves | Deliberately does not establish |
| --- | --- | --- |
| `Pitch { letter, accidental }` | A–G letter and signed i8 alteration | Register, MIDI validity, unique spelling of a PC |
| `Note { pitch, octave }` | Exact Pitch and u8 written octave | Finite MIDI validity |
| `Pitch::as_u8()` | Sound modulo12 | Spelling and octave |
| `Note::absolute_semitones()` | Signed i16 sound | MIDI validity or spelling identity |
| checked MIDI conversion | Sound in0..127 | Recovery of the original spelling |
| `PcChord` | Exactly4 distinct sorted PCs0..11 | Original root, traversal, register, OTH legality |
| `PcStack` | Named legal ordered4-PC traversal | Physical register |
| `VoicedChord` | Strictly ascending4 MIDI voices | Distinct projected PCs or legal OTH stacking |

For a stored Note, sound is `12*(written_octave+1)+natural_letter_offset+accidental`, with arithmetic widened before addition. The accidental is applied before reducing modulo12. Cb4 therefore sounds like B3, not B4. A structural equality check still distinguishes those written notes.

The default-feature program below demonstrates both preserved information and loss. `parse_midi_pitch` is available without enabling `midi`; it can read a signed textual octave that raw Note's u8 octave cannot store.

```rust
use music_comp_mt::note::{parse_midi_pitch, Note, NoteError, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cb4 = Note::new(Pitch::new(NoteLetter::C, -1), 4);
    let b3 = Note::new(Pitch::new(NoteLetter::B, 0), 3);
    let b4 = Note::new(Pitch::new(NoteLetter::B, 0), 4);
    let bs4 = Note::new(Pitch::new(NoteLetter::B, 1), 4);
    let c5 = Note::new(Pitch::new(NoteLetter::C, 0), 5);
    assert_ne!(cb4, b3);
    assert!(cb4.pitch.is_enharmonic_to(&b3.pitch));
    assert_eq!((cb4.absolute_semitones(), b3.absolute_semitones()), (59, 59));
    assert_eq!(b4.absolute_semitones() - cb4.absolute_semitones(), 12);
    assert_eq!((bs4.absolute_semitones(), c5.absolute_semitones()), (72, 72));
    assert_eq!(cb4.to_string(), "Cb"); // Display deliberately omits octave.
    assert_eq!(parse_midi_pitch("C-1")?, 0);
    assert_eq!(parse_midi_pitch("B#3")?, 60);
    assert!(matches!(parse_midi_pitch("Cb-1"),
        Err(NoteError::MidiPitchOutOfRange { absolute_semitones: -1 })));
    assert!(matches!(parse_midi_pitch("H4"), Err(NoteError::InvalidPitch)));
    Ok(())
}
```

With the library's `midi` feature enabled, Note gains a separate checked conversion. A valid symbolic Note can fail that conversion. Its sound is neither clamped nor wrapped.

```rust
use music_comp_mt::note::{Note, NoteError, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c4 = Note::new(Pitch::new(NoteLetter::C, 0), 4);
    assert_eq!(c4.midi_pitch()?, 60);
    let high = Note::new(Pitch::new(NoteLetter::C, 0), 10);
    assert_eq!(high.absolute_semitones(), 132);
    assert!(matches!(high.midi_pitch(),
        Err(NoteError::MidiPitchOutOfRange { absolute_semitones: 132 })));
    assert_eq!(high.octave, 10);
    Ok(())
}
```

For an external consumer, configure the optional conversion explicitly:

```toml
[dependencies]
music-comp-mt = { path = "/path/to/mt-rs/crates/mt", features = ["midi"] }
```

Replace the illustrative checkout path with the actual clone. Use the final accepted published version for a registry consumer. This guide does not assume that an unreleased0.7 package is already available.

`PitchSymbol` is a convenience vocabulary of21 spellings, rather than every Pitch. General Pitch supports i8 accidentals; use `Pitch::new` or complete-token parsing for spellings outside the enum. PitchSymbol Display uses Unicode accidentals, while Pitch/Note Display uses ASCII #/b. Display text is presentation, not a wire encoding of register.

`Interval::between` accepts Pitch references and has no register. It combines ascending letter distance modulo7 with ascending chromatic distance modulo12, and supports standard single qualities. Thus F→B and F→Cb have equal chromatic size but distinct written numbers/qualities. This is different from subtracting two Note sound coordinates.

```rust
use music_comp_mt::interval::{Interval, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Pitch::new(NoteLetter::F, 0);
    let b = Pitch::new(NoteLetter::B, 0);
    let cb = Pitch::new(NoteLetter::C, -1);
    let fourth = Interval::between(&f, &b)?;
    let fifth = Interval::between(&f, &cb)?;
    assert_eq!(fourth.semitone_count, 6);
    assert_eq!(fifth.semitone_count, 6);
    assert_eq!((fourth.number, fourth.quality), (Number::Fourth, Quality::Augmented));
    assert_eq!((fifth.number, fifth.quality), (Number::Fifth, Quality::Diminished));
    Ok(())
}
```

When maintaining a conversion, check the boundary it promises. A valid symbolic pattern can fail to realize its chosen spelling in a u8 written octave. A valid four-MIDI carrier can fail four-distinct-PC projection. A valid four-PC set can have no legal OTH stack. One successful constructor does not silently certify all downstream domains.

Implementation: [note production and MIDI](../../../../crates/mt/src/note/mod.rs), [Pitch arithmetic/parser](../../../../crates/mt/src/note/pitch.rs), [finite convenience spellings](../../../../crates/mt/src/note/pitch_symbol.rs), [letter-aware interval](../../../../crates/mt/src/interval/mod.rs). Tests: [Note](../../../../crates/mt/tests/note/test_note.rs), [enharmonic boundaries](../../../../crates/mt/tests/note/test_enharmonic.rs), [interval distinctions](../../../../crates/mt/tests/interval/test_between.rs). These are navigation anchors, not a claim those tests ran here.
