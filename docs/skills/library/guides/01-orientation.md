# Start with the right package and representation

## Repository, packages, crate and binary

| Name | Meaning | Use |
| --- | --- | --- |
| `mt-rs` | This Git repository and two-member Cargo workspace | Browse source, develop and run repository checks |
| `music-comp-mt` | Published library Cargo package | Declare a Rust dependency or select `-p music-comp-mt` |
| `music_comp_mt` | Rust crate name | `use music_comp_mt::note::Note;` |
| `music-comp-mt-cli` | Published CLI Cargo package | Install or select the CLI package |
| `mt` | Installed executable | Run `mt scale C Ionian` or `mt oth orbits` |

The [workspace](../../../../Cargo.toml) contains two packages, the
[library](../../../../crates/mt/Cargo.toml) and the [CLI](../../../../crates/mt-cli/Cargo.toml).
Both require Rust 1.91 or newer. They share a release number and are
published separately.

## A first library task

Are C♭4 and B3 the same note? Try the spelling exercise with the published
library. For a project that also uses the 0.9 harmonic series, follow
[Getting started](../../../getting-started.md).

```sh
cargo new spelling-study
cd spelling-study
cargo add music-comp-mt
```

Replace `src/main.rs` with this program, then run `cargo run`.

```rust
use music_comp_mt::note::{parse_midi_pitch, Note, NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let written_c_flat = Note::new(Pitch::new(NoteLetter::C, -1), 4);
    let written_b = Note::new(Pitch::new(NoteLetter::B, 0), 3);
    assert_ne!(written_c_flat, written_b);
    assert_eq!(written_c_flat.absolute_semitones(), 59);
    assert_eq!(written_c_flat.absolute_semitones(), written_b.absolute_semitones());
    assert_eq!(parse_midi_pitch("C-1")?, 0);
    assert_eq!(parse_midi_pitch("C4")?, 60);
    Ok(())
}
```

The assertions pass quietly. C♭4 and B3 have different spellings and
written octaves, yet both sound at semitone 59. The parser accepts the
text `C-1` and returns MIDI 0. A `Note` stores its octave as an unsigned
integer, so it cannot store that written octave. No optional features are
needed for this exercise.

For a local path dependency, point Cargo at `crates/mt`.
[Check the dependency tree](../../../discrete-maths-development.md)
to confirm where Cargo found the maths library.

## Features belong to the library dependency

| Library features | Adds | Leaves available |
| --- | --- | --- |
| default/empty | Core Rust API | Note/chord/scale theory, OTH, set class, analysis, voice assignment and other non-gated surfaces |
| `midi` | Checked `Note::midi_pitch` conversion | The core and text MIDI parser |
| `serde` | Each annotated type's serialization contract | The same checked constructor boundaries and core operations |
| both | Both optional surfaces | All core operations |

For checked conversion from `Note`, run `cargo add music-comp-mt --features midi`
in the spelling project. For JSON, enable `serde` and run `cargo add serde_json`.
The application chooses the format.

The CLI enables both `midi` and `serde`. [Check the library separately](12-maintenance-and-release.md) to verify its default features.

## A first CLI task

Install the published CLI and try a scale, a chord and a list of OTH orbits.

```sh
cargo install music-comp-mt-cli --locked
mt --version
mt scale C Ionian
mt chord C Major
mt oth orbits
```

From a [prepared source checkout](../../../discrete-maths-development.md#run-the-release-branch), try the same commands.

```sh
cargo run -p music-comp-mt-cli --locked -- scale C Ionian
cargo run -p music-comp-mt-cli --locked -- oth orbits
```

The separator `--` ends Cargo’s arguments. Use `mt --help` and
`mt oth --help` to explore the commands. For melody harmonization, run
the [example](../../../examples.md#voice-leading-and-oth) or use the
[library API](09-assignment-and-harmonization.md).

[CLI and MIDI examples](11-cli-and-midi-examples.md) covers JSON shapes, orbit filters, process exit behavior, closed output pipes and finite MIDI export. Treat generated CSV/JSON/MIDI as the requested output, checking process status before trusting a partially written file.

## Find the owning concept

Use the [library root](../../../../crates/mt/src/lib.rs) to find a module by name or this table to find one by task.

| Modules | Typical task | Start here |
| --- | --- | --- |
| `acoustics` | Generate an ideal series and compare partials with a tuning | [First project](../../../getting-started.md) |
| `oth` | Name a tetrad, identify a voicing or follow a pair of dyads | [OTH notation](../../../../crates/mt/src/oth/mod.rs) · [Dyads](05-oth-sets-and-stacks.md#ordered-dyads-and-possible-parents) |
| `note`, `interval` | Preserve spelling/register, compare signed sound, name intervals | [Representations](02-representations.md), [core](03-core-and-parsing.md) |
| `chord`, `scale` | Construct, parse, recognize and realize named material | [Core and parsing](03-core-and-parsing.md) |
| `harmony`, `analysis`, `neo_riemannian` | Compare keys, label roots, find common tones or apply P/R/L | [Harmony and analysis](04-harmony-and-analysis.md) |
| `quintal`, `quartal` | Choose sets/stacks/voicings, traverse OTH geometry, inspect modes | [Sets and stacks](05-oth-sets-and-stacks.md), then [geometry](06-oth-fibers-and-geometry.md) or [modes](07-oth-modes-and-functional-views.md) |
| `set_class` | Distinguish normal order, prime form, interval vector and Forte subset | [Set class](08-set-class.md) |
| `voice_leading`, `harmonize` | Assign generic voices or optimize selected finite OTH paths | [Assignment and harmonization](09-assignment-and-harmonization.md) |
| `figured_bass`, `counterpoint` | Realize numeric figures or check the implemented five-rule subset | [Figured bass and counterpoint](10-figured-bass-and-counterpoint.md) |

A useful learning sequence is spelled pitch → signed sound → set versus order → physical voicing → the desired musical operation. For C–G–D–A, a sorted set records `[0,2,7,9]`, the quintal walk records `[0,7,2,9]`, and a physical voicing can be `[48,55,62,69]`. Sorting one representation into another loses information needed by a different task. The detailed OTH guide includes altered intervals and a selection-policy counterexample; perfect fifths alone are insufficient to explain the whole family.

## Source and checks

The [README](../../../../README.md) introduces the library.
For changes to this workspace, read [AGENTS.md](../../../../AGENTS.md) and
the [maintenance guide](12-maintenance-and-release.md).
