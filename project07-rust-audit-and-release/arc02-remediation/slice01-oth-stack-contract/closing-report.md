# Slice close report — P07-A02-S01 explicit OTH stack contract

Status: first refinement candidate attempt2 independently accepted by CDC for the bounded stack-contract increment; all8rows closed. Root source commit/integration and full001/P08remain open. CCinitial/refinement proposals and the failed first review are preserved below; the explicitly CDC-authored final addendum and cdc-verification.md supply current independent status, not CCself-acceptance.

## Assignment and source state

- Assignment: issued immutable `cc-prompt.md`, iteration 1, planning dispatch commit `176baee`.
- Planning authority: reviewed design in `oth-contract-design.md`; whole diagnosis accepted at `ceb9a76`.
- Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, HEAD `30e9aaf14a8663bb00b085672ca579e27daad944`, clean before edits.
- Ownership: root retains Git index, staging and commits; CC has exclusive source and `.7/target` mutation/build ownership until handoff. No other builder was active at dispatch.
- Assignment restrictions: source changes limited to quintal/quartal modules and affected tests/wiring, library docs if needed, and active `README.md`. No manifests, dependencies, versions, CI, Make, external repositories, archives, staging, commits or publication.

## Intake — complete before source edits

All required text below was read from the exact installed skill root `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills` and planning root `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release`. The source files were read from the pinned worktree above. Range reads were contiguous; oversized combined outputs that reported truncation were recovered with contiguous smaller reads. No known required-text gap remains.

| Manifest item | Loaded extent / state |
| --- | --- |
| `cc-prompt.md`, `slice-plan.md`, `ledger.md`, `oth-contract-design.md` | Complete files. Prompt unchanged after issue. |
| `project-plan.md` | Complete sections `Definition of done and boundaries`, `Binding Open Tone Harmony acceptance`, and `Workflow, authority and ownership` (lines 13–56). |
| `arc-plan.md`, arc `ledger.md` | Complete files. |
| Audit report | Complete `RUST-001`, `RUST-002`, `RUST-003`, `Things inspected without additional findings, and limits`, and `Coherence and cross-cutting observations` sections. |
| `collaboration-framework/SKILL.md` | Complete file, lines 1–581; loaded in contiguous ranges including recovery after truncated combined output. |
| `project-management/guides/README.md`, `project-management/SKILL.md` | Complete files, 232 and 88 lines. |
| `engineering-methods/guides/01-engineering-methodology.md` | Complete lines 1–153, 326–550 (Autonomous Mode through assignment/closure), 551–581 (workflow selection); Codex authority section complete, lines 582–630. |
| `engineering-methods/guides/07-implementation-prompt-authoring.md` | Complete `Required reading and CC intake` subsection, lines 297–398. |
| Project-management guides `02-canonical-planning-worktree.md`, `04-closing-slices.md`, `06-confirmation-protocol.md` | Complete files: 334, 122, and 103 lines. |
| Work-verification `SKILL.md`, guides `01`–`05` | Complete files: skill 51 lines; guides 115, 72, 81, 59, and 147 lines. |
| Rust `SKILL.md` | Complete file, lines 1–611. |
| Rust `11-anti-patterns.md` | Complete file, lines 1–2188, contiguous chunks; all AP-01–AP-70 and summary/reminders loaded. |
| Rust `05-type-design.md` | Complete required sections TD-03 (89–167), TD-05 (168–215), TD-12 (467–553), TD-14 (554–608). |
| Rust `02-api-design.md` | Complete required sections API-18 (537–606), API-20 (607–647), API-24 (748–785), API-27 (837–866), API-39 (1221–1266). |
| Rust `03-error-handling.md` | Complete required sections EH-01/02/03/04 (6–167), EH-10 (370–401), EH-14 (529–565), EH-19 (752–793). |
| Testing `SKILL.md`, guides `01-testing-discipline.md`, `03-validation-gates.md` | Complete files: 35, 91, and 132 lines. |
| Source `README.md`, `CLAUDE.md` | Complete files: 477 and 75 lines. |
| Quintal source `types.rs`, `display.rs`, `constructors.rs`, `duality.rs`, `error.rs`, `mod.rs` | Complete files: 198, 186, 42, 118, 41, and 51 lines. |
| Quartal source `types.rs`, `display.rs`, `constructors.rs`, `conversion.rs`, `duality.rs`, `voicing.rs`, `error.rs`, `mod.rs` | Complete files: 84, 154, 196, 22, 74, 69, 60, and 66 lines. Also complete affected `quartal/verification.rs` (143 lines) and `quartal/interval.rs` (38 lines). |
| Library docs and test wiring | Complete `crates/mt/src/lib.rs` (50 lines), `crates/mt/tests/tests.rs` (50 lines), quintal/quartal test module roots. |
| Affected test files | Complete quintal `test_types.rs`, `test_constructors.rs`, `test_duality.rs`, `test_display.rs`; quartal `test_types.rs`, `test_constructors.rs`, `test_root_constructors.rs`, `test_duality.rs`, `test_display.rs`, `test_voicing.rs`, `test_quartal_quintal_identity.rs`, `test_verification.rs`, `test_modes.rs`, and `test_functional.rs`. Retained `QuartalOrbit::to_quintal` caller bodies were inspected. |

### Required-data query coverage (separate from text reads)

On pinned source HEAD `30e9aaf14a8663bb00b085672ca579e27daad944`, ran repository-wide `rg -n` over **all `crates/` and active `README.md`** for `quintal_reading`, `quartal_reading`, free `to_quartal` / `to_quintal`, `quartal_interval_structure`, `quintal_interval_structure`, `legal_quintal_stacking`, `interval_structure`, `quartal_root`, both stack renderers, `from_stacked_fourths`, and `chord_notes`. Command exited 0 with complete output. The only CLI hits are unchanged-signature quintal renderer calls in `crates/mt-cli/src/cli.rs:705,718`; their containing function is read as part of implementation follow-through. No CLI caller uses a removed name. `QuartalOrbit::to_quintal` in quartal implementation/tests is a distinct retained method and is excluded from free-function removal. All affected library/test/doc bodies were read above. The MCP mapping from sorted `PcChord.pcs()` to `chord_notes` is described in the approved design; no external repository was queried or modified. No query error or truncated query result occurred.

## Contract readback

`PcChord` is an unordered, sorted set and cannot preserve a root or traversal; its `pcs()` result is not a stack. New `PcStack` is the validated ordered object: preserve the supplied root and order, validate PC range first, duplicates second, then widened upward modular adjacent steps against quintal `{6,7,8}` or quartal `{4,5,6}`; derive intervals and set projection instead of storing duplicate facts. Under the existing optional `serde` feature, use exact snake-case `kind` plus `pitch_classes_in_stack_order` JSON and route deserialization through the same validation. The subtle rejection is sorting input during stack ingestion or reducing each malformed recipe interval modulo 12 before checking it: both would turn invalid caller intent into a different valid object.

Selection is deliberately two-policy: `quintal_stack()` and independently selected `quartal_stack()` each return their lexicographically first legal tuple; `quartal_stack_from_quintal()` instead dualizes the selected quintal tuple. The known 13-of-228 difference is valid. Renderers retain their own named policies and sorted set fallback; root construction follows the corresponding accessor. Generic `VoicedChord` remains ascending absolute MIDI, with physical upward and signed descending gaps separate from modular stack direction. `QuartalVoicedChord` is only a fiber-direction wrapper, so nonroot inversions may have gaps outside fourth bounds. `QuartalOrbit::to_quintal` remains; removed free voicing conversion names and reading aliases are migrated to explicit accessors/wrappers.

Scope delivers RUST-001 and the new validated-stack part of RUST-003. Existing finite MIDI bounds, existing `PcChord`/voice/metadata serde and storage invariants, centrality, and all other diagnosis findings remain later work; no opportunistic fixes. Acceptance is still CDC's independent reproduction against the current source and ledger, followed by the required slice close/arc bubble-up; CC's command results are attested only.

## Implementation and closure status

Source edits had not begun when this intake was written. Per-row S01–S08 evidence, exact checks, failed attempts, artifact inventory, silent-drop comparison and bubble-up are to be appended after implementation. This record does not claim independent acceptance.

## Implementation candidate and proposed closure

The candidate remains uncommitted in the source worktree; root owns the index and commit. Implemented the reviewed boundary: `PcStack`/`StackKind`/`StackError` and validated optional serde; independent lexicographic set selectors; dual-derived quartal stack; set and physical-voice accessors; render/root/conversion wiring; removal of the ambiguous free conversion and voiced-reading APIs; migration to `QuartalVoicedChord::{from_voiced,into_voiced}`; and active README examples including a stack-ordered MCP `chord_notes` mapping. `QuartalOrbit::to_quintal` and interval complement/reversal/orbit APIs remain. The source patch preserves the pre-existing root-before-count error precedence in `from_stacked_fourths`.

Source files changed:

- `README.md`
- `crates/mt/src/quintal/stack.rs` (new), `types.rs`, `display.rs`, `duality.rs`, `mod.rs`
- `crates/mt/src/quartal/constructors.rs`, `conversion.rs`, `display.rs`, `duality.rs`, `error.rs`, `mod.rs`, `types.rs`, `verification.rs`
- `crates/mt/tests/quintal/mod.rs`, `test_duality.rs`, `test_stack_contract.rs` (new)
- `crates/mt/tests/quartal/test_duality.rs`, `test_quartal_quintal_identity.rs`, `test_types.rs`, `test_verification.rs`, `test_voicing.rs`

No manifest, lockfile, Make/CI file, unrelated musical algorithm, external repository, or archive was changed. `git diff --check` is clean. Re-ran exact removed-name caller query over `crates/` and `README.md` after migration: only the migration paragraph names removed compatibility APIs; no active source caller remains. `QuartalOrbit::to_quintal` hits are its retained method, not the removed free function.

### Behavioral evidence

- Independent integration oracle enumerates every one of 495 four-PC sets and all ordered permutations without calling the implementation selector. It agrees with quintal and quartal selector tuples and reports 228 legal sets for each direction; on the 228 legal sets, independently selected quartal differs from dual-of-selected-quintal exactly 13 times. Dual involution and set projection hold for every legal quintal selection.
- Public-value tests prove sorted set `[0,2,7,9]` differs in representation from preserved stack `[0,7,2,9]`; asymmetric `[0,6,1,9]` duals to intervals `[4,5,6]`, while recipe `[7,7,8]` duals to `[4,5,5]`.
- Validation tests establish range-before-duplicate-before-step behavior and reject raw invalid recipe size 19 instead of reducing it modulo 12.
- Optional serde emits the exact `kind` / `pitch_classes_in_stack_order` shape, preserves order on round-trip, and rejects invalid kind, length, out-of-range pitch, duplicate pitch, illegal step, and unknown field.
- Physical voice tests separate `[48,55,62,69]` upward MIDI gaps `[7,7,7]`, descending pitches `[69,62,55,48]`, and signed descending gaps `[-7,-7,-7]` from modular dual intervals. A fiber-direction quartal wrapper also preserves `[6,7,8]` physical gaps.
- Existing renderer examples/fallback, root-constructor checks across the 228-set base space, quartal fiber identity, orbit/fiber laws, and the migrated wrapper caller suite all pass.

### Commands and outcomes

All commands ran from `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x` on the assigned source branch; all are attested by CC and remain subject to CDC reproduction.

| Command | Result |
| --- | --- |
| `cargo fmt --all` | Exit 0. |
| `cargo test -p music-comp-mt --all-features --offline --no-run` | Exit 0; test executables built. |
| `cargo test -p music-comp-mt --all-features --offline` | Exit 0; 73 unit, 86 coverage, 656 integration, 31 doctests passed; 846 total, none failed/ignored. |
| `cargo test -p music-comp-mt --no-default-features --offline && cargo test -p music-comp-mt --no-default-features --features midi --offline && cargo test -p music-comp-mt --no-default-features --features serde --offline && cargo test -p music-comp-mt --all-features --offline` | Exit 0 for the full serial chain. |
| `cargo test --workspace --all-features --offline` | Exit 0, workspace tests and doctests pass. |
| `make lint` | Exit 0; format plus default-feature and all-feature Clippy pass. Repeated after final constructor precedence adjustment, still exit 0. |
| `make docs` | Exit 0; library and CLI docs generated without warnings. Repeated after final documentation/source change, still exit 0. |
| `cargo llvm-cov --workspace --all-features --fail-under-lines 90` | Exit 0; 7,689/7,967 lines, 96.51%; threshold passed. |
| `cargo test -p music-comp-mt --all-features --offline --test tests quintal::test_stack_contract -- --nocapture` | Exit 0; 5/5 new stack contract tests passed (run repeated after final small constructor adjustment). |
| `cargo test -p music-comp-mt --all-features --offline --test tests quartal::test_constructors` | Exit 0; 13/13 affected constructor tests passed. |
| `git diff --check` | Exit 0, no whitespace errors. |

During the in-progress migration, an early `cargo check` reported one unresolved internal import after the free conversion was removed; that internal verification caller was migrated to `from_voiced`. An initial integration compile surfaced remaining test imports/old assertions; those were migrated to the explicit wrapper and physical accessors. These were implementation feedback, not unresolved candidate failures. No gate remains unrun.

### Eight-row proposed reconciliation

| ID | Proposed state | Evidence / limitation |
| --- | --- | --- |
| S01 | proposed-done | Exact dispatch/source state, read extents, all-crates required-data query and disposition, and source-cited contract readback are recorded above. |
| S02 | proposed-done | Public constructors/accessors and independent all-495-set oracle; 228 legal in each kind; validation and dual tests. |
| S03 | proposed-done | Feature-gated valid/invalid JSON tests and no-default plus serde-only matrix. This covers new `PcStack`; existing voice/metadata serde defects remain RUST-003 follow-up. |
| S04 | proposed-done | Physical up/down MIDI APIs, native/wrapper tests, and legal nonroot fiber inversion with non-fourth gaps. |
| S05 | proposed-done | Independent lexicographic quintal and quartal selectors, retained dual policy, 13 distinct choices, old renderer expected strings/fallback and 228-root checks. |
| S06 | proposed-done | Migrated source/tests and README side-by-side, migration, and MCP `chord_notes` example. No external consumer repository was changed. |
| S07 | proposed-done | Package feature matrix, full workspace offline tests, lint, docs, direct line coverage and scoped regressions pass. Other audit findings/bounds were left untouched. |
| S08 | open | CDC has not yet independently reproduced current source results or written closure retrospective/bubble-up evidence. CC makes no independent acceptance claim. |

The only material validation friction was the expected transient compiler feedback during caller migration, recorded above and resolved before all final gates. No final-gate failure or deviation from approved design remains. The assignment's future findings remain as recorded in the contract readback; no opportunistic RUST-002 bounds/metadata or centrality change was made. Proposed-done is not accepted-done: await CDC's row-by-row source review and independent checks; root remains sole stage/commit owner.

## 2026-12-08 first refinement intake — candidate attempt 2

Active assignment is `arc02-remediation/slice01-oth-stack-contract/cc-prompt-iteration01.md`, first refinement of the preserved `cc-prompt.md`, issued by root from planning snapshot `6c0fb79`. The slice-plan Assignment history matches this path, predecessor, unresolved findings, and current disposition. Root transferred exclusive source/`.7/target` ownership. Rechecked source `release/0.7.x` at HEAD `30e9aaf14a8663bb00b085672ca579e27daad944`; the 22 changed-file hashes and tracked-diff SHA `4865c7b7be1f2380ef995667836cf95f1d68566fa2f7a88b335a251613546625` match the immutable `artifacts/root-candidate-iteration-1.json` identity. This is the deliberate uncommitted 164-input/22-path first candidate, not a clean tree; no reset or staging was done. Source stayed unchanged through the full intake below.

| Refinement input | Loaded extent / outcome |
| --- | --- |
| Current `cc-prompt-iteration01.md`, prior `cc-prompt.md`, `slice-plan.md`, `ledger.md`, `oth-contract-design.md`, `cdc-verification.md`, `closing-report.md`, `artifacts/root-candidate-iteration-1.json` | Complete current assignment/history/records. CDC's first-attempt failure and retained/invalidated evidence read in full. |
| `arc-plan.md`, arc `ledger.md`, root `root-fiber-direction.md` | Complete applicable slice breakdown, current arc state, and independently attributed direction witness. |
| Installed implementation-prompt guide | Required intake subsection lines 297–398 and corrective-iteration section lines 441–470, complete. |
| Installed PM guide 03 | Complete `Issuing and executing an iteration` lines 202–263. PM guide 04 | Complete named subsections: iteration on failed review (28–41), closing report (43–71), bubble-up check (72–end). |
| Installed work-verification guide 05 | Separation rule (7–25), Autonomous Mode reviewer attribution (27–50), assigned reviewer slice verification (52–72), and correction retention rule (73–105), complete. |
| Rust/testing governing references retained from attempt 1 | The same context previously loaded Rust `SKILL.md` complete lines 1–611 and mandatory `11-anti-patterns.md` complete lines 1–2188; Rust type-design TD03/05/12/14, API-design API18/20/24/27/39, error-handling EH01/02/03/04/10/14/19, testing `SKILL.md` and guides 01/03 remain the recorded governing extents in the intake above. The current pass changes prose/tests only; no changed contract design. |
| CDC iteration-1 artifacts | Read complete original README failure/log, failed extracted `src/main.rs`, corrected `readme_fixed.rs`, public `contract.rs`, its log, and observation JSON. Independently attributed fiber witness also loaded in full. |
| Current source for this pass | Complete active README perspective/fence/migration region; full quintal `types.rs`, `duality.rs`, `fiber.rs`, `constructors.rs`; quartal `types.rs`, `conversion.rs`, `duality.rs`, `voicing.rs`, `constructors.rs`, `interval.rs` as applicable; complete stack test and quintal duality test; complete affected quartal constructor/root-constructor/duality/voicing tests. Existing direct callers/comments queried below. |

### Refinement contract readback

`PcChord` is sorted set data; `PcStack` preserves a named ordered PC traversal with positive modular steps, and reversal plus domain change is its dual. `VoicedChord`/`QuartalVoicedChord` carry ascending absolute MIDI notes and physical gaps; descending physical intervals are signed and cannot be called positive fourths. A quartal wrapper is a fiber-direction carrier. The actual `t_quartal` implementation invokes `t_minus1`, which moves every voice via the predecessor step in the cyclic chord scale; it is not a top-note-only octave displacement. For safe seed `r=[57,62,67,72]`, the first step is `[55,60,62,69]`, with physical gaps `[5,2,7]`; that is a supported carrier despite gaps outside the root-stack fourth domain. The selected cycles satisfy uniform-octave equivalence `D0=U0` and `Dk=U(4-k)-12` voicewise for `k=1..3`, not equality as finite MIDI tuples, and two selected root cycles do not enumerate all possible same-set voicings.

The remaining authorized delta is I1-01..03: correct the README array iterator and compile/run its actual full fence; correct owning active prose, including raw structure definitions, PC-dual direction, same-kind orbit reversal, projection-only fiber equivalence, and MIDI-block octave docs; retain public tests for the asymmetric physical example, actual native and nonroot operations, and exact valid nonzero-root JSON for both kinds. No production API/schema/feature/algorithm change is authorized or required by the public witnesses. Keep earlier CDC findings and full-gate evidence unchanged; retain initial full workspace/matrix/coverage only as prior evidence for unchanged product algorithms. Doer results stay proposed-done pending CDC.

Required-data caller/prose search over all `crates/` and active `README.md` inspected complete returned hits for direction, octave/fiber claims, interval-partition claims, removed names and stack/physical accessors. Relevant remaining prose locations are `README.md` perspective intro and corrected-example fence; `quartal/mod.rs`; quintal/quartal types, conversion, duality and quartal voicing modules; root constructor docs; and the changed quintal duality comment. Hits for raw `reverse_interval_structure`, the `QuartalOrbit::to_quintal` mapping, active `pc_chord_quartal_intervals`, and description of upward modular steps are distinct legitimate operations and will be clarified rather than blanket-rewritten. No new dependency/manifest or external source trigger applies. Intake complete before edits; no blocker or unresolved contract decision.


## 2026-12-08 first refinement execution — candidate attempt 2

Executed `cc-prompt-iteration01.md` as the first corrective pass; this does not rewrite either issued prompt or the first-attempt evidence. Current source remains `release/0.7.x` at `30e9aaf14a8663bb00b085672ca579e27daad944`. Relative to attempt 1, the tracked-diff SHA is `12088bb1e901e3d66cb115f3c08fdaec4849282fd38719b114ac78b165de864e`; all changes remain uncommitted/unstaged. The correction delta is prose and tests only; public APIs, schema, feature set, and executable production algorithms are unchanged. `quartal/conversion.rs` changes only its explanation; its expression and behavior are unchanged.

### Findings repaired

- **I1-01 / S06:** inserted `.into_iter()` before array mapping/collection in the active README fence. The exact extracted fence is byte-for-byte the preserved `artifacts/readme-consumer-iteration01/src/main.rs`; a real path-dependent consumer at `/private/tmp/mt-rs-readme-iteration01` compiled and ran it successfully. A durable integration assertion also collects the ordered C/G/D/A names from `PcStack::pitch_classes_in_stack_order()`. This is actual README-consumer execution, not a claim that rustdoc runs README fences.
- **I1-02 / S04/S06:** corrected active prose in quintal/quartal types, duality, conversion, traversal, constructors, module docs, and README. Raw `reverse_interval_structure` is described as exact tuple reversal, while `PcStack::dual` reverses order and changes to complementary upward modular steps. `orbit_self_duality` is accurately described as same-kind T/I tuple reversal. `t1_reversal_equivalence` and its quartal delegate are explicitly projection-only. Quartal fiber steps describe all-voice chord-scale action; cycle prose states the uniform octave relation and limits claims to selected representatives. Constructor docs distinguish MIDI-block indexing (`12 * base_octave`) from scientific octave labels. The prior misleading quintal test comment was renamed/reworded as physical-gap compatibility.
- **I1-03 / S03/S04:** extended public regressions. Asymmetric MIDI `[48,54,61,69]` is checked for upward `[6,7,8]`, PC order `[0,6,1,9]`, descending pitches `[69,61,54,48]`, signed gaps `[-8,-7,-6]`, and distinct modular dual `[4,5,6]`. Native fourth construction checks `[48,52,57,63]` with physical `[4,5,6]`; actual nonroot `t_quartal` checks `[55,60,62,69]` with physical `[5,2,7]`. Serde checks exact nonzero-root JSON for quintal `[2,8,3,11]` and quartal `[11,3,8,2]`, retaining kind/order on round-trip. Cycle tests check `D[0]=U[0]` and `D[k]=U[4-k]-12` for all voices on a safe seed, plus disjointness of selected root cycles without claiming all possible same-set voicings. The independent 495-set/228/13 oracle remains intact.

### Current changed paths and artifacts

Source correction paths (all within the original permitted surface): `README.md`; `crates/mt/src/quartal/{constructors,conversion,duality,mod,types,voicing}.rs`; `crates/mt/src/quintal/{constructors,duality,types}.rs`; `crates/mt/tests/quartal/{test_quartal_quintal_identity,test_types}.rs`; `crates/mt/tests/quintal/{test_duality,test_stack_contract}.rs`. No manifest/lock/CI/Make/other algorithm/external repository changed. The final source has 24 changed paths: the 22 initial candidate paths plus the two newly touched allowed prose files `quartal/voicing.rs` and `quintal/constructors.rs`.

Useful new raw execution artifact: `artifacts/readme-consumer-iteration01/{Cargo.toml,src/main.rs,readme-check.log}`. These are a temporary path-dependent consumer source, isolated package manifest, and actual final command output. The consumer's generated lock/build live only under `/private/tmp/mt-rs-readme-iteration01`, not in product source or planning artifacts. No other durable artifact was created in this iteration.

### Required-data disposition

The complete pass-2 query was `rg -n -i 'top.to.bottom|top to bottom|bottom.to.top|bottom to top|drop(ping)? the top|rais(e|ing) the bottom|same (four|4)|same voiced chords|all 8|eight distinct voicings|partition the octave|quartal (reading|structure)|quintal (reading|structure)|quintal_reading|quartal_reading|(^|[^[:alnum:]_:])to_quartal\s*\(|(^|[^[:alnum:]_:])to_quintal\s*\(|quartal_interval_structure|quintal_interval_structure|intervals_upward_mod12|signed_intervals_descending|adjacent_intervals_upward|pitch_classes_in_voice_order' crates README.md`. Exit 0, complete output inspected. Remaining source hits are corrected direction/accessor descriptions and legitimate APIs. `QuartalOrbit::to_quintal` in `quartal/orbit.rs`, its functional/mode callers/tests, and its README example are retained orbit mappings, not removed free voice converters. `reverse_interval_structure` remains raw tuple reversal; `pc_chord_quartal_intervals` remains a selected quintal dual; physical `adjacent_intervals_upward` remains on the ascending MIDI carrier. No active stale top-note-only or finite-tuple-reversal statement remains in owning quintal/quartal prose or README.

### Fresh correction checks

All command results below are CC-attested for attempt 2; retained attempt-1 results are separately labeled and were not rerun unless stated.

| Command | Current result |
| --- | --- |
| `cargo fmt --all` | Exit 0. |
| `cargo test -p music-comp-mt --all-features --offline --test tests quintal::` | Exit 0; 270 passed, 0 failed/ignored. |
| `cargo test -p music-comp-mt --all-features --offline --test tests quartal::` | Exit 0; 112 passed, 0 failed/ignored. |
| `cargo test -p music-comp-mt --all-features --offline --doc` | Exit 0; 31 passed, 0 failed/ignored. |
| `cargo test -p music-comp-mt --all-features --offline --test tests quintal::test_stack_contract` | Exit 0; 6 passed, 0 failed/ignored. |
| `cargo test -p music-comp-mt --no-default-features --offline --test tests quintal::test_stack_contract` | Exit 0; 5 passed, 0 failed/ignored. |
| `cargo test -p music-comp-mt --no-default-features --features serde --offline --test tests quintal::test_stack_contract` | Exit 0; 6 passed, 0 failed/ignored. |
| `cargo run --offline --manifest-path /private/tmp/mt-rs-readme-iteration01/Cargo.toml` | Exit 0; actual extracted README fence compiled and ran as a consumer of the public path dependency. Output/source archived at `artifacts/readme-consumer-iteration01/`. |
| `make lint` | Exit 0 after final source/test/doc edits; format and default/all-feature Clippy pass. |
| `make docs` | Exit 0 after final source/doc edits; library and CLI docs generated without warnings. |
| `git diff --check` | Exit 0. |

### Retained evidence and current eight-row proposal

CDC's first-attempt record explicitly supports retaining S01/S02/S05 if governing inputs and production algorithms remain unchanged. The source HEAD, prompt/design/ledger, dependencies and selector/schema/render/root algorithms are unchanged; the 495-set oracle, constructor paths, renderer/root regressions and initial full tests therefore retain their original independent scope/date. The complete first-attempt `cargo test --workspace --all-features --offline`, isolated feature matrix, `make lint`, `make docs`, and direct `cargo llvm-cov --workspace --all-features --fail-under-lines 90` (96.51%) are **retained CC-attested gate evidence**, not fresh iteration-2 runs. CDC's review explicitly permits that retention for unchanged production code; affected scoped suites, no-default/serde regressions, doctests, lint/docs and the README consumer were freshly run above. No production algorithm/API/schema/feature changed, so no workspace/coverage rerun was triggered.

| ID | Current CC proposal | Evidence / remaining gate |
| --- | --- | --- |
| S01 | proposed-done, retain prior independent evidence | Assignment identity, exact candidate hashes, intake/readback and complete query are recorded above; CDC may revalidate current assignment. |
| S02 | proposed-done, retain prior independent evidence | Same public API/validation/selector implementation; independent 495/228/13 oracle retained. |
| S03 | proposed-done | Both-kind, nonzero-root exact JSON/order regression and malformed cases; fresh no-default and serde-only runs. Existing legacy-type serde/bounds remain later scope. |
| S04 | proposed-done | Corrected prose, asymmetric physical direction, native fourth, actual nonroot carrier and exact octave-cycle relation all freshly pass. |
| S05 | proposed-done, retain prior independent evidence | Selector/render/root code unchanged; independent 495/228/13 and existing canonical display/root tests retained. |
| S06 | proposed-done | Corrected README compiles/runs from exact extracted fence; durable public integration mapping; migration/caller prose updated. |
| S07 | proposed-done | Fresh affected quintal/quartal suites, stack feature variants, doctests, lint/docs, and actual README consumer pass. Prior workspace and 96.51% direct coverage remain explicitly retained only because executable production code is unchanged. |
| S08 | open | CDC must independently inspect attempt 2 and decide retained evidence, reproduce the corrections, and finish retrospective/bubble-up if accepted. CC does not claim independent acceptance. |

Earlier attempt-1 proposed-complete entries and its reviewer rejection remain preserved as chronology; the current ledger reflects S01/S02/S05 evidence retention, S03/S04/S06/S07 proposed-done, and S08 open. The known RUST-002 bounds/storage issues, RUST-003 existing voice/metadata/graph serde concerns, stronger fallible tuple-level reversal verification, centrality, and later arc work remain deferred. No failure, scope change, API/schema/algorithm deviation, or unrun correction gate remains. Root retains source/index/commit ownership; candidate is ready for CDC review and source/target freeze.


## CDC independent close and bubble-up — 2026-12-08

CDC (OpenAI GPT6.1 Sol High, a separate context from CC) independently accepted the bounded first stack-contract increment at frozen candidateattempt2/tree3907de60688a7222291a6b0d289bc15c85cd47628ff9e5b9ea2c98b484560350 after reviewing the actual first refinement6c0fb79. See cdc-verification.md for all8row dispositions, fresh270quintal/112quartal/31doctest/feature/lint/docs/actualREADMEconsumer checks and carefully attributed retained evidence. cdc-retrospective.md records actual difficulties, planning/review contributions and next-slice watch items. This addendum is CDC's statement, not a rewritten CCattestation or erasure of attempt1failure.

Arc02A01now has the bounded public set/stack/physical contract and machine-visible new-stack schema, with two canonical quartal policies and actual ordered-name caller. Root source commit/integration remains pending. No new algorithm/scope expansion was needed; the first refinement corrected prose/public example and completed retained regressions. Approved02storage/operations plus03metadata split remains the next sequence, revalidated from accepted01commit before issue. Complete RUST-001/003, OperatorP08 and all other finding/release gates remain assigned/open. The arc/project ledger bubble-up reflects that boundary; root's unrelated prior P01/P02rowstate mistake is explicitly corrected against actual criterion identity.
