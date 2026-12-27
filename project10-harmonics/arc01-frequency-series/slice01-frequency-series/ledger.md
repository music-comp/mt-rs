# Slice01 · Raw frequency series

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Musical construction | Compare default 16, explicit 1, 3, 16, larger lengths and off-grid Hz. Check exact index, direct frequencies, 7/4, 3/2 and octave unisons. | correctness-grade | Arc01 M1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S2 | Failure and resource policy | Reject invalid frequencies, count zero, excessive requests and overflow before returning any result. Verify maximum and adjacent counts and distinguish errors. | correctness-grade | Arc01 M1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S3 | Provider reuse | Inspect code for delegation of both numerical operations. Prove selected package identity and compare integer results with independent witnesses. | correctness-grade | Arc01 M1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S4 | Library behaviour | Repeat public calls under no defaults, midi, serde and both. Confirm old API and CLI tests on 1.91.0 and stable. | correctness-grade | Arc01 M1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S5 | Distribution | Test the external staged consumer and README, doc examples and documented development override with no machine-specific tracked config. | correctness-grade | Arc01 M1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
