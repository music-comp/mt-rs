# Slice01 · Comparison model

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Source and registration | Test registered vs raw, Unicode and ASCII spelling, octave crossings, -1, out of range, bad syntax, A4=415 gives A2=103.75 and A3=207.5. Raw Hz stays fixed. | correctness-grade | M2 model | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| S2 | Comparisons | Preserve partials and exact ratios. Independently verify selected note, Hz, sign and cents for A2, C2 and 256 Hz to project tolerances. | correctness-grade | M2 model | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| S3 | Shared MIDI | Check all 128 round trips, −1/128 neighbours, conventional name formatter reused by OTH, forced 415 Hz maps to MIDI 68 and independent residual. | correctness-grade | M2 model | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| S4 | Model and JSON contract | One ordered library result with serde gated. Check JSON v1 shape, disabled vs unavailable MIDI and defaults. No partial success for invalid counts, frequencies or reference. | correctness-grade | M2 model | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| S5 | Clients | Test no defaults, MIDI alone, serde alone and both, older OTH and note behaviour, both compiler profiles and staged external library with the reviewed D2. | correctness-grade | M2 model | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
