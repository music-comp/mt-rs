# Project08 · Arc05 · Slice01 · Integration review

[Plan](slice-plan.md) · [Issued prompt](cc-prompt.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Decision

Accepted locally on 24 December 2026. Provider `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` and consumer `24226d8cda266404ed5bc38cf1ba947bc31a769c`. CC's record follows the integration evidence. CDC independently checked the committed result. Sophie reviewed the implementation and reproduced the checks independently. The decision covers this slice only.

[Guide correction](cc-prompt-iteration01.md) · [README correction](cc-prompt-iteration02.md)

The two supplemental assignments correct references to the retired one-pass search. CC also removed a proposed BaseSpace::edges wrapper after review. The example needs directed incidences and two-step walks, so these are the only new public methods in mt-rs.

## A listening check

From C3–G3–D4–A4 the [two routes](artifacts/paths.txt) to C3–F♯3–D4–G♯4 each cost two semitones. One lowers G first, the other A. The [fixed performance](artifacts/fixed.mid) selects G first. With inversions allowed the starting notes become C3–F3–D4–G4, and the [second performance](artifacts/route.mid) raises G first, then F. A scalar movement cost would miss that difference. The [fixed](artifacts/fixed.txt) and [inversion-aware](artifacts/picked.txt) transcripts preserve every pitch and octave.

From the planning checkout use the two repository paths as arguments to [replay.sh](artifacts/replay.sh). It exports all three revisions to scratch with isolated Cargo configuration and runs the [graph](artifacts/graph-proof.rs) and [wire](artifacts/wire.rs) checks. It compares graph transcripts directly and checks both regenerated MIDI files. It retains its scratch directory for inspection.

```bash
bash project08-discrete-maths-migration/arc05-graphs-of-musical-relationships/slice01-graph-adoption/artifacts/replay.sh ~/lab/music-comp/discrete-maths ~/lab/music-comp/mt-rs
```


## Independent integration evidence

Sophie reviewed the actual production diff and independently ran the following checks from committed inputs. The two references were mt-rs 0.7.3 at `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef` and the immediate pair `e715c3c16e17875d72904c168fbb3c36b88381e6` plus `974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c`. The candidate was `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` plus `24226d8cda266404ed5bc38cf1ba947bc31a769c`. CC supplied patch SHA-256 `65d31335784bea81e13c6407a42c685cda9222dcfbdb86909a37373208763cfb`. CDC's separate observations are in [verification](cdc-verification.md).

### Musical graph

I regenerated the 228 legal pitch-class sets from 324 possible root and interval combinations. Each directed incidence follows from changing one pitch by one semitone modulo twelve. There are 1,200 incidences of 600 edges. Distance closure and counts by distance shell agree on all 51,984 ordered pairs. The graph has diameter eight and 54 centre vertices. Each path starts and ends at the requested chords and has minimum length. There are 2,101,092 shortest paths including the 228 singleton paths. The maximum per pair is 1,136. I checked exact order before any presentation sorting.

The complete graph transcript has SHA-256 `a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b` across both references, the source candidate and the extracted client. It includes all 228 distributions and the floating-point bits of every betweenness score. Independently summing each vertex's fraction of each pair's paths agrees within 1e-12. Passing chords, quartal neighbours, absent endpoints, saddle membership and orbit rankings agree. Saddle ties and the farthest example previously followed hash iteration for equal scores or distances. Those ties now use ascending pitch classes. The transcript compares saddle membership separately. I preserved path order and the pre-existing ordering for all deterministic output.

The compact and pretty Debug outputs, JSON, canonical round trip and rejection text for 14 malformed variants have SHA-256 `c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6` together. The wire probe changes vertex and row counts, positions, endpoints and field names. The graph has a single persistent CSR. Serialization and Debug borrow its rows into a temporary view.

The ridge example counts ordered walks through a middle vertex. At each connector with k ridge neighbours, k(k−1) counts the distinct ordered endpoints. Summing independently gives 384 walks among 30 ridge vertices. Q786 accounts for 288, or exactly 75%. The complete example output matches both references, including the failed uniqueness claim for Q686. Q676, Q686 and Q688 each score two. This is an existing research finding. The migration leaves the claim visible.

The distance matrix, farthest, geodesic and ridge examples were exercised. For farthest I compared the output lines as a multiset where tie presentation was unstable. Four CLI distribution calls, including named and pitch-class input in text and JSON, agree across 7,018 lines, SHA-256 `ec68c821d20ef7c31b79238d031388cb5c2c534d16672666e2b18d8513334d5e`.

### Delivery checks

The final portable replay ran against all three revisions after the saved list fixture was trimmed of the CLI’s final blank separator. The script restores that separator before byte comparison. I checked both the list and the two generated MIDI files on every revision.

The local action replay checked the exact provider checkout, documentation pin, refusal to overwrite a Cargo configuration and locked package identities on both compilers. The mt manifest still declares the ordinary versioned dependency. A private Cargo patch selected the exact provider. I ran formatting, make lint, make docs, make coverage-check and ten locked test configurations. Each of stable and Rust 1.91.0 ran workspace all features and the library with defaults, midi, serde and both features. The test harnesses reported 1,112, 1,017, 1,023, 1,039 and 1,045 passes respectively on each toolchain. These overlapping configurations exercise many of the same tests. The integrated workspace includes the patched dependency in its coverage report. Both independent runs exceeded the 90% line threshold. They hit 8,458 lines each. The only difference in line totals was graph.rs, with 208 of 243 lines exercised in my integrated run and 208 of 244 in CDC’s. That yields 96.51% and 96.50% overall. I did not establish the cause of the one-line instrumentation difference. A separate cargo +stable llvm-cov --locked --all-features --all-targets --summary-only in the exported provider ran its own tests and covered 235 of 244 graph.rs lines (96.31%) and 670 of 696 lines across the provider (96.26%).

```text
TOTAL                                            14293               543    96.20%        1008                34    96.63%        8764               306    96.51%           0                 0         -
```

Unmodified make package-check cannot yet resolve music-comp-discrete-maths 0.1.0 on crates.io. Separate staging exported the committed trees, added the provider as a temporary workspace member and gave the versioned dependency a local path in the scratch workspace only. Both compiler stages passed. I verified all 172 packaged Rust files against the source and extracted copies in each stage, along with the package hashes and lock checksums. On the first stable attempt the new client stopped while unpacking thiserror 2.0.24 because the shared cache already contained a .cargo-ok file. I preserved that failed attempt under /private/tmp/discrete-maths-stage.jzy4zJWH and reran the entire stable stage offline from the populated cache in a fresh directory. I checked archive identity, lock references, extracted package selection and source equality. The stable stage produced these local archive hashes.

| Archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | 2f5baf7963f1fae1668c35ad69a676243bd1f7b676e9db76da62f2817c7f11e1 |
| music-comp-mt-0.7.3 | 9699373e621f7580f22c102875d447308060e31d6b5ed558bf224cac851c5c1c |
| music-comp-mt-cli-0.7.3 | 97deb6f4da240f8eeb01ddf7bda5ec84d5362dc82739b876f71e8aa843977df6 |

### Regression and music

The archived reproduction passed unchanged. I also replayed the earlier exact consumer, then compared 162,663 existing observation rows, ordered dyad and CLI checks with the new source and staged packages. The source run also checked all 10,668,000 strictly ascending MIDI quartets and reproduced 3,494,016 complete bidirectional cycles. The standalone harmony and transport programs ran on both candidate source and extracted code. All 49 rows of Four Returns and the regenerated MIDI matched the originals byte for byte. The independent reader verified 52 attacks.

An earlier non-graph reference in the geometry guide points to fiber.rs#L232. The unchanged file ends at 231. The positional l1_distance function is at 224. This pre-existing documentation issue is recorded for future physical-voice guide maintenance. The revised graph references resolve.

Local evidence for this run used `/private/tmp/paired-arc05.oY60tb8N/pair.cPqKhU`, `/private/tmp/discrete-maths-stage.cJ11HIBC` and `/private/tmp/discrete-maths-stage.zHV6N2Em` respectively. These temporary paths identify the observed runs. Permanent comparison programs and MIDI fixtures live in the mt-rs planning slice. No GitHub-hosted run, registry publication, release, merge or Arc06 is included.

## Ownership and historical coverage

A site here is a pre-migration production calculation at a named symbol or numbered example layer. Count the shared body once even when several clients call it. Separate laws within one symbol are separate sites. Pure views, documentation, tests and transitive callers follow the owning key. E means extracted into a provider composition, D means delegated directly to an existing operation through the provider or Rust, R means retained musical or compatibility policy. The last column names the observation and the reason for any residual work.

Paths under crates/mt/src/quintal use B for base_space.rs (ae7796a), Dst for distance.rs (1ab8433), G for geodesics.rs (57fab14, 073c5a3 and d2ce453), C for centrality.rs (7ec728e, normalization 2e8cf1f, rename 17870a9). Q denotes the parallel quartal directory. X is crates/mt/examples/oth_ridge_verify.rs (9e0cb32, ecc80f0). Provider names refer to src/graph.rs on the accepted provider unless qualified.

| Key | Old site and law | Sites | Decision and route | Clients and evidence |
|---|---|---:|---|---|
| B1 | B new, simple graph on stable indices | 1 | E · Graph::from_predicate builds petgraph CSR | All BaseSpace callers. 228 nodes and 600 edges, no persistent copy. |
| B2 | B neighbors and internal neighbors_by_index (1ab8433), sorted borrowed row | 2 | D · CSR neighbors_slice | Both verification modules, Q constructors, X and old traversals. Every row and missing source. |
| B3 | B degree, cardinality | 1 | D · CSR out_degree | Individual chord degrees agree. |
| B4 | B degree_distribution, frequency per degree | 1 | E · Graph::degree_distribution reduces CSR degrees | Histogram including zero on independent graphs. |
| B5 | B is_connected, single component | 1 | D · connected_components and empty guard | BaseSpace true, disconnected control false. |
| D1 | Dst bfs_distances and G bfs_dist_only, finite distance labels | 2 | D · unit-weight Dijkstra through distance and distances_from | Dst distance and all_distances_from, G passing_chords, matrix, geodesic and farthest. Every ordered pair. |
| D2 | Dst eccentricity, greatest reachable distance | 1 | E · eccentricity reduces labels | All 228 sources plus isolates. |
| D3 | Dst diameter, greatest eccentricity | 1 | E · diameter over D2 | Eight on this graph. |
| D4 | Dst center, all minimum eccentricities | 1 | E · center over D2 | 54 vertices in index order. |
| G1 | G bfs_with_parents and C betweenness_centrality, predecessor relation in discovery order | 2 | E · Bfs, distance labels, temporary directed graph | Geodesics, counts and C. Parents 5 then 1 disprove sorted order. |
| G2 | G collect_paths, enumerate shortest sequences | 1 | D · all_simple_paths over G1 with direction reversal | G geodesics and geodesic example. 2,101,092 ordered paths. |
| G3 | G bfs_with_parents and C betweenness_centrality, multiplicities | 2 | E · checked sums over G1 | count_geodesics, distances_and_geodesic_counts, C and farthest. Maximum 1,136. Overflow control in provider. |
| G4 | G passing_chords, strict intermediate points | 1 | E · passing_points combines two distance maps | Endpoint exclusion and exact order on all pairs. |
| C1 | C betweenness_centrality, normalized shortest-path share | 1 | E · reverse dependency accumulation over G1 and G3 | saddle_chords, Q centrality, X and farthest. All 228 score bits match. |
| X1 | X Layer 4, both directed incidences of each edge | 1 | E · arcs iterates ordered CSR rows | Orbit quotient. Both directions and within-orbit contributions survive. |
| X2 | X Layer 6, walks of length two | 1 | E · two_step_walks composes CSR rows | 384 qualifying walks, 288 via Q786. Walks through distinct middles count separately. |
| R1 | B enumerate_all and is_adjacent, legal sets and one-semitone exchanges | 2 | R · OTH policy after finite combinations, single_exchange and cyclic forward_distance | 495 subsets give 228 legal chords. Graph construction accepts any predicate. |
| R2 | B BaseSpace debug and serde (89a727e), canonical chord and row projection | 2 | R · wire and diagnostic contract | No cached second graph. Reject malformed rows and unknown fields. |
| R3 | G geodesic_distribution, orbit-labelled buckets and chord ranking | 1 | R · grouping and standard sorting after G3 | CLI run_oth_geodesic_distribution at crates/mt-cli/src/cli.rs. All source profiles. |
| R4 | C saddle_chords and Q centrality.rs (fa499e6), saddle and orbit presentation | 3 | R · chord ranking, quartal rendering and orbit maxima after C1 | Six saddles, crossroads alias, quartal order and fixed equal-score ties. |
| R5 | X Layers 4, 6 and 7, orbit weighting, ridge qualification, label intersections | 3 | R · musical filters over X1, X2 and B2 | Complete output including the pre-existing failed uniqueness assertion. |
| R6 | Q constructors.rs quartal_neighbors (bb076a5) and quintal Orbit::degree (90dce44) | 2 | R · attach quartal intervals or look up fixed orbit data | Borrowed rows and named orbit classifications. No second traversal. |

These 22 keys account for 33 production calculation sites. Eleven extracted compositions cover 13 sites, five delegations cover seven sites and six retained policies cover 13 sites. There are zero unresolved graph candidates. The original fork contributes zero keys and zero sites in all four groups in this scope. The earlier finite and cyclic implementations used by R1 remain credited to their owning arcs.

I traced the files through the cc84e27 directory move by following their history, inspecting blame and searching the original tree at 20c9f2ad846eb3126106c44b4f8b80bb6873fed3. The four graph modules first appear after that fork, with Duncan McGreggor as author. They survive as adapters at their current paths. The old private traversal bodies and indexed-neighbour escape hatch have no independent consumers after migration. The provider NOTICE records the source line of descent. The existing MIT notices and credits remain in the packages.

The quintal and quartal module roots are re-exports or construction views. Display, duality, both verification modules, harmonize candidates and functional labels, and orbit_progression use the chord catalogue or delegated neighbours. They retain naming, lookup, transposition, voicing or checks against musical laws. The distance_matrix example (75aec9f) consumes D1. The geodesic example (06fec42) consumes D1 and G2 before choosing physical registers. The farthest example (9e0cb32) consumes D1, G3, C1 and R4. The ridge example uses B2 for direct-neighbour tests as well as X1 and X2. Its voicing checks and the assignment and top-k performance searches remain outside the graph calculation. Arc06 owns the latter searches. Legacy fixture calculations in tests are independent checks. No graph backend is exposed in mt-rs signatures.

### Why the remaining graph arithmetic exists

I reviewed the [petgraph 0.8.3 algorithms](https://docs.rs/petgraph/0.8.3/petgraph/algo/index.html), the CSR implementation and traversal order. The important distinction is between counting shortest paths and generating them. Unit-weight Dijkstra gives the distance labels. Petgraph BFS fixes the order among parents at the same depth. From the target, follow only edges that reduce distance by one. Every path to the source must then be shortest, so petgraph's [simple-path iterator](https://docs.rs/petgraph/0.8.3/petgraph/algo/simple_paths/fn.all_simple_paths.html) supplies the ordered sequences. Using the full cyclic graph would also visit detours.

For counts, sum the parent counts in discovery order, starting with one at the source. For centrality, distribute each vertex's dependency in reverse order in proportion to those counts. Normalise by (n−1)(n−2) because both directions contribute. Enumerating and filtering every path to recover these numbers would make the overflow case impractical. A count can overflow even though the distance fits easily. The provider therefore checks the additions and keeps ordinary distance and reachability independent of the count. The verified bound on this musical graph allows the existing mt-rs return types to remain intact.


## CC · Intake

### Paired consumer intake

Private export /private/tmp/arc05-consumer-cc.1Koi9uMY/mt at 974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c; provider export at 8e6cd5266a6b7bc0298403eef1754bc609b44ad7. Planning b2623d07d2b5737677d75a78879225848191c3db and c900193230e9bd3f92462870e48038fe95115bc5. Read both complete issued handoffs, plans and ledgers, accepted provider plan and CDC verification, both arc plans/ledgers, required project sections and mt planning AGENTS.md. Read mt CLAUDE.md, full four quintal graph modules, quartal centrality and reexports, accepted provider graph.rs, full distance_matrix/farthest/oth_ridge_verify, geodesic/orbit_progression selection and dependent helpers/tests. Read Makefile and CI gate sections, development guide, required Rust API/error/anti-pattern and prompt intake/correction sections. Supplement iteration 01 at 5dd62ba/7f5bba7 read and applied to guide and distance_matrix introduction.

Complete git grep of graph symbols across source, CLI, examples, tests and docs produced 532 matching lines in callers.txt. Followed relevant implementation bodies, tests and wrappers; historical log/pickaxe for graph operations identifies Duncan McGreggor and the original fork has no quintal graph modules. Further per-operation dispositions belong in close.md.

The slice plan requires the stable musical chord list and borrowed rows to remain observable while the accepted provider owns graph storage and traversal. Project canonical Debug/serde from CSR rows, validate exact wire identity, preserve missing/self behavior, narrow distances and counts with checked conversions based on diameter 8 and maximum count 1136. Preserve BFS predecessor order and exact centrality arithmetic through provider; stabilize only previously unspecified saddle/farthest ties. Ridge quotient and two-step walks use provider arcs/walks, with orbit and physical policy retained locally. No provider or versioned manifest edits. Focused gates are ours, full populations and paired native/staged evidence belong to Sophie and CDC. The baseline Q686 unique-stability hypothesis remains visibly false.

Supplement iteration 02 at 84a07eb/ce6ed0d read and applied to the three root README traversal claims. Removed the unused BaseSpace::edges wrapper after caller review.

## CC · Implementation and proposed evidence

### Paired graph adoption · CC proposed delivery

Private export `mt` of mt-rs `974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c`; provider export `8e6cd5266a6b7bc0298403eef1754bc609b44ad7`. Proposed patch `mt.patch` SHA-256 `65d31335784bea81e13c6407a42c685cda9222dcfbdb86909a37373208763cfb`. Read the paired packets and supplements as recorded in `intake.md`. Both source checkouts, indexes and manifests remain untouched. Private Cargo home links only the registry cache and patches the provider to the accepted export. No commits or publication were performed.

#### Ownership and caller dispositions

The complete baseline symbol search is `callers.txt` (532 matching lines across source, CLI, examples, tests and guide). It includes documentation and imports as well as calls. Relevant bodies and their dependent helpers were inspected.

| Source or operation | Disposition and reason |
|---|---|
| quintal/base_space.rs enumeration, chord indexing and is_adjacent | Domain retained. Legal musical stacks and one-semitone PC exchange define this graph. Canonical chord order is unchanged. |
| BaseSpace adjacency construction, neighbors, degree, histogram and connectivity | Moved to provider Graph. CSR rows are borrowed directly. Debug and Serde transiently project rows into the historical shape. Wire validation compares canonical indexed chords and rows and retains the mismatch error. No persistent duplicate adjacency. |
| quintal/distance.rs distances, all-distances, eccentricity, diameter and center | Moved to provider. Convert distances with checked narrowing using the canonical diameter bound. Map missing and disconnected results to the existing public forms. |
| quintal/geodesics.rs enumeration, counts, passing and source profiles | Moved to provider shortest paths, distances/counts and passing points. Stable indices map back to musical chords. Preserve source inclusion, sorting, orbit buckets, integer accumulation and missing/equal endpoint behavior. Count conversion is checked. |
| quintal/centrality.rs Brandes and saddle selection | Provider computes scores; musical map, top six and deprecated alias remain local. Exact score ties now use ascending chord order as authorized. |
| quartal/centrality.rs and quartal/mod.rs | Unchanged delegation and musical orbit labels/ranking through quintal adapters. Updated the centrality ownership explanation. Quartal reexports preserve public behavior. |
| quintal/display.rs, duality.rs, verification.rs and mod.rs | Unchanged wrappers or musical formatting, duality and invariant checks over public graph views. Reexports remain intact. |
| quartal/constructors.rs and verification.rs | Musical construction, interval complements and checks remain local. Graph queries inherit provider behavior through shared views. |
| harmonize/candidates.rs, functional.rs and mod.rs | Musical candidate selection and physical/functional policy retained. Graph callers use existing public wrappers. Physical voice optimization belongs to Arc06. |
| examples/distance_matrix.rs | Requests provider-backed distances through the public adapter; CSV ordering and rendering retained. Updated algorithm description. |
| examples/geodesic.rs | Public distance and ordered paths delegate through quintal; endpoint selection, rendering, MIDI and failure handling retained. |
| examples/orbit_progression.rs | Public base space supplies graph-backed membership/selection. Orbit progression and physical voicing remain musical policy. |
| examples/farthest.rs | Public metric/centrality adapters; stabilize formerly unordered farthest bucket and exact saddle ties. Preserve values and all other output. |
| examples/oth_ridge_verify.rs | Layer 4 consumes directed provider arcs, retaining orbit multiplicities, within-orbit arcs and local normalization. Layer 6 consumes ordered two-step walks, including distinct middles, then applies endpoint/ridge/connector policy. Layers 1–3 retain orbit and inversion checks, Layer 5 retains saddle selection through the adapter, Layer 7 retains categorical reachability/intersection over provider neighbors, Layer 8 retains physical voicing comparisons. These are walks, not shortest-path substitutions. |
| mt-cli/src/cli.rs | Existing geodesic-distribution adapter, argument validation and rendering retained. |
| tests/quintal and tests/quartal | Existing public contract tests retained, including malformed canonical wire cases. Added independent all-row adjacency and borrowed-row, arc/walk order and Debug checks, fixed musical BFS parent-discovery route, and exact saddle tie order. |
| README, development guide, OTH guide | Corrected traversal and ownership descriptions and source anchors under the issued supplements. Preserved musical examples and limits. Action and both development-guide provider pins advanced together. |
| Cargo.lock | Updated using the private provider patch; added only provider-transitive petgraph dependencies. Versioned manifest unchanged. |

#### Provenance

Git `log --follow`, blame and pickaxe traced the graph across directory move `cc84e27`. Duncan McGreggor authored base graph `ae7796a`, distance/metrics `1ab8433`, geodesics/passing `57fab14`, distribution `073c5a3` and `d2ce453`, centrality `7ec728e`, saddle naming `17870a9` and normalization `2e8cf1f`. Later canonical validation includes `89a727e` and finite-operation adoption `ed3680f`. The original fork `20c9f2ad846eb3126106c44b4f8b80bb6873fed3` has none of these quintal graph modules. Example history includes `9e0cb32`. The musical code remains attributed to its existing history.

#### Focused evidence

Full command output is `check.log`, with script `check.sh`. All commands below exited 0 under the stable compiler.

- `cargo fmt --all -- --check`
- `cargo check --locked --workspace --all-targets --all-features`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked -p music-comp-mt --all-features --test tests -- quintal::` — 310 passed.
- Same test command with `quartal::` — 114 passed.
- `cargo test --locked -p music-comp-mt --all-features --examples` — 34 passed across example test binaries.
- `cargo metadata --locked --format-version 1` and `cargo tree --locked -p music-comp-mt --edges normal` — passed. `metadata.json` and `tree.txt` identify the private accepted provider and registry petgraph 0.8.3. Source versioned dependency remains unchanged.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps` — passed.
- Individual new focused tests passed before the suite. `git apply --check` and `git apply` on a fresh baseline export passed, followed by exact directory equality with the candidate.
- Release example output compared with a private baseline export. `distance_matrix` has 51,757 lines including header and matches byte-for-byte. `geodesic --list-all` for Q777/C3 to Q686/C3 and `orbit_progression` for Q777/Q686/Q786 match byte-for-byte. `oth_ridge_verify` matches byte-for-byte and retains `[FAIL] Q686 is the *unique* max-inversion-stability orbit` at line 99. The process exits 0. Baseline and candidate outputs are saved beside this report.
- The first farthest comparison failed because it normalized saddle rows but omitted the previously unordered farthest chord bucket. Inspection identified only bucket reordering. Comparing the bucket as a multiset and the remaining text exactly passed. The candidate stabilizes both permitted unordered outputs.

#### Proposed ledger dispositions

These are CC proposals pending Sophie integration and CDC verification. The full populations and staged/native matrices remain independently owned by Sophie and CDC.

| Project01 | Proposed evidence |
|---|---|
| S01 | Provider/action/development pins and private locked package IDs verified; ownership and all callers recorded above. |
| S02 | Delegation and focused contract tests pass. Independent exhaustive 51,984-pair, 2,101,092-path, 228-profile and score-bit evidence pending. |
| S03 | Provider-backed arcs/walks and local policy inspected; exact ridge stdout matches baseline with the known stability diagnostic. Independent multiplicity totals pending. |
| S04 | Focused stable gates pass. Full dual-toolchain native and extracted staging pending. |
| S05 | Provenance and example output comparisons above; full CLI/dyad/MIDI and pair verification pending. |

| Project08 | Proposed evidence |
|---|---|
| S01 | Canonical storage, Debug, borrowed rows and malformed wire controls retained; focused suite passes. |
| S02 | Graph adapters and fixed route test pass. Exhaustive ordered pairs, profiles and path-order comparison pending. |
| S03 | Centrality, tie, quartal and wrapper tests pass. Full score-bit and metric comparison pending. |
| S04 | Complete example comparisons and ownership review above; independent graph-operation totals pending. |
| S05 | Full native, staged, extracted, CLI, dyad and existing-music gates pending. No provider defects observed in focused checks. |
