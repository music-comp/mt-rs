---
name: mt-rs-library
description: Use, learn, teach and maintain this repository's music-comp-mt Rust library and mt CLI, with source-grounded music theory, Open Tone Harmony and repository workflows.
---

# mt-rs library

Choose a musical question from the table. If you’re new to the library,
start with [C♭4 and B3](guides/01-orientation.md#a-first-library-task).
They sound alike on a piano. When should your program treat them as equal?

Each Rust block is a separate program. Use the [first project](../../getting-started.md)
for the 0.9 API, replace `src/main.rs` and run `cargo run`. A successful
assertion is silent. For the MIDI conversion example add `features = ["midi"]`
to the library dependency. For JSON examples use `features = ["serde"]`
and add `serde_json = "1"` under `[dependencies]`.

For the repository commands, [prepare a checkout](../../discrete-maths-development.md#run-the-release-branch).
Before changing an API, read the relevant guide and check its linked source and tests.

| Task | Guide |
| --- | --- |
| Compare a harmonic partial with the nearest note | [First project](../../getting-started.md) · [CLI output](guides/11-cli-and-midi-examples.md#compare-harmonics-with-notes) |
| Compare a chromatic shift with a scale step or trace a dyad sequence | [Registered motion](../../../crates/mt/examples/registered_motion.rs) · [Borrowed step](../../../crates/mt/examples/borrowed_step.rs) |
| Choose packages, features, library imports or commands | [Orientation](guides/01-orientation.md) |
| Preserve spelling, register and sound; cross a MIDI boundary | [Representations](guides/02-representations.md) |
| Build, parse, recognize or mutate chords/scales and compute intervals | [Core and parsing](guides/03-core-and-parsing.md) |
| Find common tones, label harmony or transform major/minor triads | [Harmony and analysis](guides/04-harmony-and-analysis.md) |
| Distinguish OTH pitch-class set, named stack walk and physical voicing | [OTH sets and stacks](guides/05-oth-sets-and-stacks.md) |
| Use inversion fibers, graph paths, duality or centrality | [Fibers and geometry](guides/06-oth-fibers-and-geometry.md) |
| Interpret cyclic modes, parent collections, regions and pathways | [Modes and functional views](guides/07-oth-modes-and-functional-views.md) |
| Compute normal order, prime form, interval vectors or Forte labels | [Set class](guides/08-set-class.md) |
| Assign generic voices or find ranked OTH melody harmonizations | [Assignment and harmonization](guides/09-assignment-and-harmonization.md) |
| Realize numeric figures or check the documented two-voice subset | [Figured bass and counterpoint](guides/10-figured-bass-and-counterpoint.md) |
| Run mt, consume its JSON or export example MIDI | [CLI and MIDI examples](guides/11-cli-and-midi-examples.md) |
| Debug, extend, test, package or release this workspace | [Maintenance and release](guides/12-maintenance-and-release.md) |

Keep these distinctions explicit when explaining results or designing an adapter:

- `Pitch` stores spelling; `Note` adds written register. Signed absolute sound can exceed MIDI. `Note` equality preserves spelling and written octave.
- `PcChord` is a sorted set of four distinct PCs. `pure_quartal_tetrad` (legacy alias `pure_quartal_stack`) returns this set. `PcStack` preserves an ordered, validated quintal or quartal walk. `VoicedChord` stores ascending MIDI voices, which may share pitch classes.
- Importing a shared type through `quartal` does not change that type's method semantics. An independently selected quartal walk can differ from the dual of the selected quintal walk.
- Scientific octave 4 places C at MIDI 60, including public OTH root constructors. Opposite-direction fibers, physical octave alignment, cyclic modes and graph nodes each have their own equivalence relation.
- Constructor-validated models differ from passive requests/reports/error records. Optional serde preserves each owner's contract; a diagnostic's recorded bad value need not itself be valid input.

For contribution and release checks, see [Maintenance and release](guides/12-maintenance-and-release.md) and the [repository instructions](../../../AGENTS.md).
