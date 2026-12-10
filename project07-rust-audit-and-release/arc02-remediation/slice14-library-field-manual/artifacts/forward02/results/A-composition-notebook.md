# A — Composition notebook

The complete runnable program is `notebook/src/bin/a.rs`, with its own workspace manifest and lock. `A-output.txt` preserves the successful final stdout. Each value below was observed against the supplied local 0.7.0 candidate with Rust 1.100.1 and no library features.

Reproduce from the actual consumer directory (the absolute manifest also selects the package):

```sh
cd /private/tmp/mt-rs-slice14-forward-02/results/notebook
RUSTUP_TOOLCHAIN=1.100.1 CARGO_TARGET_DIR=/private/tmp/mt-rs-slice14-forward-02-target cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/results/notebook/Cargo.toml --bin a
```

## Spelling, order and sound

`Pitch` retains the letter and accidental. `Note` adds a written `u8` octave; its `Display` omits the octave, so the notebook prints `(spelling, octave, signed sound)` explicitly. These sound coordinates are not automatically checked MIDI.

| Written object | Signed sound |
| --- | --- |
| Cb4 | 59 |
| B3 | 59 |
| B4 | 71 |

Cb4 and B3 are structurally unequal Notes with the same sound. B4 sounds twelve semitones above Cb4. Accidentals apply before reducing modulo 12: the flat takes C4 across the octave boundary.

`Interval::between` works on spelled Pitches without register. F→B returns augmented fourth, six semitones; F→Cb returns diminished fifth, also six. Letter distance supplies the interval number. This operation is not subtraction of registered notes.

The first-inversion C-major triad has ordered PCs `[4,7,0]` and Notes E4/G4/C5, sounds `[64,67,72]`. Its stored adjacent root-position recipe remains major-third/minor-third `[4,3]`; it does not become the physical inverted gaps `[3,5]`.

C-sharp Ionian ascending from written octave 4 returns C#4, D#4, E#4, F#4, G#4, A#4, B#4, C#5, sounds `[61,63,65,66,68,70,72,73]`. Its ordered PCs include the final tonic: `[1,3,5,6,8,10,0,1]`. B#4 retains its written octave while sounding at C5.

## Construction and recognition

When the program knows the root, quality and kind, use `Chord::with_inversion` or `Chord::new`; when it knows the pattern, use fallible `Scale::new`. These express the intended musical kind directly. Chord construction itself is infallible, but subsequent Note production can fail when its spelling/register cannot be represented. Scale construction separately checks type/mode compatibility.

When pitches arrive as unknown notation, `Chord::identify(&[E,G,C])` returns a C-major triad candidate with inversion 1. The first supplied unregistered pitch acts as bass; this does not establish the lowest physical note in an arbitrary performance. Here the actual candidate list contains just that chord.

`Chord::from_string("C, E, G")` returns root-position C major, realized as C4/E4/G4 with sounds `[60,64,67]`. It removes commas, then splits whitespace and recognizes adjacent upward modular intervals. Consequently `"E G C"` is not the same operation as `identify`: its adjacent pattern `[3,5]` is unsupported. `"C,E,G"` becomes the invalid single token `CEG`. Use the API whose input contract matches the information you have. The separate `from_regex` notation recognizer used by the CLI has permissive vocabulary/default rules; it is not a strict general notation validator.

## D-sharp major and letter-aware analysis

The typed `Chord::new(D#, Major, Triad)` returns ordered PCs `[3,7,10]`, actual Notes D#4/G4/A#4 and sounds `[63,67,70]`. The chord preserves its supplied root and supports intended non-root letters when their accidentals need at most one sharp/flat. A double accidental requirement falls back to the canonical PC spelling, so G replaces theoretical F##.

The returned D#→G is therefore a diminished fourth in `Interval::between`, four semitones. The independently constructed theoretical D#→F## is a major third, also four semitones. Both observed results are correct for their respective spellings. A chord quality/recipe and letter-aware analysis of its returned names answer distinct questions; never infer that this constructor promises all theoretical tertian spellings.

## Contextual harmony

The C-Ionian diatonic triads returned by `harmony::diatonic_triads` are C major, D minor, E minor, F major, G major, A minor and B diminished, degrees 1–7. Full chord records are in the output.

C minor in C Ionian receives `RomanNumeral { degree:1, label:"i", quality:Minor, number:Triad }`. Its PCs `[0,3,7]` contain Eb outside C major. The label checks the root degree and supplied quality, rather than certifying complete scale membership.

D major receives `SecondaryDominant { label:"V/V", target_degree:5, target_chord:G-major }`. It recognizes a dominant-root relationship to the diatonic G chord; it does not inspect a later resolution.

The three independent operations from C major are:

| Operation | Returned chord | Returned registered sounds |
| --- | --- | --- |
| P, parallel | C minor: C4/Eb4/G4 | `[60,63,67]` |
| R, relative | A minor: A4/C5/E5 | `[69,72,76]` |
| L, leading-tone exchange | E minor: E4/G4/B4 | `[64,67,71]` |

These return newly constructed root-position chords at default register with canonical-PC roots. They do not preserve a custom inversion, register or every original spelling.

## Unsuccessful inputs and limits

The program executes and prints all these actual failures:

| Request | Actual outcome | Meaning |
| --- | --- | --- |
| MIDI text H4 | `InvalidPitch` | Invalid note syntax |
| MIDI text Cb-1 | `MidiPitchOutOfRange { absolute_semitones:-1 }` | Sound is below finite MIDI |
| Written C→D#### | `InvalidInterval` | Required quality is outside the supported standard qualities |
| Ordered names E G C | `UnknownIntervalPattern([3,5])` | No recognition table entry for those adjacent steps |
| Names C,E,G | `InvalidNote("CEG")` | Comma removal leaves one token |
| Diatonic + PentatonicMajor | `IncompatibleMode` with those fields | Incompatible typed pattern |
| First-inversion C major at written octave 255 | `Note(UnrepresentableNote { pitch:C, absolute_semitones:3084 })` | C256 cannot fit a stored Note octave |
| C# Ionian at written octave 255 | `Note(UnrepresentableNote { pitch:C#, absolute_semitones:3085 })` | Terminal C#256 cannot fit |
| P on C major Seventh | `NRError("Neo-Riemannian operations only apply to major/minor triads")` | The operation is restricted to major/minor triads |

Non-error absence is also meaningful: D#-major's non-diatonic root gives Roman `None`; C minor gives no secondary-dominant relation; the diatonic-triad helper returns `[]` for HarmonicMinor. Those are bounded helper outcomes rather than proof that no musical analysis exists.

My first boundary demonstration incorrectly expected root-position C major at octave 255 to fail: all three tones fit within that written octave. It panicked at my `unwrap_err`, exit 101. The corrected first-inversion example reaches C256 and exits 0. Both input snapshots and streams remain in the attempt history. This is a corrected exercise assumption, not a product defect.

Guides used: orientation, representations, core/parsing and harmony/analysis (01–04). Source checked: `note/mod.rs`, `interval/mod.rs`, `chord/mod.rs`, `scale/mod.rs`, `harmony/diatonic.rs`, `neo_riemannian/mod.rs`; those and the guide-linked analysis owners define the contracts. The full program propagates unexpected errors with `?`; `unwrap_err` is used only for intentional demonstrated failures.
