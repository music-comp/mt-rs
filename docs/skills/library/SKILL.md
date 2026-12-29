---
name: mt-rs-library
description: Use, learn, teach and maintain this repository's music-comp-mt Rust library and mt CLI, with source-grounded music theory, Open Tone Harmony and repository workflows.
---

# mt-rs library

Use this field manual to choose the right musical representation, follow the actual public API and find the source and tests that own its behavior. Read the guide for the task; follow its dependencies when a representation or failure boundary matters. Ordinary use and teaching work from the checked-in files without a global skill installation.

For first use, start with [orientation](guides/01-orientation.md). For teaching, start with [representations](guides/02-representations.md) and work through the topic's complete examples. For a change, read the affected topic and [maintenance](guides/12-maintenance-and-release.md), then inspect current code and tests before deciding the implementation. Rust authoring also uses applicable available Rust guidance or authoritative Rust sources; the manual supplies repository knowledge.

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

Choose scope from the request and current repository instructions. Historical planning records supply provenance; archived commands are historical evidence. The guides' source/test anchors identify where to recheck behavior as the repository changes.
