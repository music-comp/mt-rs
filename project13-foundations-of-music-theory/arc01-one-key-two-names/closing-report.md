# Arc01 · One key, two names

[Plan and version history](arc-plan.md) · [Arc ledger](ledger.md) · [Independent composition review](slice02-find-the-boundary/artifacts/composition/review.md) · [Project ledger](../ledger.md)

**31 December 2026.** The two increments run together on `feature/one-key-two-names` at `a1f49957bfe28f40a1404d5abdafc0efb839fd08`. A caller can preserve an entered spelling, compare a registered sound, project to MIDI and check whether the written octave fits `Note`. The [lesson output](slice02-find-the-boundary/artifacts/lesson.txt) records the results on the local package. The registry release remains 0.9.0.

## What each increment contributed

1. [Read and compare](slice01-read-and-compare/closing-report.md) at `fccdcf6d` keeps B3 and C♭4 distinct on paper while demonstrating the same sound. Cb4 and C♭4 agree in spelling after parsing, yet their original tokens remain distinguishable. [CDC verified](slice01-read-and-compare/cdc-verification.md) all eight criteria. Register movement, cyclic reduction and alteration accumulation now use discrete-maths 0.2.0 in the audited paths.
2. [Find the boundary](slice02-find-the-boundary/closing-report.md) at `a1f49957` keeps the opening comparison and asks what happens to B♯3 when the written octave becomes 2. Pitch class stays 0 and sound moves from 60 to 48. The same study distinguishes parser range, MIDI range and the unsigned written octave. [Slice02 verification](slice02-find-the-boundary/cdc-verification.md) records the six checks.

The original two increments remain intact. The [arc history](arc-plan.md#version-history) records the choice of baseline and the transition after independent review. Checked conversion using the standard library suffices. The lesson adds no public type or parser.

## Composition on one revision

The CC [downstream client](slice02-find-the-boundary/artifacts/client/src/main.rs) checks both sets of musical inputs in one program. A CDC context independent of the Arc01 design, implementation and slice reviews wrote a [second application](slice02-find-the-boundary/artifacts/composition/src/main.rs). It adds extreme signed coordinates and reconstructs a flat name at MIDI 61. The coordinator made the package path relative, formatted the source and reproduced its [default](slice02-find-the-boundary/artifacts/composition/default.txt) and [MIDI](slice02-find-the-boundary/artifacts/composition/midi.txt) output byte for byte. Run from the source root after [packaging](slice02-find-the-boundary/artifacts/integration.md).

```text
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice02-find-the-boundary/artifacts/composition/Cargo.toml
cargo run --offline --locked --features midi --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice02-find-the-boundary/artifacts/composition/Cargo.toml
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice02-find-the-boundary/artifacts/composition/Cargo.toml --example packaged_lesson
```

The last command runs the lesson directly from the extracted package. The normal reader command is `cargo run --locked -p music-comp-mt --example one_key_two_names` on the feature branch. That command needs no planning worktree.

## Bubble-up to the project

- **MT13-01.** C−1 is MIDI 0, yet its negative written octave cannot fit a Note. G♯9 fits a Note and sounds at 128, beyond MIDI. The spelling, signed coordinate and two projections remain separately accessible.
- **MT13-09–11.** The [integration record](slice02-find-the-boundary/artifacts/integration.md) identifies the checks and toolchains. The [release comparison](slice01-read-and-compare/artifacts/release-check/README.md) covered every representable Note plus selected text and MIDI boundaries. It cannot establish compatibility of every unrelated operation.
- **MT13-12.** The [first comparison](slice01-read-and-compare/artifacts/findings.md) and [boundary findings](slice02-find-the-boundary/artifacts/findings.md) record the Tonal evidence. The sharp default, explicit steps for flat output, tuning, requested respelling, list order and duplicate handling remain distinct questions for later coverage review.
- **Next lesson.** Pass B3–F4 and C♭4–F4 to Arc02. Both give 59 and 65. Distinct written interval inversions remain the next design issue. Preserve the [double-flat input note](../teaching-study.md) for Arc03. Duncan accepted Arc01 for `release/0.10.x` and commissioned Arc02 on 31 December 2026. Publication remains separate.
