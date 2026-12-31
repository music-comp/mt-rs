---
project: project12-harmony-and-coverage
version: '1.5'
status: research
depends-on: ["music-comp-mt 0.9.0"]
related: ["project08-discrete-maths-migration", "project11-musical-transport", "discrete-maths Project06"]
---

# Project12 · Harmony and coverage after 0.9.0

[Release options and decisions](decisions.md) · [Ledger](ledger.md) · [Evidence and replay](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/evidence.md)

**Order agreed · 31 December 2026.** Duncan selected [#7 followed by #1–6](decisions.md#a-teaching-sequence) and commissioned [Project13 · Foundations of Music Theory](../project13-foundations-of-music-theory/project-plan.md) planning. Release scope and research acceptance remain open.

## One phrase, three questions

Play Dm7 – G7 – Cmaj7, with F4 held over the first two chords before settling on E4. Now replace G7 with D♭7. The same F is the seventh of G7 and the third of D♭7. The bass takes a new route while the melody stays put.

| Question | Where 0.9.0 gets us | Read the assessment |
|---|---|---|
| What is doing the work of a dominant? | We can build the chords and label diatonic roots. A local relation supplies a candidate. We still need context to weigh readings and test a resolution. | [Functional harmony](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/functional.md) |
| Can we change the bass and keep the melodic line? | We can spell both sevenths, compare sounds and search selected OTH voicings. A jazz edit needs a source phrase, a target, a melody and a voicing policy. | [Reharmonisation](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/jazz.md) |
| Can a musician type this, transpose it, recover it from notes and put it on a chart? | Compact symbols can silently change the music. Some extensions can be constructed but cannot be identified. Charts and general musical time remain open. | [Tonal comparison](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/coverage.md) |

**Teaching path.** Project13 takes the notes of the phrase through spelling, register, transposition, key context and musical time. The later projects return to its symbols, analysis, alternative harmonies and realisations. Compare each stage against the [published Tonal benchmark](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal.md).

## Comparing libraries

The [cross-language survey](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/libraries.md) recommends music21 for analytical breadth and Tonal for everyday symbolic tasks. A [two-key example](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/libraries.md#one-chord-two-keys) checks where inversion and seventh quality disappear between recognition and analysis. These are comparison criteria for later review.

## Four mathematical perspectives

- [McClimon · Four routes to Cmaj7](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/mcclimon.md) follows the root, third and seventh. All 48 routes across twelve keys reach their target.
- [Fiore and colleagues · Triads and sevenths](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/fiore.md) explains why extending C minor can give Aø7. All 576 transposition and inversion comparisons agree.
- [Agustín-Aquino and Mazzola · Key evidence](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/modulation.md) distinguishes identifying a major-key collection from hearing a cadence. The Rust study recovers all five minimal triadic and six minimal tetradic collections.
- [Tymoczko and Newman · Inferring harmony from voices](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tymoczko-newman.md) asks when a new note warrants a new chord. The same sounding F–A–C–D admits F6 and Dm7/F. The current detector returns only the latter.

## Roadmap and bounds

1. [Arc01 · Compare the three paths](arc01-compare-release-paths/arc-plan.md) delivers the first usable result here. Inputs are the published API and its source, Duncan’s three references and complementary primary sources. One bounded comparison covers one release, all three questions, the listed Tonal families, selected book passages and a reproducible Rust exercise. Stop when each path has an evidenced gap assessment and a testable first outcome. Mark unknowns. No corpus ingestion, full literature review, port, solver build or listening trial.
2. **Arc02 · Decide what to commission.** [Decision recorded](decisions.md#a-teaching-sequence). Foundations planning is underway. Preserve later scope decisions, dependencies and links to successor plans as they are commissioned. Formal review remains open.

The research is complete when the [composition criteria](ledger.md) are reviewed and a disposition for each direction is recorded. This project makes no changes to shipped code, dependency policy, release numbering or tags. Future projects own implementation and acceptance. The design alternatives live in the decision record.

## Authority and verification

Duncan owns priorities and acceptance. Sofie is maintaining the planning record and supplied this initial direct assessment. Default two-contributor convention for formal review. No CC assignment, independent review or closure is claimed. Use sibling plans and ledgers, slice evidence under `artifacts/`, and `cdc-verification.md` for subsequent CDC verification. Record further discussion here before changing scope.

## Version History

- 1.0 · 31 December 2026 · Created the comparison and decision roadmap from Duncan’s post-0.9.0 request.
- 1.1 · 31 December 2026 · Arc01 includes Duncan’s three additional papers, the resulting calculations and the distinction between analytical views.
- 1.2 · 31 December 2026 · Arc01 adds Tymoczko and Newman, four recognition cases and a proposed comparison of observation steps with harmonic spans.
- 1.3 · 31 December 2026 · Duncan chose the teaching sequence and commissioned Project13 planning. Record the provider-first rule for all general mathematics.
- 1.4 · 31 December 2026 · Added a versioned function inventory, catalogue checks and a downstream Tonal comparison.
- 1.5 · 31 December 2026 · Compared general and specialist open-source libraries and replayed an inversion and function case from music21.
