# Slice07 closing report — exact generic voice assignment

**Close state:** CC author delivery proposed; candidate is unaccepted. Distinct CDC review, mandatory retrospective, and Root pin/integration remain pending. This report does not close S09 or Arc02/A04.

## Assignment and delivered candidate

Slice07 replaces the generic factorial matcher and narrow/saturating outputs with the issued equal-length `Result` API, exhaustive length/overflow errors, full symbolic sound movements (`i16`) and total (`u64`). The implementation rank-pairs `(sound, source index)` in `O(n log n)` time and `O(n)` space, builds the target mapping, then returns exact cloned Notes in original source order. It preserves deterministic ties and spelling. Unequal lengths error before the both-empty case; the empty pair succeeds. Checked accumulation is real and used in the production loop.

The fixed 24-permutation matcher, body, signature, exports and consumers remain intact; only its positional-equality explanation changed. The existing fixture helper now uses its representable MIDI range and scientific octave conversion. The README has an immediate migration section and runnable example. Changes are exactly these five Source paths:

- `crates/mt/src/voice_leading/mod.rs`
- `crates/mt/src/voice_leading/min_l1.rs` (documentation only)
- `crates/mt/tests/voice_leading/test_voice_leading.rs`
- `crates/mt/tests/voice_leading/test_min_l1.rs`
- `README.md`

The candidate is the five-path uncommitted diff against accepted15 Source HEAD `7b265370c4e8c96c7800fb174867cfd4812b486e` on `release/0.7.x`; no Source commit has been made. The branch HEAD and index remain Root-owned. Source diff is 779 insertions and 112 deletions; `git diff --check` passed. Cargo.lock retains SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. No manifests, dependency, feature, CLI/parser/scientific/Note/Pitch, export, bounded production matcher or unrelated Source path changed.

## Row-by-row disposition

| Row | Proposed status | Evidence and remaining boundary |
| --- | --- | --- |
| S01 | done | `VoiceLeadingError` variants, length-first ordering, both-empty behavior, typed lengths, Display/Error/source/downcast assertions; focused debug and release logs. CC attests; CDC must reproduce. |
| S02 | done | Rank-key implementation and complexity inspection; literal exact mappings, input preservation, spelling/tie behavior, and 12-voice mapping; focused debug/release logs. CC attests; CDC must inspect and reproduce. |
| S03 | done | All14 literal cases including ±3326, +132, 432 and 12-voice144; full symbolic bounds and widths; focused debug/release logs. CC attests; CDC must reproduce. |
| S04 | done | Independent bounded cost oracle: 820 ordered pairs through n=3, literal costs through n=6 and extension fixtures; private checked-add boundary tests against actual helper, debug/release. No astronomical public allocation claim. CC attests; CDC must reproduce. |
| S05 | done | Accepted15 byte guards for `PERMS` and fixed matcher body; three positional equality literals; MIDI fixture helper checks all representable values. CC attests; CDC must reproduce. |
| S06 | done | Standard Error consumer, optional passive serde positive/negative/unknown-field cases, module documentation and README migration example. All final README fences executed externally with actual `midi`+`serde` features. CC attests; CDC must reproduce. |
| S07 | done | Workspace all-features, four isolated library feature states, focused assignment debug/release, optimized CLI integration, `make lint`, `make docs`, and direct llvm-cov all pass. Direct line coverage: 96.29% (90% required). Final README population: 16 Rust-class fences; 14 runnable pass, 2 expected privacy compile-fail pass. CC attests; CDC must reproduce. |
| S08 | done | Five-path scope diff, fixed matcher guards, complete accepted15 query projections and classifications, actual readback, execution log, artifact inventory and this nine-row report. CC attests; CDC must check. |
| S09 | deferred | Distinct CDC acceptance/verification and mandatory CDC retrospective have not occurred; Root has not pinned or integrated the candidate. Root owns these next actions. Candidate remains unaccepted and Arc02/A04/full release acceptance remain open. |

The eight `done` entries are CC proposals, not independent acceptance. Earlier failed observations and their corrections are retained in `artifacts/execution.log` and the corresponding initial/final raw command logs. Query projections cover all150 tracked Rust/Markdown paths (165 tracked total); query1 returned50 lines/10 paths, query2 returned45 lines/14 paths. They are lexical overapproximations, not a call graph.

## Validation record

All required final commands exited zero. `cargo test --workspace --all-features --locked` passed library 90 unit, 86 coverage integration, 722 integration, CLI 35 unit, CLI 11 integration and 46 doctests. Isolated library `--no-default-features`, `midi`, `serde`, and `--all-features` passed respectively 82/86/707/46, 87/86/708/46, 85/86/721/46, and 90/86/722/46. The nine focused assignment integration tests plus private helper test passed in debug and release; optimized CLI integration passed all11. `make lint`, `make docs` and direct `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90` passed; coverage total was 9877 lines at96.29%. The README consumer run used final extracted bodies with current Source, `midi`+`serde`, and external temporary target; all14 runnable fences ran and both expected E0616 privacy fences failed to compile. PF01 uses the explicitly adopted source-complexity/context exception; no benchmark or speed claim is made.

## Artifact inventory and custody

Durable supporting outputs are under `artifacts/`: current query stdout; complete root-promotion data; final and initial workspace/feature/CLI/focused/lint/docs/format/coverage logs; retained initial failures; final external README source, manifest, lock and per-fence outputs; pre-final external README records; static CC preparation record; and consolidated `execution.log`. First-class prompt, plan, ledger and this report remain in the slice root and are not counted as supporting artifacts. Full inventory and provenance are in `artifacts/execution.log`.

The Source candidate and exclusive `.worktrees/release-0.7.x/target` are returned to Root after this report and the ledger proposal. CC07 will start no more Source/native work. Root alone owns Source Git/index/ref/remote/integration mutation. No native process remains active. Root may now dispatch independent CDC review against the exact dirty five-path candidate; review and Root pin/integration are still required.

## Bubble-up to the arc

1. **Did this slice deliver the piece assigned by Arc02’s slice breakdown?** It delivered the stable exact generic assignment core planned for Slice07: equal-cardinality errors, full symbolic movement and totals, deterministic mapping, unchanged bounded matcher, tests, and immediate usage teaching. The usable improvement has the stated test, consumer, feature, lint, docs and coverage evidence above and in the artifact logs. The revision is an uncommitted five-path candidate against accepted15 `7b265370…`, not integrated or accepted. Root must retain/pin and integrate it after distinct CDC review.
2. **What did implementation reveal that changes the Arc02 plan?** No new dependency, sequence change, scope correction or required slice surfaced. The fixed positional metric boundary remained coherent under the accepted15 implementation and is guarded by direct tests. No `arc-plan.md` amendment is proposed; remaining protected slices and broader A04/release gates remain as already planned.
3. **Silent-drop diff: specified versus delivered.** The issued allowance’s five paths and proof obligations were addressed, with no extra Source path, API boundary or required input removed. The final README fence count is16 (14 runnable, 2 expected compile-fail), all exercised. The exact generic contract, 14 literals, bounded oracle, overflow helper, passive serde/error consumer, fixed matcher boundary, full required native gates and logs are present. No benchmark/hang claim was assigned or added. Independent S09 acceptance, CDC retrospective, Root pin/integration and all later project gates are **not delivered by this CC handback**; they are explicitly deferred to CDC/Root and are not silently treated as child acceptance.
