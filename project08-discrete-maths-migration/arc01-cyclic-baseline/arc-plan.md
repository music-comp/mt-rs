# Arc01 · Establish the cyclic migration baseline

[Project08](../project-plan.md) · [Ledger](ledger.md) · [First assignment](slice01-release-candidate/cc-prompt.md)

## Capability and inputs

Start 0.8.x with the reviewed cyclic maths, preserving the committed main build fix and every musical output. This arc imports an existing implementation. It does not reimplement it. See the [upstream acceptance and hosted check](https://github.com/music-comp/discrete-maths/blob/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/arc01-cyclic-structure/closing-report.md).

- Common ancestor `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`. Adopter reference `f2e07bba0cd460184f3bd1da4ebb594b2edda131`. Provider reference `03df7dc76fb8ae556ae3cf762ad037a73bc01314`. The provider may advance while this runs. Always export the pinned commit.
- Committed main `40a54cb62ec55cbb40b934b61bc6ea4488fc3a64` changes only Makefile and README. Protect all uncommitted work. Source destination `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x`. The original adopter worktree remains intact.

## Delivery and verification

[Slice01](slice01-release-candidate/slice-plan.md) carries the four reviewed commits as a single coherent delivery and verifies the resulting candidate. [Slice02](slice02-dyad-integration/slice-plan.md) adds the newly committed 0.7.3 dyads and repeats the comparison on the combined tree. Check the union of both histories, the default shortcut and custom target, all typed and musical contracts and package identity. Preserve the diagnostic that the unpublished provider prevents registry-only packaging. Arc02 consumes this pair only after acceptance and a separate handoff for the signed operation.

CC provides a clean-room evidence report. Sophie owns application and the index. CDC independently checks both the source and evidence. Record a separate composition decision on this assembled pair with a reviewer independent of the assembler. Stop before any coordinate migration, external action or further version change.

## Version History

- **v1.0 · 2026-12-22.** Sophie opened the baseline arc using the accepted provider and the committed main change.
- **v1.1 · 2026-12-22.** The operator added the 0.7.3 comparison to this arc. A02 covers the initial transfer, A03 and A04 apply to the final assembly, and A05 covers the second slice.
