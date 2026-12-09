# CC corrective iteration05 — document the two core generation error contracts

Prepared for Root review, **NOT ISSUED**, 2026-12-09. Project07/Arc02/Slice05. Predecessor is `cc-prompt-iteration04.md`, issued2c67403c/SHAfee4dece. Receiver remains `/root/cc05_completion`, selected OpenAI gpt-6-luna/high; independent CDC `/root/cdc` remains selected OpenAI GPT6.1 Sol High. Four actual refinements have been used; this becomes the **fifth and final permitted refinement only at Root issue**, without resetting the slice or A/B history. All nine original criteria and higher acceptance remain open. This is an original S07/MUST documentation gap and completion of original S08/S09 duties, not a new finding, API or blanket missing-docs campaign.

`SOURCE=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`; `SLICE=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice05-core-sound-and-production`; `SKILLS=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`. Root owns all Source/build targets/Git/external actions. Returned04 is an **unaccepted** overlay on HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, branch release/0.7.x,165 inputs/40 changed paths, tree `4bf8e979e717690dd2eabca723106f3d511a26ea6c362e8dd837fb3a1e4ce41f`, exact patch `4acf524d9665df358ef9bc2dd78535b29d03effd99aa5e206c0e7c9c570368f9`, unchanged audit-time Cargo.lock SHA256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, empty index. Authoritative pin is `SLICE/artifacts/stage-b/iteration04/root-return-pin/root-candidate-iteration-1.json/.patch`. Do not restore/replay/reset/stash this overlay or use a prior progress pin as the current baseline.

## Actual gap, precise comments and protected product

CDC read the complete changed library owners, integration owners and public docs, plus the complete affected CLI body/delta, without native commands. Its actual40-path preload hashes match the returned04 pin; all165 current input tuples were separately checked. This is source reconnaissance, **not** a final semantic verdict or independent runtime/source acceptance. Root confirmed the two-method gap under assigned Rust EH-14 and DC-04/DC-05, each **MUST**: callers need the actual new/changed failure conditions at the fallible method. Existing Midi/physical Interval/set_pattern error prose does not document these two methods.

After a separate Root transfer, replace only the rustdoc comments immediately attached to these two existing methods. Use the following literal blocks; keep the signatures and every executable statement unchanged. Rustdoc links below use actual public types/variants already in scope. No new code examples or tests are needed.

1. Absolute `SOURCE/crates/mt/src/note/mod.rs`, `Notes::notes`, currently summary at129/signature130. Replace its one-line summary with:

```rust
    /// Get the sequence of notes.
    ///
    /// # Errors
    ///
    /// Implementations define their own generation failures through `Self::Error`.
    /// For [`Chord`](crate::chord::Chord) and [`Scale`](crate::scale::Scale),
    /// the error wraps [`NoteError::UnrepresentableNote`] when a selected spelling
    /// cannot represent its target sound with a written octave in `0..=255`.
    /// This differs from checked MIDI conversion: successfully produced symbolic
    /// notes may still lie outside MIDI's `0..=127` range.
```

This is an implementor-defined trait contract. Custom `Notes<Error=io::Error>` may have genuine production errors unrelated to representability; do not promise that all implementors wrap NoteError, restrict all producers to MIDI, or conflate `NotesOutputError::Production` with writer I/O. Existing generic/dyn/custom-error controls remain intact.

2. Absolute `SOURCE/crates/mt/src/scale/mod.rs`, `Scale::new`, currently summary163/signature164. Replace its one-line summary with:

```rust
    /// Create a new scale with a given direction.
    ///
    /// # Errors
    ///
    /// Returns [`ScaleError::IncompatibleMode`] when a named `mode` is not
    /// supported by `scale_type`. `None` is accepted for every scale type.
    /// Construction validates the symbolic pattern, not the physical register.
    /// It may succeed while [`Notes::notes`] later returns [`ScaleError::Note`]
    /// because a selected spelling cannot fit its required written octave.
```

All nine ScaleType values accept None; named compatibility remains the existing46-valid/224-rejected270-request policy. This comment adds no constructor MIDI or physical representability restriction, new mode, fallback, range, cache or serde rule. The canonical built-in interval recipes and complete current bodies determine the stated errors; no implementation change is authorized.

**Product allowance for this pass is exactly those two rustdoc blocks.** Against returned4bf, every other product byte is protected: all signatures/executable tokens/private tests, the rest of these two files, all other163 inputs, README/CLAUDE/examples, fixtures, manifests/locks/features/versions/Make/CI. No new product files, examples, tests, lints, lint suppression, dependency, broad formatter write or public API/schema change. Initial/03/04 describe the preserved cumulative implementation; their earlier broader B editing allowances do not authorize additional product work in05. A required extra repair stops for Root/CDC with actual evidence; at the cap do not invent iteration06 or a scope/criterion waiver.

## Phase0 — actual current readback, then STOP

Before any edit, native/formatter/Cargo/tool-version command, load the required text below completely in bounded outputs, recovering every truncation. This is the same B context: preserve actual historical first loads and its planned compaction recoveries. A summary/hash never substitutes for an actual first full load; after actual context loss reload consequential bodies/contracts before dependent action and STOP for Root resume. Do not claim that reloading now proves an earlier read-before-edit/native chronology.

- **Required-full:** this entire05 prompt, complete immutable initial `SLICE/cc-prompt.md` (93 lines, SHA2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c), current entire `slice-plan.md` and `ledger.md` with all nine original first-five fields. Reconcile the current prepared/issued status with Root's factual dispatch rather than the draft's preserved NOT ISSUED header. All original B proof, consumers, query, self-review, close and independent-review duties continue.
- **Required-section, exact preserved cumulative bounds:** issued03 `SLICE/cc-prompt-iteration03.md` lines5–15 (actual A baseline, exact three expression exceptions and full B scope) and48–50 (cumulative preservation/return); issued04 `SLICE/cc-prompt-iteration04.md` lines5–20 (pin, exact private-module/test repairs, cumulative scope),28–32 (Make/data/ownership/recovery),36–57 (preservation, complete gates and close). Historical pin descriptions are qualified by current4bf; no earlier expression/module relocation may be reapplied as new work. The exact two comments and tighter current product protection above govern this pass.
- **Required-full source:** actual `SOURCE/crates/mt/src/note/mod.rs`559 lines/18,085 bytes and `SOURCE/crates/mt/src/scale/mod.rs`568/19,956, including every trait/default/helper/private-test/serde body; full `note/errors.rs`48/1,404, `chord/errors.rs`50/1,420 and `scale/errors.rs`66/1,897. **Required-section:** actual `SOURCE/crates/mt/src/chord/mod.rs` complete `impl Notes for Chord` at373–385. This supplies the actual generic trait and both built-in production/source contracts. Resolve drift against4bf before action; named complete bodies govern if offsets move after the authorized comment insertions.
- **Required-section domain:** installed `SKILLS/rust-guidelines/guides/03-error-handling.md` complete EH-14(529–565); `guides/13-documentation.md` complete DC-04(93–141) and DC-05(142–167). Their MUST error documentation applies to these actual two changed contracts, not an unrelated legacy docs/lint campaign. Complete `SKILLS/work-verification/guides/05-independent-verification.md`80–105 governs correction-proof applicability, and `SKILLS/testing/guides/03-validation-gates.md`103–109 governs actual lint/format significance. Initial current Rust/edition2021/90% floor/no-ignore/no-weakening/framework/Autonomous authority remains binding, with honest recovery of any lost consequential assigned sections before dependent work.
- **Required-full current return context:** `SLICE/artifacts/stage-b/iteration04/recovery04.md`; it qualifies all-green doer receipts versus open S07, absent canonical04 close and returned ownership. **Required-data:** all165 keyed path/bytes/SHA entries of Root's returned4bf pin and exact patch/HEAD/branch/40-path/index/lock comparison. Preserve original04 completion-check/recovery/receipts and all previous failures byte-for-byte. Its structured completion-check and final-gate/public-consumer records are historical reference-only for result details, not authority to skip new proof or claim prior independent acceptance.
- **Before any new native command:** fully reload actual `SOURCE/Makefile`1–60/196–202/203–215/239–251/303/304–313 and record actual read-before-new-command timing. It may be loaded during phase0, but if still pending at source transfer name it explicitly and complete it before the first native command. No Make introspection/Cargo/tool-version command before the relevant read and Root transfer.
- **Conditional before canonical close, when missing or lost:** complete initial assigned work-verification01–05, PM guides README and full04-closing-slices; PM02 existing/supporting evidence89–113, per-slice/verification/retrospective156–301 and iteration-preservation302–end; PM05 plan-change99–132. Preserve historical complete loads at their actual dates, recover current consequential text rather than silently assuming a compaction summary is sufficient. No new record type or acceptance role is introduced.

Write only `SLICE/artifacts/stage-b/iteration05/cc-intake.md` and needed current source/readback data in that home before transfer. State actual extents, truncation recovery, source-cited two-method semantics, generic/custom versus built-in failures, all nine consequences, unchanged original final duties, cumulative allowance and cap, current source/target ownership, remaining reads and real context limits. Retain the04 read-only post-compaction return and every earlier intake/observation; qualify incomplete original chronology rather than rewriting it. Then **STOP**. Root/CDC checks the actual intake; only Root's separate explicit transfer grants these two comment edits and exclusive absolute `CARGO_TARGET_DIR=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target`. Root keeps every other target, Git/index/external action, main and siblings. No source/native action is granted by this prepared prompt or a favorable intake check alone.

## Two-block preservation, full fresh proof and honest canonical close

After transfer recheck4bf, make exactly the two comment replacements, and inspect their rendered meaning and links against the complete current bodies **before gates**. Prove actual old/new doc-only delta at the two named anchors; remove only those complete attached comment blocks from old/new versions and compare every remaining byte, and compare the other163 inputs/lock/index exactly. This narrowly proves unchanged production/private tests, not identical compiled bytes or independent runtime acceptance. Retain cumulative6f22 plus03/04 expression/module proof at its actual identity; new current proof must explicitly account for both allowed05 blocks. No source changes after self-review/gates without reporting/reconciling freshness and scope.

Retain the original ten exact fresh final commands below, run after final doc edits/full source-and-row self-review from SOURCE with only the transferred absolute target:

```bash
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --locked
cargo test -p music-comp-mt --no-default-features --features midi --locked
cargo test -p music-comp-mt --no-default-features --features serde --locked
cargo test -p music-comp-mt --all-features --locked
make lint
make docs
cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90
cargo test -p music-comp-mt --all-features --locked core_sound_contract -- --nocapture
cargo test -p music-comp-mt --all-features --locked --release core_sound_contract -- --nocapture
```

The initial complete affected-family/both-profile duty also needs the existing CLI boundary in release. Actual04 workspace debug executed33 common-prefix cases (32 library plus `core_sound_contract_cli_reports_physical_scale_failure`), whereas each `-p music-comp-mt` selector executed32 and omitted CLI. The actual CLI Cargo target is `crates/mt-cli/tests/cli_tests.rs`; it currently contains7 tests, including the one witness that exercises both128-flat Scale and Chord output failures. Run this **single fresh supplement**, without replacing any of the ten commands or adding a redundant separate debug invocation:

```bash
cargo test -p music-comp-mt-cli --all-features --locked --release --test cli_tests
```

Final workspace gate01 supplies actual debug CLI integration proof; the supplement supplies optimized CLI proof. These are identified source populations, not predicted green counts: inspect actual target paths/test names/results and report any difference. Preserve genuine production exit1/empty stdout/diagnostic versus panic101 and the normal-output controls. This closes an existing whole-family/profile omission, not a new test or product change.

All eleven commands and all complete final README Rust/compile_fail specimens plus original generic/dyn/custom-error/NR/privacy/serde/CLI consumers require fresh execution on the same final bytes. Four isolated library states are TESTS including doctests, not compile checks or workspace serde-unification. Inspect exact nonzero debug/release families and actual coverage header/TOTAL lines;90% line floor/no ignored or weakened tests/exclusions remain unchanged. Preserve first-invocation raw stdout/stderr/argv/cwd/absolute target/UTC/real exit and every failed/successful attempt. Prior04 ten-green doer observations,95.75% lines (6,289 total/267 missed) and32/32 library selectors retain their own identity/date/actor; they substitute for no binding current-candidate gate and are not independently accepted source. No make push/publish/check-all, dependency/tool install or credential access by B.

Refresh all five original complete148-path caller projections, separate CLAUDE and every current new-API matching-line array/classification on final source; account for comment-induced hits and line shifts without forcing old counts. Refresh source inventory, preservation/current exception proof, all-nine source/proof self-review and actual supporting-artifact inventory. Source completeness and caller semantics remain required; a query cannot replace a full affected-body review, and unchanged executable tokens alone cannot waive native freshness.

There is currently **no canonical04 closing-report.md**. Its recovery04 and all original raw gate/consumer/history records remain supporting evidence at their exact identities; do not fabricate an accepted/complete earlier close or backdate one. After this assignment, write the single canonical `SLICE/closing-report.md` for current05 with attributed A/B and01–04 history, including the honest04 open S07/profile limits, new exact source/planning/artifact/command inventories, all actual failures/context recoveries/ownership timing, every original S01–S09 doer-attested disposition and specified-versus-delivered comparison. First-class plans/prompts/ledger/close are excluded from supporting-artifact inventory; generated reconstructible binaries/caches are not durable evidence entries. Keep last-three-column ledger/admin authority only, preserving every original first-five field and all prior observations/issued prompts/reviewer/parent records.

Stop every source/build process and return all transferred ownership to Root **before** the final three-part “Bubble-up to the arc”: delivered capability/exact candidate and unintegrated/unaccepted state; unforeseen scope/dependency/sequence changes or none with reason, including actual A/B/refinement mechanics; specified-versus-delivered and every remaining05 versus06–14 obligation. CDC still owns full independent source/all-nine reproduction, verdict and mandatory retrospective; Root alone pins/integrates/publishes exact accepted bytes. No A04/full RUST003/007/015/P03/P09/project/release/Operator acceptance follows from doer gates or this assignment. At the fifth-refinement cap without convergence, STOP and return the actual unresolved work to Root/CDC rather than creating another iteration or reducing a criterion.
