# Arc05 · Come home differently

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Project11](../project-plan.md)

## What the quartet can do

Start on **C3 G3 D4 A4**. Let one player at a time rise a semitone, keeping three notes fixed. After twelve such moves a closed route can arrive at **D3 A3 G4 C5**. The four pitch classes have returned, yet each player now holds the next note of the opening collection. The bassoon has travelled two semitones and the clarinet five.

[Home on D](artifacts/README.md) plays an ascending circuit, then a different descending circuit with no shared interior chord. The second circuit undoes the first return without reversing the music. [Hear the four lines](artifacts/Home-on-D.mid) or follow the [score](artifacts/notes.txt). For the repeated ascent instead, run `cargo run --locked --offline -p music-comp-mt --example harmonic_return` in the UAT workspace. The basses at the seams of *Four Returns* are C3, D3, G3, A3 and C4.

## What is invariant

The [argument and census](artifacts/returns.md) give a shortcut for a closed common-tone route. Count rising semitones minus falling semitones, then divide by twelve. This signed integer counts the scalar degrees travelled by **every** player through the opening collection. Its residue modulo four determines both families’ finite permutations. Native quartal rank counts in the opposite direction.

The common-tone group is one simultaneous cyclic rotation of order four. Fixed-index motion has only the identity as its finite return. A change of labels conjugates the answer, a change of tree changes the generating walks, and neither changes the physical pitches. Four positive reference laps recover the starting finite state an octave higher. For a future route search, retain the register and check the intervening pitches even when the finite goal matches.

## Acceptance

The [slice](slice01-harmonic-returns/closing-report.md) and [fresh review](cdc-verification.md) cover the same six-file change at `5bdc38433090e2375f3b4682b96a2e8eb004b6fe` on `uat/discrete-maths-0.2.0` with staged discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`. Both independent clients consume the public mt library.

| Row | Evidence |
|---|---|
| A1 | Nine [child decisions](slice01-harmonic-returns/ledger.md) reconciled with the reviewed source, provider and archived clients. The README and public example accompany the API. |
| A2 | The [five-arc client](artifacts/composition.txt) goes from the dyad connector to the scalar target and registered return. It checks both families, inverse paths, octave shifts, bounds, errors and the 49 stops of four laps. |
| A3 | Each reviewer checked 11,936 cases on two genuinely different trees. The coordinator’s [all-root census](artifacts/census.txt) checks 85,044 fundamental walks, eight states per walk and both motion rules. |
| A4 | [Independently built frames](slice01-harmonic-returns/artifacts/oracle.txt) and a three-cycle distinguish the two possible orders of conjugation. Interior labels cancel. |
| A5 | [Package rehearsal and replay](artifacts/replay.md) cover stable Rust and 1.91.0, CLI parity, acoustics, coverage and the [feature matrix](artifacts/matrix-audit.txt). Generic graph and group work remains in the existing provider. |

Local Arc05 acceptance covers MT11-10 and contributes evidence for MT11-09 and MT11-14–16. Arc06, project review, registry adoption and publication remain open. Only the preceding planning tip `a7c9c0f9` was pushed.
