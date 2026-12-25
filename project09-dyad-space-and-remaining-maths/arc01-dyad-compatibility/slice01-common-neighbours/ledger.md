# Slice01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| MS01 | Checked unordered representation | Check all byte pairs, canonicalisation, intervals, duplicates, spelling and both orientations. Verify 30 sorted vertices. | correctness-grade | PcDyad | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
| MS02 | Graph and partition | Compare every ordered vertex pair and diagonal to a stack-derived oracle. Check degrees, 228 edges and 228/48/39 disjoint outcomes. | correctness-grade | DyadSpace | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
| MS03 | Existing queries preserved | Check ordered parents, 630 ordered disjoint pairs and 4,260 lineages, all symbols, ties, C–G/E–B, CLI and orientation. Inspect removal of alternate adjacency. | correctness-grade | Compatibility | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
| MS04 | Consumer delivery | Check exact provider metadata and three pin sites, documentation, workspace, features, lint and public use. | correctness-grade | Delivery | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
