# Arc01 · Acceptance ledger

[Plan](arc-plan.md) · [Project criteria](../ledger.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | One verified delivery | Reconcile the slice ledger, independent result and corrections with this tree. | serious | Slice01 | done | [Evidence](slice01-musical-actions/closing-report.md) · [Review](cdc-verification.md) | S1–S8 reconciled |
| A2 | A connector leads to two readings | Derive D–A, C⟨5⟩ and both actions in a packaged client. Check the dyad exchange and traversal reversal. | correctness-grade | MT11-01 | done | [Evidence](artifacts/README.md) · [Review](cdc-verification.md) | Both readings and second-stack control |
| A3 | Complete pitch-class actions | Match direct enumeration on all 51,984 pairs, orbits, stabilisers, products, inverses and invalid cases. | correctness-grade | MT11-02 | done | [Evidence](artifacts/composition.rs) · [Review](cdc-verification.md) | Complete pitch oracle |
| A4 | Slot labels survive analysis | Compare all 24 permutations on three pairings with a direct oracle. Check formal pairing, kernel, image, stabiliser and all transporters. | correctness-grade | MT11-03 | done | [Evidence](slice01-musical-actions/artifacts/direct.rs) · [Review](cdc-verification.md) | Complete slot oracle |
| A5 | Compatible handoff | Check both compiler matrices, actual archive resolution, public examples, legacy musical clients, harmonics and scope. | serious | Project11 | done | [Evidence](artifacts/replay.md) · [Review](cdc-verification.md) | Stable and 1.91.0, both extracted packages |
