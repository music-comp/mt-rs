# Slice01 · Release candidate

[Slice plan](slice-plan.md) · v1.0. Keep attestation separate from independent reproduction. Record exact revisions, observations, failures and owners before closing a row.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Only the reviewed migration was transferred | Check ancestry, -x trailers, four stable patch IDs, exact tree difference and preservation of protected worktrees. | serious | Transfer contract | done | [CDC S01](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
| S02 | Both build routes work in clean directories | Verify real executable, link destination, custom target isolation and no unintended checkout write. | serious | Build fix | done | [CDC S02](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
| S03 | Pinned provider serves the release CLI and library | Check metadata and normal tree against the archived provider. Compare real CLI specimens, recorded collision and public API transcript. | serious | Pair | done | [CDC S03](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
| S04 | Musical and native results survive | Stable and MSRV feature matrix, lint/docs/coverage, old and candidate transport, walk, renderer and strict reader. | serious | Project proof | done | [CDC S04](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
| S05 | Extracted consumer uses both intended dependencies | Verify the three staged package checksums and extracted client and CLI manifests. Record live unpatched failure separately. | serious | Packaging | done | [CDC S05](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
| S06 | Evidence is attributable | Reconcile exact commands, scoped ownership, inputs, failures, independent verdict, retrospective and follow-up owners. | serious | Closure | done | [CDC S06](cdc-verification.md#row-dispositions-and-reproduced-evidence) · [Return](closing-report.md) | Accepted for 55e8a3e and 03df7dc. |
