# A — Composition notebook

Run `consumer/src/bin/a_notebook.rs` using the command in `report.md`. It is a standalone binary using an empty-default-feature path dependency on the supplied library. The separate application owns its Cargo.lock. `Notes` must be imported to call `notes()`; its associated production error composes with `?` into the program's boxed error. `Note` is Clone, not Copy; compare borrowed bindings before moving them into the display slice.

## Spelling, register and sound

The run prints `(written note, pitch class, signed absolute sound)`:

| Written note | PC | Sound |
| --- | ---: | ---: |
| Cb4 | 11 | 59 |
| B3 | 11 | 59 |
| B4 | 11 | 71 |

Cb4 and B3 are structurally unequal but their pitches are enharmonic and they sound alike. B4 is an octave higher. `Note` Display omits register, so the program deliberately formats `note.pitch` plus `note.octave`. Signed sound is a wider domain than MIDI; optional MIDI conversion is a separate checked boundary.

`Interval::between` takes spelled Pitches, not registered Notes. F→B is an augmented fourth and F→Cb a diminished fifth, each six semitones. Their diatonic letter distances differ. C→C## returns `InvalidInterval`: the current single-quality interval vocabulary cannot express this doubly augmented unison.

First-inversion C major has the unchanged root-position adjacent recipe `[4,3]`, ordered PCs `[4,7,0]`, and registered notes E4/G4/C5 at `[64,67,72]`. The inversion rotates the tone order; that recipe is not the physical gaps of the inversion.

C-sharp Ionian is C#4/D#4/E#4/F#4/G#4/A#4/B#4/C#5, sounds `[61,63,65,66,68,70,72,73]`, and ordered PCs `[1,3,5,6,8,10,0,1]`. The terminal tonic is retained. B#4 remains written B#4 while sounding at 72.

## Construction and recognition

Use typed `Chord::with_inversion` and `Scale::new` when the application already knows the musical kind. They expose the domain choices to Rust's type system and avoid guessing notation. Scale pattern compatibility and physical note production remain fallible.

`Chord::identify(&[E,G,C])` returns a C-major triad candidate with inversion 1. It interprets the first supplied Pitch as bass; unregistered names cannot establish an actual physical bass. `Chord::from_string("C, E, G")` constructs recognized root-position C major. This route removes commas, splits whitespace, parses each whole Pitch token, and recognizes adjacent ascending modular intervals. It is not a general unordered-set recognizer or a CSV parser. `"E G C"` fails with `UnknownIntervalPattern([3,5])`, while `"C,E,G"` fails with `InvalidNote("CEG")`.

`Chord::from_regex` is a notation recognizer with bounded grammar, prefix/default behavior and a different purpose from strict token parsing. `"H minor"` fails with `InvalidRegex`. Successful recognition is neither a unique analysis nor a promise that every constructor recipe has a recognized notation round trip.

## Contextual harmony

The C-Ionian diatonic triads are C major, D minor, E minor, F major, G major, A minor and B diminished, with recorded degrees 1–7 and `Number::Triad`. The complete returned records are in the A raw stdout.

C minor, PCs `[0,3,7]`, receives `RomanNumeral { degree:1, label:"i", quality:Minor, number:Triad }` in C major. This labels the supplied root and kind: it does not certify that Eb belongs to C Ionian. A C#-rooted triad gets `None` because its root is not a diatonic degree.

D major receives `V/V`, target degree 5 and target G-major triad. That recognizes a major/dominant-kind root a fifth above a non-I target; it does not observe a subsequent resolution. C minor gives no secondary-dominant relation.

Separate transformations of C major produce:

| Operation | Triad | PCs | Default registered sounds |
| --- | --- | --- | --- |
| P | C minor | `[0,3,7]` | `[60,63,67]` |
| R | A minor | `[9,0,4]` | `[69,72,76]` |
| L | E minor | `[4,7,11]` | `[64,67,71]` |

The operations construct new root-position/default-register results with canonical PC spelling. They do not preserve a custom register/inversion. P on a seventh fails with `NRError("Neo-Riemannian operations only apply to major/minor triads")`.

## Other exercised failures

`Scale::new(Diatonic, ..., PentatonicMajor, ...)` rejects `IncompatibleMode`. Setting the inverted chord's octave to 255 leaves a symbolic chord but `notes()` rejects its unrepresentable C at absolute semitone 3084. C# Ionian at written octave 255 similarly fails note production for C# at absolute semitone 3085. `parse_midi_pitch("H4")` returns `InvalidPitch`, and `"Cb-1"` returns `MidiPitchOutOfRange { absolute_semitones:-1 }`. These are expected domain failures printed by a successfully running consumer, distinct from process failures.

Sources used: manual orientation, representations, core/parsing and harmony/analysis guides; `harmony/diatonic.rs`, `analysis/roman.rs`, `analysis/secondary.rs`, module export owners, and executable consumer observations.
