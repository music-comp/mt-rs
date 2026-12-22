# Arc01 · Baseline composition

[Arc plan](arc-plan.md) · v1.1. Keep attestation separate from independent reproduction. Record exact revisions, observations, failures and owners before closing a row.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01 | Slice01 independently accepted | Check contributor report, independent review, exact pair and remaining obligations. | serious | Slice01 | done | [Slice01](slice01-release-candidate/ledger.md) | Accepted at 55e8a3e. |
| A02 | Release tree holds both histories | Compare every file to the previous adopter except Makefile and README, then those two to committed main. Verify build isolation. | serious | Integration | done | [Transfer](slice01-release-candidate/cdc-verification.md) | Both tree projections and isolated builds verified. |
| A03 | The actual package still makes the same music | Check package paths, CLI outputs, parity and original transport/MIDI witnesses on the same pair. | serious | Composition | done | [Composition](cdc-verification.md) | Final pair eac868e and 03df7dc. |
| A04 | Reconciled handoff | Independent decision, residual release gates, protected checkouts, downstream pins and project ledger recorded. | serious | Closure | done | [Handoff](closing-report.md) · [Parent](../ledger.md) | P01 complete. P02–P09 stay open. |
| A05 | Slice02 independently accepted | Verify the 0.7.3 merge, dyad recognition, stack precedence and full paired regression. | serious | Duncan | done | [Slice02](slice02-dyad-integration/ledger.md) | Approved 0.7.3 integration independently checked. |
