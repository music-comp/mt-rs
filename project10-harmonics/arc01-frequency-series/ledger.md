# Arc01 · Harmonic series composition

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Child scope | Review S1–S5, the exact public API, all changed paths and findings. Check the absence of CLI and tuning scope creep. | correctness-grade | MA01, MA08, MA11–12 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A2 | Series composition | Query from an independent packaged Rust client. Check all ordered partials, signed or invalid inputs, exact reduced ratios and failures against an independent oracle. | correctness-grade | MA01, MA08, MA11–12 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A3 | Dependency integrity | Identify provider SHA, tree, digest and resolved dependency in both workspaces. Compare the mt-rs source and staged archives and reconstruct the same series through the reviewed pair. | correctness-grade | MA01, MA08, MA11–12 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A4 | Continuity | Verify both toolchains, feature isolation, rustdoc, examples, workspace and CLI regressions and carry scope forward. Separate staged and published status. | correctness-grade | MA01, MA08, MA11–12 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
