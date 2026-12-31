# Arc01 · Acceptance ledger

[Plan](arc-plan.md) · [Project ledger](../ledger.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01-01 | Written identity survives input | Compare B3, Cb4 and C♭4. Inspect original name, written octave and sound 59. Check B#3 and C4 at 60. | correctness-grade | Slice01 | CDC pass | [Slice01](slice01-read-and-compare/cdc-verification.md) | Separate lexical token and spelling. |
| A01-02 | Same pitch class need not mean same register | Compare B#2 at 48 with C4 at 60 and B#3 at 60. | correctness-grade | Study | open | | Use complete notes. |
| A01-03 | MIDI projection is checked | Test C-1 and G9 at 0 and 127. Cb-1 and G#9 retain signed sounds but fail MIDI. Reject malformed input separately. | correctness-grade | Slice02 | open | | Exercise both feature states. |
| A01-04 | No narrowing is silent | Show the outcome for a negative written octave and a value beyond u8, plus a signed parser overflow. | correctness-grade | Slice02 | open | | Test valid and invalid syntax. |
| A01-05 | Calculations use the provider | Trace touched code, tests and example to M1 and verify the resolved dependency. | serious | Duncan | open | | A missing operation blocks adoption. |
| A01-06 | A reader can replay the lesson | Run the packaged example and variation from a fresh client. Confirm spelling, output, documented features and links. | serious | MT13-10 | open | | No planning branch required. |
| A01-07 | Both increments compose | Reproduce on one revision, reconcile child findings and hand the two spelled pairs to Arc02. | serious | Project | open | | Independent review required. |
| A01-08 | Record the opening Tonal comparison | Check [N01–02, N06–12, N16–17, U01 and L01](../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md) including MIDI 61 with flat and sharp output. Record remaining limits and route unrelated cases onward. | serious | MT13-12 | open | | Comparing tuning and sorting does not add implementation scope. |
