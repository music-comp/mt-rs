# Slice01 · Carry the reviewed implementation onto the release line

[Arc01](../arc-plan.md) · [Ledger](ledger.md) · [CC assignment](cc-prompt.md)

## Objective and ownership

Produce and validate the actual local `release/0.8.x` candidate in `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x`. No upstream edits. On 2026-12-22 Duncan asked for a parallel migration project with the same workflow. Sophie owns the source/index application under [AGENTS.md](../../../AGENTS.md), the planning branch and final record. CC (GPT-6 Luna High) produces independent implementation evidence in scratch. CDC (GPT-6.1 Sol High) independently reviews after the candidate and report are available. This assignment covers the baseline only. No remote mutation, version change, merge to main or follow-on implementation.

## Transfer contract

The [arc pins](../arc-plan.md#capability-and-inputs) are binding. Check branch, clean status, committed main, common ancestor and complete four-commit series. The source owner cherry-picks with -x in order 717b519, 21b2225, dbd4879, f2e07bb using full object IDs. Fail on drift or conflicts. Exactly the twelve tracked paths changed in the reviewed series are allowed. No modification to the Makefile, root README, versions, workflows or additional files. Candidate ancestry includes committed main. Verify entire tracked tree outside those two files matches f2e07bb, then prove those two match 40a54cb. Check each patch against its source, including documentation corrections. Never clean, stage or follow user outputs in a protected checkout.

## Evidence and boundaries

Use distinct fresh Git archives for each verifier. Patch exactly music-comp-discrete-maths 0.1.0 to an archive of the Arc01 pin in a disposable Cargo home. Confirm actual dependency edge and manifest. A later 0.1.0 checkout is not interchangeable. Compare an unmodified old reference with the new candidate for all five identifying forms in the paired review (D3 A3 G4 C5, D3 A3 C4 G4, D A G C, C G Db Ab, C3 G3 D4 A4). Check the known multiset collision remains visible. Check default make build creates bin/mt pointing to ../target/bin/mt and an explicit custom target leaves a fresh checkout without that link. Only use disposable exports with fresh owned output roots for these Make targets as prepare-bin invokes clean.

Sophie runs the complete [project proof](../../project-plan.md#proof-and-release-boundary), including provider pin and old/new transcript, real staged package matrix and replay. CC checks the release-specific tree, source behaviour, build copies and feature compatibility. CDC verifies each ledger criterion independently, retaining unchanged upstream proof by identity where applicable. The GitHub CI observed for the provider is distinct from mt-rs. Its current workflow filters do not cover a push to 0.8.x. No implied publishing, CI dispatch or claim of an unpatched build.

## Return and readiness

Report current assignment, intake, exact source identities, concrete test results, all failures, retained evidence, remaining release work and per-row dispositions. Scratch reports go to Sophie. No durable extra artifact is planned. A necessary failure fixture would belong under this slice's artifacts/. Changes require an explicit numbered assignment, never edits to the issued prompt.

Sophie verified the branch, disjoint path sets, local graph, Make targets, current manifest and release boundaries. This is transfer and behavioural verification of previously reviewed source. No new API design is delegated.

## Assignment history

Initial `arc01-cyclic-baseline/slice01-release-candidate/cc-prompt.md` prepared 2026-12-22. Issue with both the planning and new candidate commit in the dispatch. No predecessor.
