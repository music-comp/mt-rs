# Arc02 · Acceptance ledger

[Plan](arc-plan.md) · [Project criteria](../ledger.md)

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Complete delivery | Reconcile final source, slice ledger, findings, changes and independent review. | serious | Slice01 | done | [Evidence](slice01-registered-motion/closing-report.md) · [Review](cdc-verification.md) | All S rows verified |
| A2 | Registered musical distinction | Derive C⟨5⟩, compare chromatic and scalar answers, undo and raise an octave. Check legacy inversion calls. | correctness-grade | MT11-04 | done | [Evidence](artifacts/README.md) · [Review](cdc-verification.md) | Connector, inverse and octave |
| A3 | Movement keeps the players and register | Check both signs, seams, carry, one-note and irregular collections, repeats, unsorted slots, nonmembers, bounds, overflow and endpoint versus played stops with independent arithmetic. | correctness-grade | MT11-04 | done | [Evidence](slice01-registered-motion/artifacts/oracle.rs) · [Review](cdc-verification.md) | All nonempty collections |
| A4 | Explicit alignment | Compare direct, composed and reversed motion across anchored collections. Raise a target by an octave. Verify incompatible sizes, bad origins and first offending slot without partial output. | correctness-grade | MT11-05 | done | [Evidence](artifacts/alignments.txt) · [Review](cdc-verification.md) | All collection pairs for the recorded policy |
| A5 | Compatible public package | Inspect provider reuse, manifests and archive contents. Verify the shipped example, features, CLI, legacy and acoustics clients on stable and 1.91.0. | serious | MT11-14–16 | done | [Evidence](artifacts/replay.md) · [Review](cdc-verification.md) | Both compilers and archives |
