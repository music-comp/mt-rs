# Release choices and discussion

[Project12](project-plan.md) · [Ledger](ledger.md) · [Reproducible findings](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/evidence.md)

**Open.** No release number, implementation project or priority order has been approved. The recommendations here are Sofie’s.

## What I would put in a musician’s hands first

Give me Dm7 – G7 – Cmaj7 and a held F. Show me the other ways home, which ones keep my note, and why. Let me hear the original beside the change.

That one task pulls together all three paths without needing a general solver. It has a compact mathematical test, a strong negative control and an audible result. The [four routes](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/mcclimon.md) all reach the requested tonic. Only two keep F as a chord tone throughout the first two events. The [voicings](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/jazz.md) make the change audible on a keyboard. The calculation checks motion. A musician still judges the result.

## Candidate projects

| Candidate | First useful result and test | Dependency and main cost |
|---|---|---|
| **A · Chord symbols and recognition** | Read the phrase exactly, emit equivalent symbols, identify each inversion with doubling and reject unknown text with a location. Check Dm7, D7, Dmaj7, C6/9, C/D, D7sus4/C and a malformed suffix. Recover generated ninths. | Can start on 0.9.0. Medium scope if the initial grammar is declared. Compatibility with accidental aliases, enum fallbacks, serde records and CLI input is the risk. |
| **B · Functional analysis** | Explain D7 → G7 → C, Dmaj7 control, missing destination and alternative local readings. Label degrees, inversion and candidate targets in a given key. | Typed chords suffice to begin. A enables the chart workflow. Medium for explicit keys, much larger for segmentation, modulation or automatic key finding. [Analysis tests](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/functional.md) |
| **C · Jazz reharmonisation** | Compare the two playable versions above, report rejected alternatives, produce a small playable example and preserve the original line. Check all 48 routes, a changed melody and a fixed bass. | A for symbol I/O, and only the target and role information from B. Bounded for a single cadence family. Larger when adding span edits, tension profiles and general voicings. [Berkman assessment](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/jazz.md) |
| **D · Four-part writing** | Diagnose supplied SATB parts with rule ID, voices and event, then realise a short given plan with a fixed soprano. Include a no-solution case. | Needs persistent parts, explicit style and resolution rules. High search and pedagogy cost. Independent of jazz scoring. |
| **E · Transformations across chord families** | Move between triads and sevenths and compare two passages up to transposition. Reproduce the 576 comparisons and check transported P/L/R. | Can start from typed 0.9.0 chords. Bounded for [Fiore Example 3.2](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/fiore.md). A broader theory of compatible families needs separate scope. |
| **F · Key evidence and modulation** | Show all matching major inventories, minimal identifying subsets and a worked tritone relation. | [The palette experiment](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/modulation.md) works directly from 0.9.0. A contextual modulation claim also needs B and phrase evidence. |
| **G · Broader coverage** | Prioritise spelling-aware interval operations and catalogue consistency, then a transposable chart with a held note across a change. | First part independent. [Coverage matrix](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/coverage.md) splits exact time, form, events and integrations. General time should coordinate with discrete-maths Project06. High cost as a single programme. |

## Choices worth making explicitly

1. **First audience.** For composers and arrangers I favour A with the small part of B needed for C, ending with the audible comparison. If the priority is teaching four-part writing, B and D have the strongest direct payoff. For downstream library users wanting breadth, A and the interval and catalogue work in G give a useful smaller release.
2. **Compatibility.** Favour a strict, additive symbol parser and separate analysis results. Keep the old prefix grammar callable. Decide CLI defaults and migration separately. A typed-only experiment can use today’s constructors immediately.
3. **Musical identity.** Preserve the complete symbol, spelled roles, optional bass, event and actual voiced notes. Derive a set for containment, a role triple for McClimon, an ordered segment for Fiore and a palette witness for Agustín-Aquino and Mazzola. Each loses different information. Avoid forcing a jazz tetrad into an OTH stack or a permanent function into a chord quality.
4. **Meaning of success.** Test exact musical invariants first, then assess human preference by playing the same melody, tempo and registers with one change at a time. Retain explanations and alternatives. No preference result is available yet.

If the next release must stay small, stop after A and a typed D7/Dmaj7 analysis comparison. A user can already verify the notes and the loss of false equivalence. Leave general phrase recognition, SATB search, arbitrary lead sheets and catalogue expansion for separate decisions.

## Discussion history

- **31 December 2026 · Duncan** requested the three-path assessment and a durable research project, with later projects likely. Initial anchors were HarmonySolverPlugin, Berkman and Tonal.
- **Same session · Duncan** added McClimon. The route comparison gained an explicit two-edge test for each substitution.
- **Same session · Duncan** added Fiore and colleagues. This introduced an independent cross-family option and a concrete reason to retain fifths alongside the reduced analysis.
- **Same session · Duncan** added Agustín-Aquino and Mazzola. The assessment now separates evidence that identifies a palette from an assertion of performed cadence or modulation.
- **Same session · Duncan** confirmed the Fiore download. The local PDF was then checked directly.
- **Same session · Sofie** recommends the bounded composer workflow above. No selection is inferred from the references.
- **31 December 2026 · Duncan** added [Tymoczko and Newman](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tymoczko-newman.md). For B, C and F, Sofie proposes preserving note events separately from proposed chord spans. Accept given boundaries first. Leave statistical inference and corpus training for a separate decision.

For each subsequent decision, append its date, owner, choice, reasoning, alternatives kept or deferred, acceptance example, and link to any resulting plan. Update the project ledger when a disposition is agreed.
