# Project08 · Arc05 · Graphs of musical relationships · Composition review

[Arc plan](arc-plan.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Parent](../project-plan.md)

## Scope and decision

This is the local Arc05 integration decision for Project08. The provider is discrete-maths `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` on release/0.1.x. The musical consumer is mt-rs `24226d8cda266404ed5bc38cf1ba947bc31a769c` on release/0.8.x. The independently accepted child packets were installed on the two planning branches through commits `533f8d876d67e9a21d6000497b41ebff216e3dd4` and `20ac265692e7b3c0e99d2959e45a79c27f2f1201` respectively. P05 closes locally with the accompanying independent composition review. Neither project is complete.

- [slice01-graph-adoption](slice01-graph-adoption/closing-report.md) · [Independent review](slice01-graph-adoption/cdc-verification.md) · [Ledger](slice01-graph-adoption/ledger.md)

## The musical result

All 51,984 ordered pairs preserve distance, count, passing chords and the exact sequence of routes. Counting singleton paths, the 228-chord graph contains 2,101,092 shortest paths. The maximum for one pair is 1,136. Comparing centrality as raw bits preserves even tiny distinctions between scores. Only exact ties formerly ordered by hash iteration now use ascending pitch classes. The 54 centre vertices, diameter eight and all 228 geodesic profiles match both the immediate predecessor and 0.7.3.

There is an audible reason for comparing path order. Lowering G and A by a semitone in C–G–D–A can start with either voice. The fixed performance chooses G first. The inversion-aware search uses a different initial voicing. Both cost two semitones. We compared the generated MIDI bytes separately for both cases.

[Reproduce the graph and MIDI comparison](slice01-graph-adoption/closing-report.md#a-listening-check)

The ridge calculation has 384 ordered walks between distinct ridge chords. Counting ordered pairs of neighbours at each connector independently confirms that 288 pass through Q786. The old example still reports its failed uniqueness hypothesis. Q676, Q686 and Q688 tie for maximum inversion stability with two each. Changing that research claim was outside the migration.

## Ownership and historical coverage

The [operation inventory](slice01-graph-adoption/closing-report.md#ownership-and-historical-coverage) traces 22 mathematical and policy keys at 33 calculation sites. Eleven compositions and five delegations remove all generic graph calculations from mt-rs. The six retained keys describe musical or compatibility rules. No unresolved graph candidate remains. The four graph modules were introduced after the original fork, so this arc contributes no new inherited sites. The provider NOTICE preserves authorship and source history.

Petgraph owns canonical sparse storage, neighbours, degrees, connectivity, distance labels, discovery order and the iterator over shortest-path sequences. The provider combines those operations for ordered predecessor graphs, exact counts, centrality, passing points, metric reductions and two-step walks. It retains finite-graph conventions, validation and checked arithmetic. Its nonmusical tests cover 1,100 labelled graphs on at most five vertices, all 26,705 ordered pairs and separate long-line, tie-order and count-overflow cases. The mt-rs adapter owns pitch identity, legality, chord projection, orbit interpretation and presentation. The canonical wire representation remains unchanged.

## How we checked the pair

[Complete run evidence](slice01-graph-adoption/closing-report.md#independent-integration-evidence) includes the archived and candidate musical demonstrations, hashes, attempts, extraction and temporary build identities. Both stable Rust and 1.91.0 passed the provider gates, the consumer feature matrix and the isolated three-package checks. The independent integrated line coverage totals were 96.51% and 96.50%. Both hit 8,458 lines. The provider run with its own tests covered 96.31% of graph.rs. The archive digests are for the stable staging run.

```text
TOTAL                                            14293               543    96.20%        1008                34    96.63%        8764               306    96.51%           0                 0         -
```

| Archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | 2f5baf7963f1fae1668c35ad69a676243bd1f7b676e9db76da62f2817c7f11e1 |
| music-comp-mt-0.7.3 | 9699373e621f7580f22c102875d447308060e31d6b5ed558bf224cac851c5c1c |
| music-comp-mt-cli-0.7.3 | 97deb6f4da240f8eeb01ddf7bda5ec84d5362dc82739b876f71e8aa843977df6 |

The 162,663 regression rows, dyads, CLI, 10,668,000 ascending MIDI inputs and Four Returns replay all agreed. Four Returns retained all 49 rows, all 52 attacks and the original MIDI bytes. The ordinary unpatched registry package check still requires publication of music-comp-discrete-maths 0.1.0. No hosted CI run or publication is claimed.

## Review and remaining scope

Duncan set the petgraph policy and delegated both local arcs. Sophie planned the paired delivery and reviewed integration. CDC designed the slices, challenged the design, independently reproduced the implementation and reviewed the assembled children. CC implemented in private exports. Feedback removed duplicate distance work, an unused proposed mt-rs API and obsolete teaching claims. The two adoption supplements remain beside the initial assignment. The details and independent findings are in the linked packets.

No assignment, top-k or physical optimisation algorithm moved here. Arc06 owns those. Project-level historical accounting, a full system review and Duncan's final acceptance remain open. This local decision does not authorise a push, merge, version bump, tag or publication.

The assembly review corrected the description of quartal orbit ranking in the inventory. Each orbit uses its maximum member score. This documentation correction leaves the verified source and outputs unchanged.
