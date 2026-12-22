# Slice01 · Release candidate

[Slice plan](slice-plan.md) · v1.0. Keep attestation separate from independent reproduction. Record exact revisions, observations, failures and owners before closing a row.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Only the reviewed migration was transferred | Check ancestry, -x trailers, four stable patch IDs, exact tree difference and preservation of protected worktrees. | serious | Transfer contract | open |  |  |
| S02 | Both build routes work in clean directories | Verify real executable, link destination, custom target isolation and no unintended checkout write. | serious | Build fix | open |  |  |
| S03 | Pinned provider serves the release CLI and library | Check metadata and normal tree against the archived provider. Compare real CLI specimens, recorded collision and public API transcript. | serious | Pair | open |  |  |
| S04 | Musical and native results survive | Stable and MSRV feature matrix, lint/docs/coverage, old and candidate transport, walk, renderer and strict reader. | serious | Project proof | open |  |  |
| S05 | Extracted consumer uses both intended dependencies | Verify the three staged package checksums and extracted client and CLI manifests. Record live unpatched failure separately. | serious | Packaging | open |  |  |
| S06 | Evidence is attributable | Reconcile exact commands, scoped ownership, inputs, failures, independent verdict, retrospective and follow-up owners. | serious | Closure | open |  |  |
