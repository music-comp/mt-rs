# Slice01 · Bounded routes

28 December 2026 · [Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [Implementation return](artifacts/cc-return.md) · [Ledger](ledger.md) · [Independent checks](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Implementation

Luna’s six-file change was integrated on `uat/discrete-maths-0.2.0` at `67ef6005697dac0a4a5a9799bc1169a7cf3ac3cc`, with [staged provider](../artifacts/replay.md) `7d2507691a6cfa6af33d0adceab5d98521df3576`. The [review input](artifacts/final-snapshot-comparison.txt) matched all 232 tracked files. The existing connections expose `shortest_route`, `RoutePolicy` and typed results. Finite search visits voicing states. Registered search visits the selected state together with its signed bass octave, enough to recover each ordered tuple exactly. Both delegate traversal to the provider.

The query returns one unit-cost minimum with endpoints, including one stop for a zero-edge answer. Finite goals reject sounding bounds. Direction governs the chromatic replacement on the base. The explicit fixed-index policy still governs how that edge sounds. The budget counts the start and goal among distinct valid discoveries. An invalid request, `DiscoveryLimit` and a fully explored domain with no solution have distinct outcomes.

## Reconciliation

In the first draft the example expected a zero-length route to the finite successor. The base chord is unchanged, yet the successor rank is different. The corrected demonstration checks twelve finite moves to the predicted rank and zero to the projected octave. The actual pitches require twelve and forty-eight respectively. The coordinator also requested direct budget errors, explicit representability checks for neighbours instead of swallowing arbitrary errors, and actual data flow through the symmetry result and loop prediction. The README follows the Arc05 section. All these changes preceded the frozen review.

Sol’s [physical model](artifacts/oracle.rs) and [public client](artifacts/main.rs) independently checked [7,314 finite cases and 885 bounded or budget cases](artifacts/oracle.txt), plus signed boundary and seam cases. The [fresh client](../artifacts/composition.txt) exercises the whole public journey on both packages. The coordinator checked the [printed stops](../artifacts/comparison.txt) against an independently derived MIDI schedule for [The Borrowed Step](../artifacts/README.md). Its three phrases end on C, D and D. The historical four continuous laps are verified separately to retain their final C4.

The [matrix](artifacts/matrix.txt), [package review](artifacts/package-inspection.txt) and [dependency inspection](artifacts/metadata-inspection.txt) address the wider compatibility criteria. The [arc review](../cdc-verification.md) reconciles these child decisions at the same source pair. Project review, hosted CI and release remain open.
