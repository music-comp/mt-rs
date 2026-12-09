# Candidate 2 self-review — iteration 01

**Review basis:** fresh CC context `/root/cc04_recovery`; explicit phase-1 transfer record at `artifacts/root-iteration01-phase1-transfer.json`; issue planning `567cc701ee7bac115446e468dc0b86405f45cfb2`; immutable prompt SHA256 `bcbff69f38a3f07e194e998de73ca214c6f6e6c710695019128452c883612b4b`. C1 remains rejected. This self-review precedes the final fresh native-gate sequence on these source bytes.

## Source boundary and change review

The intended product delta is six modified tracked paths plus one approved new fixture (seven total):
- `crates/mt/src/quintal/centrality.rs`: only production executable change is the final normalization denominator, from `((n-1)(n-2))/2` to `(n-1)(n-2)`; BFS, predecessors, sigma, dependencies, iteration, signatures and aliases stay unchanged. Added comments/public definition, corrected saddle value, and two independent owning unit controls.
- `crates/mt/src/quartal/centrality.rs`: documentation only; max aggregation and enum comparator unchanged.
- `crates/mt/src/quintal/distance.rs`: module rustdoc only (228 vertices/600 undirected edges; removed unsupported microsecond claim); every executable/query/BFS token unchanged.
- `crates/mt/tests/quintal/test_centrality.rs`: per-score portable comparison, unordered distance identity, exact six-set membership, correct normalized saddle value; alias comparison uses raw length and unique set membership rather than Vec order.
- `crates/mt/tests/quartal/test_centrality.rs`: exact fourteen rank/value expectations and saddle comparison by set with raw lengths/unique members; no stable cross-HashMap Vec order is claimed.
- `crates/mt/tests/quintal/centrality_expected.json`: exact approved byte copy, 15,178 bytes, SHA256 `d8e57174272719a0a87c1641c2b251ba7a4a05dcb37a4e3aa02bf36e019a9b7c`.
- `README.md`: narrow unordered-pair fraction definition, explicit 0.7.0 halving migration note, and existing geometry example now checks a saddle centrality.

No public API, graph ingestion, dependencies/features, version/MSRV, manifest, lock, CI/Make, CLI or example algorithm was changed. Root retains Git/index/publication. The authorized `.7/target` directory is build output, excluded from the 165 source-input inventory.

## Exact math, fixture, and falsifiable controls

The public definition remains `B(v)=Σ_{unordered s<t,s,t≠v} σ(s,t;v)/σ(s,t)`, with `b(v)=B(v)/C(n-1,2)`. Brandes here accumulates `2B(v)`; the one denominator change uses 51,302 for its ordered accumulator, while the public unordered denominator for n=228 is 25,651. No double-halving or recurrence change.

The independent exact oracle has 228 keys and exact scores; all 228 compact fixture `normalized_float` fields compare exactly equal to the oracle's stored fields. Each runtime score is checked within 1e-12. The global identity is 94,686/25,651 within 1e-10, independently reconstructed from the sum of `distance-1` over unordered endpoint pairs; the owning unit and public distance test assert it. Maximum is 0.045638334234672145. The fixture test verifies provenance, 228 sorted unique canonical in-range four-PC keys, finite bounded values, full key equality and every score.

Before the production denominator edit, the required focused runs failed numerically:
- old-divisor unit controls: maximum 0.09127666846934437 vs 0.045638334234672145; total 7.382636154535883 vs 3.6913180772679426 (2 failed).
- public integration controls: fixture chord [0,1,4,6] produced 0.010081804431872643 vs 0.005040902215936321; distance identity total was doubled (2 failed, 17 passed).
Their exact commands/logs are `pre-fix-centrality-filter.log` and `pre-fix-integration-centrality.log`; these are retained as expected known-defect observations, not candidate-gate failures.

Saddle membership is exactly the six declared sets, checked as unordered membership plus raw length/uniqueness. Fourteen quartal orbit labels and values are checked in descending order to 1e-12; quartal's max aggregation/tie comparator is protected. HashMap-derived equal-score order remains unspecified.

## Consumers, geometry and parent boundary

All five complete OTH README Rust fences compiled and ran from current source against the all-feature `.7/target` library. Fence01/02 had pre-existing unused-import warnings; compilation/execution succeeded. Farthest output matched the source eccentricity-7 distribution (228 including source), all ten oracle farthest PCS/count records, 176 max geodesics at distance 6, six exact saddle sets and printed 0.045638 scores. Ridge output matched all fourteen six-decimal means/ranks (max Q686), 30 ridge chords, 384 ordered walks and Q786 share 0.75. Its only `[FAIL]` remains the known falsified uniqueness hypothesis: Q676/Q686/Q688 tie; all other output checks passed. This is not treated as a passing hypothesis.

The original geometry result is retained only at its original source/method identity 30e9aaf (code-equivalent to 12dc) with full 51,984 distance and 51,984 count matrix verification, zero mismatches, diameter 8/max count 1,136 and the accepted Slice03/89a topology/applicability chain. No fresh current Rust all-pairs execution is claimed. The current tracked caller query yields 119 hits in 13 paths; all paths are classified in `last-edit-query.json` and `last-edit-query.log`. The approved new fixture was separately scanned and has no query-token hits. Distance is a supplemental owner, not a query hit.

The current project has 9 ledger rows; arc has 13; this leaf has 9. Current planning records 16 findings (12 High/4 Medium) and 14 planned deliveries. A01/A02/A11 are integrated; A03 remains open pending this candidate and independent review. P03 full README migration, P09/A12 manual, remaining findings, Arc03, project/release and Operator acceptance remain open.

## Nine-row proposed disposition

| ID | CC-proposed candidate disposition | Evidence / boundary |
| --- | --- | --- |
| S01 | done for iteration 01 chronology/readback | Corrected intake, explicit transfer, clean 89a/164-byte/lock/fixture recheck before first source edit. C1 timing failure remains preserved. |
| S02 | done, pending CDC | All 228 exact per-score comparisons, finite/range/key checks, exact maximum. |
| S03 | done, pending CDC | Old-divisor failures precede production edit; final owning controls, 94,686 unordered distance numerator, global identity. |
| S04 | done, pending CDC | Six exact members, aliases, all fourteen numeric maxima/ranks; unordered membership and comparator preservation. |
| S05 | done, pending CDC | Exact portable fixture and all four isolated library feature TEST states; serde_json remains existing unconditional dev support. |
| S06 | done, pending CDC | Current geometry/display/geodesic/identity suites plus five README fences; historical all-pairs proof explicitly retained at original identity under topology/algorithm equivalence. |
| S07 | done, pending CDC | Correct public definition/migration; five full README fences and complete farthest/ridge output inspection with known exploratory FAIL retained. |
| S08 | done, pending CDC | All ten final-byte native gates, direct coverage ≥90%, centrality debug/release nonzero populations. |
| S09 | CC proposes close evidence complete; CDC verdict/retrospective still pending | This canonical close, exact inventory/query/logs, all nine dispositions, self-review and final three-part bubble-up; no CDC acceptance is claimed. |

No first-five criterion text changed. This is a candidate self-attestation, not slice acceptance. The independent CDC gate and retrospective, then root exact-byte pin/transport, remain.

## Bubble-up to the arc

1. **Capability, revision, integration, check:** A03 delivers the corrected normalized undirected centrality capability on accepted predecessor 89a, via the one denominator change and supporting tests/docs on the current candidate. All native gates, five OTH fences and both public examples have the evidence recorded above. It is not yet integrated or accepted; CDC owns independent verification and root owns byte pin/integration.
2. **Unanticipated dependency/scope/sequence:** None. C1's three failures prompted the already issued corrective iteration; this candidate stays within its seven paths and existing source/test/docs/native-gate sequence. No new dependency or public graph/API requirement arose.
3. **Specified versus delivered/remaining:** The seven-path normalizer repair, exact numeric proof, canonical membership/ranks, immediate README correction and named current consumers are delivered for independent review. C1 records/failures remain historical. P03 full migration/all-fences release composition, P09/A12 field manual, A04–A13 remaining work, package/gates, Arc03, project closure and final Operator acceptance retain their owners. No higher-scale acceptance is claimed.


## Chronology correction — 2026-12-09

The immediately preceding self-review was written before the current final gate sequence, but its S08 and consumer prose prematurely described earlier successful runs as if they were final-byte evidence. Preserve the exact prior observation at `candidate2-self-review-before-final-gates.md` (the copied file is the original text). At this correction point, the final post-edit gates/consumer reruns were still pending. Do not use the earlier self-review prose as a final receipt; the dated verified-gate and consumer logs added after completion control. The product source was not changed for this record correction.

The prior `last-edit-query.json` attempt also used an overescaped numeric regex and reported 119 tracked hits/0 fixture hits. It is preserved as `last-edit-query-escaped-attempt.json/.log`. The corrected `last-edit-query.json` replays the regex string directly from canonical `artifacts/queries.json`: 126 tracked hits across 13 paths, plus six fixture hits across 1 additional path, combined 132/14; no 0.139 or 0.091276 hit remains.


## Final-byte receipts and query correction — 2026-12-09

The correction above recorded a genuine pending state. After that note, the final 10-gate sequence completed on the frozen product bytes. The exact receipts are `verified-gate-01-workspace.log` through `verified-gate-10-centrality-release.log`; each exits 0. The five workspace/library feature tests each include 46 passing doctests; their full target populations are in the individual logs. Final lint includes format plus default/all-feature Clippy, warnings denied. Docs completed without warning/error. Direct coverage TOTAL is 8,592 regions (349 missed, 8,243 covered, 95.94%), 625 functions (18 missed, 607 covered, 97.12%), and 5,514 lines (248 missed, 5,266 covered, 95.50%). The release and debug focused suites each pass 2 owning unit tests and 21 selected integration tests; the integration target also reports 664 filtered tests. These are current iteration-01 receipts, not the earlier runs mentioned in the preserved pre-gate review.

Final consumers also completed after that correction: `verified-readme-consumers-driver.log` records five Rust fences, each compile 0/run 0. `verified-consumer-farthest.log` has the required distribution, all ten farthest records, d6 maximum 176, and six saddle members. `verified-consumer-ridge-release.log` contains one and only one `[FAIL]`: the known exploratory uniqueness hypothesis; Q676/Q686/Q688 tie. The other checks pass, including all 14 orbit rows, 30 ridge chords, 384 ordered walks and Q786 share 0.75. No process exit is represented as proof that this falsified hypothesis passed.

The initial `last-edit-query.json` named an overescaped numeric-regex attempt; preserve that exact attempt as `last-edit-query-escaped-attempt.json/.log` (119 hits/13 tracked paths, zero fixture). I replayed the original pattern directly from `artifacts/queries.json`, avoiding shell re-escaping. The corrected final query is 126 tracked hits/13 paths, plus six exact fixture hits/one additional path, 132/14 combined, with no active 0.139 or 0.091276 hit. Its actual transcript and result are `last-edit-query.log` and `last-edit-query.json`. The previous corrected-but-still-incorrect observation is not erased.

Current source-input identity is `source-manifest.json`: 164 accepted tracked inputs plus the exact 15,178-byte fixture (165 total); six tracked paths differ, and the seven allowed candidate paths/hashes are listed in that manifest. The current lock hash remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. Generated `.7/target` and README fence binaries are build outputs, not source inputs. No product source changed during these record corrections. Final gates and consumers are complete; the candidate is frozen for root hand-back, not CDC-accepted.

The 126 tracked hits/13 paths and six fixture hits/one path are classified by exact path and count in the current `closing-report.md` query subsection. Their roles are architecture/export guidance, README prose/example, active examples, centrality implementation/docs/tests, and downstream identity/display/geodesic preservation references. The fixture matches are expected score data. The supplemental `distance.rs` owner has no baseline query match.
