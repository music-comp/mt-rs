---
slice: slice01-voicing-space
version: '1.1'
status: closed
---

# Slice01 · Voicing space

28 December 2026 · Arc03 · CDC Sol

## Outcome and scope

A public mt-only Rust client can select either four-state family above every accepted OTH chord, inspect the chosen stack and origin, project a registered voicing, and recover its relative cyclic step within the same family. Changing the zero changes coordinates while retaining the same physical voicing. This delivers MT11-06 and supporting MT11-14–16 for Arc03; connections, returns, searches and release remain later work.

## Contract and implementation shape

Use the accepted 228-set catalogue and existing musical constructors. The default quintal selection is the existing lexicographic legal quintal stack; its reversed dual supplies the paired quartal family. Preserve explicit supplied stack order when supplied. Expose the independent quartal root as a distinct selection/comparison, retaining all 13 cases where it differs from the selected quintal stack's dual. Never identify the families by sorted set data alone.

Each family has four selected states modulo a common octave displacement. Quintal native rank follows the successor and quartal native rank follows the predecessor; convert quartal ranks explicitly into successor coordinates before cross-family comparison. Preserve the musical family tag on projection, validate membership, and reject relative-step requests between different chords or families. A legal pitch set does not imply that every ordered registered tuple is in either selected family.

Use signed i64 registered pitches and checked Arc02 RegisteredScale motion for realization. Finite projection compares full ordered tuples modulo one uniform multiple of twelve, never just per-slot pitch classes. A single-player octave displacement can leave the model; compute its actual membership instead of assuming acceptance. Validate overflow, malformed or wrong chords, duplicated classes, invalid ranks/origins, family mismatch and out-of-family tuples without partial output. Preserve existing VoicedChord, PcChord, PcStack, BaseSpace, DyadSpace and inversion APIs.

Delegate generic finite projection, section and torsor computation to the staged discrete-maths 0.2.0 provider. Own stable musical catalogue/projection data without self-referential storage; use provider borrowed views as needed. Avoid a copied group/projection/coordinate engine or new generic graph machinery. Actual implementation details and any deviation are reviewed before dependent code.

## Verification and delivery

CC delivers the public typed API, discriminating tests, rustdoc and a packaged usable example/README client. CDC reviews the actual source and independently runs a standalone client importing music_comp_mt alone. Derive expected family representatives from existing constructors and adjacent scalar stepping, then verify exactly 228 chords, 456 fibres, 1,824 states and all 7,296 within-family relative moves. Check changed origins, signed common octave shifts, each single-player octave alteration, wrong-family/chord inputs, altered sets, all 13 root/dual differences, invalid bounds/ranks/registration and existing APIs. Confirm native predecessor numbering separately from successor comparisons.

Upon source freeze, CDC makes a review copy and runs stable and Rust 1.91.0 concurrently using separate target directories and uniquely compiler-labelled logs. Each compiler gets debug/release default workspace, mt no defaults, midi, serde and combined features; formatting; locked all-target Clippy across supported features; and warning-denied docs. The matrix driver requires an explicit compiler argument and rejects overlapping identical invocations. Coordinator owns integration/package matrix and supplies attributable package/provider pin and single inverse-tree evidence for CDC review.

## Ownership and exit

Baseline f97ecc4 on the UAT adoption worktree. Provider is the accepted staged 0.2.0 source selected by parent .cargo/config.toml. Coordinator owns all source integration, canonical planning, Git and package operations. CC Luna implements only in /private/tmp/mt11arc3.qg42G7Qe/cc. CDC Sol writes only /private/tmp/mt11arc3.qg42G7Qe/sol, including Rust probes, logs and review copy; no Git writes, external actions or agents. Coordinator integrates durable evidence under arc03-choose-the-players/slice01-voicing-space/artifacts/.

Every ledger row receives an exact final candidate/provider pair, attributable evidence and finding disposition. CDC returns done-ledger.md, cdc-verification.md, cdc-retrospective.md and arc-cdc-retrospective.md after frozen verification and final pin/archive checks. Coordinator independently verifies composition and closes/bubbles up. Project rows remain open for final project review. Scope, conventions, dependencies and release choices return to Duncan through the coordinator. Stop at Arc03 local closure; retain the five-unsuccessful-iteration limit.

## Assignment history

- The coordinator issued [the initial assignment](cc-prompt.md) on 28 December 2026. It is [closed locally](closing-report.md).

## Version History

- **1.0 · 28 December 2026** — Define the single Arc03 voicing-space slice and independent acceptance obligations.
- **1.1 · 28 December 2026** — Close S1–S8 on `d5015f2` after final candidate and package review.
