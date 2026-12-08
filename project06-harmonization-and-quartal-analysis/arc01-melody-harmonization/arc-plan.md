# Melody harmonization

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md`. Resolve preserved bytes via the migration manifest.

## Context and goal

The feature lets a user supply a melody and receive the top-K voice-led OTH chord progressions whose top voices trace out that melody, ranked by least total semitone movement. Candidate chords are drawn from the full fiber bundle E over B (all 4 inversions of every PcChord), in both quintal and quartal voicings, with the top voice pinned to a configurable offset (default −12 semitones) below each melody note.

This plan covers the first three of five phases; Phases 2 and 3 (production implementation, MCP wiring, end-to-end verification) are tracked separately and depend on Phase 1 review approval.

The phases are deliberately ordered so each builds confidence for the next:

- **Phase 0** settles a conceptual question about fiber-bundle structure that affects how candidate enumeration is written.
- **Phase 0.5** lifts symmetric quintal/quartal vocabulary into the public API surface so Phase 1 reads as one sentence in the implementation.
- **Phase 1** produces a reviewable reference sketch of `harmonize_melody` before any production code lands.

---

## Slice decomposition

- [Empirical fiber-orbit verification](slice01-fiber-orbit-verification/slice-plan.md) — extracted original scope; acceptance unknown.
- [Symmetric API surface](slice02-symmetric-api/slice-plan.md) — extracted original scope; acceptance unknown.
- [Harmonize melody reference sketch](slice03-harmonize-reference/slice-plan.md) — extracted original scope; acceptance unknown.
- [Cleanup, errors and API stability](slice04-cleanup-errors-api/slice-plan.md) — extracted original scope; acceptance unknown.
- [Documentation and examples](slice05-docs-and-examples/slice-plan.md) — extracted original scope; acceptance unknown.
- [Historical future robustness, performance, CLI and MCP work](slice06-future-hardening/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.
