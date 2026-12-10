# Slice08 CC candidate close report — canonical normal order

Status: CC candidate returned for independent CDC review; not independently accepted or integrated.

## Assignment and exact candidate

This report accounts for initial issued assignment `arc02-remediation/slice08-canonical-normal-order/cc-prompt.md` (planning commit `18c063741d961810f4c71770112c82c8a77a61af`, SHA-256 `05c9a80615fc0fb642c1570d2158e4994039a7ec16e043431e522e50ad6a532b`), zero refinements. Source baseline: accepted07 commit `4871c6b139049f1cfab44511aa5a909f176bfcb1`, branch `release/0.7.x`, tree `7f55f469cde2b01c5ce46771a2bdc20453ff0c88`, lock SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd` unchanged.

Candidate remains an uncommitted Source working tree at `4871c6b`. Only the four assigned product paths differ: `crates/mt/src/set_class/mod.rs` (normal_form doc/body only), `crates/mt/tests/set_class/test_set_class.rs` (new tests only), exact new `crates/mt/tests/set_class/normal_order_expected.json`, and immediate README set-class teaching/example. Source population is 165 tracked plus exactly that one nonignored untracked JSON =166. Candidate file byte counts and SHA-256 values, whole-source comparison and staged-state result are in `artifacts/candidate-manifest.json`; all other162 tracked files were compared byte-for-byte to HEAD and match. No changes were staged. Root retains Git/index/ref/remotes/commit/integration authority. No source integration, publication or higher acceptance is claimed.

## Delivered behavior

`normal_form` now minimizes `(outer span, full ascending zero-based offsets from candidate origin, numeric origin)` and returns the original PCs in cyclic ascending order. It reuses the unchanged private zero_based helper. Empty/singleton behavior and symmetric-origin completion are documented and tested. Three separate public literal tests were added before the production edit; on untouched production code all three failed with the expected old versus prescribed arrays. Their raw exit101 output is preserved in `artifacts/pre-fix-literals.log`.

The exact independent fixture was copied without regeneration: 376,425 bytes, SHA-256 `e299d9ee2725337bcc557ebed19c9745a7e2d9109a5608f99186c71df3eac26b`. The public test validates all4,096 ordered unique mask records and exact public normal/prime/interval-vector results, validates normal mask membership/cardinality/one-wrap representation and interval-pair counts, derives224 distinct prime forms with the specified cardinality distribution, and calls the unchanged Forte lookup on all sets (715 Some / 3,381 None). Separate assertions cover the 41 fixed labels and all14 fixed OTH representative/prime/Forte controls. Existing raw construction/T-I and validated serde tests remain unchanged. The four-note prime `[0,1,5,8]` and Forte `4-20` remain correct.

The narrow README passage distinguishes unordered sets, cyclic normal order, zero-based prime form, stack traversal and MIDI; states the selected deeper tie policy and current three-/four-note Forte table scope; and retains the major-triad example while adding the wrapped four-note and deeper-tie examples.

## Native and public verification

All ten issued native commands exited0: workspace all-features tests; four isolated library TEST states (no default features, midi, serde, all features); focused contract tests in debug and optimized release; `make lint`; `make docs`; and `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90`. The workspace test run passed997 tests across lib/CLI unit, integration and doc suites. Every isolated profile's suites and doctests passed. Focused contract tests passed7/7 in each profile (722 filtered, zero ignored). Lint performed fmt check plus default/all-feature Clippy; docs built. Coverage passed at96.30% lines (9,887 total,366 missed),96.56% branches and95.84% functions. Full raw outputs and command chronology are in the artifact inventory.

No-default-feature and midi-only test logs both retain a pre-existing `unused import: VoiceMovement` warning at protected `crates/mt/tests/voice_leading/test_voice_leading.rs:4`. Root assigned that inherited07 cleanup to the existing A04 owner after this candidate’s review/integration; Slice08 did not change that path. The warning did not fail `make lint`.

The final current README inventory was rederived at16 complete Rust-class fences (14 runnable,2 standalone compile_fail); the complete bodies and per-body hashes are in `artifacts/readme-fences-final.json`. An external standalone consumer imported the actual full Source README and ran all16 doctests:14 runnable examples and both compile_fail cases passed. Separate direct rustc checks confirmed the intended E0616 private-field diagnostics for both compile_fail fences. Debug and release CLI runs of `oth orbits`, `oth modes --orbit Q777`, and `oth export` each exited0. Both modes/orbits outputs and flattened export map all14 labels exactly; export reports14 orbits and52 modes. The existing export `prime_form` field still returns Q777’s modal representative `[0,2,7,9]`, not the set-class prime `[0,2,5,7]`; this remains RUST-011/delivery12 and is not certified as correct or fixed here.

Final caller projection reread all128 matching lines across all seven paths from the150 explicit current Rust/Markdown inputs. Full output and exact query identity are `artifacts/cc08-query-final.stdout`; no new caller outside the existing set-class, README, OTH and CLI routes appeared. The JSON adds no Rust/Markdown match and is counted in the complete166-input population.

## Nine-row CC walk

The opening ledger and closing walk both contain nine original IDs; first-five ledger cells remain unchanged. `attested` below means CC supplied candidate evidence only; it is not CDC acceptance.

| ID | CC candidate status | Evidence and remaining distinction |
| --- | --- | --- |
| S01 | attested | Three true pre-fix numerical failures; post-change compact/four-note/deep/empty/singleton/chromatic/periodic cases pass in focused debug/release. Full comparator and returned representation are source-reviewed. Await CDC reproduction/review. |
| S02 | attested | Exact pinned fixture identity; every record compared against public normal/prime/IV in both focused profiles, with shape/cardinality/membership/pair-count checks and224-form profile. Await CDC review of oracle use and implementation. |
| S03 | attested | All4096 actual prime/IV comparisons;41 literal Forte controls;715/3381 outcome counts; existing raw/T-I/serde assertions pass all isolated feature tests. Protected bodies/table unchanged by scoped diff. Await CDC review. |
| S04 | attested | Fourteen fixed OTH representative/prime/Forte tests pass; real debug/release CLI outputs preserve all14 labels and52-mode metadata. RUST-011 export-field limitation is explicitly retained. Await CDC reproduction/review. |
| S05 | attested | Attached API docs and scoped README explanation/examples; all16 complete current Rust-class README fences externally pass, including exact E0616 controls. Await CDC review. |
| S06 | attested | All ten issued native gates exit0; 90% floor exceeded at96.30%. Existing default/midi test warning is preserved and separately owned by Root/A04; lint/docs pass. Await CDC review of captured command/population evidence. |
| S07 | attested | Candidate manifest shows exactly four allowed product paths, no staged changes, unchanged lock, and162 other tracked files byte-identical. Final caller projection is128/7; whole source is166 with exactly the authorized fixture. Await CDC source-preservation review. |
| S08 | attested | This report, complete execution log, initial/final queries, raw gates, consumer sources/outputs and final candidate manifest are present. Initial false/failed attempts remain recorded; no acceptance is claimed. Await CDC row/account review. |
| S09 | open | Assigned independent CDC verification, retrospective, dated Arc02 bubble-up and Root candidate pin/acceptance have not occurred. CDC/Root own these steps; no self-acceptance. |

## Artifact inventory

CC-produced durable records under `artifacts/`: `execution.log`; `candidate-manifest.json`; `cc08-query-initial.stdout`, `cc08-query-final.stdout`; `pre-fix-literals.log`, `focused-debug-first.log`, `focused-release.log`, `forte-label-test.log`, `oth-forte-test.log`, `workspace-test.log`, four `library-*-test.log` profile logs, `make-lint.log`, `make-docs.log`, `coverage.log`; six `cli-{debug,release}-{orbits,q777-modes,export}` logs and `cli-readback.json`; `readme-fences-final.json`, `readme-consumer-doc-test.log`, two direct compile-fail diagnostic logs, and the standalone `readme-consumer/` sources/lock plus setup/format-failure records. Raw logs retain actual failures and warnings. `root-promotion/` files predate this CC execution and remain Root’s promotion evidence; they were not rewritten.

## Bubble-up to the arc

1. **Assigned capability:** Arc02 assigns Slice08 A13 canonical normal-order packing after accepted07. This candidate implements the adopted left-prefix policy, returns the cyclic actual-PC view, and preserves prime/Forte/vector/OTH behavior. The complete finite proof, native gates and public consumers pass on the exact uncommitted accepted07-derived Source candidate. It is not yet integrated: CDC must independently review this frozen worktree and Root must pin/integrate only accepted bytes.
2. **Arc-plan effect:** no A13 scope or delivery-order change was revealed. The known RUST-011 export prime-field limitation remains delivery12. The inherited VoiceMovement warning is a separate A04 cleanup that Root assigned to its existing owner; it does not expand Slice08. The arc plan remains a truthful guide for the next owner, so no structural edit is proposed here.
3. **Silent-drop diff:** specified four product paths and assigned evidence are delivered; no added test module/wiring, dependencies, CLI/export/body/table, parser/science/assignment/manual, or other production owner was changed. All162 non-allowed tracked files and the ignored lock are unchanged. The exact fixture is the one authorized new file. Failed attempts/setup corrections and the unrelated warning are recorded above and in raw artifacts. Pending CDC review, retrospective, dated arc update and Root integration are explicit S09 work, not silently counted as delivered.

Candidate handback is to Root/CDC at the unchanged Source base commit plus this exact working-tree manifest. CC does not commit, stage, push, mark rows done, or close A13/A04/project/release/Operator gates.
