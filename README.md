# Music Theory for Rust

[![CI](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml/badge.svg?branch=release%2F0.9.x)](https://github.com/music-comp/mt-rs/actions/workflows/ci.yml?query=branch%3Arelease%2F0.9.x)
[![Coverage](https://img.shields.io/badge/coverage%20gate-90%25%20minimum-blue)](https://github.com/music-comp/mt-rs)
[![Crates.io](https://img.shields.io/crates/v/music-comp-mt.svg)](https://crates.io/crates/music-comp-mt)
[![Documentation](https://docs.rs/music-comp-mt/badge.svg)](https://docs.rs/music-comp-mt)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/music-comp/mt-rs/blob/release/0.9.x/LICENSE)

[![Music Comp logo](https://avatars.githubusercontent.com/u/255628285?s=250)](https://avatars.githubusercontent.com/u/255628285)

Explore notes, chords and scales in Rust, then compare physical harmonic
partials or investigate Open Tone Harmony (OTH) voicings. The library grew
from Ozan Kaşıkçı's [rust-music-theory](https://github.com/ozankasikci/rust-music-theory).

## Use the library

This is the 0.9 development branch. The crates.io badge links to the
published 0.8 library. To try the new features, use Rust 1.91 or newer
and Git. Add the library under `[dependencies]` in `Cargo.toml` and put
the patch in the workspace root manifest. It selects discrete-maths
0.2.0 while that release is in preparation.

```toml
[dependencies]
music-comp-mt = { git = "https://github.com/music-comp/mt-rs.git", rev = "0ff677bd97f293fceab41462f23958ca4fe652f2" }

[patch.crates-io]
music-comp-discrete-maths = { git = "https://github.com/music-comp/discrete-maths.git", rev = "39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b" }
```

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::C};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
    println!("{}", chord.format_notes()?);
    Ok(())
}
```

This prints C, E and G in chord order.

The default feature set is empty. Enable `midi` for checked MIDI pitch
conversion and `serde` for serialization on supported types. The CLI enables
both features.

## Use the CLI

The `music-comp-mt-cli` package installs the `mt` command. To try this
branch in a fresh clone, use the same maths revision as CI. Cargo's
binary directory must be on your PATH.

```sh
git clone --branch release/0.9.x https://github.com/music-comp/mt-rs.git
cd mt-rs
cargo install --path crates/mt-cli --config .github/harmonics.toml
mt scale C Ionian
mt harmonics A2 --max-partial 7
mt oth identify D3 A3 G4 C5
```

## Explore

- [Getting started](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/getting-started.md)
  — Measure how far the seventh harmonic of A2 falls below G5.
- [Runnable examples](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/examples.md)
  — Try a chain of pure fifths, harmonize a melody or export a progression to MIDI.
- [Rust API documentation](https://docs.rs/music-comp-mt/0.8.0/music_comp_mt/)
  — Look up types and methods in the published 0.8.0 library.
- [Library field manual](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/skills/library/SKILL.md)
  — Choose a representation for a musical task and find the corresponding
  Rust API or CLI command on this branch.
- [Advanced studies](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/advanced-studies.md)
  — Explore voice assignment, OTH inversions and how two voices can move
  while a dyad stays fixed.

## License

[MIT](https://github.com/music-comp/mt-rs/blob/release/0.9.x/LICENSE)
