# Slice01 · Acceptance ledger

[Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [Arc ledger](../ledger.md)

All rows begin open. CC may report checked outcomes with evidence. CDC independently accepts them after root integration. Slice01 contributes A01-01 and the scoped A01-05, A01-06 and A01-08 checks. It does not close the whole arc or project rows.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01-01 | Complete notes preserve written identity | Public tests inspect B3, Cb4, C♭4 and F4 with literal fields and sounds 59, 59, 59, 65. Check B#3, B♯3 and C4 at 60. | correctness-grade | A01-01 | CDC pass | [Results](artifacts/results.txt) | Name, structured spelling and sound equality are distinct. |
| S01-02 | Pitch-only input has an explicit register limit | C is a valid Pitch and fails complete-note/MIDI parsing. C4 succeeds. H4 fails with InvalidPitch. Keep Note display pitch-only. | correctness-grade | Arc01 first increment | CDC pass | [Results](artifacts/results.txt) | No parser or error category change. |
| S01-03 | M1 general operations come from the provider | Trace every changed path and active expected calculation to the pinned public provider operations. Check signed and extreme literal regressions, unchanged grammar and one registry resolution/checksum. | serious | A01-05, MT13-09 | CDC pass | [Findings](artifacts/findings.md) | A missing provider contract blocks its consumer. Correlated exhaustive checks are labelled. |
| S01-04 | The lesson teaches a replayable distinction | Run default-feature one_key_two_names. Check prediction, answer, Cb4-to-C♭4 variation and canonical-name information loss. Review rustdoc and the example index. | serious | A01-06, MT13-10 | CDC pass | [Results](artifacts/results.txt) | No copied full lesson in README or guide. |
| S01-05 | Opening Tonal contracts have honest dispositions | Findings cover N01–02, N06–12, N16–17, U01 and L01 with exact public routes or explicit limits. MIDI 61 has checked sharp and flat spellings. | serious | A01-08, MT13-12 | CDC pass | [Findings](artifacts/findings.md) | No tuning or sorting implementation is added. No full parity claim. |
| S01-06 | Relevant compatibility survives | Record focused default/midi/serde/combined checks, workspace default/all-feature tests, doctests, fmt, Clippy and rustdoc. Replay focused tests and example on 1.91.0 and stable. | serious | MT13-11 | CDC pass | [Results](artifacts/results.txt) | Preserve existing aliases, serde, Arc00 APIs and error values. |
| S01-07 | The package supplies the useful result | Inspect Cargo package contents, run extracted packaged example and fresh external client with opening literals and variation. Check new repository links and packaged README links. | serious | A01-06, MT13-10 | CDC pass | [Results](artifacts/results.txt) | Record package identity, consumer/provider revisions, features and extra client work. |
| S01-08 | Review can reproduce the candidate and limits | Closing report maps each row to actual evidence, lists changed paths and carries Slice02, Arc02 and Tonal findings onward. CDC reruns acceptance after root integration. | serious | A01-07 contribution, MT13-13 | CDC pass | [Closing report](closing-report.md) | Implementation report does not establish independent acceptance. |

The [independent review](cdc-verification.md) records reproduction, limits and the handoff.
