# Release choices and discussion

[Project12](project-plan.md) · [Ledger](ledger.md) · [Reproducible findings](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/evidence.md)

**Order agreed · 31 December 2026.** Duncan selected [the teaching sequence](#a-teaching-sequence) and commissioned [Project13 · Foundations of Music Theory](../project13-foundations-of-music-theory/project-plan.md) planning. The first project’s internal roadmap is proposed. No release number or implementation start has been selected.

## A teaching sequence

**Duncan’s decision · 31 December 2026.** Start with #7, then work through #1–6 in order (G → A → B → C → D → E → F in the candidate table). Project13 opens #7. Comprehensive coverage continues across the programme. The six subsequent subjects retain their places without assigning them project numbers or releases. Teaching takes priority over the earlier proposal for the quickest playable edit.

| Stage | A question a musician can answer |
|---|---|
| 7 · Broader coverage | Why do B3–F4 and C♭4–F4 sound alike in twelve-tone equal temperament but invert differently on the page? |
| 1 · Chord symbols and recognition | Which notes make those pairs the third and seventh of G7 and the seventh and third of D♭7? What changes if we omit the root? |
| 2 · Functional analysis | Given C major, what evidence supports hearing G7 as a dominant? What does its next chord tell us? |
| 3 · Jazz reharmonisation | Can D♭7 replace G7 while F4 stays in the melody? What changes under a fixed bass? |
| 4 · Four-part writing | Can four named players realise each route? Which constraints depend on the chosen style? |
| 5 · Transformations across families | Why does the Fiore extension take G major to G7 and G minor to Eø7? |
| 6 · Key evidence and modulation | If we withdraw the supplied key, what can these sonorities establish, and when would we hear a change of centre? |

**Suggested stopping point for the opening project.** Teach spelling, register, directed intervals, transposition, scale degrees and key context with supplied notes. Start with the [written inversion discrepancy](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/evidence.md). Invert B3–F4 to F4–B4 and C♭4–F4 to F4–C♭5. The two results still sound alike, but the first is an augmented fourth and the second a diminished fifth. Then transpose the notes of our three-chord example up a minor third from C to E♭, retaining the sustained F4 as A♭4 and its resolution to G4. Let #1 introduce compact chord input and recognition, then #2 explain the roles. This splits the [breadth test](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/coverage.md) at its actual dependencies.

Keep the wider coverage inventory in view across the series. Introduce fixed parts and bass as early as the jazz example needs them, leaving style-specific four-part rules to #4. Keep the key explicit from the start and reserve inference for #6. [Project13](../project13-foundations-of-music-theory/project-plan.md) proposes rhythm and event work inside Foundations, with exact mathematics supplied by discrete-maths.

## A yardstick for coverage

**31 December 2026.** Duncan asked whether a Tonal user has everything they need in mt-rs. [The 0.9.0 answer is no](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal.md). Compare real musical outcomes and preserve the gaps, including features outside Foundations. This benchmark supplies evidence for priorities. Reproducing every JavaScript convention or committing every gap to a release remains undecided.

**Broader survey · 31 December 2026.** Duncan asked which open-source libraries are most complete. The [comparison](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/libraries.md) suggests adding music21 as a second general reference. Its [first-inversion dominant](arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/libraries.md#one-chord-two-keys) exposes a distinction that Tonal’s progression conversion leaves open. Use specialists for particular questions. This recommendation leaves the teaching order and scope decisions intact.

**Direction agreed · 31 December 2026.** Duncan endorsed the comparative approach. Before proceeding with the lessons he asked for a usable common basis for chord construction so that we can research with the library as we go. [Project13 Arc00](../project13-foundations-of-music-theory/arc00-chord-stacks/arc-plan.md) takes priority. A construction can belong to a declared system, have a written interval family and admit alternative readings. We keep those questions separate. Specific API choices and acceptance of the implementation remain open.

## Earlier composer-first proposal

Retained for its musical example and alternatives. The teaching sequence above supersedes the priority recommendations below.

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

## Choices considered before the ordering decision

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
- **31 December 2026 · Duncan** proposed [#7 followed by #1 through #6](#a-teaching-sequence) for pedagogical reasons. The extent of #7 before #1 remains open.
- **31 December 2026 · Duncan** approved that ordering and requested Project13 planning with the computational music theory textbook in mind. All general mathematics belongs in discrete-maths, even for an interim need. The [ownership register](../project13-foundations-of-music-theory/mathematics.md) records the delivery order. Existing research calculations remain historical evidence.

- **31 December 2026 · Duncan** wants a common language and symbolism for the elements of harmony, so that different constructions can be compared even before a unifying theory exists. [Project13’s experiment](../project13-foundations-of-music-theory/arc00-chord-stacks/slice03-shared-language/artifacts/one-voicing.md) demonstrates the difference between three constructions of one exact voicing. The proposed symbols and API choices remain open.

For each subsequent decision, append its date, owner, choice, reasoning, alternatives kept or deferred, acceptance example, and link to any resulting plan. Update the project ledger when a disposition is agreed.
