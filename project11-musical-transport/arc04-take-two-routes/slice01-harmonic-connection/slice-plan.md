---
slice: slice01-harmonic-connection
version: '1.1'
status: closed
---

# Slice01 · Harmonic connection

28 December 2026 · Arc04 · CDC Sol

## Outcome and scope

A public mt-only Rust client takes an accepted Arc03 registered voicing along checked BaseSpace paths under either common-tone or fixed-index transport, receives finite and registered traces, and compares two arrivals at their common destination. This delivers MT11-07–08, the Arc04 part of MT11-09 and supporting MT11-14–16. Arc05 return-group analysis, coordinate changes and Arc06 search/performance remain later work. Four laps are a register-loss regression, not Arc05 group acceptance.

## Contract and implementation shape

Use existing BaseSpace, VoicingSpace, family selection and signed i64 registered tuples. A connection borrows stable musical catalogue data, keeps the two StackKind families distinct under one chosen edge rule, and constructs checked provider views without self-reference. Reuse provider Connection and DM-08 IntegerMap/IntegerConnection for inverse, composition, path lift, comparison and trace; mt-rs owns only musical legality, state indexing, edge permutations and the rank-indexed register offsets. Generic graph work stays on the shared petgraph-backed graph. Preserve all old APIs.

For each directed common-tone edge, compute the unique source-only and target-only pitch classes. Change exactly the corresponding physical slot by one signed semitone, holding the other three slots. Project the actual result into the same selected family. Derive the octave offset by comparing its bass with the destination state's normalized bass. The reverse offset is evaluated at the mapped destination rank; do not negate offsets at the source rank. Retain actual registered tuples separately from finite states, including uniform octave changes and the +12-per-player displacement after four reference laps.

Fixed-index transport preserves a declared local rank along every edge. Finite operations require no sounding choice. Registered operations require an explicit checked register policy. The proposed NormalizedBass policy preserves the common-octave coordinate relative to each normalized representative; explain that normalization can move the physical bass. Its reverse must recover the exact original tuple. Reject a missing policy instead of silently sounding a fixed-index route.

Use successor coordinates in provider maps and expose the convention clearly; quartal native predecessor numbering remains available through Arc03 conversion. Validate catalogue membership, selected family, path start/end, every adjacent edge, joins, bounds and signed overflow. Empty paths are valid identities and their opening tuple is checked against bounds. Inverted bounds are invalid. Return typed errors without mutation or partial result. Registered bounds apply to every visited tuple, not only the endpoint.

For paths F and B with the same source and destination, comparison is F composed with inverse(B), acting at the destination and carrying B's arrival to F's arrival. It retains both the destination permutation and rank-dependent integer offsets and can be applied to an arbitrary valid destination tuple. Swapping paths gives its inverse. Unequal endpoints are an error. Sequential A then B acts as B composed with A.

## Verification and delivery

CC delivers public typed APIs, focused Rust tests, rustdoc, README use and a packaged harmonic_connection example. CDC independently derives all directed physical edges from unordered set differences and source tuples, without using the production connection as oracle. Check exactly 228 chords, 600 undirected edges and all eight selected representatives: 9,600 directed cases per rule. Verify physical motion, finite rank, rank-dependent offsets, shifted registered representatives, both reverse identities and two-edge composition. Independently check the reference midpoint F=[48,56,65,71], B=[47,53,60,68], apply second-to-first comparison in actual register and reverse it. Include nonadjacent paths, invalid joins/endpoints, mismatched families/chords, missing policy, inverted/intermediate bounds, overflow and identity cases. A complete standalone mt-only client runs on the frozen source and on both actual extracted library archives.

After CC freeze, CDC copies the candidate and adapts the Arc03 Rust matrix driver. Stable and Rust 1.91.0 run simultaneously with separate targets, explicitly labelled logs, actual cwd and execution locks. Each runs debug/release default workspace, mt no defaults, midi, serde and combined features; fmt; six locked all-target Clippy variants with warnings denied; warning-denied docs; and all four incremental examples. Coordinator owns integration/package operations and supplies actual archives, pins and attributable logs. CDC independently checks final source equality to frozen input, package source/README/example equality, manifest paths, actual single provider metadata/inverse trees and digests, and executes both extracted mt-only clients.

## Ownership and exit

Baseline d5015f2 on the dedicated UAT adoption branch; provider staged 0.2.0 source 7d2507691a6cfa6af33d0adceab5d98521df3576 selected by external parent .cargo configuration. Coordinator owns canonical planning, source integration, all Git writes, package creation and higher-scale composition. CC Luna writes only its assigned export. CDC Sol writes only /private/tmp/mt11arc4.nV2OQlSR/sol and performs no source repair, Git write, network action or delegation. The coordinator integrates durable evidence into arc04-take-two-routes/slice01-harmonic-connection/artifacts/.

Close every ledger row against one final source/provider pair, preserving CC findings and independent failures/retries with attribution. Return done-ledger.md, cdc-verification.md, cdc-retrospective.md and arc-cdc-retrospective.md for coordinator integration and fresh arc composition. Project rows remain open. Scope, conventions, dependencies and release choices return to Duncan through the coordinator. Stop at Arc04 local closure and retain the five-unsuccessful-iteration limit.

## Assignment history

- The coordinator issued the [initial assignment](cc-prompt.md) to Luna on 28 December 2026. [Closed locally](closing-report.md).

## Version History

- **1.0 · 28 December 2026** — Define the single end-to-end harmonic-connection slice and independent acceptance obligations.
- **1.1 · 28 December 2026** — Close S1–S9 on `04b4613` after independent review of the final pair.
