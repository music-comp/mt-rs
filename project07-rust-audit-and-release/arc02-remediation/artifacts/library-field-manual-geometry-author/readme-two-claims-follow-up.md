# Bounded static follow-up: two README claims

Role: selected CDC static author, OpenAI gpt-6.1-sol/high. Inputs only source `e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d` and planning `49cf19f`. This is a narrow author recommendation for Root's future Slice14 documentation decision, not a new finding, repository audit, product change or acceptance. Original 27 author artifacts and both guide drafts are unchanged.

## Geodesic maximum: 298 is source-specific, 1,136 is the preserved global maximum

**Recommend a narrow correction to README.md:171.** It currently says “geodesic enumeration (up to 298 shortest paths)” inside the general metric-space feature bullet, without naming the source or target-distance restriction.

Current source/test meaning:

- `crates/mt/src/quintal/geodesics.rs:15–56` counts shortest paths by the complete predecessor-layer BFS recurrence, with no 298 cap. `count_geodesics` at 152–169 returns that target's count; the path enumeration uses the same parents/counting population.
- `crates/mt/tests/quintal/test_geodesics.rs:130–145`, `test_geodesic_max_at_distance_7`, takes **only source [0,2,7,9] (C–G–D–A)** and **only distance 7 targets**, then asserts 298.
- The same file's `cgda_max_sigma_at_d_7_lives_in_q867` at 275–298 asserts 298 for that source's distance 7 bucket and two tying Q867 targets. The tests do not state a global 298 bound.

Exact retained proof origins at planning49cf19f:

1. `project07-rust-audit-and-release/arc01-diagnosis/slice01-oth-representation/artifacts/cdc-public-probe/src/bin/geometry.rs:3` visits all 228 source × 228 target pairs, comparing `distance`/`count_geodesics` against `distances_and_geodesic_counts`, and emits `GRAPH_JSON`.
2. Its complete `geometry-oracle.py:1–27` independently constructs legal sets/adjacency, completes BFS distances, then separately accumulates counts by predecessor distance layers; it compares every native observation row. Adjacent `geometry-oracle.json:1–9` records 51,984 ordered pairs, 0 distance/count mismatches,diameter 8 and maximum_geodesic_count 1136.
3. `arc01-diagnosis/slice03-geometry/cdc-verification.md:3–14` attributes the independent root reproduction to source 30e9aaf (code-equivalent 12dc43f), accepts **bounded diagnosis**, and records the same 51,984 / 1,136 result. It is not release acceptance.
4. `arc02-remediation/slice04-centrality-normalization/cdc-verification.md:131` accepts bounded centrality candidate 3. Its line 161 explicitly retains this all-pairs proof at its original identity, with accepted03/89a applicability, rather than claiming a fresh candidate 3 Rust all-pairs run. Supporting `artifacts/cdc-review-iteration-2/geometry-retention.json` identifies exact protected input hashes; `artifacts/cdc-review-iteration-3/preservation.json` retains their applicability under the final README-only delta.

This follow-up queried both raw historical native logs as structured data, without executing their code. The CDC log has SHA256 `855522e81520ced9b03f36fe9db569b1c130bcffdb1f4f106bdca6fa1b540f0c` and GRAPH_JSON at line 4; the independently reproduced root log has SHA256 `e524ffa7c898682cf0f43c89ae37fd4c8285a664d79abe68e19f3278769733c4` and GRAPH_JSON at line 1. Their entire 228-row GRAPH_JSON arrays are equal. These are **different log identities**, not one relabeled log. All 51,984 stored counts/distances were queried; maximum is 1,136 at 12 ordered pairs. One literal witness is source [0,1,4,9] → target [3,6,7,10], distance 8, count 1,136. C–G–D–A's maximum over all its targets is 298, also its distance 7 maximum.

I also hashed the immutable e0d `quintal/{base_space,types,stack,geodesics}.rs` and compared each with the exact protected hash in retained C2 geometry proof: all four are byte-identical. That checks the actual graph/legality/count owner applicability at this pin; it is not a native run. Full values and exact paths are in `readme-two-claims-observations.json`.

Suggested replacement phrase, if Root retains the numbers: **“geodesic enumeration and counting (up to 1,136 shortest paths across canonical graph pairs; up to 298 from C–G–D–A)”**. Alternatively, omit the bound from this compact feature list and leave exact source-qualified values in the guide. Final14 should reconcile against final13 before publication. There is no source-algorithm defect established here.

## Fiber-cycle comparison: exact octave-aligned tuples, not projection alone

**Recommend a narrow clarification to README.md:176.** Its final clause currently says “fiber-cycle comparisons use pitch-class projections, not finite MIDI-tuple equality”. That can correctly warn that opposite-direction arrays are not unshifted-equal, but it understates and misdescribes the current **reversal checkers**. The06draft teaches exact tuples **after a specified octave alignment**, not Dk=Uk or equality of arbitrary quintal/quartal root cycles.

Actual e0d contracts and discriminating tests:

- `crates/mt/src/quintal/duality.rs:23–32` specifies `D0=U0` and `Dk=U(4−k)−12` voicewise for k 1..3, comparing only the required four-element cycles. `t1_reversal_equivalence` at 43–50 constructs U0..3/D0..3, then `physical_reversal_matches` at 52–64 compares the actual pitches, widened to i16 before subtracting12.
- The inline negative test at 111–122 replaces D1 with[57,62,72,79], asserts equal PC projection and unequal physical pitches, then asserts the checker rejects it. This directly rules out projection-only comparison.
- `crates/mt/src/quartal/duality.rs:11–34` delegates the same actual tuple check and maps its error, rather than implementing a weaker PC-only check.
- `crates/mt/tests/quintal/test_duality.rs:91–144` pins complete low/high finite cycles for both wrappers and expects Ok(true). Lines146–165 pin a required-step error at MIDI−3 for both wrappers. The unused fourth successor/predecessor is not constructed by the reversal checker.
- `crates/mt/tests/quartal/test_quartal_quintal_identity.rs:44–62` explicitly asserts the voicewise uniform-octave relation. Other projection-level tests remain useful for their weaker set statements; do not rewrite them as stronger tuple proofs or claim all cycle comparisons everywhere use the same test.

Accepted repair origin at planning49cf19f:

- `arc02-remediation/slice02-checked-oth-operations/artifacts/root-reversal-boundaries.md:3–17` is a **candidate 1 diagnostic failure**, showing required cycles fit but discarded U4/D4 caused false range errors. Its formula is the intended tuple contract; its old Err outcomes are not passing final behavior.
- `arc02-remediation/slice02-checked-oth-operations/cdc-verification.md:118–140` accepts candidate 3/tree d6efbf4c… for bounded S01–S09. Lines124/130 preserve no-unused-fourth-step and qualified candidate 2 physical-boundary/wrapper proof; S05 at 140 explicitly names the actual tuple relation, negative same-PC case and genuine required-step errors. This is the accepted repair record, distinct from the earlier failed probe.

Suggested final clause: **“opposite-direction fiber reversal checks exact finite MIDI tuples under the uniform-octave relation D0=U0 and Dk=U(4−k)−[12;4] for k 1..3”**. Keep the separate warning that the arrays are not equal without that alignment, and retain typed errors when required finite steps leave MIDI. Selected quintal-rooted and derived-quartal-rooted cycles are a separate representative policy; this correction must not promise their unshifted equality.

## Read and execution limits

The two README lines, consequential current algorithms/tests/wrappers, complete small oracle source/summary and bounded accepted-proof excerpts were actually read. Large native GRAPH_JSON logs were structured queries over their full228×228population, not claimed as line-by-line prose reads or rerun evidence. Initial broad path-discovery and later broad proof-search output truncated; relevant exact paths and consequential proof passages were recovered in bounded calls. No affected claim relies on hidden truncated text. The available tool inventory again exposed no update_running_summary tool.

No Cargo/compiler/native target/liveSource/remote/Git mutation was used. No private rubric was read. No canonical/product/draft-guide correction was made. Root decides whether and how these two prose changes enter final14, with final13/current-source reconciliation and independent review still required.
