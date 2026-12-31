# Slice05 · Evidence ledger

[Plan](slice-plan.md) · [Findings](artifacts/findings.md) · [Arc ledger](../ledger.md)

| ID | Check | Status |
|---|---|---|
| S1 | Preserve occurrences with equal content, borrowed values and downstream types | Author checked in harmonic_spaces and the [client](artifacts/client/src/main.rs) |
| S2 | Distinguish invalid endpoints, loops, isolates and disconnected pairs | Author checked with provider results |
| S3 | Keep all diatonic degrees, test all mode variants, verify all P/L/R neighbours | Author checked in harmonic_spaces |
| S4 | Preserve released tetrad order, adjacency, JSON, formal pairings and held neighbours | Author checked [the comparison](artifacts/compatibility.txt) |
| S5 | Keep the two voicing families and their eight states per chord separately accessible | Author checked 1,824 states, with a detailed D minor seventh lookup |
| S6 | Reproduce the [study](artifacts/study.txt) using the extracted package and run workspace checks | Author checked within the [verification scope](artifacts/findings.md#verification) |
| S7 | Independent replay, integration and Duncan’s acceptance | Open |
