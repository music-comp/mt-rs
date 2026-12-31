# Slice02 · Evidence ledger

[Plan](slice-plan.md) · [Rust audit and proposed order](artifacts/audit.md) · [Arc ledger](../ledger.md)

| ID | Question | Evidence and disposition |
|---|---|---|
| S2-1 | Which layer chooses the musical recipe? | [Route inventory](artifacts/audit.md#route-inventory). Mixed ownership confirmed. A00-02 remains open. |
| S2-2 | Do construction, parsing and identification agree? | [Results](artifacts/results.txt). CH-01 and CH-02 give distinct failures. CH-03 records a separate grammar issue. |
| S2-3 | What about harmony, OTH and registered input? | [Rust probe](artifacts/probe/src/main.rs). CH-04 and CH-05 identify remaining ownership work and boundaries to preserve. |
| S2-4 | Is the audit reproducible? | [Replay](artifacts/audit.md#replay). Author ran probe, tests and CLI. No independent replay or integration acceptance. |

The audit establishes a baseline. No remediation, public API changes or release decisions are recorded as complete.
