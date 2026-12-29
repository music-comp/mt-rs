---
project: project11-musical-transport
version: '1.15'
status: closed
depends-on: ["project09-dyad-space-and-remaining-maths", "music-comp/discrete-maths project03-groups-fibres", "reviewed discrete-maths 0.2.0 API for implementation"]
blocks: []
related: ["project10-harmonics", "music-comp/discrete-maths project04-acoustics", "music-comp/discrete-maths project05-transporters-and-lifts"]
---

# Project11 · Musical transport

[Acceptance ledger](ledger.md) · [DyadSpace](../project09-dyad-space-and-remaining-maths/closing-report.md) · [Mathematical design and conventions](https://github.com/music-comp/discrete-maths/blob/planning/project03-groups-fibres/project-plan.md) · [Provider backlog](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md#next-project--musical-transport)

**Planned on 28 December 2026.** [Arc01](arc01-hear-a-symmetry/closing-report.md) closed locally at `a0a1371`. [Two Hands of Nine](arc01-hear-a-symmetry/artifacts/README.md) demonstrates the distinction between pitch and slot operations. [Arc02](arc02-move-by-degrees/closing-report.md) closed locally at `f97ecc4`. [The Fifth That Stayed](arc02-move-by-degrees/artifacts/README.md) explores aligned movement. [Arc03](arc03-choose-the-players/closing-report.md) closed locally at `d5015f2`. [Call This Zero](arc03-choose-the-players/artifacts/README.md) explores voicing and changes of origin. [Arc04](arc04-take-two-routes/closing-report.md) closed locally at `04b4613`. [Six Each Way](arc04-take-two-routes/artifacts/README.md) compares the two arrivals. [Arc05](arc05-come-home-differently/closing-report.md) closed locally at `5bdc3843`. [Home on D](arc05-come-home-differently/artifacts/README.md) explores two circuits with inverse returns. [Arc06](arc06-ask-for-the-bass/closing-report.md) closed locally at `67ef6005`. [The Borrowed Step](arc06-ask-for-the-bass/artifacts/README.md) compares three journeys, with a separate [mirror pair](arc06-ask-for-the-bass/artifacts/paths.md). All six arcs passed [technical review](cdc-verification.md) together. The local `release/0.9.x` branch now contains the exact UAT commit. Duncan [formally accepted Project11](closing-report.md#decision) on 29 December 2026. Release management remains on hold.

## What can a composer ask?

Start with the dyads C–G and E–B from Duncan’s sextet. Of their seven connectors, D–A alone completes two pure fifth stacks. Take the C–G side of that result and sound C3 G3 D4 A4. Which symmetries preserve the chord? Which preserve the players’ order? Can two routes to the same harmony change who plays the bass? Can I ask for the shortest route to a particular inversion in a particular register?

Answer those questions in a Rust client using musical values from `music_comp_mt` alone. Let the client inspect intermediate results, choose a rule, reverse a path and play the answer. The existing [dyad study](https://github.com/music-comp/discrete-maths/blob/planning/project02-remaining-maths/artifacts/acceptance/README.md) supplies the opening question. [Four Returns](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/README.md#four-returns) supplies a scored reference for the result.

## Design and ownership

Proposed public vocabulary is provisional. The contracts below are the design baseline. Keep `DyadSpace`, `PcDyad`, `PcChord`, `PcStack`, `VoicedChord`, `OthSymbol` and `BaseSpace` interoperable. Let a musician work from pitches, a recognised stack, a dyad result or a registered chord. A sorted set alone cannot recover the entered spelling, instrument order or intended dual. Preserve those choices when supplied and identify any selection policy applied when they are absent.

| Musical question | Proposed mt-rs surface | Mathematics to reuse |
|---|---|---|
| How are these chords related? | `ChordAction` gives T/I operations, witnesses, orbits, stabilisers and the effect on ordered dyads and slots. | `PermutationGroup`, `FiniteAction`, `CyclicSet` and DM-07 |
| What is one step in this collection? | `RegisteredScale` shifts a pitch or ordered voices and maps between two explicitly anchored collections. | `PeriodicScale::{shift,map_to,map_voices}` |
| Which voicings live above this chord? | `VoicingSpace` enumerates family, rank, chosen origin and voicing. It projects and recovers a relative step within a family. | `Projection`, `Section`, `Torsor`, `geometry` |
| How did the players get there? | `HarmonicConnection` transports a starting voicing along a chord route and compares two arrivals. | `Connection::{walk,lift,compare}` and DM-08 |
| What can a closed progression change? | `HarmonicReturn` reports one loop’s permutation, the registered result and the group of possible finite returns for a specified rule. | `CycleBasis`, `loop_map`, `holonomy`, `tree_frames`, `reframe` |
| Can I arrive in this register? | A route query on the connection accepts a finite or registered goal, permitted motion, bounds and a search budget. | `shortest_lift` and `shortest_lift_by` |

**Representation.** A musical space owns or borrows a stable catalogue and its validated projections. A connection borrows the space. Keep the provider’s indices internal and avoid self-referential storage. Reuse the graph already held by `BaseSpace`. Its accessor currently has `pub(super)` visibility, so prefer a crate-private bridge or an implementation inside the existing module with a public musical re-export. No duplicate adjacency engine. Never rely on a catalogue row number as a durable chord identifier.

**Responsibility.** mt-rs supplies legal OTH membership, spelling, dual selection, motion and registration policy, bounds, player identity and presentation. discrete-maths owns any reusable computation independent of those meanings. Reuse its petgraph operations. Keep the dependency one-way and support the existing Rust 1.91.0 floor. Preserve existing calls, error behaviour, octave-free identification and CLI output. An octave-free query can describe a class. A claim about actual players requires an explicit register.

## Delivery order

Each arc delivers a directly usable library capability, a checked README or rustdoc example, independent tests and a backwards-compatibility check. Open the detailed arc plans and slice assignments only as each arc approaches.

| Arc | Delivery in mt-rs | Inputs and exit demonstration |
|---|---|---|
| 01 · Hear a symmetry | Public group actions on pitch sets and ordered readings alongside `DyadSpace`. First usable increment. | Existing dyad and chord catalogues plus Project03 actions. Derive C⟨5⟩ from D–A. Report both T₀ and I₉ fixing its set. I₉ reverses C G D A into A D G C. Show what happens to the two constituent dyads. |
| 02 · Move by degrees | Registered scalar motion for a supplied collection, including aligned movement between collections. | Requires the periodic-scale API. Independent of Arc01 algebra. On C⟨5⟩ contrast chromatic T₁ with scalar t₁ and show that four degree steps raise every player twelve semitones. |
| 03 · Choose the players | A first-class voicing space with two four-state families above each accepted chord. | Use Arc02 and existing root constructors. Choose another zero in a family, then recover the same physical voicing. Keep the independent quartal root and the dual of a chosen quintal stack distinguishable. |
| 04 · Take two routes | Checked common-tone and fixed-index connections. Return a trace and a comparison at the common destination. | Use Arc03 over `BaseSpace`. Verify DM-08’s registered lift or its agreed provider composition. Reproduce the two halfway arrivals in the study below. |
| 05 · Come home differently | Closed-walk analysis, finite return groups and changes of local coordinates. | Use Arc04 and the group vocabulary of Arc01. Compare two trees and two edge rules. Explain why a closed pitch-class route can leave the bass on D. |
| 06 · Ask for the bass | Bounded shortest musical routes, a packaged Rust example, performance instructions and a listening study. | Use Arc04 for the search and Arc05 for the prediction. Start from Arc01’s connector, derive the target with Arc02, use Arc03’s state and compare the search with a separately prescribed score. |

## Musical contracts

### Actions and scalar steps

Use `Tₙ(x) = x + n` and `Iₙ(x) = n − x` modulo twelve. Apply the rightmost map first. Report the acting elements, including those with the same induced effect. A T/I action on pitch classes differs from permuting four labelled slots. A chromatic transposition of a voiced chord adds the chosen signed number of semitones before any projection. Expose the three unordered slot pairings for analysis and mark the OTH formal pairing separately. A transformed set of parents can agree even when their musical ranking changes.

A scalar step moves each supplied member in the increasing periodic collection. For C3 G3 D4 A4, T₁ gives `[49,56,63,70]` while t₁ gives `[50,57,67,72]`. Preserve voice slots. Support signed degree offsets, seam crossings, explicit origins, period carry and compatible source and destination collections. Distinguish a bounded endpoint query from a played sequence with intermediate bounds. Reject nonmembers, unequal sizes, invalid alignments and overflow without partial results. Keep the existing `t1`, `t_minus1` and inversion functions compatible.

### Voicings, connections and returns

Project sounding tuples to pitch sets and separately to a pitch set with a chosen family. A common octave displacement identifies representatives in the finite model. Moving only one player an octave can change the state or leave the selected families. A legal chord does not imply every register arrangement belongs to the model. Within one family there is one relative cyclic step modulo four. Retain native quartal predecessor numbering and convert explicitly to successor coordinates before comparing families.

For common-tone motion, hold three slots and move the remaining player one semitone into a vacant class. A fixed-index rule preserves a specified local rank along each edge. It supplies a finite comparison. Require an explicit register policy before sounding a fixed-index path. Validate endpoints, family, direction and reversibility. Traversing A then B acts by B ∘ A. Compare two routes F and B at their common target by F ∘ B⁻¹, which carries the second arrival to the first.

A relabelling conjugates the return at the base point. Changing the edge rule can change the group itself. On this catalogue, common-tone transport acts by simultaneous rotations of the two families, generating one cyclic group of order four. Fixed-index transport has order one. Test the signed semitone sum divided by twelve modulo four as an independent prediction for this specific rule. Keep the full integer displacement alongside any finite answer.

Search uses a state appropriate to the requested goal. A finite rank may already be satisfied while its registered representative is an octave away. Preserve actual ordered pitches in the visited key for registered goals. Distinguish a valid empty journey, proven unreachability, invalid input and an exhausted discovery limit. Claim shortest length only for the declared unit-cost moves. Do not assign musical preference to the first equally short route.

## The Borrowed Step

A proposed companion to *Four Returns* for bassoon, clarinet, oboe and flute, in sounding pitch. Give the quartet the same opening each time. Leave space at the midpoint for the listener to recognise what changed.

| Phrase | Instruction | Midpoint | Arrival |
|---|---|---|---|
| Retrace | Follow the last six edges of the opening lap backwards, then undo them. | B2 F3 C4 A♭4 | C3 G3 D4 A4 |
| Borrow | Take the same outward route. Move **all four players up one degree of the midpoint chord**. Then retrace the same six base edges. | B2 F3 C4 A♭4 becomes C3 A♭3 F4 B4 | D3 A3 G4 C5 |
| Go round | Follow the original first six edges forwards and finish the lap. | C3 A♭3 F4 B4 | D3 A3 G4 C5 |

The borrowed step is a deliberate move within the fibre. Count it separately from the twelve base edges. The second and third phrases end on the same four sounding notes. Only the third makes the original circuit. Carry the last phrase through three more laps without resetting register. The bass visits C3 D3 G3 A3 C4 and the whole stack ends one octave higher.

The packaged example should print enough information to play all three phrases and optionally write a MIDI study with the existing Rust example tooling. Check the score and decoded events independently. Preserve the original four-part score and attribution. Whether the middle gesture sounds like a suspension remains a listening question.

## Provider handoff and sequencing

**Project review · 29 December 2026.** The [tested pair](artifacts/acceptance/README.md) uses the local and GitHub provider tip `7d250769` and integrated consumer `67ef6005`. No new maths request or harmonics change was needed. Keep the temporary override outside the source tree. [Remaining release checks](closing-report.md#integration-and-handoff) require separate authorisation.

**Original UAT handoff · 28 December 2026.** Project05 delivered DM-07 and DM-08. DM-09 retains standard Euclidean operations for exact relative carry and absolute acoustic register. The [local UAT pair](artifacts/uat-0.2.0/pair.md) combines the accepted harmonics, groups and transport work. A [dyad study](artifacts/uat-0.2.0/README.md) checks the two packages together. The manifest now requests 0.2.0 on the dedicated branch, with a local override outside the worktree. Complete musical adoption and feed any defects back to the provider before publishing. The project criteria remain open until project review.

### Original sequencing at design time

At planning, mt-rs `99dfc2d` uses the published discrete-maths 0.1.0. The [accepted Project03 candidate](https://github.com/music-comp/discrete-maths/tree/9c5ac78a19640b1cc5a3d558245a2349b178c81c) still declares 0.1.0. **0.2.0 is the intended discrete-maths API.** Verify source identity independently of the manifest version.

The next discrete-maths project should consider DM-07 (all witnesses) and DM-08 (registered transport) before freezing 0.2.0. DM-09 records a possible overlap with periodic tuning. Existing operations suffice to express the reference study. The new requests give shared calculations an explicit home. Record whether each is implemented, met by an existing composition, or deferred with its impact before adopting the API. If a missing operation is necessary, take it back to the provider before completing the affected arc. Keep this list current as the design develops.

[Project10](../project10-harmonics/project-plan.md) and [Project04](https://github.com/music-comp/discrete-maths/blob/planning/project04-acoustics/project-plan.md) share release coordination. The five capabilities can be designed and their mathematics reviewed independently of acoustics. The D2 equal-division code at `a9aa431` computes signed logarithmic distance and nearest registered values. Project11 operates on exact members. Respect Duncan’s sequencing for the dependency switch. After the intended harmonics work lands, review the boundary around signed registered coordinates, note spelling, MIDI and nearest-degree calculations. The first harmonics checkpoint is finite in scope. Project04 remains open for later work. Reconcile the README and CI changes on the chosen integration base and recheck both feature sets. No acoustics closure is required to reason about transport.

For a rehearsal, unpack the reviewed candidate into an isolated directory and verify one provider via `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths`. Use a compatible temporary manifest when the 0.1 requirement would exclude 0.2. Pin the candidate and inspect actual source paths. Keep unpublished overrides out of shipped manifests. When authorised for release, verify the published provider and checksum first, then the consumer library, then its CLI.

## Definition of done and authority

A fresh external client can use the packaged public musical APIs for all six arcs without a direct maths import, private indices or a planning checkout. It carries the selected chord, registered voices, relative move, prediction and goal through the demonstration. A separate oracle can use the source catalogue and original MIDI. No new CLI grammar, temperament, natural-scale rule for altered stacks, arbitrary voice permutations or wider gauge-theory claims are assumed.

Use the [ledger](ledger.md) against a single final candidate. Keep implementation, tests, examples and custom verification in Rust. Check both compiler versions, supported features, package contents, user documentation, current musical clients, CLI and the integrated harmonics baseline. Require all child decisions, a fresh composition review, resolution of findings and Duncan’s explicit project decision.

Duncan is Operator and co-designer. The coordinating chat owns the roadmap and first handoff for each arc. The default two-contributor workflow gives CDC slice planning and independent verification of CC’s implementation. Record independent checks in `cdc-verification.md`, decisions in `closing-report.md` and lessons in `cdc-retrospective.md`. Escalate changes of scope, musical convention, dependencies or release order to Duncan. The original request authorised planning only. Duncan subsequently authorised [Arc01 Autonomous Mode](arc01-hear-a-symmetry/arc-plan.md#authority) through local arc closure. Duncan subsequently authorised the other five arcs individually, then [project-wide Autonomous Mode and local integration](artifacts/acceptance/assignment.md). Duncan’s formal decision completed MT11-18. Release management requires separate authorisation.

## Version History

- **1.0 · 28 December 2026** — Define the six musical increments, the three-phrase study and the handoff for discrete-maths 0.2.0.
- **1.1 · 28 December 2026** — Record the combined 0.2.0 provider, initial dependency switch and UAT branch after the acceptance of Projects05 and 10. Retain the six-arc scope and registry handoff.
- **1.2 · 28 December 2026** — Start Arc01 after the combined provider passed hosted CI. Retain the UAT branch and release boundary.
- **1.3 · 28 December 2026** — Record Arc01 acceptance and preserve the independent project gate. No further arc opened.
- **1.4 · 28 December 2026** — Open Arc02 with Duncan’s [Autonomous Mode authorisation](arc02-move-by-degrees/arc-plan.md#authority) through local closure.
- **1.5 · 28 December 2026** — Close Arc02 against the staged provider, leaving Arc03 and project acceptance open.
- **1.6 · 28 December 2026** — Open Arc03 with Duncan’s [Autonomous Mode authorisation](arc03-choose-the-players/arc-plan.md#authority) through local closure.
- **1.7 · 28 December 2026** — Close Arc03 against the staged provider, leaving Arc04 and project acceptance open.
- **1.8 · 28 December 2026** — Open Arc04 with Duncan’s [Autonomous Mode authorisation](arc04-take-two-routes/arc-plan.md#authority) through local closure.
- **1.9 · 28 December 2026** — Close Arc04 against the staged provider, leaving Arc05 and project acceptance open.
- **1.10 · 28 December 2026** — Open Arc05 with Duncan’s [Autonomous Mode authorisation](arc05-come-home-differently/arc-plan.md#authority) through local closure.
- **1.11 · 28 December 2026** — Close Arc05 against the staged provider. Arc06 and project acceptance remain open.
- **1.12 · 28 December 2026** — Open Arc06 with Duncan’s [Autonomous Mode authorisation](arc06-ask-for-the-bass/arc-plan.md#authority) through local closure.
- **1.13 · 28 December 2026** — Close Arc06 and retain all project criteria for project-wide acceptance.
- **1.14 · 29 December 2026** — Record local integration and technical acceptance on one final pair. Retain MT11-18 and the release hold.
- **1.15 · 29 December 2026** — Record Duncan’s formal acceptance and close Project11 with all 18 criteria complete. Release management remains on hold.
