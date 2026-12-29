# Music Theory for Rust

[![CI](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/badge/coverage%20gate-90%25%20minimum-blue)](https://github.com/music-comp/mt-rs)
[![Crates.io](https://img.shields.io/crates/v/music-comp-mt.svg)](https://crates.io/crates/music-comp-mt)
[![Documentation](https://docs.rs/music-comp-mt/badge.svg)](https://docs.rs/music-comp-mt)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[![][logo]][logo-large]

*A comprehensive music theory library and CLI for Rust*

This library covers music-theoretic fundamentals through graduate-level theory: notes, intervals, chords, scales, harmony analysis, voice leading, neo-Riemannian transformations, pitch-class set theory, counterpoint, figured bass, and a complete quintal/quartal voice-leading geometry based on the fiber bundle framework.

The checked-in [library field manual](https://github.com/music-comp/mt-rs/blob/0.8.0/docs/skills/library/SKILL.md) explains the public representations, APIs, examples and maintenance boundaries. In a normal clone, open `docs/skills/library/SKILL.md`.

Note that this project started as a fork of Ozan Kaşıkçı's [excellent library](https://github.com/ozankasikci/rust-music-theory).

## Quick Start

### As a Library

```toml
[dependencies]
music-comp-mt = "0.8"
```

```rust
use std::error::Error;
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::NoteLetter;
use music_comp_mt::scale::{Mode, Scale};
use music_comp_mt::interval::Interval;

fn main() -> Result<(), Box<dyn Error>> {
// Notes and chords
let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
assert_eq!(chord.format_notes()?, "Notes:\n  1: C\n  2: E\n  3: G\n");

// The supplied root spelling is retained.
let gm = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
let notes = gm.notes()?;
assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["G", "Bb", "D"]);

// Non-root spellings use the intended letter only through single accidentals.
let d_sharp_major = Chord::new(Pitch::new(NoteLetter::D, 1), Quality::Major, Number::Triad);
let d_sharp_notes = d_sharp_major.notes()?;
assert_eq!(d_sharp_notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["D#", "G", "A#"]);

// Identify chords from notes
let matches = Chord::identify(&[Pitch::from(E), Pitch::from(G), Pitch::from(C)]);
assert!(matches.iter().any(|chord| chord.root() == Pitch::from(C) && chord.inversion() == 1));

// Calculate intervals between pitches (letter-aware)
let interval = Interval::between(
    &Pitch::from(F),
    &Pitch::from(B),
)?;
assert_eq!(interval.semitone_count, 6); // Augmented fourth

// Find scales containing a set of notes
let scales = Scale::identify(&[
    Pitch::from(C), Pitch::from(D), Pitch::from(E),
    Pitch::from(Fs), Pitch::from(G), Pitch::from(A), Pitch::from(B),
]);
assert!(scales.contains(&(Pitch::from(C), Mode::Lydian)));
Ok(())
}
```

Chord spelling is intentionally bounded. The supplied root spelling is kept; for generated non-root tones, the intended note letter is kept when it needs a natural, single sharp, or single flat. If it needs a wider accidental, the chord uses the canonical spelling for that pitch class. D-sharp major therefore sounds correctly as D-sharp/G/A-sharp, but G is not the theoretical F-double-sharp. Raw `Pitch` and `Note` values can still store wider accidentals.

### Physical harmonic series

The fundamental is partial 1. Frequencies remain in Hz, and each row keeps
its number and exact octave-reduced ratio.

```rust
use music_comp_mt::acoustics::HarmonicSeries;

fn main() -> Result<(), music_comp_mt::acoustics::AcousticsError> {
    let series = HarmonicSeries::with_default(110.0)?;
    let seventh = series.partials()[6];
    assert_eq!(seventh.number(), 7);
    assert_eq!(seventh.frequency_hz(), 770.0);
    assert_eq!(seventh.reduced_ratio(), (7, 4));
    Ok(())
}
```

This API is under development. This branch uses the staged discrete-maths 0.2.0 package. See [the isolated development recipe](docs/discrete-maths-development.md)
before building this branch. The published 0.8 release does not include this API.

### Comparing harmonics

The fundamental is partial 1. Compare the physical series of A2 with 12-EDO,
inspect an unretuned raw frequency, or request conventional MIDI projections
at an alternate reference pitch.

```sh
mt harmonics A2 --max-partial 7
mt harmonics --frequency 256 --max-partial 1 --format md
mt harmonics A4 --reference-pitch 415 --with-midi --format json
```

The Note column uses the selected A4 reference, and cents are signed relative
to that note. MIDI always uses A4 = 440 Hz. It is automatic at the default
reference and opt-in at other references. Unavailable MIDI notes appear as an
em dash in tables and null in JSON. The JSON v1 result retains the physical
frequencies, exact ratios and separate MIDI deviations. This development
branch needs the combined 0.2.0 candidate described in the
[development guide](docs/discrete-maths-development.md#staged-harmonic-development).

A2's seventh partial is 770 Hz, about 31.17 cents flat of G5.
Comparison names use canonical sharps. The maximum count is 65,536.

### Comparing explicit periodic tunings

A caller can supply a repeating table and degree labels. The physical partials
retain their frequencies and exact ratios when the comparison changes.

```rust
use music_comp_mt::acoustics::{HarmonicSeries, PeriodicTuning};

let tuning = PeriodicTuning::new(100.0, 2.0, &[1.0, 1.5], &["root", "fifth"]).unwrap();
let rows = tuning.compare(&HarmonicSeries::new(76.0, 1).unwrap()).unwrap();
assert_eq!((rows[0].frequency_hz, rows[0].period_index), (75.0, -1));
```

The pure fifth example lowers partials 1, 3, 9 and 27 by 0, 1, 2 and 3
octaves respectively. The resulting ratios 1, 3/2, 9/4 and 27/8 retain
the rising stack C3–G3–D4–A4. The octave-reduced 27/16 is at A3.
Rounding to MIDI would discard the physical frequency and accumulated
cents difference from 12-EDO.

The two-routes example joins a quintal stack and its quartal dual at partial
54, then compares the two E5 frequencies and their syntonic comma.
Run `cargo run --locked -p music-comp-mt --example periodic_harmonics`,
`cargo run --locked -p music-comp-mt --example pure_fifths`, or
`cargo run --locked -p music-comp-mt --example two_routes_to_e` using the
[isolated development recipe](docs/discrete-maths-development.md#staged-harmonic-development).

### As a CLI

```sh
cargo install music-comp-mt-cli --version 0.8.0 --locked
```

`make build` and `make build-release` copy the binary to `./target/bin/mt`
and create the shortcut `./bin/mt` → `../target/bin/mt`. Both paths run
the most recent build. An existing file or unrelated link is left untouched.
With a custom `CARGO_TARGET_DIR`, the copy stays in its `bin/` directory
and the checkout shortcut is left alone. `make clean` removes the copy
and leaves the shortcut ready for the next default build.

```sh
$ ./target/bin/mt scale C Ionian
Notes:
  1: C
  2: D
  3: E
  4: F
  5: G
  6: A
  7: B
  8: C

$ ./target/bin/mt chord G "dominant seventh"
Notes:
  1: G
  2: B
  3: D
  4: F

$ ./target/bin/mt scale D Locrian
Notes:
  1: D
  2: Eb
  3: F
  4: G
  5: Ab
  6: Bb
  7: C
  8: D

$ ./target/bin/mt scale list
$ ./target/bin/mt chord list
```

## Modules

### Fundamentals

| Module | Description |
|--------|-------------|
| `note` | `Pitch`, `Note`, `NoteLetter`, `PitchSymbol`, `KeySignature`, enharmonic equivalence, transposition |
| `interval` | Simple and compound intervals (0-24 semitones), quality/number classification, letter-aware `between()`, inversion |
| `chord` | 22+ chord types, letter-based spelling, identification with inversion detection, regex parsing |
| `scale` | 9 scale types, 14 named mode variants, identification from notes, ascending/descending support |

### Harmony & Analysis

| Module | Description |
|--------|-------------|
| `harmony` | Diatonic triads/sevenths, common tones, chord-scale compatibility, pivot chords |
| `analysis` | Roman numeral labeling (I, vi, V7, vii°, etc.), secondary dominant detection (V/x) |
| `voice_leading` | Optimal voice assignment minimizing total semitone movement |

### Advanced Theory

| Module | Description |
|--------|-------------|
| `neo_riemannian` | P, R, L operations on triads with chaining |
| `set_class` | `PitchClassSet` with normal/prime form, T_n, I_n, interval vector, Forte numbers |
| `counterpoint` | Five first-species predicates: vertical consonance, opening, closing, same-direction same-perfect-family motion (including octave displacement), and voice crossing |
| `figured_bass` | Realize figured bass symbols into chord voicings |

First-species checking borrows two equally sized note lines and returns a
`Result<CounterpointResult, CounterpointError>`. Unequal lengths are the only
input-shape error; equal empty lines produce an empty valid report. Musical
rule violations are reported in `Ok` with `valid == false`. The report checks
vertical consonance, role-aware opening and closing, parallel perfect-family
motion, and fixed-side voice crossing. Its motion rule includes octave
displacement and is not a complete style certification. Sound is taken from
the written notes, so symbolic notes outside MIDI's 0–127 range remain
checkable. A closing must be a unison or single octave; an opening may also be
a fifth only when the counterpoint sounds above the cantus firmus.

```rust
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
```

### Quintal/Quartal Voice-Leading Geometry

Open Tone Harmony (OTH) is **tetradic** because its basic chord is a
**tetrad**, a chord of four distinct pitch classes. The generating
intervals describe its construction. C–G–D–A is **quintal** (fifths)
and its dual A–D–G–C is **quartal** (fourths). Both stacks project to
the same **tetrachord**, the pitch-class set `{0, 2, 7, 9}`.

Common-practice harmony is **triadic** because its basic chord is the
triad. C–E–G is a triad and C–E–G–B is a tetrad. Both are **tertian**
(built in thirds). A jazz practice that takes seventh chords as its
basic units can be both tertian and tetradic.

| Module | Description |
|--------|-------------|
| `quintal` | Complete fiber bundle framework for quintal harmony (fifths perspective) |
| `quartal` | Dual quartal perspective on the same 228-chord space (fourths perspective) |
| [`oth`](#naming-open-tone-harmony-chords) | Name stacks and inversions, recognize MIDI voicings and render jazz symbols |

The `quintal` and `quartal` modules implement the voice-leading geometry from *"Quintal Harmony as a Fiber Bundle"*. Both use the same pitch-class-set base space. A `PcChord` stores the sorted set. A `PcStack` preserves the ordered traversal with positive upward modular steps. The quartal dual of a quintal stack reverses the traversal and complements its steps.

`VoicedChord` and `QuartalVoicedChord` store four ascending MIDI pitches.
Octave doublings add voices without increasing cardinality. C3–G3–C4–G4
has four voices and just two pitch classes, so it cannot project to a
`PcChord`.

The OTH root factories `quintal_root` and `quartal_root` take signed scientific
octaves for the selected bottom pitch class: MIDI is `12 * (octave + 1) + pc`.
Thus C4 is MIDI 60 and octave −1 covers MIDI 0–11. Quartal root position is
derived by reversing and complementing the selected quintal stack. The raw
`from_stacked_fourths_voiced` constructor still takes an absolute MIDI root;
for example, root 57 remains MIDI `[57, 62, 67, 72]`. When migrating an old
MIDI-block argument `b`, use scientific octave `b − 1` (convert to a wider
signed integer before subtracting if `b` is a variable).

```rust
use std::error::Error;
use music_comp_mt::quartal::{from_stacked_fourths_voiced, quartal_root};
use music_comp_mt::quintal::{quintal_root, PcChord};

fn main() -> Result<(), Box<dyn Error>> {
let cgda = PcChord::new([0, 2, 7, 9])?;
assert_eq!(quintal_root(&cgda, 4)?.pitches(), [60, 67, 74, 81]);
assert_eq!(quartal_root(&cgda, 4)?.pitches(), [69, 74, 79, 84]);
assert_eq!(quintal_root(&cgda, -1)?.pitches(), [0, 7, 14, 21]);

// C–F–Bb–Eb is a different set with a C-rooted selected quartal stack.
let c_f_bb_eb = PcChord::new([0, 3, 5, 10])?;
assert_eq!(quartal_root(&c_f_bb_eb, 4)?.pitches(), [60, 65, 70, 75]);

// This constructor's root is absolute MIDI and remains unchanged.
assert_eq!(
    from_stacked_fourths_voiced(57, &[5, 5, 5])?.pitches(),
    [57, 62, 67, 72]
);
Ok(())
}
```

- **228-chord base space B** — of the 495 tetrachords, 228 admit an ordered stack with upward modular steps of 6–8 semitones (quintal) or 4–6 semitones (quartal). The adjacency graph has 600 edges and degree distribution {4:90, 5:48, 6:60, 8:30}.
- **14 T/I orbits** — classification under the 24-element T/I group, with dual labeling (quintal Q777 = quartal Q555, etc.) and structural analogies to major/minor/augmented/diminished
- **Metric space** — shortest-path distance via the graph provider (diameter 8), eccentricity (range 7-8), 54-chord center, geodesic enumeration (up to 1,136 shortest paths across ordered pairs; the C–G–D–A source has a maximum of 298 to six tied targets), passing chords, single-source geodesic-distribution profiles (`geodesic_distribution`, `distances_and_geodesic_counts`)
- **Betweenness centrality** — Brandes' algorithm identifies 6 saddle chords as the most structurally important
- **Tymoczko inversion operators** — chord-scale construction, t1/t-1 interscalar transposition, inversion cycles in both quintal and quartal traversal directions
- **Universal L1 Law** — consecutive inversions always cost [12, 12, 12, 36] semitones, verified across all 228 chords in both directions
- **Fiber classification** — 11 Class A orbits (1 inversion in [6,8]) and 3 Class B orbits (2 inversions in [6,8])
- **Quartal/quintal duality** — stack dual reverses an ordered pitch-class traversal and complements each upward modular step. Raw same-kind interval-tuple reversal and its T/I-orbit property are separate operations. The physical opposite-direction checker compares finite tuples: `D[0] = U[0]`, then `D[k] = U[4-k] - 12` per voice for `k=1..3`; matching pitch classes alone is insufficient.
- **Quartal-native API** — interval complement bijection (P5 <-> P4), quartal chord constructors (`from_stacked_fourths`, `pure_quartal_tetrad`), quartal orbit labels, shared base space re-exports
- **Chord rendering** — paired helpers for the two natural string forms of a `PcChord`: `render_chord_dashed` returns root chord form ordered by the chord's `[6, 8]` stack walk (`"C–G–D–A"` for C-G-D-A), `render_pcset_dashed` returns ascending-pc form (`"C–D–G–A"` for the same chord) — pick the one that matches the identity you want
- **OTH mode analysis** — Open Tone Harmony (quartal/quintal music system) step sequences, cyclic rotations (52 distinct modes across 14 orbits), step-vocabulary clusters (4 provisional categories), parent-scale identification (pentatonic, diatonic, whole-tone, octatonic, etc.), and fiber-mode connection verification
- **Melody harmonization** — top-K voice-led OTH chord progressions ranked by least total semitone movement, drawing from quintal and/or quartal voicings of the full 228-chord space

## Feature Flags

| Flag | Description |
|------|-------------|
| `midi` | Enables checked `Note::midi_pitch() -> Result<u8, NoteError>` conversion |
| `serde` | Enables `Serialize`/`Deserialize` on the public types that declare serde support |

```toml
music-comp-mt = { version = "0.8", features = ["serde", "midi"] }
```

## Core Note API

`Note` is a spelled pitch plus its written octave. `absolute_semitones()` gives its signed sound coordinate; MIDI conversion is separate, feature-gated, and checked with a `Result`. The `Notes` trait now has an associated error type, and `notes()`, `format_notes()`, and `print_notes()` are fallible. Handle those results with `?` or a match instead of assuming every symbolic value has a physical note.

Chord and Scale state fields are private. Use their getters and setters, and use the ordered pitch-class views when a register-free result is what you need:

```rust
use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() -> Result<(), Box<dyn Error>> {
    let mut chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    let chord_notes = chord.notes()?;
    assert_eq!(chord_notes.len(), 3);
    assert_eq!(chord.pitch_classes_in_chord_order(), [0, 4, 7]);
    chord.set_octave(5);
    assert_eq!(chord.octave(), 5);
    assert_eq!(chord.root(), Pitch::from(C));

    let mut scale = Scale::new(
        ScaleType::Diatonic,
        Pitch::from(C),
        4,
        Some(Mode::Ionian),
        Direction::Ascending,
    )?;
    let scale_notes = scale.notes()?;
    assert_eq!(scale_notes.len(), 8);
    assert_eq!(scale.pitch_classes_in_traversal_order(), [0, 2, 4, 5, 7, 9, 11, 0]);
    scale.set_octave(5);
    assert_eq!(scale.octave(), 5);
    Ok(())
}
```

The getters expose read-only state such as `Chord::intervals()` and `Scale::intervals()`; setters preserve each type's invariants. These public accesses compile:

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
assert_eq!(chord.root(), Pitch::from(C));
assert_eq!(chord.intervals().len(), 2);

let scale = Scale::new(
    ScaleType::Diatonic,
    Pitch::from(C),
    4,
    Some(Mode::Ionian),
    Direction::Ascending,
)?;
assert_eq!(scale.tonic(), Pitch::from(C));
assert_eq!(scale.intervals().len(), 7);
Ok(())
}
```

### Numeric figured-bass realization

`figured_bass::realize` now returns `Result<Vec<Realization>, FiguredBassError>`.
Each `Figure::interval` is a whole positive interval number (so 10 is a tenth
and 53 is a fifty-third); it is never reduced to a simple interval. The
`Figure::accidental` field is a signed semitone delta from the key and mode's
default for the target note letter, not a sharp/flat glyph selector. The
realizer keeps the bass spelling and written register, and returns upper notes
in numeric figure order even when their sounds descend or tie. Each returned
upper note must sound strictly above its bass; symbolic notes are not limited
to MIDI's 0–127 range.

Shorthand is selected by the complete distinct figure-number list. A lone 6
implies a third, while the complete 6/4 list contains only its two requested
voices. Custom lists such as `[4]`, `[3, 10]`, or `[53]` gain no generic
thirds, fifths, or octave reduction. Seven diatonic modes, harmonic minor, and
ascending melodic minor provide seven-letter key defaults; pentatonic, blues,
chromatic, and whole-tone modes return `UnsupportedKeyMode`.

Handle the result with `?` or a match. `FiguredBassError` is non-exhaustive and
reports length/mode/request validation, accidental/octave range, or a target
that is not above its bass. For example, G3 with the complete 6/4 list in C
major returns exactly C4 and E4:

```rust
use std::error::Error;
use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn Error>> {
    let bass = [Note::new(Pitch::new(NoteLetter::G, 0), 3)];
    let figures = vec![vec![
        Figure { interval: 6, accidental: 0 },
        Figure { interval: 4, accidental: 0 },
    ]];
    let result = realize(&bass, &figures, Pitch::new(NoteLetter::C, 0), Mode::Ionian)?;
    assert_eq!(result[0].bass, bass[0]);
    assert_eq!(result[0].upper_voices, [
        Note::new(Pitch::new(NoteLetter::C, 0), 4),
        Note::new(Pitch::new(NoteLetter::E, 0), 4),
    ]);
    assert_eq!(result[0].upper_voices.iter().map(Note::absolute_semitones).collect::<Vec<_>>(), [60, 64]);
    Ok(())
}
```

### Reading symbolic notation

The regex constructors recognize the library's existing notation vocabulary. Their `Match`
values borrow from the exact string passed to that helper, and `start()`/`end()` are UTF-8 byte
offsets into that string. `Pitch::from_regex` reads a maximal prefix at byte zero; it does not
trim leading whitespace or require the rest of the string to be a pitch. `Pitch::try_parse` and
`FromStr` instead validate the complete string. Use typed constructors such as `Chord::new` and
`Scale::new` when the kind is already known by your program.

Chord recognition keeps its prefix and fallback rules: the first slash starts the bass or
inversion suffix, an unrecognized quality defaults to Major/Triad, and extension search begins
after a recognized quality. An unrecognized extension defaults to Triad.

The trimmed slash suffix is accepted as a `u8` inversion when possible and reduced modulo the
chord's tone count. Otherwise, a recognized maximal pitch prefix selects the first exactly equal
spelled tone; trailing text after a valid pitch prefix is tolerated, so `C/G trailing` selects G.
An empty suffix, an invalid or unrecognized pitch prefix, a nonmember bass, or a number outside
`u8` falls back to root position (inversion zero).

Because `s` is a supported sharp spelling, `C sus2` is a suspended chord while `Csus2` starts with
C-sharp and uses the default Major/Triad. Write the separator when you mean the suspended quality.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::from_regex(" C♯ minor major seventh ")?;
    assert_eq!(chord.root(), Pitch::from_str("C#")?);
    assert_eq!(chord.quality(), Quality::Minor);
    assert_eq!(chord.number(), Number::MajorSeventh);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["C#", "E", "G#", "B#"]);

    let major_seventh = Chord::from_regex("C Major Seventh")?;
    assert_eq!(major_seventh.quality(), Quality::Major);
    assert_eq!(major_seventh.number(), Number::Seventh);
    Ok(())
}
```

Direct field access is intentionally rejected outside the library:

```compile_fail
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Pitch, PitchSymbol::*};

let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
let _root = chord.root;
```

```compile_fail
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut scale = Scale::new(
    ScaleType::Diatonic,
    Pitch::from(C),
    4,
    Some(Mode::Ionian),
    Direction::Ascending,
)?;
scale.intervals[0] = scale.intervals[1];
Ok(())
}
```

### Exact voice assignment

In 0.7, `voice_leading::minimal_movement` returns a `Result` and requires
equal voice counts. Unequal lengths, including one empty slice, return
`VoiceLeadingError::LengthMismatch`; two empty slices succeed with an empty
result. The assignment compares full signed `Note::absolute_semitones()`
sound, preserves each note's spelling, and returns movements in the original
source order through the discrete-maths rank assignment. Ties are deterministic: notes are ranked by sound and then by
their original index. Signed movements use `i16`, and the checked total uses
`u64`; an unrepresentable sum returns
`VoiceLeadingError::DistanceOverflow`. These result and width changes, and
the explicit tied mapping below, are intentional 0.7 API migration changes.

```rust
use std::error::Error;
use music_comp_mt::note::{Note, NoteLetter::{C, D}, Pitch};
use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};

fn main() -> Result<(), Box<dyn Error>> {
    let from = [Note::new(Pitch::new(C, 0), 4), Note::new(Pitch::new(C, 1), 4)];
    let to = [Note::new(Pitch::new(D, 1), 4), Note::new(Pitch::new(D, 0), 4)];
    let result = minimal_movement(&from, &to)?;
    let total: u64 = result.total_distance;
    let first_movement: i16 = result.movements[0].semitones;
    assert_eq!(total, 4);
    assert_eq!(first_movement, 2);
    assert_eq!(result.movements[0].to, to[1]);
    assert_eq!(result.movements[1].to, to[0]);
    assert!(matches!(minimal_movement(&from, &to[..1]),
        Err(VoiceLeadingError::LengthMismatch { from: 2, to: 1 })));
    Ok(())
}
```

The `min_voiced_chord_l1` helper remains a separate four-voice API for
strictly ascending MIDI `VoicedChord` values. Its minimum assignment cost
equals positional `quintal::l1_distance` for every such pair, because rank
pairing minimizes one-dimensional absolute distance. Both use the discrete-maths positional adapter; the library retains musical validation and spelling.

## Indexed harmonization candidates

The harmonizer indexes the base space by pitch class once per melody.
Candidate positions retain base-space order and the quintal-before-quartal
order for each chord. Ranking preserves distinct occurrences at the K boundary.

```rust
// indexed-harmonization-example
use music_comp_mt::harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput};

let options = HarmonizeOptions {
    top_voice_offset: 0,
    duality: DualityScope::Both,
    k: 2,
    ..HarmonizeOptions::default()
};
let paths = harmonize_melody(MelodyInput::Pitches(vec![60, 64]), options).unwrap();
assert_eq!(paths.len(), 2);
assert_eq!(paths[0].chords()[1].pitches()[3], 64);
```

## Examples

### Harmony Analysis

```rust
use std::error::Error;
use music_comp_mt::analysis;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::harmony;
use music_comp_mt::note::{Pitch, PitchSymbol::*};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn Error>> {
// Diatonic chords in C major
let chords = harmony::diatonic_triads(Pitch::from(C), Mode::Ionian);
assert_eq!(chords.len(), 7);

// Roman numeral analysis
let g7 = Chord::new(Pitch::from(G), Quality::Dominant, Number::Seventh);
let rn = analysis::roman_numeral(Pitch::from(C), Mode::Ionian, &g7)
    .ok_or("G7 should have a Roman-numeral label in C Ionian")?;
assert_eq!(rn.label, "V7");

// Secondary dominant detection
let d_major = Chord::new(Pitch::from(D), Quality::Major, Number::Triad);
let sd = analysis::secondary_dominant(Pitch::from(C), Mode::Ionian, &d_major)
    .ok_or("D major should be recognized as V/V in C Ionian")?;
assert_eq!(sd.label, "V/V");

// Pivot chords between C major and G major
let pivots = harmony::pivot_chords(
    Pitch::from(C), Mode::Ionian,
    Pitch::from(G), Mode::Ionian,
);
assert!(!pivots.is_empty()); // C major and G major share pivot chords.
Ok(())
}
```

### Neo-Riemannian Transformations

```rust
use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{transform, transform_chain, NROperation};
use music_comp_mt::note::{Pitch, PitchSymbol::*};

fn main() -> Result<(), Box<dyn Error>> {
let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);

// P (Parallel): C major → C minor
let c_minor = transform(&c_major, NROperation::P)?;

// R (Relative): C major → A minor
let a_minor = transform(&c_major, NROperation::R)?;

// Chain operations: C major → P → R → L
let path = transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L])?;
assert_eq!(c_minor.root(), Pitch::from(C));
assert_eq!(a_minor.root(), Pitch::from(A));
assert_eq!(path.len(), 4);
Ok(())
}
```

### Pitch-Class Set Theory

`PitchClassSet` is unordered set data. Its normal order is a canonical cyclic
ascending rotation: choose minimum outer span, then the lexicographically
smallest complete sequence of ascending offsets from the first pitch class,
then the smallest numeric starting pitch class only when those offset sequences
are identical. The returned rotation contains the original pitch classes and
may wrap from 11 to 0. It is not an input stack order, a MIDI voicing, or the
zero-based prime form. Prime form separately chooses the smallest zero-based
normal across transposition and inversion. This page documents one explicit
tie policy; other sources and software can choose different deeper ties.
The current Forte lookup covers trichords and tetrachords; other set sizes
return `None`.

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let major_triad = PitchClassSet::new(&[0, 4, 7]);
    assert_eq!(major_triad.normal_form(), vec![0, 4, 7]);
    assert_eq!(major_triad.prime_form(), vec![0, 3, 7]);
    assert_eq!(major_triad.forte_number(), Some("3-11".to_string()));
    assert_eq!(major_triad.interval_vector(), [0, 0, 1, 1, 1, 0]);

    let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
    assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
    assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
    assert_eq!(wrapped.forte_number(), Some("4-20".to_string()));

    let deeper_tie = PitchClassSet::new(&[0, 1, 5, 6, 8]);
    assert_eq!(deeper_tie.normal_form(), vec![5, 6, 8, 0, 1]);

    // Transpose and invert
    let transposed = major_triad.transpose(5);  // T_5
    let inverted = major_triad.invert(0);       // I_0
    assert_eq!(transposed, PitchClassSet::new(&[0, 5, 9]));
    assert_eq!(inverted, PitchClassSet::new(&[0, 5, 8]));
}
```

### Quintal Voice-Leading Geometry

Betweenness centrality uses unordered endpoint pairs. For each pair `{s, t}`
and interior chord `v`, the raw score `B(v)` adds the fraction of shortest
`s`-to-`t` paths that pass through `v`; the normalized score is
`b(v) = B(v) / C(n-1, 2)`. In the 0.7.0 migration, these normalized values
are half the doubled values returned by the previous implementation.

Only the numeric normalization changes: the canonical graph, public API shape, ranking and tie policies are preserved.

```rust
use std::error::Error;
use music_comp_mt::quintal::{
    BaseSpace, PcChord, VoicedChord, Orbit, betweenness_centrality,
    classify_orbit, distance, diameter, center,
    saddle_chords, geodesic_distribution,
    render_chord_dashed, render_pcset_dashed,
    chord_scale, inversion_cycle,
    verify_universal_l1_law, verify_all_orbits_self_dual,
};

fn main() -> Result<(), Box<dyn Error>> {
// The 228-chord base space
let space = BaseSpace::new();
assert_eq!(space.len(), 228);
assert_eq!(diameter(&space), 8);
assert_eq!(center(&space).len(), 54);

// Orbit classification
let cgda = PcChord::new([0, 2, 7, 9])?;  // C-G-D-A
assert_eq!(classify_orbit(&cgda), Some(Orbit::Q777));   // "major analogue"

// Geodesic distances
let saddle = PcChord::new([0, 2, 6, 8])?;
assert_eq!(distance(&space, &cgda, &saddle), Some(2));

// 6 saddle chords with highest betweenness centrality
// (legacy `crossroads_chords` is still available as a deprecated alias)
assert_eq!(saddle_chords(&space).len(), 6);
// For each unordered endpoint pair {s, t}, s != t and v != s and v != t,
// sigma(s,t) counts shortest paths and sigma(s,t;v) those through v.
// Raw B(v) sums sigma(s,t;v) / sigma(s,t) over those pairs.
// Two tied shortest paths with only one through v contribute 1/2.
// Public normalized b(v) = B(v) / C(n-1,2).
// Brandes accumulates 2B(v), so its divisor is (n-1)(n-2).
// At n=228, C(n-1,2)=25,651 and (n-1)(n-2)=51,302.
let centrality = betweenness_centrality(&space);
assert!((centrality[&saddle] - 0.045638334234672145).abs() < 1e-12);

// Single-source geodesic-distribution profile from provider distances and path counts.
// `per_chord` excludes the source itself — one row per *other* chord.
// For the include-source view, use `distances_and_geodesic_counts`.
let dist = geodesic_distribution(&space, &cgda)
    .ok_or("C-G-D-A should be a legal base-space chord")?;
assert_eq!(dist.reachable_chords, 227);                  // |B| − 1
assert_eq!(dist.eccentricity, 7);
assert_eq!(dist.per_chord.len(), 227);                   // source excluded
let bucket_counts: Vec<usize> = dist.buckets.iter().map(|b| b.chords_at_d).collect();
assert_eq!(bucket_counts, vec![8, 18, 36, 45, 66, 44, 10]);  // §6 paper table

// Two paired chord-rendering helpers — pick by identity you want.
assert_eq!(render_chord_dashed(&cgda), "C–G–D–A");        // root chord (stack) form
assert_eq!(render_pcset_dashed(&cgda), "C–D–G–A");        // pcset (ascending) form

// Tymoczko inversion cycle: C3-G3-D4-A4
let root = VoicedChord::new([48, 55, 62, 69])?;
let cs = chord_scale(&root)?;
assert_eq!(cs.steps(), [2, 5, 2, 3]);  // chord-scale step sizes

let cycle = inversion_cycle(&root)?;
assert_eq!(cycle[1].pitches(), [50, 57, 67, 72]);  // 1st inversion

// Universal L1 Law: [12, 12, 12, 36] for every chord
assert!(verify_universal_l1_law(&space).is_ok());

// Raw same-kind interval reversal stays within each of the 14 T/I orbits.
assert!(verify_all_orbits_self_dual(&space));
Ok(())
}
```

### Sets, stacks and finite classification

The inversion `I9` fixes the set C–G–D–A and reverses that ordered
stack. The set alone does not identify the traversal.

```rust
use music_comp_mt::quintal::{classify_all, invert_transpose, Orbit, PcChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = PcChord::new([0, 7, 2, 9])?;
    assert_eq!(invert_transpose(&set, 9), set);
    let unrecognized = PcChord::new([0, 1, 2, 3])?;
    let groups = classify_all(&[set, unrecognized, set]);
    assert_eq!(groups[&Orbit::Q777], [set, set]);
    Ok(())
}
```

### Quartal Perspective (Dual View)

```rust
use std::error::Error;
use music_comp_mt::quartal::{
    QuartalVoicedChord, QuartalOrbit, QuartalIntervalStructure,
    pure_quartal_tetrad, quartal_l1_distances, pc_chord_quartal_intervals,
    BaseSpace,
};
use music_comp_mt::quintal::{Orbit, VoicedChord};

fn main() -> Result<(), Box<dyn Error>> {
// Same 228 chords, dual vocabulary
let space = BaseSpace::new();  // re-exported from quintal
assert_eq!(space.len(), 228);

// A–D–G–C and C–G–D–A project to the same sorted pitch-class set.
let quartal_a = pure_quartal_tetrad(9);
assert_eq!(quartal_a.pcs(), [0, 2, 7, 9]);

// Upward modular steps of the selected quintal-stack dual: (5,5,5)
let qis = pc_chord_quartal_intervals(&quartal_a)
    .ok_or("selected quartal stack should have a quartal interval structure")?;
assert_eq!(qis, QuartalIntervalStructure(5, 5, 5));

// Quartal orbits biject with quintal orbits
assert_eq!(QuartalOrbit::Q555.to_quintal(), Orbit::Q777);  // major analogue

// Quartal cycle has the reverse pitch-class projections
let root = VoicedChord::new([48, 55, 62, 69])?;
let qvc = QuartalVoicedChord::from_voiced(root);
let q_dists = quartal_l1_distances(&qvc)?;
assert_eq!(q_dists, [12, 12, 12, 36]);  // Universal L1 Law, both directions
Ok(())
}
```

Pitch-class sets, ordered stacks, and voiced MIDI chords have separate APIs. `PcChord::pcs()` is always sorted set data. Stack order is represented explicitly by `PcStack`; physical MIDI direction stays on `VoicedChord` and `QuartalVoicedChord`.

```rust
use std::error::Error;
use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};
use music_comp_mt::quartal::QuartalVoicedChord;

fn main() -> Result<(), Box<dyn Error>> {
let set = PcChord::new([0, 2, 7, 9])?;
let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
assert_eq!(set.pcs(), [0, 2, 7, 9]);
assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
assert_eq!(stack.to_pc_chord(), set);
assert_eq!(
    set.quartal_stack_from_quintal()
        .ok_or("C-G-D-A has a selected quartal dual")?,
    stack.dual()
);
// An MCP `chord_notes` field that means stack order uses the ordered stack,
// not `set.pcs()` (which remains ascending set data).
let chord_notes: Vec<_> = stack
    .pitch_classes_in_stack_order()
    .into_iter()
    .map(music_comp_mt::quintal::pc_to_note_name)
    .collect();
assert_eq!(chord_notes, ["C", "G", "D", "A"]);

let voiced = VoicedChord::new([48, 55, 62, 69])?;
assert_eq!(voiced.adjacent_intervals_upward(), [7, 7, 7]);
let quartal_direction = QuartalVoicedChord::from_voiced(voiced);
assert_eq!(quartal_direction.adjacent_intervals_upward(), [7, 7, 7]);
Ok(())
}
```

Migration: replace removed `quintal_reading` / `quartal_reading` calls with the named `PcChord` stack selector, `PcStack::dual`, or physical MIDI gap accessors according to the meaning required. Replace free `to_quartal` with `QuartalVoicedChord::from_voiced`; extract the physical value with `into_voiced`. The unrelated `QuartalOrbit::to_quintal` mapping remains available.

In 0.7, read the now-private `PcChord`, `VoicedChord`, and `ChordScale` storage through `pcs()`, `pitches()`, and `steps()`. Handle fallible fiber, cycle, projection, and distance calls with `?` or match their domain errors; a physical `VoicedChord` may still contain repeated pitch classes even when four-PC projection fails.

### Open Tone Harmony Mode Analysis

```rust
use music_comp_mt::quintal::{
    orbit_modes, orbit_step_sequence, step_vocabulary_cluster,
    all_modes, parent_scales, verify_fiber_mode_connection,
    Orbit, StepVocabularyCluster,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {

// Step sequence: chromatic intervals between sorted PCs of orbit representative
let summit_steps = orbit_step_sequence(&Orbit::Q777);
assert_eq!(summit_steps, [2, 5, 2, 3]);  // from {C, D, G, A}

// Modes: cyclic rotations of the step sequence
let om = orbit_modes(&Orbit::Q777);
assert_eq!(om.distinct_count(), 4);   // 4 distinct rotations
assert_eq!(om.modes()[0].steps(), [2, 5, 2, 3]);  // M1
assert_eq!(om.modes()[1].steps(), [5, 2, 3, 2]);  // M2

// Step-vocabulary clusters (provisional grouping by step-size membership)
assert_eq!(
    step_vocabulary_cluster(&Orbit::Q777),
    StepVocabularyCluster::NoSemitoneNoTritone
);

// 52 total distinct modes across all 14 orbits
// (2 T₆-symmetric orbits have 2 modes each, rest have 4)
let total: usize = all_modes().iter().map(|om| om.modes().len()).sum();
assert_eq!(total, 52);

// Parent-scale analysis: which traditional scales contain the orbit's PC set?
let scales = parent_scales(&[0, 2, 7, 9])?;  // Summit PCs; malformed sets return ParentScaleError
let pentatonic = scales.iter().find(|s| {
    s.scale_type() == music_comp_mt::scale::ScaleType::PentatonicMajor && s.root() == 0
});
assert!(pentatonic.is_some());
let coverage = pentatonic.ok_or("C-G-D-A should be contained in C major pentatonic")?.coverage_ratio();
assert_eq!(coverage, (4, 5));  // 4 of 5 notes

// Fiber-mode connection: mode rotation = projection of t₁ fiber action
verify_fiber_mode_connection()?;
Ok(())
}
```

`OthMode::new` derives its steps and normalized-C pitch classes from a checked orbit rotation. Parent-scale query results retain the legacy template/root tie order after cardinality ordering; nested `OrbitModes` parent snapshots may be non-exhaustive contained subsets and have their own canonical ordering. Metadata serde validates dependent arrays, scale caches, nested containment, and the exact indexed `BaseSpace` topology before returning values. `ParentScale::new` accepts an unordered pitch-class set and sorts it; its serialized wire form requires sorted pitch classes and exact `4/cardinality` coverage caches.

### Melody Harmonization

The `harmonize` module requires a nonempty melody. It checks every raw value in input order before computing any targets: `PitchClasses` must be in `0..=11`, and absolute MIDI `Pitches` in `0..=127`. Only after the complete raw pass does it compute signed `i16` targets in input order (`12 * (melody_octave + 1) + pitch_class + top_voice_offset`, or `pitch + top_voice_offset`). Thus a later invalid raw value is reported before an earlier target-range failure. Once all targets are valid, `k = 0` returns an empty list without enumerating candidates; for `k > 0`, the first target with no playable finite placement returns an error.

Candidates come from the 228-chord OTH base space's selected quintal and quartal cycles. Their `{6, 7, 8}` and `{4, 5, 6}` values are modular root steps, not limits on adjacent physical MIDI intervals. A position has at most 76 candidates per perspective (152 together), before finite MIDI placement. The discrete-maths layered-path operation ranks progressions by total semitone movement across all four voices. For equal-cost paths, colexicographic order compares candidate-index sequences from the last melody position backward, using canonical surviving candidate order (legal sets, quintal before paired quartal, with only unplayable placements omitted).

Each result is an immutable, validated `Harmonization`. Its public `new` factory accepts any nonempty progression of legal OTH chords with arbitrary strictly ascending physical spacings, and derives `u32` per-step costs plus a checked `u64` total. Read them through `chords()`, `per_step_movements()`, and `total_movement()`; callers cannot forge the caches. With the optional `serde` feature, the wire fields are exactly `chords`, `per_step_movements`, and `total_movement` in that order. Deserialization revalidates chords and recomputes the caches, rejecting malformed/empty/non-OTH chords, missing/unknown/duplicate fields, wrong or out-of-range numeric types, and mismatched edge or total values.

```rust
use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};

fn main() -> Result<(), Box<dyn std::error::Error>> {
// Harmonize a C–E–G melody with default options (K=10, both dualities).
let results = harmonize_melody(
    MelodyInput::PitchClasses(vec![0, 4, 7]),
    HarmonizeOptions::default(),
)?;

// Results sorted by ascending total voice-leading cost.
let best = results.first().ok_or("no progression returned for the C-E-G melody")?;
println!("Best progression: {} semitones total movement", best.total_movement());
for chord in best.chords() {
    println!("  {:?}", chord.pitches());
}
Ok(())
}
```

Run the full example: `cargo run -p music-comp-mt --example harmonize_melody`

The melody example accepts `--sort=functional` or `--sort=movement` and an
optional `--export-midi PATH`; an empty `--sort=` is a missing value, while an
unsupported nonempty value is invalid. The geodesic and orbit examples accept
only their documented finite duration, MIDI, tempo and inversion ranges. A
geodesic path with no edges is a zero-cost one-chord path only when its start
and end are the same physical four-pitch MIDI tuple; the same pitch-class set
in another register is a distinct endpoint. All request validation and full
SMF encoding complete before an export path is opened. A later filesystem
write failure is reported with its original I/O source; no rollback is
promised after a partial write.

Geodesic voicing choices keep the established voice-leading cost, bottom-pitch,
then first-encountered order. Orbit progression choices keep cost, bottom
pitch, then lexical sorted pitch-class-set order. These tie rules are part of
the examples' reproducible output.

For melody harmonization, run the existing `harmonize_melody` example with
`cargo run -p music-comp-mt --example harmonize_melody`. It uses the fixed
seven-note melody and prints the three supported scope analyses; there is no
`mt harmonize` CLI subcommand.

### Naming Open Tone Harmony chords

Play C3–G3–D4–A4. That's **C⟨5⟩**, three perfect fifths stacked on C.
Lower just the top A by an octave. Now you're playing **A⟨4⟩/C**, an
inversion of the fourths stack A–D–G–C. Both fit the jazz symbol
**D7sus4/C**. The OTH names tell you which A to play once you know the
register of the bass.

#### Eight voicings, four jazz symbols

Each row keeps the bass and the lower dyad fixed. Read left to right to
hear the top note drop an octave, or down either column to change the bass.

| Fifths | Low to high | Fourths | Low to high | Jazz |
|---|---|---|---|---|
| C⟨5⟩ | C3 G3 D4 A4 | A⟨4⟩/C | C3 G3 A3 D4 | D7sus4/C |
| C⟨5⟩/D | D3 A3 G4 C5 | A⟨4⟩/D | D3 A3 C4 G4 | D7sus4 |
| C⟨5⟩/G | G3 C4 A4 D5 | A⟨4⟩/G | G3 C4 D4 A4 | D7sus4/G |
| C⟨5⟩/A | A3 D4 C5 G5 | A⟨4⟩ | A3 D4 G4 C5 | D7sus4/A |

Try the G-bass pair from the command line. The first command takes a
symbol. The second recognizes the other voicing from ascending MIDI pitches.

```sh
mt oth name 'C<5>/G'
mt oth name --midi 55,60,62,69
```

The second command prints

```text
OTH: A⟨4⟩/G
ASCII: A<4>/G
Intervals: <5,5,5>
Jazz: D7sus4/G
Bass as root: Gsus4(add9)
Stack root: Am7(add11,no5)/G
```

#### Ordered inversion and pitch classes

A successor moves every voice to its next chord-scale pitch. Projecting the
result keeps voice order, even when the pitch classes wrap around C.

```rust
use music_comp_mt::quintal::{t1, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = VoicedChord::new([48, 55, 62, 69])?;
    let ordered_successors = t1(&root)?;
    assert_eq!(ordered_successors.pitches(), [50, 57, 67, 72]);
    assert_eq!(ordered_successors.pitch_classes_in_voice_order(), [2, 9, 7, 0]);
    Ok(())
}
```

#### Altering stack members

Count from the bottom of the **generating stack**, starting at 1. In
**C⟨5 ♭3 ♭4⟩/A♭**, the third member is D and the fourth is A. Lower both
by a semitone, then select the inversion with A♭ in the bass. The D–A
fifth survives intact, so only the middle interval changes. Double
alterations use two signs.

```rust
use music_comp_mt::oth::OthSymbol;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord: OthSymbol = "C<5 b3 b4>/Ab".parse()?;
    assert_eq!(chord.to_string(), "C⟨5 ♭3 ♭4⟩/A♭");
    assert_eq!(chord.interval_name(), "<7,6,7>");
    let open = chord.with_bass(0)?; // C in the bass
    assert_eq!(open.voicing(3)?.pitches(), [48, 55, 61, 68]); // C3 G3 D♭4 A♭4
    assert_eq!(open.interval_name(), chord.interval_name());
    Ok(())
}
```

#### From a stack to a lead sheet and back to MIDI

```rust
use music_comp_mt::oth::{JazzStyle, OthSymbol};
use music_comp_mt::quintal::{PcStack, StackKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stack = PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 7])?;
    let name = OthSymbol::from(stack).with_bass(7)?;
    assert_eq!(name, "C<5>/G".parse()?);
    assert_eq!(name.to_string(), "C⟨5⟩/G");
    assert_eq!(name.interval_name(), "<7,7,7>");
    assert_eq!(name.jazz(), "D7sus4/G");
    assert_eq!(name.jazz_with(JazzStyle::BassAsRoot), "Gsus4(add9)");
    assert_eq!(name.jazz_with(JazzStyle::PreserveRoot), "C6/9(no3)/G");
    let voices = name.voicing(3)?; // bass in scientific octave 3
    assert_eq!(voices.pitches(), [55, 60, 69, 74]);
    assert_eq!(OthSymbol::try_from(voices)?, name);
    Ok(())
}
```

The default jazz reading uses `7sus4` for pure stacks. For other sets it
chooses the shortest exact suffix in the library's vocabulary, breaking ties
in stack order. The slash gives the sounding bass whenever it differs from
the jazz root. Jazz symbols preserve pitch content and bass but leave upper
voices open. Keep the OTH symbol to reproduce the voicing.

Keep the explicit stack when its identity matters. MIDI recognition checks
the exact spacing, preferring a literal open stack, then the library's
selected quintal stack and its dual. A MIDI tuple cannot retain every
alternative generating root or written spelling. Parsing a symbol preserves
its root spelling. Pitch-class inputs default to sharp roots.

#### Connecting two independent dyads

`DyadSpace` exposes the formal graph directly. Its vertices are unordered
pitch-class pairs, while `Dyad` retains directed spelling. C–G and E–B have
seven common neighbours. Each gives a possible pair of parent sets.

```rust
use music_comp_mt::oth::{DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::new();
    let cg = PcDyad::new([0, 7])?;
    let eb = PcDyad::new([4, 11])?;
    let shared = space.common_neighbours(cg, eb);
    assert_eq!(shared.iter().map(|d| d.pcs()).collect::<Vec<_>>(),
        [[1, 8], [1, 9], [2, 8], [2, 9], [2, 10], [3, 9], [3, 10]]);
    assert_eq!(space.chord(cg, PcDyad::new([2, 9])?).unwrap().pcs(), [0, 2, 7, 9]);
    Ok(())
}
```

Only D–A ([2, 9]) completes two pure fifth stacks. These graph connections
are possible derivations. They do not establish what a listener hears.

#### Moving two voices over a held dyad

Hold C–G while D–A moves to B–F♯. The eight shortest routes each take six
steps. F–B♭ is the only internal dyad required by every legal route, including
longer ones. Each partner identifies a complete chord with C–G. The example
voices one route with C3 and G3 sustained. The graph establishes formal
connectivity, without a claim about perceived resolution.

```rust
use music_comp_mt::oth::{DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::default();
    let cg = PcDyad::new([0, 7])?;
    let start = PcDyad::new([2, 9])?;
    let finish = PcDyad::new([6, 11])?;
    let held = space.holding(cg);
    let paths = held.shortest_paths(start, finish)?;
    assert_eq!(paths.len(), 8);
    assert!(paths.iter().all(|path| path.len() == 7));
    assert_eq!(held.separators_between(start, finish)?, [PcDyad::new([5, 10])?]);

    // Sustain C3 and G3 (MIDI 48 and 55). Move the upper voices.
    let upper = [[2, 9], [3, 9], [4, 9], [5, 9], [5, 10], [5, 11], [6, 11]];
    let route: Vec<_> = upper.into_iter().map(PcDyad::new).collect::<Result<_, _>>()?;
    assert!(paths.contains(&route));
    for partner in route {
        let chord = space.chord(cg, partner).unwrap();
        let [a, b] = partner.pcs();
        let voiced_midi = [48, 55, 60 + a, 60 + b];
        assert!(voiced_midi.iter().all(|p| chord.pcs().contains(&(p % 12))));
        println!("{voiced_midi:?}");
    }
    Ok(())
}
```

### Hearing a symmetry

Play C–G–D–A, then A–D–G–C. The four pitch classes stay the same.
The inversion `ChordAction::invert(9)` sends each pitch class *x* to
*9 − x* modulo 12. It exchanges C–G with D–A and reverses each pair.
Reversing the four players’ parts gives the same result here. Try it
on D–A–E–B and the two operations come apart. Inversion gives G–C–F–B♭,
while reversing the parts gives B–E–A–D.

Run `cargo run -p music-comp-mt --example musical_actions` to find D–A
starting from C–G and E–B, then recover both symmetries with
`ChordAction::stabilizer`. The [example](crates/mt/examples/musical_actions.rs)
also uses `SlotPermutation` to count the ways four labelled players
can change places while keeping the same pairing.

### Registered scalar motion

Play C3 G3 D4 A4. One semitone gives C♯3 G♯3 D♯4 A♯4. One degree in
the collection C–D–G–A gives D3 A3 G4 C5. Four degrees raise every player
by an octave.

```rust
use music_comp_mt::scale::{chromatic_shift, RegisteredScale};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scale = RegisteredScale::new([0, 2, 7, 9], 48)?;
    let voices = [48, 55, 62, 69];
    assert_eq!(chromatic_shift(48, 1)?.coordinate, 49);
    let next = scale.shift_voices(&voices, 1, Some(0..=127))?;
    assert_eq!(next.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [50, 57, 67, 72]);
    let target = RegisteredScale::new([0, 3, 5, 8], 60)?;
    assert_eq!(scale.map_to(&target, 48, 0)?.coordinate, 60);
    Ok(())
}
```

The registered origin is degree zero. Voice operations preserve supplied
order and doubles. Optional inclusive bounds check inputs and endpoints.
Use `played_steps` to check each requested stop as well. Run
`cargo run -p music-comp-mt --example registered_motion` for the full example.

### Choosing a voicing

Each legal chord has four quintal states and four states in the quartal
family of its selected quintal stack. Quartal ranks count predecessors.
`relative` and `apply` always count successors and identify common octave
displacements. The sounding register remains a separate choice.

```rust
use music_comp_mt::{oth::VoicingSpace, quintal::{PcChord, StackKind}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = VoicingSpace::new();
    let chord = PcChord::new([0, 2, 7, 9])?;
    let states = space.states(chord, StackKind::Quintal)?;
    let opening = space.place(states[0], 48)?;
    let zero = space.apply(states[0], 1)?;
    let distance = space.relative(zero, states[0])?;
    assert_eq!(distance, 3);
    assert_eq!(space.place(space.apply(zero, distance.into())?, 48)?, opening);
    let sounding_zero = space.place(zero, 50)?;
    assert_eq!(space.recover(&sounding_zero, StackKind::Quintal, -1)?, opening);
    assert_eq!(space.recover(&sounding_zero, StackKind::Quintal, 3)?.pitches(),
               [60, 67, 74, 81]);
    Ok(())
}
```

The finite distance has no octave carry. Moving up three degrees from the
new zero reaches the opening one octave higher. Moving down one returns to
the original register. `project_registered` and `realize` also support
signed pitches. `origin_from_stack` retains an explicitly supplied traversal,
including an independently selected quartal root that may occupy another
rank in the selected dual family. Run
`cargo run -p music-comp-mt --example voicing_space` to compare the choices.

### Taking two routes

`HarmonicConnection` follows chord edges using common tones or a fixed
family index. Finite traces retain the selected family. A registered view
also carries signed octave displacement and can check bounds at every stop.
Fixed-index playback requires an explicit register policy.

```rust
use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicRule, VoicingSpace},
    quintal::{BaseSpace, PcChord, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let registered = connection.registered()?;
    let chord = PcChord::new([0, 2, 7, 9])?;
    let neighbour = PcChord::new([0, 2, 7, 10])?;
    let opening = [48, 55, 62, 69];
    let family = StackKind::Quintal;
    let trace = registered.trace(opening, family, &[neighbour, chord], Some(0..=127))?;
    assert_eq!(trace.pitches()[1], [48, 55, 62, 70]);
    assert_eq!(trace.pitches().last(), Some(&opening));
    Ok(())
}
```

Run `cargo run -p music-comp-mt --example harmonic_connection` to compare
the two halfway arrivals in *Four Returns*, by Duncan McGreggor and Sofie.
The comparison acts at the shared destination and carries the second arrival
to the first. Swapping the routes gives its inverse.

### Come home differently

A closed chord route can return with different players on the same pitch
classes. `HarmonicReturn` checks closure and edges, then reports the action
on the eight selected voicings. A tree gives fundamental walks and the whole
finite return group. The group is computed from the connection's rule.

```rust
use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicReturn, HarmonicRule, VoicingSpace},
    quintal::{BaseSpace, PcChord, StackKind},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let returns = HarmonicReturn::new(&connection);
    let root = PcChord::new([0, 2, 7, 9])?;
    let tree = returns.tree(root, 100)?;
    assert_eq!(tree.elements().len(), 4);
    assert_eq!(tree.cycle_count(), 373);
    let state = space.states(root, StackKind::Quintal)?[0];
    let rotation = tree.elements().iter().find(|m| m.apply(state).ok() != Some(state))
        .ok_or("no moving return")?;
    let arrival = rotation.apply(state)?;
    assert_eq!(rotation.inverse().apply(arrival)?, state);
    Ok(())
}
```

Run `cargo run -p music-comp-mt --example harmonic_return` for *Four
Returns*, by Duncan McGreggor and Sofie. Its twelve-edge lap starts at C3 G3
D4 A4. The registered output is `[50, 57, 67, 72]`, or D3 A3 G4 C5.
The individual semitone moves add to twelve, giving one ascending scalar
step on the returning chord. Four laps raise every player by an octave.
The finite map alone omits that octave carry. Fixed-index transport instead
preserves the rank, and playback requires an explicit `FixedIndexRegister`
policy.

The action of a closed route on its starting voicings is called its
*holonomy*. The pitch classes come home while the bass moves from C3 to D3.
Across all routes, common-tone motion gives four finite returns, the four
successive rotations. Fixed-index motion gives only the identity. The group
describes finite changes, so use registered playback to see octave carry.

Tree frames give identity on tree edges. A local relabelling changes labels
at each chord independently, and the loop map at the root changes by
conjugation. The physical players remain the same. Quintal native ranks
count successors, while quartal native ranks count predecessors.
`successor_rank()` puts both families in ascending scalar coordinates.

For example, let a loop have successor images `P = [1, 2, 3, 0]` and
change its root labels by `g = [1, 2, 0, 3]`. The new images are
`g P g⁻¹ = [3, 2, 0, 1]`. Reversing the conjugation gives
`g⁻¹ P g = [1, 3, 0, 2]`, a different permutation. The labels change
while the sounding players remain the same.

### Asking for the bass

The finite chord graph can return to the same chord while its players move
to a different rank or octave. A shortest route depends on which goal you
specify. The registered search preserves all four sounding pitches and checks
inclusive bounds at every stop.

```rust
use music_comp_mt::{
    oth::{HarmonicConnection, HarmonicRule, RouteDirection, RoutePolicy, VoicingSpace},
    quintal::{BaseSpace, StackKind},
};

let base = BaseSpace::new();
let space = VoicingSpace::new();
let connection = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
let registered = connection.registered()?;
let policy = RoutePolicy {
    direction: RouteDirection::Ascending,
    bounds: Some(0..=127),
    limit: 100_000,
};
let route = registered.shortest_route(
    [48, 55, 62, 69], [50, 57, 67, 72], StackKind::Quintal, &policy,
)?.expect("reachable");
assert_eq!(route.edges(), 12);
assert_eq!(route.trace().pitches().last(), Some(&[50, 57, 67, 72]));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Finite searches take a `VoicingState` and omit register bounds. Both searches
return one shortest unit-edge route, including its endpoints. Equal-length
routes follow catalogue order without musical ranking. An empty journey has
one stop and zero edges. `None` means the permitted domain was fully explored.
Invalid inputs and an exhausted `DiscoveryLimit` are errors. The limit counts
distinct discoveries, including the start and goal. A zero limit fails even
for an empty journey. Direction describes the chromatic base replacement;
with fixed-index transport it does not describe each player's motion.
Fixed-index playback requires an explicit `FixedIndexRegister` policy.

Print the playable score for *The Borrowed Step* and optionally write the
three-phrase MIDI study for playback.
The example also checks the separately prescribed *Four Returns* by Duncan
McGreggor and Sofie over four continuous laps.

```sh
cargo run -p music-comp-mt --example borrowed_step
cargo run -p music-comp-mt --example borrowed_step -- --midi borrowed-step.mid
```

The quartet uses bassoon, clarinet, oboe and flute in sounding pitch.
At 76 BPM, hold each opening, midpoint and arrival for two beats, with one
beat of silence between phrases. Borrow adds a simultaneous scalar step at
the midpoint, holding both sides for two beats. The cutoff is beat 52.
Whether that gesture sounds like a suspension is a listening question.

### Identifying an OTH voicing

Give `mt oth identify` four distinct pitch classes in order from bass to top voice. Try
these two voicings with the same bass and the same four pitch classes.

```sh
mt oth identify D3 A3 G4 C5
mt oth identify D3 A3 C4 G4
```

| Notes | Symbol | Perspective | Inversion | Natural scale | Parent key | Jazz |
|---|---|---|---|---|---|---|
| D3 A3 G4 C5 | C⟨5⟩/D | Quintal | 1 | C Lydian | G major | D7sus4 |
| D3 A3 C4 G4 | A⟨4⟩/D | Quartal | 2 | A Locrian | B♭ major | D7sus4 |

The command also shows the generating root, open stack, intervals, open dual
and orbit. Inversion 0 is the open stack. Count forward through the chord
scale for fifths and backward for fourths. A pure stack extends to seven
notes by continuing in perfect fifths or fourths. Its parent key is the
major scale with those seven notes. The key of a whole piece still depends
on musical context.

```sh
mt oth identify D A G C              # Same order as the first example
mt oth identify --midi 50,57,67,72   # Same physical voicing
mt oth identify C G Db Ab            # Altered stack with two compatible parents
```

With octaves or MIDI, the command checks the exact spacing. Without octaves
it checks the supplied order and reports spacing as unverified. For example,
`D A G C` matches C⟨5⟩/D, while `D3 A3 G5 C6` puts the upper dyad an octave
too high. Use octaves on all four notes or none.

For **C⟨5 ♭3 ♭4⟩** the compatible parents are A♭ major and F harmonic minor.
Altered stacks get every matching parent from the OTH scale library, with
no preferred mode. The search uses the actual notes in their transposition.

#### Reading dyads across time

The moving pairs D–A, A–E, E–B and B–F♯ share a note at each
adjacent attack. Connecting alternate observations recovers the D and A fifth
stacks. C–G and E–B also give the Cmaj7 collection without a formal edge.
The G–D pair in the generating stack is a possible reconstruction, and the
sequence below contains only the four supplied observations.

```rust
use music_comp_mt::oth::{DyadSequence, DyadSpace, PcDyad};
use std::num::NonZeroUsize;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sequence = DyadSequence::new([
        PcDyad::new([2, 9])?, PcDyad::new([9, 4])?,
        PcDyad::new([4, 11])?, PcDyad::new([11, 6])?,
    ]);
    let space = DyadSpace::default();
    assert!(space.implied_chords(&sequence).iter().all(|r| r.chord.is_none()));
    let alternate = space.at_stride(&sequence, NonZeroUsize::new(2).unwrap());
    assert_eq!(alternate.len(), 2);
    assert!(alternate.iter().all(|r| r.is_pure()));
    Ok(())
}
```

### Borrowing two dyads

Square brackets describe a two-note stack. In **`G[4]|B[4]`** the lower
fourth is G–C and the upper fourth is B–E. The vertical bar keeps the two
units together in voice order. Quote the symbol so the shell passes the bar
through to `mt`.

```sh
mt oth identify G C B E
mt oth identify G2 C3 B3 E4
mt oth identify --midi 43,48,59,64
mt oth name 'G[4]|B[4]'
```

All four examples give `G[4]|B[4]` and **Cmaj7/G**. To see one possible
source, play C⟨5⟩ (C G ∣ D A) and D⟨5⟩ (D A ∣ E B). Set aside their common
D–A and turn each remaining fifth over. The two fourths are exactly G–C
and B–E.

`identify` counts each dyad's possible parent sets and shows its pure
parents with their duals. Then it lists every possible shared dyad. Each
row gives one quintal representative for each parent set, with the lower
dyad's parent first. The shared notes must form a formal pair in both
parents. Seven rows qualify here. Only D–A gives two pure parents, so it
comes first. The ranking counts pure parents and breaks ties by ascending
shared pitch classes. Independent borrowing can also use unrelated sources.

A formal OTH voicing takes precedence. Use `--dyads` to explore its two
pairs explicitly. The following readings both give **Cmaj7(#11,no3)**.

```sh
mt oth identify C G B 'F#'           # G⟨4 ♯3 ♯4⟩/C
mt oth identify --dyads C G B 'F#'   # C[5]|B[5], eleven possible shared dyads
```

Both readings require four distinct pitch classes. For dyads, voices 1–2
and 3–4 each span 4–8 semitones. With octaves or MIDI the gap *between*
dyads is free as long as the four notes ascend. A formal order with wrong
spacing still fails automatic identification. Alterations address the second
member of a dyad. C–F♯ gives `C[4 ♯2]` and C–G♭ gives `C[5 ♭2]`.

In Rust, `OthReading::from_pitch_order` recognises both cases.
`OthSymbol::from_pitch_order` accepts only a generating stack or one of
its inversions.

```rust
use music_comp_mt::oth::DyadPair;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pair: DyadPair = "G[4]|B[4]".parse()?;
    assert_eq!(pair.jazz(), "Cmaj7/G");
    let paths = pair.lineages();
    assert_eq!(paths.len(), 7);
    assert_eq!(paths[0].shared, [2, 9]); // D and A
    assert_eq!(paths[0].parents.map(|s| s.ascii()), ["C<5>", "D<5>"]);
    Ok(())
}
```

### Open Tone Harmony CLI Commands

```sh
mt oth name 'C<5 b3 b4>/Ab'       # Canonical, ASCII, interval and three jazz readings
mt oth name 'A⟨4⟩/C'              # Unicode input
mt oth name --midi 48,55,62,69    # Recognize a voicing of the quintal tetrad C–G–D–A
mt oth modes                      # List all 52 distinct modes
mt oth modes --orbit Q777         # Modes for a specific orbit
mt oth modes --opening 1          # Modes with semitone opening interval
mt oth orbits                     # Summary of all 14 orbits
mt oth parent-scales              # Parent scale analysis
mt oth parent-scales --orbit Q686 # Parent scales for a specific orbit
mt oth verify                     # Run verification checks
mt oth export                     # Full JSON export

# §6 single-source geodesic-distribution profile (default source: C-G-D-A)
mt oth geodesic-distribution                                # markdown table
mt oth geodesic-distribution --from "C,G,D,A"               # by note names (Db/Eb flats accepted)
mt oth geodesic-distribution --from-pcs "0,2,6,8"           # by pitch classes
mt oth geodesic-distribution --from "C,G,D,A" --format json # machine-readable JSON
```

When `oth modes` receives both `--orbit` and `--opening`, it validates the
Orbit name and then shows the opening-filter result. Orbit names must be one of
the fourteen exact names such as `Q777`; prefixes, suffixes, and display forms
such as `Q(7,7,7)` are rejected. The JSON export's `representative_pcs` records
the selected orbit recipe as a sorted pitch-class set; it is separate from
the ordered stack traversal and from physical MIDI voice order. `prime_form`
is the canonical transposition/inversion set-class representative under the
accepted T/I policy. A zero-based normal form does not perform inversion
equivalence: for example, the major-triad normal order is `[0, 4, 7]`, while
its prime form is `[0, 3, 7]`. `oth verify` reports the known multiset collisions as
informational and says explicitly that uniqueness did not pass. A broken pipe
from direct stdout is a quiet successful exit; other stdout write or flush
failures, application/file/encoding failures, and invalid supplied Orbits exit
1. Structural Clap usage errors exit 2. Help/version output uses Clap's own
renderer and reports a failed stdout write or flush as status 1.

### Runnable Examples

The `crates/mt/examples/` directory ships exploratory programs that exercise
the public API end-to-end. They're auto-discovered by Cargo, so the standard
`cargo run --example` workflow applies:

```sh
# List the available examples
cargo run -p music-comp-mt --example

# Print the distance distribution from C-G-D-A across the 228-chord base
# space, the farthest chords with their geodesic counts, and the 6 saddle
# chords with their betweenness centrality.
cargo run -p music-comp-mt --example farthest

# Verification harness for OTH ridge / connector-profile claims:
# independently re-derives orbit cardinality, summit/ridge identification,
# and the saddle triple-property from the public quintal API. Use --release
# — the harness evaluates profiles across ~228 sources and runs much
# faster optimised.
cargo run -p music-comp-mt --example oth_ridge_verify --release
```

The `-p music-comp-mt` selector tells Cargo which workspace member owns the
example; without it Cargo asks you to disambiguate.

## Building From Source

For this UAT branch, follow the [candidate setup](docs/discrete-maths-development.md#staged-harmonic-development) before running Cargo.

For the released mt-rs 0.8.0 checkout below, Cargo resolves [music-comp-discrete-maths 0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0) from crates.io. The workspace lockfile records the published checksum. Remove any local Cargo patch used during 0.8 development before checking a release build.

```sh
git clone --branch 0.8.0 https://github.com/music-comp/mt-rs
cd mt-rs
cargo fetch --locked
make build        # Build library + CLI
make test         # Run the workspace test suite
make lint         # Clippy + fmt (same checks as CI)
make coverage     # Generate a workspace coverage report
make docs         # Build rustdoc (warnings as errors)
make check-all    # Build + lint + coverage + docs
```

### Package and Release Checks

Both crates are version 0.8.0 and declare Rust 1.91.0 as their minimum supported version. The workspace `Cargo.lock` is tracked so `--locked` checks and installs use the reviewed dependency graph.

`make package-check` runs Cargo package extraction and build validation for both workspace crates. Acceptance packaging must run from a clean source archive; this target does not publish. `make publish-dry-run` runs Cargo’s real per-crate publish dry run in dependency order. The CLI dry run depends on the matching `music-comp-mt` 0.8.0 library already being visible to the registry index; local package validation does not establish that registry condition.

The native coverage gate requires at least 90% line coverage. `make coverage-check` delegates that threshold to `cargo llvm-cov` and fails when the command or threshold fails.

## Project Structure

```text
Cargo.toml              workspace root
crates/
  mt/                   library crate (music-comp-mt)
    src/
      lib.rs
      note/, interval/, chord/, scale/
      harmony/, analysis/, voice_leading/
      neo_riemannian/, set_class/, counterpoint/, figured_bass/
      oth/                      stack symbols, voicing recognition and jazz names
      quintal/                  fiber bundle voice-leading geometry (fifths)
        modes.rs                Open Tone Harmony mode analysis (step sequences, clusters, parent scales)
      quartal/                  dual quartal perspective (fourths)
        modes.rs                quartal-native mode computation (delegates to quintal)
    tests/
  mt-cli/               binary crate (music-comp-mt-cli)
    src/
      main.rs, cli.rs
    tests/
```

## License

MIT

[//]: ---Named-Links---

[logo]: https://avatars.githubusercontent.com/u/255628285?s=250
[logo-large]: https://avatars.githubusercontent.com/u/255628285
