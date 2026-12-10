# Start with the right package and representation

> Author draft, held for final accepted13/14 reconciliation. Proposed0.7 workflow and all programs below are UNCOMPILED/UNRUN in this draft. Remove this notice only after the final source, dependencies, CLI commands, links and examples are actually verified.

## Repository, packages, crate and binary

| Name | Meaning | Use |
| --- | --- | --- |
| `mt-rs` | This Git repository and two-member Cargo workspace | Browse source, develop and run repository checks |
| `music-comp-mt` | Published library Cargo package | Declare a Rust dependency or select `-p music-comp-mt` |
| `music_comp_mt` | Rust crate name | `use music_comp_mt::note::Note;` |
| `music-comp-mt-cli` | Published CLI Cargo package | Install or select the CLI package |
| `mt` | Installed executable | Run `mt scale C Ionian` or `mt oth orbits` |

The library is in [crates/mt](../../../../crates/mt/Cargo.toml), the CLI in [crates/mt-cli](../../../../crates/mt-cli/Cargo.toml). The root [Cargo.toml](../../../../Cargo.toml) describes a workspace, not an importable third crate. The library and CLI have a shared release version but separate package/publication identities. Both require Rust1.91.0 or newer for0.7. The library's Rust edition is2021; an application can choose its own supported edition.

## A first library task

In an application's Cargo.toml, declare:

```toml
[dependencies]
music-comp-mt = "0.7"
```

Then use a complete program such as this:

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

This runs with empty default features. It deliberately separates two decisions: the written notes are different, while their sound is equal. `parse_midi_pitch` is available without the `midi` feature; its result is already a checked finite number. A `Note` can represent sounds outside that range. Its written octave is unsigned, so a parsed `C-1` is a MIDI result rather than a promise that `Note::new` accepts a negative octave.

For local development before a registry release is available, a consumer can instead use a path dependency to this checkout's `crates/mt` directory. That path names the library member, not the workspace root. Keep application manifests and locks in the application; inspect the repository's tracked lock for workspace reproducibility. Do not add a local path or patch to a published application's manifest merely because a guide was tested from a checkout.

## Features belong to the library dependency

| Library features | Adds | Leaves available |
| --- | --- | --- |
| default/empty | Core Rust API | Note/chord/scale theory, OTH, set class, analysis, voice assignment and other non-gated surfaces |
| `midi` | Checked `Note::midi_pitch` conversion | The core and text MIDI parser |
| `serde` | Each annotated type's serialization contract | The same checked constructor boundaries and core operations |
| both | Both optional surfaces | All core operations |

For MIDI conversion use `music-comp-mt = { version = "0.7", features = ["midi"] }`. For wire formats enable `serde`; a JSON consumer separately declares `serde_json = "1"`. The library's serde feature does not choose a storage format or install a JSON dependency in the application.

The CLI's library dependency enables serde. Consequently a workspace all-feature or unified build does not independently demonstrate that the library's empty-default build works. Maintainers test the library member in all four feature states; see [maintenance](12-maintenance-and-release.md).

## A first CLI task

For the published CLI:

```sh
cargo install music-comp-mt-cli --version 0.7.0 --locked
mt --version
mt scale C Ionian
mt chord C Major
mt oth orbits
```

From a repository checkout, use the corresponding Cargo invocation:

```sh
cargo run -p music-comp-mt-cli --locked -- scale C Ionian
cargo run -p music-comp-mt-cli --locked -- oth orbits
```

The separator `--` ends Cargo arguments. The CLI takes scale/chord tokens through its own parser, which then calls the library. Token parsing, pitch spelling, recognition and realization are separate operations. Start with `mt --help`, then `mt oth --help` for current commands. OTH melody harmonization is a library API and repository example; use [assignment and harmonization](09-assignment-and-harmonization.md) rather than guessing an `mt harmonize` command.

[CLI and MIDI examples](11-cli-and-midi-examples.md) covers JSON shapes, orbit filters, process exit behavior, closed output pipes and finite MIDI export. Treat generated CSV/JSON/MIDI as the requested output, checking process status before trusting a partially written file.

## Find the owning concept

The [library root](../../../../crates/mt/src/lib.rs) exposes14 public modules. Read the manual by task rather than loading all guides for every question.

| Modules | Typical task | Start here |
| --- | --- | --- |
| `note`, `interval` | Preserve spelling/register, compare signed sound, name intervals | [Representations](02-representations.md), [core](03-core-and-parsing.md) |
| `chord`, `scale` | Construct, parse, recognize and realize named material | [Core and parsing](03-core-and-parsing.md) |
| `harmony`, `analysis`, `neo_riemannian` | Compare keys, label roots, find common tones or apply P/R/L | [Harmony and analysis](04-harmony-and-analysis.md) |
| `quintal`, `quartal` | Choose sets/stacks/voicings, traverse OTH geometry, inspect modes | [Sets and stacks](05-oth-sets-and-stacks.md), then [geometry](06-oth-fibers-and-geometry.md) or [modes](07-oth-modes-and-functional-views.md) |
| `set_class` | Distinguish normal order, prime form, interval vector and Forte subset | [Set class](08-set-class.md) |
| `voice_leading`, `harmonize` | Assign generic voices or optimize selected finite OTH paths | [Assignment and harmonization](09-assignment-and-harmonization.md) |
| `figured_bass`, `counterpoint` | Realize numeric figures or check the implemented five-rule subset | [Figured bass and counterpoint](10-figured-bass-and-counterpoint.md) |

A useful learning sequence is spelled pitch → signed sound → set versus order → physical voicing → the desired musical operation. For C–G–D–A, a sorted set records `[0,2,7,9]`, the quintal walk records `[0,7,2,9]`, and a physical voicing can be `[48,55,62,69]`. Sorting one representation into another loses information needed by a different task. The detailed OTH guide includes altered intervals and a selection-policy counterexample; perfect fifths alone are insufficient to explain the whole family.

## Source and checks

Read [README](../../../../README.md) for the user-facing overview and [CLAUDE](../../../../CLAUDE.md) for current repository work instructions. Source anchors above resolve in a normal repository clone, and the topic guides name public integration and inline regression owners. Root workspace manifests define membership/features; member manifests define packages, versions and dependencies. The [maintenance guide](12-maintenance-and-release.md) explains how to distinguish a passing focused test, a complete native gate, clean package verification and actual publication.
