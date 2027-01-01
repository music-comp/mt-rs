# Music Theory for Rust

[![CI](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml/badge.svg?branch=release%2F0.9.x)](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml?query=branch%3Arelease%2F0.9.x)
[![Coverage gate](https://img.shields.io/badge/coverage%20gate-90%25%2B-blue)](https://github.com/music-comp/mt-rs)
[![Crates.io](https://img.shields.io/crates/v/music-comp-mt.svg)](https://crates.io/crates/music-comp-mt)
[![Documentation](https://docs.rs/music-comp-mt/badge.svg)](https://docs.rs/music-comp-mt)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/music-comp/mt-rs/blob/release/0.9.x/LICENSE)

[![Music Comp logo](https://avatars.githubusercontent.com/u/255628285?s=250)](https://avatars.githubusercontent.com/u/255628285)

Explore notes, chords and scales in Rust, then compare physical harmonic
partials or investigate Open Tone Harmony (OTH) voicings. The library grew
from Ozan Kaşıkçı's [rust-music-theory](https://github.com/ozankasikci/rust-music-theory).

## Capabilities

The last column gives the first `music-comp-mt` version with each capability.

| Name | Description | Introduced in |
|---|---|---|
| Notes, intervals and scales | Spell notes, measure intervals and build scales in different modes. | 0.4.0 |
| Chords and harmony | Build and identify chords, label them with Roman numerals and realise figured bass. | 0.4.0 |
| Chord construction | Generate spelled stacks, combine independent voices and compare how different recipes respond to the same edit. | Unreleased |
| Harmonic spaces | Choose what connects chords and compare neighbours in a key, across keys or in OTH. | Unreleased |
| Harmonic series | Compare partials with nearby notes and measure the difference in cents. | 0.9.0 |
| Voice leading and counterpoint | Minimise movement between chords and check selected rules of two-voice counterpoint. | 0.4.0 |
| Chord transformations | Apply neo-Riemannian moves to triads or compare pitch-class sets under transposition and inversion. | 0.4.0 |
| OTH tetrads | Build stacks of fourths or fifths and explore their inversions and duals. | 0.5.0 |
| OTH notation | Read and write stack symbols and convert them to jazz chord names. | 0.7.1 |
| OTH identification | Find the generating stack, dual and inversion of a recognised four-note voicing. | 0.7.2 |
| OTH modes | Find the modes of a tetrad and the parent scales that contain its notes. | 0.5.1 |
| Borrowed dyads | Trace two pairs of notes back to possible parent tetrads. | 0.7.3 |
| Dyad sequences | Trace changes in harmony over time, including paths that keep one dyad fixed. | 0.8.0 |
| Melody harmonisation | Rank OTH chord progressions that carry a given melody in the top voice. | 0.6.0 |
| Harmonic transport | Follow voices through scale steps and compare voicings reached by different chord paths. | 0.9.0 |

## Use the library

With Rust 1.91 or newer, add this line under `[dependencies]` in `Cargo.toml`.

```toml
music-comp-mt = "0.9"
```

To spell a C major triad, put this in `src/main.rs` and run `cargo run`.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::C};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    println!("{}", chord.format_notes()?);
    Ok(())
}
```

This prints C, E and G in chord order. The library uses
[discrete-maths](https://crates.io/crates/music-comp-discrete-maths)
for the underlying calculations. Cargo fetches it automatically.

The default feature set is empty. Enable `midi` for checked MIDI pitch
conversion and `serde` for serialization on supported types. The CLI enables
both features.

## Use the CLI

The `music-comp-mt-cli` package installs the `mt` command. Make sure
Cargo’s binary directory is on your PATH.

```sh
cargo install music-comp-mt-cli --locked
mt scale C Ionian
mt harmonics A2 --max-partial 7
mt oth identify D3 A3 G4 C5
```

## Explore

- [Walk through a harmonic space](docs/harmonic-walk.md)
  — Record explicit moves and holds while retaining the original chords.
- [Getting started](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/getting-started.md)
  — Measure how far the seventh harmonic of A2 falls below G5.
- [Runnable examples](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/examples.md)
  — Try a chain of pure fifths, harmonize a melody or export a progression to MIDI.
- [Rust API documentation](https://docs.rs/music-comp-mt/)
  — Look up types and methods in the published library.
- [Library field manual](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/skills/library/SKILL.md)
  — Choose a representation for a musical task and find the corresponding
  Rust API or CLI command on this branch.
- [Advanced studies](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/advanced-studies.md)
  — Explore voice assignment, OTH inversions and how two voices can move
  while a dyad stays fixed.

## License

[MIT](https://github.com/music-comp/mt-rs/blob/release/0.9.x/LICENSE)
