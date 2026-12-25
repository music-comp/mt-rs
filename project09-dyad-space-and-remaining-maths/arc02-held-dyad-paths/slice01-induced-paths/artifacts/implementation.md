# Arc02 Slice01 CC intake

Inputs read from private dm a46a747a0a2c6034a7114f6289bcb81bff37591f (release/0.1.x), mt 885b0715ac20e323bef38575f7308e9ab3d0d433 (release/0.8.x); both clean. Planning heads 4d6e72229952b75ec962960e395865ffc1607f7f and 2fc5d38996b2789dc7f31c8d9aa5665ab59ad122. The planning worktree has unrelated untracked Project07 readme smoke binaries; left untouched.

Read both arc plans and ledgers, slice plans, ledgers and prompts (arc02-held-dyad-paths/slice01-induced-paths), planning AGENTS.md, both project-plan.md lines 22–48, project02 artifacts/dyad-space.md lines 45–67, dm/src/graph.rs lines 1–411 and mt/crates/mt/src/oth/dyad_space.rs lines 1–160. Read local CLAUDE.md, mt docs/discrete-maths-development.md, graph and DyadSpace README blocks, guide 05, graph and dyad integration tests, module exports. Read engineering-methods guide 07 and consulted Rust guidance on public types, errors, idioms and documentation. Verified petgraph 0.8.3 NodeFiltered::from_fn, astar and has_path_connecting against local crate source. Graph uses Csr with usize node IDs and sorted adjacency, existing shortest_paths uses BFS predecessor order. DyadSpace catalogue has 30 validated unordered dyads and 228 formal compatibility edges. Existing dependency petgraph 0.8.3 (std, no defaults) is in provider manifest and both locks; mt manifest uses music-comp-discrete-maths 0.1.0. Baseline git grep in tracked mt returns .github/actions/discrete-maths/action.yml:9, docs/discrete-maths-development.md:4,24, docs/skills/library/guides/12-maintenance-and-release.md:73. Only these pin locations may change. No lock or version change intended.

## Contract readback

* DS01 (slice ledger): validate each supplied index in input order, then sort/deduplicate, retain isolates and map compact indices back to parent. Existing Graph::shortest_paths on the restricted graph preserves its order. Empty and duplicate selections remain valid.
* DS02: validate source then target; disconnected gives None and identity gives Some(empty). For connected distinct endpoints, any mandatory internal vertex belongs to a single witness path. Delete each such candidate using a petgraph node filter and test reachability over the full remaining graph. Longer bypasses count. Sort the result by index.
* DS03: retain CSR and petgraph traversal and connectivity, no hand traversal or all-path enumeration for cuts. A witness plus at most its length in filtered reachability checks bounds work; document costs.
* DS04: standalone README example, test native public API, lint and check dependency and docs. Root owns package and wider matrix verification.
* MS01: fixed held dyad identifies each incident chord by its compatible partner. Build one semitone-exchange motion graph on the 30 catalogue vertices and induce on compatible partners. Motion requires one pitch class retained and the other moved ±1 mod 12. Ascending catalogue order preserves identities.
* MS02: check start before finish, return NotPartner for either invalid partner and Unreachable for disconnected valid endpoints. Map both directions around provider shortest paths and separators, including identity and empty cuts.
* MS03: C–G held, D–A to B–F♯, eight six-step routes through F–B♭, the sole internal separator. Restore full chords with chord(held, partner); voice C3 G3 throughout. Formal connectivity makes no listening claim.
* MS04: update all three pin locations to the committed provider, retain examples and verify scoped dependency resolution and existing behaviour. Independent tests compare chord-space adjacency and deletion across all held views. Root owns full matrix and package gates.

## Proposed dispositions and evidence

Provider d289b5e39af572d84fdafc9ba6f81d337f7ff028 and adopter a14d71d15e627f5c074773c4616fb349b5ec3640 are proposed for independent review.

* DS01 proposed done. tests/induced.rs enumerates all simple graphs of order 0 through 5 and all vertex subsets, with reversed and duplicated input, checks parent/local maps, edges, isolates, distances, path endpoints and steps, and parent preservation. Invalid input order and empty selection checked separately.
* DS02 proposed done. All ordered pairs compared with independent adjacency-list deletion BFS; explicit disconnected, identity, off-path articulation, longer bypass and endpoint error cases.
* DS03 proposed done. Graph::separators_between uses petgraph astar for one witness, NodeFiltered and has_path_connecting for each internal candidate. No production hand traversal or enumeration of all paths for cuts. Complexity and longer bypass semantics documented.
* DS04 proposed done for CC scope. Standalone README example and public docs tested; root owns package and broader matrix. No version or dependency changes.
* MS01 proposed done. Tests enumerate legal chords independently and compare each held view with complete chord-set single-semitone motion, including octave wrap. 30 views, 456 vertex occurrences, 600 edges and 7044 ordered pairs checked.
* MS02 proposed done. Independent BFS predecessor events and recursive route reconstruction compare ordered routes. Independent deletion BFS checks separators. Invalid start and finish, identity and unreachable branches checked where applicable.
* MS03 proposed done. C–G held, eight seven-vertex routes from D–A to B–F♯, F–B♭ sole internal separator. README and guide voice the selected route with C3 and G3 sustained and recover chords. Formal connectivity only.
* MS04 proposed done for CC scope. git grep old provider SHA returned no tracked matches. New SHA occurs in the action and two development guide references. Scoped private patch resolves provider. Root owns package and broader matrix.

Commands used private CARGO_HOME, separate private CARGO_TARGET_DIR, CARGO_NET_OFFLINE=true, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, RUST_TEST_THREADS=2. Provider cargo fmt --all, cargo clippy --all-targets --locked -- -D warnings and cargo test --locked passed. Adopter cargo fmt --all, cargo test --locked -p music-comp-mt --test held_dyad_space and cargo clippy --workspace --all-targets --locked -- -D warnings passed. Adopter cargo test --workspace --all-features --locked started, log luna-mt-workspace.log. New README and guide blocks each passed rustdoc --edition 2024 --test -D warnings against private built libraries.

Initial provider compile failed on use of graph::NodeIndex with CSR; corrected to usize. Clippy identified a collapsible conditional and two index loops; corrected and rerun clean. Initial adopter compile failed on a temporary borrow; bound DyadSpace first. Initial standalone rustdoc invocation defaulted to edition 2015; rerun with edition 2024 passed. All changes remain within assigned paths. No remote writes or publication.

Adopter cargo test --workspace --all-features --locked completed successfully (exit 0).
