# Slice close report — P07-A02-S01 explicit OTH stack contract

Status: implementation in progress; this intake record was written before dependent source edits. CC proposed-done report only; CDC independent verification and the slice retrospective remain outstanding.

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
