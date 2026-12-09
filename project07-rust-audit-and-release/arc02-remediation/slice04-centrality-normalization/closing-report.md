# Slice04 CC closing report — proposed completion, 2026-12-09

## Assignment and candidate

This report closes the implementation assignment in the preserved `cc-prompt.md` (SHA256 `4d824c9fed8854b5b81cc358d9a7fd71cef840cf4398f21e424f58958ad57b74`), planning pin `9720117e46f58393c23ab5f8d565116904e62e43`. Source began at accepted HEAD `89a727e7455292b350a92fdb9b397129194b61ee` on `release/0.7.x`. Candidate source is now frozen for hand-back at that base plus exactly six modified tracked files and one new approved fixture. No staging, commit, reset, stash, push, or publication occurred. The ignored `Cargo.lock` remains SHA256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.

The only change to executable production algorithm is the final Brandes normalizer: `cb` is the ordered accumulator `2B(v)` and now divides once by `(n-1)(n-2)` to return `B(v)/C(n-1,2)`. The recurrence, graph construction, indexes, queries, public API, aliases, quartal max aggregation and explicit enum comparator are unchanged. For the canonical `n=228`, the unordered denominator is 25,651 and ordered denominator is 51,302. The independent 228-score fixture and pair-distance identity agree: sum `94686/25651`, maximum `0.045638334234672145`, all per-key values within `1e-12`.

## Intake, falsification and implementation evidence

The required source/oracle readback and formula boundary are in [cc-intake.md](artifacts/cc-intake.md). The timing correction in that record also names the required project/arc plan and ledger sections, centrality design, full process guides, manifests/toolchain/Make sections, and their actual post-edit extents. These reads confirmed the current arc/README sequence and attested-versus-reproduced distinction without changing the numeric design. S01 is therefore proposed deferred, not represented as an on-time intake success. The baseline independent oracle has SHA256 `d504d7ad485941d0f18f34e472343926d1e458b5371378fe6890858cf3eb566c`; the exact approved 15,178-byte portable projection has SHA256 `d8e57174272719a0a87c1641c2b251ba7a4a05dcb37a4e3aa02bf36e019a9b7c` and is copied without changes to `crates/mt/tests/quintal/centrality_expected.json`.

The deliberately pre-fix focused tests exercised the old production normalizer before its edit. `cargo test -p music-comp-mt --all-features --locked centrality -- --nocapture` failed the owning global control with sum `7.382636154535883` instead of `94686/25651`. The integration focused command `cargo test -p music-comp-mt --all-features --locked --test tests centrality -- --nocapture` failed four meaningful numeric assertions: first expected score `0.00504090221593632` versus old actual `0.01008180443187264`; pair-distance sum disagreed; saddle score remained about `0.09127666846934437`. Full pre-fix outputs are retained in `artifacts/pre-fix-centrality.log` and `artifacts/pre-fix-integration-corrected.log` (both exit 101). The attempted `--test test_centrality` target was not a Cargo target (exit 101); corrected target is `--test tests`, preserving the original failed command in `artifacts/pre-fix-integration.log`.

After the one-line correction, focused debug centrality tests passed: 1 owning unit test and 21 integration tests selected, zero failed. The suite now checks all 228 unique canonical keys against independent fixture values, a separate actual `all_distances_from` unordered-pair count of 94,686, exact six saddle members by set membership and Q686 identity, and all 14 quartal labels/maxima/rank values. The two cross-perspective and alias comparisons no longer rely on a Vec tie order. The earlier first `make lint` failed only on rustfmt layout/import ordering; `cargo fmt --all` corrected it, and fresh final `make lint` passes. Its original failure is retained in `artifacts/gate-make-lint.log`.

## Final native gates

Toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`, `cargo-llvm-cov 0.6.21`. All commands below ran in the source worktree with `--locked`; saved final transcripts are under `artifacts/`.

| Command | Result |
| --- | --- |
| `cargo test --workspace --all-features --locked` | exit 0; 934 tests/doctests passed across workspace targets (76 lib, 86 coverage, 685 integration, 35 CLI lib, 6 CLI integration, 46 docs) |
| `cargo test -p music-comp-mt --no-default-features --locked` | exit 0; 879 tests/doctests passed (71, 86, 676, 46) |
| `cargo test -p music-comp-mt --no-default-features --features midi --locked` | exit 0; 884 passed (76, 86, 676, 46) |
| `cargo test -p music-comp-mt --no-default-features --features serde --locked` | exit 0; 888 passed (71, 86, 685, 46) |
| `cargo test -p music-comp-mt --all-features --locked` | exit 0; 893 passed (76, 86, 685, 46) |
| `make lint` | final exit 0; format plus default/all-feature Clippy passed |
| `make docs` | exit 0; docs generated, no warning/error |
| `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90` | exit 0; 95.93% lines, 97.12% regions, 95.50% functions; required 90% floor met |
| `cargo test -p music-comp-mt --all-features --locked centrality -- --nocapture` | exit 0; unit 1/1 and integration 21/21 selected, zero failures |
| `cargo test -p music-comp-mt --all-features --locked --release centrality -- --nocapture` | exit 0; unit 1/1 and integration 21/21 selected, zero failures |

The successful feature-state logs are `final-workspace-all-features.log`, `final-library-no-default.log`, `final-library-midi.log`, `final-library-serde.log`, and `final-library-all-features.log`. Lint/docs/coverage and debug/release focused transcripts are `final-make-lint.log`, `final-make-docs.log`, `final-llvm-cov.log`, `final-centrality-debug.log`, and `final-centrality-release.log`.

## Real consumers and preservation

The complete existing farthest example ran successfully. Its distribution is `{0:1,1:8,2:18,3:36,4:45,5:66,6:44,7:10}`, 228 total, diameter distance 7, maximum shortest-path count at distance 6 is 176, and the ten exact farthest PCS/count pairs match the independent oracle. It prints the exact six saddle members at `0.045638` to six decimals; member order is intentionally not asserted. Full output: `artifacts/final-farthest.log`.

The complete release ridge example ran successfully and reports all 14 expected means to six decimals, maximum Q686, 228 vertices/14 orbits/30 ridge chords, 384 ordered two-step ridge walks and Q786 fraction 0.75. It still emits the known `[FAIL] Q686 is the *unique* max-inversion-stability orbit`; its printed tie is Q676/Q686/Q688. This is the falsified exploratory uniqueness hypothesis preserved from the original accepted analysis, not a passing assertion or an unowned release deferral. All other printed checks are `[PASS]`; full output is `artifacts/final-oth-ridge-verify.log`.

The five complete existing OTH Rust fences in the actual README were separately compiled and run against the current all-feature library: all five compile/run exit 0. Exact fence source hashes, line positions, rustc commands and output are retained under `artifacts/readme-smoke-final/` and summarized in `artifacts/final-readme-consumers.log`.

The distance module edit is module rustdoc only: 228 vertices/600 undirected edges and no unsupported microsecond timing claim. Graph/query/BFS functions, canonical BaseSpace bodies and topology inputs are unchanged. Fresh workspace geometry, display, geodesic and identity tests pass. The original independent 51,984 ordered-relation geometry evidence is retained with its original identity/method and Slice03 applicability chain; it is not represented as a fresh all-pairs run.

## Caller/data reconciliation and exact source state

The final repeated tracked working-tree query was `git grep -n -i -E 'betweenness|saddle_chords|crossroads_chords|0\\.139|0\\.091276|0\\.045638' --` (exit 0, 122 matches/13 tracked paths). Because `git grep` excludes untracked files, a separate explicit `rg` scan of the new fixture found six score rows in one path. Combined final population: 128 matching lines across 14 paths (13 tracked paths plus the new fixture). Logs: `artifacts/final-tracked-query.log` and `artifacts/final-fixture-query.log`. No active stale 0.139/0.091 assertion remains. The unchanged remaining hits are API/export references, computed consumer use, updated accurate definitions/examples and the preserved farthest/ridge consumers; `CLAUDE.md`, module reexports, identity, display and geodesic callers remain intentionally untouched.

`artifacts/final-source-manifest.json` inventories all 165 product source inputs (the 164 accepted inputs plus one approved fixture), byte counts and SHA256 values. The seven candidate paths and hashes are:

- `README.md` — `03e298a2fde2d695cf93519065cac7e615404b31da718f4ae9c73afeeb6f0c8b`
- `crates/mt/src/quintal/centrality.rs` — `31444df96acaf0b6e96eb98e445d6fc769fdc5b6a57953bc1f99943a47e4b2d6`
- `crates/mt/src/quartal/centrality.rs` — `b579456282da3dc615fa81c8f47cd286e362c6ba2748a11f122df422b57336ee`
- `crates/mt/src/quintal/distance.rs` — `1398c27120ef3606d1f1c62a2bbbafdf6a65a9ab802d02a4f87b7d518bb1b064`
- `crates/mt/tests/quintal/test_centrality.rs` — `9fd75b0e5b95d0b4a70703031da0a39c9d2ee521ca48bb18c6e0d820f3f170dc`
- `crates/mt/tests/quartal/test_centrality.rs` — `1af95dd515a723ebbd2535b5b8012644a947870bc715af3f3dd2695514d03ba7`
- `crates/mt/tests/quintal/centrality_expected.json` — `d8e57174272719a0a87c1641c2b251ba7a4a05dcb37a4e3aa02bf36e019a9b7c`

No extra source path, dependency, API, feature, version, lock, Makefile, CI or example-code change is present.

Durable supporting artifacts produced in this attempt under `artifacts/` are: `cc-intake.md`; the three pre-fix records `pre-fix-centrality.log`, `pre-fix-integration.log`, `pre-fix-integration-corrected.log`; preliminary first-pass records `gate-make-lint.log`, `gate-no-default-midi.log`, `gate-no-default-serde.log`, `gate-package-all-features.log`; final native transcripts `final-workspace-all-features.log`, `final-library-no-default.log`, `final-library-midi.log`, `final-library-serde.log`, `final-library-all-features.log`, `final-make-lint.log`, `final-make-docs.log`, `final-llvm-cov.log`, `final-centrality-debug.log`, `final-centrality-release.log`; actual consumers `final-readme-consumers.log`, `final-farthest.log`, `final-oth-ridge-verify.log`; last-edit queries `final-tracked-query.log`, `final-fixture-query.log`; and `final-source-manifest.json`. The README runner additionally generated `readme-smoke-final/src/` fence extractions and a reproducible rustc transcript at `readme-smoke-final/readme-consumers-rustc.log`. `readme-smoke-final/bin/` contains reconstructible compiled consumer binaries; these are generated local output, excluded from the durable evidence inventory. Root may preserve or remove the generated README-smoke directory during planning-artifact housekeeping after pinning.

## Proposed nine-row reconciliation

Each row below is CC's proposed disposition only. S01 is deferred for the disclosed intake timing miss; the other eight rows are doer-attested proposed done. CDC's independent source/gate/row/bubble-up review and retrospective remain outstanding; this report does not claim independent acceptance.

| ID | Proposed status | Evidence and disposition |
| --- | --- | --- |
| S01 | deferred (attested evidence of gap) | Baseline, caller and oracle inspection are recorded in [cc-intake.md](artifacts/cc-intake.md), but complete work-verification 01–05 and PM close-guide reads were recovered after edits, so its before-edit timing criterion was missed. Re-entry: CDC independently assess this procedural deviation and issue a bounded refinement if required before acceptance. |
| S02 | done (attested) | One ordered-accumulator denominator correction; all 228 independent values/maximum, finite/bounded checks and centrality unit/integration tests pass. |
| S03 | done (attested) | Pre-fix expected failures retained; independent global sum plus actual unordered distance-pair integer 94,686; final focused debug/release suites pass. |
| S04 | done (attested) | Exact six unique saddle members/Q686/Q646 IS, aliases, order-independent cross-perspective membership, full 14 independent maxima/ranking, descending/invariance tests pass. |
| S05 | done (attested) | Exact portable 15,178-byte fixture, provenance, all 228 keys/scores; actual five feature-state tests pass without new dependency. |
| S06 | done (attested) | Current 228/600 geometry docs, fresh full suites and existing geometry/display/geodesic/identity tests pass; prior 51,984-pair proof retained at original identity/applicability. |
| S07 | done (attested) | Normalization definition and actual README score assertion; five full OTH README consumers, farthest and ridge outputs match required checks with the preserved known falsified hypothesis. |
| S08 | done (attested) | All ten required native gates pass; direct coverage 95.93% line. Initial format lint failure was fixed, with initial output preserved. |
| S09 | done (attested) | Complete current query, 165-input manifest, failed-attempt records, canonical close, nine-row walk, artifact inventory and three-part bubble-up are present. CDC will independently reproduce and author reviewer-owned verification/retrospective. |

## Bubble-up to the arc

1. **Assigned capability and integration:** Slice04 delivers A03/RUST-004's corrected normalized undirected centrality on accepted metadata-integrated 89a. The candidate changes only the final divisor and allowed docs/tests; all workspace/feature gates, direct independent score/distance identities and real public examples pass. Root must pin the exact unfrozen-worktree bytes before CDC reviews them. No source commit, integration into release history, or independent acceptance is claimed here.
2. **Unanticipated findings or sequence changes:** No new dependency, source-scope, architecture, or sequence change emerged. The ridge example's unique inversion-stability claim remains a documented false exploratory hypothesis, already owned in its original investigation; it does not create a new release deferral. The corrected all-pairs denominator explains the numerical reconciliation without changing the plan's graph or quartal selection policy. The operator's full README-before-release duty, remaining Slices05–09 and P03/P08/P09 work stay in their planned sequence.
3. **Specified versus delivered:** All nine opening rows are represented above. S01 is explicitly deferred for the disclosed procedural gap; there are no omitted rows. The late full reads confirmed that project P03 and arc A03 remain open until independent/release duties are met and that CC statuses are attested proposals; they did not change the candidate implementation or claim acceptance. Seven allowed source paths delivered; the one new fixture is exact; all required fresh gates, five actual README consumers, two real examples, caller/data queries and report are present. No behavior/API/schema/graph/dependency/lock or example algorithm was changed. Remaining owner work is CDC's independent candidate review/verification/retrospective, root's source pin and integration/publication actions, and later slice/arc/project/Operator acceptance.

## Freeze and hand-back

At completion of this report, source and `.7/target` are frozen; no background command remains. Root may capture/pin the exact bytes and then give CDC the frozen candidate for independent review. CDC's verdict, reviewer close/retrospective and higher-scale acceptance remain pending.
