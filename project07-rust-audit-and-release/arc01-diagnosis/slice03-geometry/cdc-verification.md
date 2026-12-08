# Independent geometry diagnosis verification

Reviewer: root coordination context, separate from CDC audit author `/root/cdc`. Date: 2026-12-08. Source: clean `release/0.7.x` at `30e9aaf14a8663bb00b085672ca579e27daad944`, code-equivalent to retained `12dc43f`.

Verdict: accepted for bounded diagnosis only; no source repairs or release acceptance.

## Four-row reconciliation

| Row | Disposition | Independent review |
| --- | --- | --- |
| S01 | done | Inspected the complete source map/extents and geometry consumer/oracle implementations. CDC complete reading is attributed, not represented as a second full reading by root. Existing accepted OTH witnesses remain tied to the unchanged source. |
| S02 | done | Finding locations, actual/expected witnesses, severities and owning contracts inspected; no unsupported source mutation or invented historical acceptance. |
| S03 | done | Independently ran the release geometry consumer against the pinned source using root-owned target output, then the separate legal-set/adjacency/BFS/predecessor-layer Python oracle. All 51,984 ordered pairs match distance/count APIs; 228 vertices, 600 edges, diameter 8, maximum geodesic count 1136. The consumer verifies 715 tri/tet sets, 41 prime forms/no missing Forte values, T/I invariance and interval-vector pair-count identities. |
| S04 | done | Opening ledger, proposed closing report, explicit limits, CDC retrospective and parent obligations reconciled. All four rows accepted; CDC bubbles the bounded result to arc records. |

## Evidence and remaining obligations

Fresh root evidence remains in `../slice01-oth-representation/artifacts/root-independent-review/`, including geometry-release.log/geometry-oracle.json, viterbi-release.log, process-probes.json and earlier profile/theory/package/gate observations. Root inspected the harnesses before running; expected diagnostic panics are observations, never passing behavior.

RUST-001 through RUST-004 and RUST-007 remain remediation obligations. Canonical quartal selection differences are legitimate policies. Correct graph adjacency, distances and counts must survive repairs. The separate centrality oracle establishes the normalization defect; passing distance checks do not clear it.

Accepted diagnosis contributes to the final separate arc composition gate; all implementation and project closure remain unaccepted.
