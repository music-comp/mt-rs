# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Planning

Planning artifacts live on the orphan `planning` branch in `.worktrees/planning`, under `projectNN-<slug>/`, with canonical project, arc and slice plans and ledgers. Durable slice artifacts belong in the owning slice's `artifacts/` directory. Projects 01–06 reconstruct historical release lines; Project 07 governs the Rust audit, remediation and 0.7.0 release. Historical documents and instructions are archival evidence. See the planning worktree's `AGENTS.md` and `migration-manifest.json` for conventions and original-file provenance.

## Library field manual

Use [`docs/skills/library/SKILL.md`](docs/skills/library/SKILL.md) as the repository guide to the public library and CLI. It routes readers to twelve topic guides with current source and test owners. For Rust authoring, apply the available Rust guidance and repository testing standards; the field manual supplies project-specific API and musical context.

## Build & Test Commands

Both workspace crates are version 0.8.0 and require Rust 1.91.0 or newer. The tracked `Cargo.lock` is used by validation commands. On this UAT branch Cargo resolves the [staged discrete-maths 0.2.0 package](docs/discrete-maths-development.md) through a checkout-local override. Verify the source before testing. Use Rust for tests, scripts and automation as specified in AGENTS.md.

```bash
cargo build --workspace --locked
cargo build -p music-comp-mt --features midi --locked
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --features midi,serde --locked
cargo test -p music-comp-mt chord::test_chord --locked
cargo test -p music-comp-mt --test tests --locked
cargo clippy --workspace --all-targets --locked -- -D warnings

cargo run -p music-comp-mt-cli --locked -- scale C Ionian
cargo run -p music-comp-mt-cli --locked -- chord C# "Dominant Eleventh"
cargo run -p music-comp-mt-cli --locked -- scale list
cargo run -p music-comp-mt-cli --locked -- chord list

make lint           # fmt + workspace and isolated library Clippy modes
make coverage-check # enforce the native 90% line-coverage floor
make package-check  # extract and build both packages; does not publish
make publish-dry-run # real Cargo publish dry runs; requires registry library visibility
```

## Architecture

### Core Trait: `Notes`

The `Notes` trait (`crates/mt/src/note/mod.rs`) is the central abstraction. It has an associated error type; `notes()` and `format_notes()` return `Result`, and `print_notes()` distinguishes production errors from I/O errors. Both `Chord` and `Scale` implement it, producing `Vec<Note>` when their chosen spelling can represent the requested sound.

```
note (Pitch, Note, NoteLetter, PitchSymbol, KeySignature)
  ↑
interval (semitone counting, note generation from intervals)
  ↑
chord + scale (both build on intervals, both impl Notes)
```

### Enharmonic Spelling System

`KeySignature` (`crates/mt/src/note/key_signature.rs`) maps tonic + mode to preferred scale spellings. `Scale::notes()` uses those key-signature spellings; `Chord::notes()` uses letter-offset spelling with single-accidental support or a canonical pitch-class fallback. Both preserve the signed target sound in the selected spelling and written octave. `Pitch` records spelling, while `Note` adds a written octave; neither is itself a MIDI value.

### Regex Parsing Pattern

Each theory type has a `from_regex()` constructor that recognizes the library's existing natural-language music notation vocabulary (e.g., "C# dominant seventh", "D Locrian"). These use `std::sync::LazyLock` compiled regexes. Returned `regex::Match` values borrow from the exact helper argument, and their ranges are UTF-8 byte offsets into that argument. `Pitch::from_regex` reads one maximal prefix at byte zero; `Pitch::try_parse` and `FromStr` validate the complete token. Quality and mode helpers retain their anchored and unanchored searches, order, and documented defaults; chord parsing stops at the first slash and searches extensions after the matched quality. Use typed constructors such as `Chord::new` and `Scale::new` when program logic already knows the kind. The CLI binary delegates to these parsers.

### Feature Flags

- **No default features**: The library's core dependencies are `regex`, `strum`, `strum_macros`, and `thiserror`; `clap` belongs to the CLI package.
- **`midi`**: Gates `Note::midi_pitch()` for checked MIDI pitch-number conversion; it adds no dependency.
- **`serde`**: Enables serde derives only on the public types annotated for serialization; it does not add a JSON format dependency.

### OTH Factory Octaves

`quintal_root` and `quartal_root` take signed scientific octave labels for the
selected bottom pitch class: C4 is MIDI 60, and octave −1 spans MIDI 0–11.
Quartal root position is derived from the selected quintal stack. Raw-MIDI
constructors such as `from_stacked_fourths_voiced` continue to take an absolute
MIDI pitch; migrating an old MIDI-block argument `b` to a root factory uses
scientific octave `b − 1`.

### Test Organization

Integration tests live in `crates/mt/tests/` organized by module (`tests/chord/`, `tests/scale/`, `tests/note/`, `tests/interval/`, `tests/quintal/`, `tests/quartal/`). The entry point is `tests/tests.rs` which declares submodules.

### Module Organization Conventions

When adding a quartal-side analytical module that mirrors a quintal-side counterpart (e.g., `quartal/duality.rs` mirrors `quintal/duality.rs`), follow the **topical-submodule re-export convention** established during the OTH4 programme:

- **Perspective-specific views** (rendering, centrality narration, functional-grammar narration, etc.) live in their topical submodule and are re-exported via that submodule's `pub use` block in `quartal/mod.rs`. Example: `quartal::display::render_quartal_chord_dashed`, `quartal::centrality::quartal_saddle_chords`.
- **Perspective-invariant infrastructure** (`BaseSpace`, the bare `betweenness_centrality` function, `enumerate_all`, etc.) continues to live in the bottom-of-file `pub use crate::quintal::*` block in `quartal/mod.rs`.
- **Perspective-invariant *helpers* used by perspective-specific views** (like `pc_to_note_name`, `render_pcset_dashed`, `FunctionalRegion`, `Pathway`) go through the topical submodule that uses them.

The convention keeps a quartal-minded reader's mental model crisp: "where do I look for X?" maps to a single submodule for any X-shaped query. New analytical work on the quartal side should follow this pattern; perspective-independent infrastructure additions can continue to land at the bottom of `quartal/mod.rs`.
