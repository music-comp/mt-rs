# Slice01 · Evidence ledger

[Slice](slice-plan.md) · [Report](artifacts/findings.md) · [Arc](../ledger.md)

| ID | Verification | Evidence |
|---|---|---|
| S1 | A third, diminished fourth and four semitones can be distinguished | chord_stacks integration tests |
| S2 | Check repeats, dyads, triads, tetrads, longer recipes, signed moves, system independence and serde validation | chord_stacks integration tests |
| S3 | Compare named legacy outputs against the registry release | [External comparison](artifacts/replay/src/main.rs) |
| S4 | Validate actual OTH recipes and compare selected stacks, reversals, dyad pairs and set admission | chord_stacks and ordered_stack_identity integration tests |
| S5 | Replay a packaged example and compare the seven degrees across twelve keys | [C major output](artifacts/c-major.txt) and chord_stacks integration tests |
| S6 | Check provider source, resolved version, feature builds, documentation and MSRV | [Verification record](artifacts/findings.md#verification) |

Author checks only. Independent review and acceptance remain open.
