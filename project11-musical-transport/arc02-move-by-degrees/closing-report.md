# Arc02 · Move by degrees

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Musical result

[The Fifth That Stayed](artifacts/README.md) brings the two dyads from the sextet back into the story. C–G–D–A and C–G–E–B share the bottom fifth. Advance both sonorities a degree within their own collections and D–A–G–C and E–B–G–C share the upper fourth. The same alignment changes which players can hold their notes.

From C3 G3 D4 A4, `chromatic_shift` by one gives C♯3 G♯3 D♯4 A♯4. `RegisteredScale::shift_chord` by one in C D G A gives D3 A3 G4 C5. Four scalar steps give C4 G4 D5 A5. The [study client](artifacts/listen.rs) starts from Arc01’s actual connector and checks the two ways to reach the raised borrowed sonority.

## Arc decision

Accept the [single planned slice](slice01-registered-motion/closing-report.md) and assembled result locally. mt-rs `f97ecc4ea15c2dd42a04fb4216e6299572131034` is paired with discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`. The coordinator reviewed the source and independent evidence, integrated the candidate and ran both package rehearsals. Sol verified Luna’s implementation. A fresh reviewer independently verified the assembled public clients.

| Row | Evidence |
|---|---|
| A1 | All eight [slice rows](slice01-registered-motion/ledger.md) accounted for. See [corrections](slice01-registered-motion/closing-report.md#corrections-and-handoff) and [source comparison](slice01-registered-motion/cdc-verification.md). |
| A2 | Both compiler builds reproduce the registered semitone, degree, inverse and octave. The [fresh client](artifacts/composition.rs) carries the opening from the two source dyads to the player results. |
| A3 | [Adjacent-step checks](slice01-registered-motion/artifacts/oracle.txt) cover all 4,095 nonempty collections, signed bounds and errors. Separate [package checks](artifacts/composition.txt) verify order, repeated voices, playback and endpoints. |
| A4 | The [alignment sweep](artifacts/replay.md#extra-alignment-sweep) compares every ordered pair, including unequal sizes. Independent checks vary the origins, compose signed moves and verify the inverse. |
| A5 | The [package record](artifacts/replay.md) covers both compilers, the complete feature evidence, CLI regression, acoustic continuity, one provider and 96.79% workspace line coverage. |

## Handoff

Projection can forget register, player identity and the selected dual. The next voicing-space work should retain those choices when accepting an input. Keep `shift_chord` for ascending MIDI chords and `shift_voices` for ordered player slots. A single endpoint cannot establish that the intervening played stops fit the range.

No unresolved correctness or provider finding remains. Preserve Arc01’s [release checks](../arc01-hear-a-symmetry/closing-report.md#release-checks-to-retain) for the registry transition. All [project criteria](../ledger.md) remain open. Arc03, hosted consumer CI, publication and project acceptance remain outside this local close. The only push in this run was the pre-arc mt-rs planning head `6145fee`.
