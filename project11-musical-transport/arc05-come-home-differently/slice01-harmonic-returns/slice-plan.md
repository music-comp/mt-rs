---
slice: slice01-harmonic-returns
version: '1.1'
status: closed
---

# Slice01 · Harmonic returns

28 December 2026 · Arc05 · CDC Sol

## Outcome and scope

A public mt-only Rust client takes the actual Arc01 connector, Arc02 scalar successor, Arc03 registered origin and Arc04 connection into checked closed-walk analysis. It obtains the return permutation, finite return group, tree frames and changed-coordinate results, while retaining the actual registered voices. This delivers MT11-10, Arc05 evidence for MT11-09 and supporting MT11-14–16. Bounded search and the final three-phrase performance remain Arc06 work.

## Contract and implementation shape

Add an OTH harmonic-return module borrowing the existing HarmonicConnection and shared musical catalogue. Keep one connection covering both StackKind families. Supply checked chord-level closed walks, a tree/cycle-basis view, finite return maps and a user-facing group whose elements act on selected states. Expose sufficient chord paths, root, frame and permutation data for a public client to replay the answer without private indices or a direct maths import. Use staged provider CycleBasis, spanning trees, Connection holonomy, finite permutations/groups and coordinate changes; do not copy a graph or group engine into mt-rs. Preserve all existing public APIs.

A closed walk must start and end at the declared chord. The empty walk is identity. Validate every chord, edge, endpoint, local frame, family and application base point. Return typed errors for open walks, nonedges, absent chords, duplicate/invalid coordinate data and a return applied at a different chord. Pass a reusable checked Arc04 RegisteredConnection to closed-walk playback and reuse registered playback, including bounds and full signed displacement; finite identity does not imply registered identity. Four reference laps return the finite state while raising every player twelve semitones.

Use successor coordinates internally; retain native quartal predecessor numbering explicitly. Local labels are coordinates, not physical ranks. Omitted local labels explicitly retain identity coordinates. A local relabelling q changes edge A→B to q_B composed with edge composed with inverse(q_A), and a based return H to q_root composed with H composed with inverse(q_root). Applying these labels to the same musical route must leave physical pitches unchanged. Include the non-involutive, order-three permutation [1,2,0,3] and a noncommuting return; verify that reversing conjugation order changes the result. Cyclic-only frames cannot discriminate that error.

Each connected catalogue has 228 vertices and 600 undirected edges, giving 373 fundamental closed walks per spanning tree. Support two genuinely different trees, not merely two root labels on an identical undirected edge set. A provider preferred-root basis is acceptable after independent comparison establishes distinct tree edges. Common-tone returns form the same diagonal cyclic group of order four on both families; fixed-index returns form order one. For this catalogue/rule, signed semitone sum along a closed chord walk divided by twelve modulo four independently predicts successor rotation on both families. Keep the signed integer sum and actual endpoints alongside that finite answer.

## Verification and delivery

CC delivers public checked APIs, focused Rust integration tests, rustdoc, README usage and the shipped harmonic_return example. CDC independently reconstructs catalogue adjacency from set differences and representative voices from pre-Arc04 root/scalar operations. For every one of the 373 walks on each of two genuinely different trees, replay both rules from all eight representatives, compare production finite maps and registered traces with physical slot motion, and compare signed predictions on both families. Check exact group element sets and orders, inverse and composition, changed frames/conjugation, the deliberate noncommuting discriminator, identity and mismatch boundaries. Carry the actual five-arc public data flow into the client; reproduce the reference bass C D G A C and full +12 result without substituting hard-coded musical outputs.

After explicit CC freeze, CDC snapshots the candidate. Stable and Rust 1.91.0 run simultaneously with separate targets, compiler-labelled logs, explicit cwd and execution locks. Each runs debug and release default workspace, mt no defaults, midi, serde and combined features; fmt; six locked all-target Clippy variants with warnings denied; warning-denied docs; and all five incremental examples. Coordinator owns integration/package creation and supplies actual archives, pins and attributable logs. CDC independently compares frozen review input with exact final pin, both extracted library source/README/examples and the staged provider; checks manifest origins, single-provider metadata/inverse trees and archive digests; then runs the independent mt-only client against both actual extracted packages.

## Ownership and exit

Baseline mt-rs 04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8 and staged discrete-maths 0.2.0 source 7d2507691a6cfa6af33d0adceab5d98521df3576. The external parent Cargo config selects the staged provider; cache is ../cargo. Coordinator owns canonical planning, first handoff, integration, all Git/remote actions, packages and fresh arc composition. Luna implements only the assigned CC export. Sol writes only /private/tmp/mt11arc5.OKq0F7YJ/sol and performs no source repair, Git write, network action or delegation. All custom helpers, scripts and verification code are Rust. Standard tools may be invoked directly; use instructed escalation fallback for the sandbox symlink failure.

Durable evidence defaults to the canonical slice artifacts/ directory, integrated by the coordinator. The independent oracle, matrix logs and source/package comparisons serve reproducible acceptance of S1–S9; retain distinct failures and retries. Return done-ledger.md, cdc-verification.md, cdc-retrospective.md and arc-cdc-retrospective.md. Close each row against one final source/provider pair; reconcile CC findings and the five-iteration limit. Stop at local Arc05 closure. Project review, hosted CI, registry checks and release remain separate gates.

## Assignment history

- The coordinator issued the [initial assignment](cc-prompt.md) to Luna on 28 December 2026. [Closed locally](closing-report.md).

## Version History

- **1.0 · 28 December 2026** — Define one end-to-end harmonic-return slice and its independent acceptance contract.
- **1.1 · 28 December 2026** — Record identity labels at omitted chords and the reusable registered view. Close S1–S9 on `5bdc3843` after independent verification.
