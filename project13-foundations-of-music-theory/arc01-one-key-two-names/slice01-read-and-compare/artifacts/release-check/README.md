# Compare the registered note paths with 0.9.0

From the mt-rs root run `cargo package --offline --locked -p music-comp-mt` on the revision being checked. With the planning worktree present, run this client against the extracted package and the registry release together.

```text
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice01-read-and-compare/artifacts/release-check/Cargo.toml
cargo run --offline --locked --features midi --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice01-read-and-compare/artifacts/release-check/Cargo.toml
```

At the Arc00 baseline `80f6dccb`, both runs matched. Every written letter, every representable accidental and every unsigned written octave are exercised. The signed parser is sampled separately at spelling, syntax and register boundaries. MIDI name coverage includes the two adjacent invalid numbers. Both spellings of a pitch class are checked through the canonical and descending pitch APIs.

At the integrated Slice01 revision `fccdcf6d` both modes agree with 0.9.0 for 458,752 written notes and the separately sampled inputs. The extended comparison adds the [study’s](../../../../teaching-study.md) double flat. The literal strings `Ebb4`, `E♭♭4` and `D4` give 62. The single double-flat character in `E𝄫4` gives InvalidPitch in both packages. This is an input limitation for Arc03. No parser policy changed in this lesson.

This is a compatibility check. Agreement between packages alone cannot establish a correct result. The lesson and literal musical expectations provide a separate check. The example for readers requires no planning worktree.
