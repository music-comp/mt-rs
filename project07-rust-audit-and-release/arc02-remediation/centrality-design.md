# Provisional undirected centrality repair

Status: stable CDC proposal for root review, 2026-12-08. This is readiness/design work for RUST-004, not an issued CC assignment, an accepted API change or source acceptance. Source inspection uses immutable Git objects at `c5b8af857c3bfff3639cb44eff716b249dd5ce48`. No changing live `.7` source or target was read or built. CC owns slice 02 source/build activity; its active records are untouched. No new slice directory or prompt is created.

CDC is Operator-selected OpenAI GPT 6.1 Sol High. Root owns transport/Git and contributor ownership; CC remains OpenAI GPT 6 Luna High. The future centrality increment must revalidate the actually accepted predecessor, including the checked storage and canonical BaseSpace ingestion interfaces, before its detailed prompt is issued. The current arc places centrality after the two checked-OTH deliveries. This proposal does not change that sequence.

## Mathematical contract and exact repair

For a vertex v, let sigma(s,t) be the number of shortest paths between endpoints s and t, and sigma(s,t;v) the number whose **interior** contains v. Endpoints equal to v are excluded. The absolute, unnormalized undirected betweenness is

`B(v) = sum over unordered s<t, s!=v, t!=v of sigma(s,t;v)/sigma(s,t)`.

The existing public function promises the dimensionless normalized fraction

`b(v) = B(v) / C(n-1,2)`.

There are C(n-1,2) possible unordered endpoint pairs after excluding v; no endpoint contribution is added. For the connected canonical graph n=228, this denominator is **25,651**. This is not division by the graph's edge count, all C(n,2) pairs, the number of paths, a maximum observed score, or an orbit's cardinality. The graph is undirected. Every vertex's normalized value lies between zero and one, but that loose bound alone cannot detect the existing defect.

The current Brandes loop accumulates ordered source/target contributions: its `cb[v]` equals **2*B(v)** because each unordered pair appears in both directions. Recommend the one-line numeric repair in `quintal/centrality.rs`: keep that accumulation unchanged and divide by `(n-1)*(n-2)` rather than half that amount. For n=228 the actual denominator of the current ordered accumulation is therefore **51,302**. Equivalently, one could halve the raw accumulated sum before dividing by C(n-1,2); the recommended implementation uses the full ordered denominator so the convention is visible in one place. Do not apply both corrections.

Retain `betweenness_centrality(&BaseSpace) -> HashMap<PcChord,f64>` and all aliases/views. Do not add a raw-score API, normalization enum, directed-graph mode, graph injection route, new dependency or approximation. Callers wanting absolute scores can understand the documented definition; this repair does not create a second public return format. Every currently returned numeric score becomes half its prior value within floating-point rounding. This is the intended correctness change, while all set/graph/stack meanings remain intact.

Preserve the BFS, predecessor lists, shortest-path multiplicities, reverse dependency recurrence, graph enumeration and indexing. No Brandes rewrite, parallelism, cache, type-width/performance project or graph refactor is needed. The accepted metadata design makes BaseSpace a canonical 228-vertex graph; this increment should not reopen its serde loophole to construct synthetic small graphs. Arbitrary or forged graph states remain the separately owned semantic-ingestion concern, not an excuse to expand this numeric repair.

## Existing evidence and new exact expectations

The accepted RUST-004 diagnosis already independently reproduced the factor of two over every vertex, with 228 vertices, 600 undirected edges, old maximum 0.09127666846934437 and definition-based maximum about 0.0456383342346722. CDC's original Python path-fraction oracle and root's separately executed results remain in the existing Arc01 first-slice artifacts; they are not rewritten or relabeled as fresh implementation checks.

For this proposal, CDC reused that mathematical construction and derived **all 228 exact rational expectations** without importing production Rust or using Brandes' dependency recurrence. The reproducible calculation is `artifacts/centrality-prerequisites/derive_expectations.py`; complete values and exact numerators/denominators are in `expected.json`, SHA256 `d504d7ad485941d0f18f34e472343926d1e458b5371378fe6890858cf3eb566c`.

The derivation enumerates all C(12,4)=495 sets and independent permutations with legal upward fifth steps 6..8, obtaining 228 legal sets. It builds undirected edges by the independently stated shared-three-PC/single-semitone rule. For each source, ordinary BFS obtains distances and path counts. For each v and unordered endpoints excluding it, distance additivity identifies through-v shortest paths; the count is sigma(s,v)*sigma(v,t), divided by sigma(s,t). Fraction arithmetic sums those values exactly, then divides by 25,651. No production centrality output or recurrence supplies an expected score.

The complete mathematical results are 228 vertices/600 edges, diameter 8, maximum shortest-path multiplicity 1,136, fourteen distinct exact score values, and maximum normalized score **0.045638334234672145** when converted from the exact rational. Its few final-bit differences from the earlier floating-point oracle are ordinary accumulation rounding, not a revised musical or normalization policy. Recommend absolute tolerance **1e-12** for per-vertex comparison with this exact reference converted to f64; it is generous relative to observed roundoff and decisively rejects doubling.

The exact six maximum-score sets, in lexical order for the *fixture only*, are:

```text
[0,2,6,8]  [0,4,6,10]  [1,3,7,9]
[1,5,7,11] [2,4,8,10] [3,5,9,11]
```

They remain the Q686 quintal / Q646 quartal saddle members. Fixture order does not introduce a new public tie order.

A second, independent scalar identity is useful for a discriminating unit test. Summing betweenness over interior vertices counts d(s,t)-1 interior positions on every shortest path, so

`sum_v b(v) = sum_{unordered s<t}(d(s,t)-1) / C(n-1,2)`.

The independently derived numerator is **94,686**, giving exact normalized total **94686/25651**. The old implementation returns twice that total. Assert the production sum against this literal ratio with absolute tolerance 1e-10; also independently compute the numerator from actual graph distances when exercising composition. This test does not recite the normalization implementation: its oracle follows a different combinatorial counting identity. Together with the full per-vertex path-fraction oracle, it avoids adding an otherwise unnecessary graph/algorithm seam solely for tiny synthetic fixtures.

## Caller, documentation and test trace

A complete case-insensitive tracked-tree query at immutable c5 found **109 matching lines across thirteen paths**. The exact command/population and full results are `artifacts/centrality-prerequisites/{query.json,callers.log}`; all 109 returned lines were inspected. This is lexical coverage plus owning-body inspection, not a compiler-derived call graph. The full two centrality modules, complete canonical BaseSpace implementation, both full centrality test files, the entire farthest example, relevant ridge aggregation and all affected test/README bodies were loaded. The existing Cargo manifest confirms serde_json is already an unconditional dev dependency; using it to read an expected-value test fixture does not add a runtime or feature dependency.

| Current owner/caller | Actual contract and recommended disposition |
| --- | --- |
| `quintal/centrality.rs` | Only numeric production change is the normalization denominator. Explain raw unordered B, ordered accumulation and normalized b; replace stale saddle ~0.139 prose with the independently derived ~0.0456383342 fraction. Keep the deprecated crossroads alias. |
| `quartal/centrality.rs` | Delegates shared scores and aggregates each orbit's maximum. Preserve its code and exact enum-order tie break; clarify that returned values are normalized fractions, not raw counts or orbit averages. No second normalization. |
| `quintal/mod.rs`, `quartal/mod.rs` | Public re-exports/aliases remain unchanged. The quartal bare centrality view is perspective invariant. |
| `tests/quintal/test_centrality.rs` | Replace the false loose ~0.091 assertion and its unsupported normalization/paper rationale with correct literal/rational expectations. Retain membership/count/orbit/range/invariance/alias assertions and add full-value/global-identity checks. |
| `tests/quartal/test_centrality.rs` | Remove the stale ~0.139 comment; validate each orbit maximum numerically against the corrected shared scores/reference, preserving descending order, all fourteen labels and Q646 first. Compare saddle membership sets, not an unstated intra-tie Vec order. |
| `tests/quartal/test_quartal_quintal_identity.rs` | Preserve the six degree-8/Q686↔Q646 saddle identities and shared-distance checks. No changed expectation is needed merely because scores are halved. |
| `tests/quintal/test_display.rs` | All six saddle members must still render as legal selected stacks with the same sets. Do not change rendering/stack-selection policies to fit numeric output. |
| `tests/quintal/test_geodesics.rs` | Existing summit-versus-saddle distance profiles continue using a returned saddle member; all six are valid choices. Preserve actual distances/counts/distributions, not an accidental HashMap first member. |
| `examples/farthest.rs` | The real printed six-decimal score becomes approximately 0.045638. Graph distance distribution, farthest sets and geodesic counts stay unchanged. Execute the actual example and interpret its unordered saddle lines by PC membership. |
| `examples/oth_ridge_verify.rs` | Orbit means scale by one half; its maximum-mean orbit remains Q686. Preserve actual exploratory failure claims and all noncentrality checks. No new theory acceptance is inferred from its exit status. |
| Root README | Current fence checks saddle count and other geometry, not a hard-coded numeric centrality. Add a concise corrected-normalization note/example where useful, retain its complete executable public geometry example and run the actual edited fence. |
| `CLAUDE.md:71–72` | Existing architecture guidance correctly distinguishes shared centrality infrastructure and perspective-specific narration. Preserve it; no centrality normalization constant or changed signature is present. This file is explicitly included in this query, unlike the earlier core caller projection. |

No CLI source, manifest, Make or CI caller appears in this complete query. Revalidate after accepted predecessors rather than treating this as future proof. Archived designs/papers are historical context; do not edit original source references, invent a paper-specific normalization explanation, or add CHANGELOG.md.

## Ranking and ties

Multiplying every finite score by the same positive half preserves all strict pairwise rankings and exact floating-point equality relationships here. Keep the accumulation order unchanged, so this repair does not reorder near-equal scores by changing arithmetic traversal. Do not round scores, add epsilon ordering, force theoretical orbit equality or sort pitch classes to impose an unrequested tie rule.

`saddle_chords` sorts by score only after HashMap iteration. Its public contract promises the top six members, not a stable order among them. Verify exact six-member membership, uniqueness and maximum-score agreement, not repeated-run Vec identity. The current alias and quartal equivalence tests compare independently recomputed Vec values; recommend aligning those assertions with their actual membership contract via sorted copies or BTreeSet plus length, without changing the production sorter. This is a deliberate correction of an overstrong incidental test assumption, not weakened saddle membership proof.

`quartal_orbits_by_betweenness` explicitly resolves equal returned maxima by QuartalOrbit declaration order. Preserve that comparator exactly. The canonical reference has fourteen distinct exact score levels, so it supplies no artificial cross-orbit tie fixture; unchanged comparator inspection establishes policy retention. Do not add a public/custom graph route or private sorting abstraction merely to synthesize a tie. The full corrected numeric maxima and actual rank order still receive public checks.

## Concrete future proof and usable boundary

Recommend one bounded usable centrality increment, after accepted-source revalidation. Its implementation changes the denominator and active explanatory prose, strengthens the existing test tree and runs real consumers; it does not refactor graph or Brandes. No new arc/slice ID or assignment is enacted here.

1. In the owning module's unit tests, invoke the actual canonical production function and assert the independently derived total 94686/25651 and maximum ~0.045638334234672145. Both fail against the old doubled values. The global identity and the per-vertex oracle provide different checks; passing only nonnegative/≤1 or pairwise rankings is insufficient.
2. Through the public API, compare the key set and all 228 returned values against the complete exact-reference fixture, converting its rational or supplied derived decimal values to f64. Use the stated tolerances and assert fixture population/unique PCs; do not silently skip missing keys. The expected table must retain independent derivation/provenance, not be generated by running the repaired implementation. Existing serde_json dev support permits fixture ingestion without enabling the library serde feature.
3. Reuse the existing independent geometry oracle and its source/command records for graph preservation. Compare all canonical chord sets/adjacency to the independent rule and all 51,984 ordered distances/path counts (including self pairs) using the existing BFS-based consumer approach; confirm 228 vertices, 600 edges, diameter 8 and max count 1,136. Adapt a candidate consumer to accepted getters in its new evidence home rather than overwriting historical probes. No source algorithm or graph fixture rewrite is necessary.
4. Assert the six literal saddle sets, aliases' membership and quartal interval pairing. Compare all fourteen quartal maxima against the corresponding corrected shared vertex scores/reference and retain Q646 first and current descending order/tie comparator. Exercise public transposition/inversion orbit invariance with numeric tolerances; do not pretend exact floats are rational identities.
5. Execute farthest and ridge consumers and the actual full geometry README fence. Verify scores versus their correct definition while preserving distance/ranking/stack output and actual research caveats. Run affected centrality/display/geodesic tests and the required full native workspace, isolated feature, lint/docs and direct truthful coverage gates on the eventual candidate. Source inspection and real expected-value assertions remain necessary even if native coverage passes.

The earlier audit already demonstrated the graph and shortest-path math; this preservation proof is a bounded regression check of the affected numeric/public feature, not a second whole-codebase audit. There is no benchmark or broad performance investigation. Changing normalized numeric values is intentionally visible to callers; release/migration prose should say they were doubled and are corrected, while the API/shape and harmonic/graph ordering policies remain the same.

## Guideline application, limits and readiness

Current installed Rust 2.0.0 remains authority. API-20 and documentation DC-01/DC-04/DC-05 support precise public definitions and actual consumer examples; API-18 keeps optional library serde unchanged; API-39 supports the existing canonical validated graph boundary rather than a new arbitrary-graph surface. Testing 01/03 and work-verification distinguish an independently derived numeric oracle, actual runtime consumer, coverage gate and accepted source identity. The author has reloaded these applicable sections in the current planning/review context. PF-01 does not justify a new benchmark: this is a proven normalization defect, and the proposal makes no measured performance claim or optimization change. Engineering-methods guide 07 requires exact source/caller revalidation and meaningful oracles before the eventual packet; this proposal does not substitute for that step.

Fresh evidence in this proposal is immutable source/query inspection and exact pure-Python mathematics only. No Rust candidate was built or modified. Root's original independent centrality observations remain separately attributed. Before any slice/prompt: pin the actual accepted predecessor, reread current centrality/BaseSpace/callers/tests and their directives, rerun the complete query, reconcile this numeric-only plan with accepted graph ingestion and current framework records, then detail allowed paths/gates/row ownership. Stop this preparatory work for the frozen slice 02 correction review when root supplies its identity. All implementation, independent acceptance, higher-scale composition and final Operator gates remain outstanding.
