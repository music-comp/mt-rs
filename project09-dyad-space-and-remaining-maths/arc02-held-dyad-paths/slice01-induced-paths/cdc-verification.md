# Paired Arc02 Slice01 independent verification

Reviewer: Sol, assigned CDC/independent reviewer. Implementer: Luna. Coordinator and wider gate executor: root. Review date: 2026-12-25. Autonomous local paired Arc02 only. This record concerns both `arc02-held-dyad-paths/slice01-induced-paths` assignments; root owns canonical integration and closing documents.

## Source binding and verdict

Provider baseline `a46a747a0a2c6034a7114f6289bcb81bff37591f` → candidate `d289b5e39af572d84fdafc9ba6f81d337f7ff028`.
Adopter baseline `885b0715ac20e323bef38575f7308e9ab3d0d433` → candidate `a14d71d15e627f5c074773c4616fb349b5ec3640`.
Planning contracts read at provider `4d6e72229952b75ec962960e395865ffc1607f7f` and adopter `2fc5d38996b2789dc7f31c8d9aa5665ab59ad122`. Both private source clones were clean at final inspection. No clone or canonical-worktree mutation by this reviewer.

Final verdict: both paired Slice01 implementations accepted at the bound candidate revisions. All eight rows pass. No blocking source/design finding. Sol independently reproduced the mathematical contracts and all three new public examples, then inspected root's completed stable/MSRV integration evidence. Root owns canonical close and local integration; this verdict authorizes no remote delivery or later arc.

## Reviewer-executed evidence

`bash replay.sh d289b5e39af572d84fdafc9ba6f81d337f7ff028 a14d71d15e627f5c074773c4616fb349b5ec3640`

The retained script archives exact Git objects from the sibling private clones into this review directory and creates a real external Cargo client with a local provider patch. Private `cargo-home` is seeded with copies of registry index/cache only; target is private. No shared Cargo configuration is written. Rust/cargo stable are 1.95.0. The external client has its own retained generated lock, run offline/locked; this supplements root's original-lock stable/MSRV matrix rather than replacing it.

`oracle.rs` expectations use adjacency matrices, iterative distance relaxation and transitive closure with vertex deletion. Route sets are generated along decreasing independent distances, then ordered by reversed source-BFS discovery ranks to match the documented predecessor order. Expected results never use candidate graph traversals. The initial oracle predated candidate inspection. The only post-handoff oracle change adds an observed unreachable-pair counter; expected-value construction is unchanged.

Final `final-replay.log` and `review/d289b5e39af572d84fdafc9ba6f81d337f7ff028_a14d71d15e627f5c074773c4616fb349b5ec3640/oracle.log` show:

- 1,100 simple graphs of order 0–5; all 33,867 vertex subsets.
- 26,705 parent ordered pairs; 251,085 induced ordered pairs; 172,634 generic error assertions.
- Sorted/reversible maps, excluded and extreme indices, isolates, empty selections, reversed and duplicated selections, original invalid-input precedence, untouched parents, exact ordered shortest routes and deletion separators all passed.
- Independently enumerate every four-PC set and all traversal permutations with increments 6..=8. Reconstruct 228 legal chords and opposite-rank formal pairs, then reconstruct adjacency by single semitone replacement modulo 12. These exact chords/edges also match public BaseSpace.
- All 30 held views, 456 vertex occurrences, exact disjoint partition of all 600 chord edges, 7,044 ordered partner queries, 50 wraparound edges and 40,356 nonpartner/error assertions passed.
- Eight ordered six-step C–G-held routes from D–A to F♯–B, all containing F–B♭ as the sole individually mandatory internal partner, matched.

`extract-examples.py` extracts exactly one new standalone block from provider README, adopter README and guide 05. All three compile and execute against the same archives, with logs `provider-readme.log`, `held-readme.log`, `held-guide.log` in that review directory. The two musical examples emit `[48,55,62,69]`, `[48,55,63,69]`, `[48,55,64,69]`, `[48,55,65,69]`, `[48,55,65,70]`, `[48,55,65,71]`, `[48,55,66,71]`; C3/G3 remain fixed and each complete chord is recovered.

## Complete row walk

Opening scope is four provider and four adopter rows. No row omitted, deferred or declared no-op.

| Row | Current verdict | Evidence and interpretation |
|---|---|---|
| DS01 | pass, reproduced | Every graph/subset through order five; compact edges and maps, isolates, empty/duplicate/reversed inputs, invalid original-order input and mapped ordered routes independently checked. |
| DS02 | pass, reproduced | Every parent and induced ordered pair compared to independent vertex-deletion closure, including reverse/identity/disconnected cases and longer bypasses. Invalid source precedes invalid target. |
| DS03 | pass, source reviewed | Existing immutable CSR retained. New induced selection builds compact CSR; separator candidates come from one petgraph A* witness and each uses NodeFiltered plus has_path_connecting. No production hand traversal or all-path enumeration for cuts. Documented full-graph bypass semantics and per-candidate O(V+E) reachability cost fit the contract. |
| DS04 | done, reconciled | Provider README, archived external client and all 30 adopter views independently reproduced. Candidate docs/pins and unchanged manifests/locks inspected. Completed root stable/MSRV tests/docs/lint/features/coverage and staged-package evidence inspected below. |
| MS01 | pass, reproduced | Full independent chord legality/adjacency reconstruction, exact view membership/edges, 456 occurrences and 600-edge disjoint partition. |
| MS02 | pass, reproduced with stated reachability limit | All 7,044 query route sets/order/endpoints and separators, all identities, 40,356 caller-order error assertions, modulo wraparound. All public held views are connected: zero valid disconnected queries exist. Unreachable adapter branches are source reviewed, while generic disconnected behavior is exhaustive. |
| MS03 | pass, reproduced | README and guide execution, exact eight-route order, six steps, sole internal F–B♭ separator, sustained MIDI 48/55 and complete chords. Formal connectivity only. |
| MS04 | done, reconciled | All nine changed adopter files read; old SHA absent, exact new SHA in action and two guides. Existing examples retained; no dependency/version/lock change. Root's completed full matrix, package, CLI, ranked-lineage and research parity evidence inspected. |

## Source review, findings and scope reconciliation

Read the complete changed-file sets: provider README, graph.rs and tests/induced.rs; adopter action.yml, README, dyad_space.rs, held_dyad_space.rs, mod.rs, held_dyad_space test, development guide, guide 05 and maintenance guide. Read neighboring baseline graph/dyad/base-space APIs, both paired plans/ledgers/assignments and CC's `../cc.md` readback/row report. CC accounts for all eight rows without claiming independent acceptance.

Induced validation precedes sort/dedup, maps remain private and derived from ascending catalogue indices, and selected isolates survive. The separator witness only limits candidates; reachability uses the complete filtered graph and permits longer bypasses. Adopter motion is semitone exchange rather than compatibility, uses one LazyLock graph, and the held view delegates routes and cuts to the provider. LazyLock initialization has no catalogue/motion recursion. All production expect calls concern private validated-index or canonical-PC invariants; caller-caused invalid partners remain typed errors. No unsafe, new dependency, version change, temporal inference, new line-graph storage or listening claim introduced.

No material deviation or need to amend Arc02 design found. Scope-as-delivered matches the requested paired increment. Root must preserve source/oracle/replay/extraction and relevant outputs as durable artifacts under the canonical slice and bind the completed gate evidence during close. No next arc or remote action authorized by this review.

## Root-executed evidence inspected; final completion confirmed

At finalization I inspected completed `../stable.proof` and `../1.91.0.proof`: both end `Arc02 replay passed`. Their first lines identify gate directories `held-dyads.gsBxBQAd` and `held-dyads.tUQk3qSw` under the session temporary root. I inspected final provider/adopter/package/baseline log summaries and tails, plus `../stable.clients`, `../1.91.0.clients` and the actual `../proof/replay.sh` / `clients.sh` methods. Both adopter logs end PASS; no failed test or compilation-error result appears in these completed logs. These executions are root's, not Sol's.

For each toolchain the matrix passes provider all-features (55), release integrations (36 plus the two induced tests), adopter feature totals 1119/1023/1023/1029/1045/1051, Rust docs and guide checks (67 line links, 41 declaration types). Staged extracted-package clients demonstrate the held-path API. Final clean development-profile clients preserve 20,736 order rows, 81 CLI transcript lines, exact ranked-lineage/compatibility comparisons, all examples, 169,056 T/I comparisons and this oracle. Both package logs show the eight-route/sole-separator demonstration.

Stable coverage is 95.43% provider lines and 96.34% adopter aggregate lines; held_dyad_space.rs covers 87/88 lines. The profile diagnostics inspected in stable.proof name petgraph, hashbrown, foldhash and memchr functions; they do not identify a project-owned function. This warning remains disclosed rather than treated as a source failure. Root separately reports the expected unpatched-registry failure while the provider is unpublished; that is not a publication success claim.

The earlier review cutoff left DS04/MS04 pending because those logs were still growing. The completed evidence now closes both integration rows; no candidate source revision changed during this finalization.

## Limitations and observations

The fixed 30-view catalogue provides no valid disconnected held query. The Unreachable adapter is therefore a static-contract check, not a dynamically reached branch; no artificial public constructor was added solely to exercise it. Exhaustive generic deletion tests and direct adapter inspection support the behavior without overstating coverage. Exhaustiveness applies to simple graphs through order five and the complete current musical catalogue, not arbitrary graph sizes. No audible listening or temporal inference was tested. No hosted candidate CI, registry publication or remote delivery was requested or claimed.
