# CC-A iteration01 read-only intake

**Status:** phase0 intake is complete; STOP before any Cargo/build/native/tool-version command. This is the first correction pass inside the same Slice05 assignment and five-refinement cap. It does not reset scope, accept the A overlay, or authorize source work. Root retains all source and build ownership. Only this new correction evidence has been written.

## Assignment and governing records loaded

- Agent `/root/cc05_production`, configured OpenAI gpt-6-luna/high for this same-context refinement. Exact issued prompt `cc-prompt-iteration01.md`, full 1–50 lines, SHA-256 `3fd8e0c5befaadcbddd4ed89d64590fd87cd5ad56cf59e9ef9eeb2e2982218ca`; issued at planning commit `7d4c527a1a0da56167fc8146d50738efed12ce0d`. This is the read-only initial stage for that prompt, not permission to run its phase1 commands.
- Read the complete initial `cc-prompt.md` (1–93; SHA-256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), current complete `slice-plan.md` (1–44; SHA-256 `4f17d90e87598381f037e2725be430a71e0c3fc55cf5d7bc8a0a8609f10a9a40`), and all nine original ledger rows and their immutable first-five fields in `ledger.md` (1–15; SHA-256 `b4221ab3b4ee641c154b5aad577961696b21c347bafab3bcaff651c66ea0dd32`). The current plan identifies iteration01 as issued, source/build transfer as still pending, and every S01–S09 row as open.
- Read the entire 53-line production handoff and 22-line historical evidence account. The original handoff remains SHA-256 `2072f3e2cf8128d9c791d166db854c10004123c0d524e9f6c0cdd11e7d98a523`; the account remains SHA-256 `3e3c02ce5d08d4f89d3b680a69e698715cf09d4934c1340030f4b9d8b538855e`. They are unchanged.
- Fully traversed Root’s 861-line keyed pin JSON programmatically and recomputed every source file’s SHA-256 and byte length. This is full data-population coverage, separate from prose reading.

## Frozen source and lock identity

`SOURCE=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`; `CWD` for the later validators is exactly SOURCE. Actual HEAD is `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, branch `release/0.7.x`. The source is intentionally an **unaccepted, dirty 19-path A overlay**, not a clean baseline. Root’s keyed pin `artifacts/stage-a/root-pin/root-candidate-iteration-1.json` has 165 entries, tree SHA-256 `832b4169bee64f62e33097bf31ffc87b24723630ea52fe656df8b2785a8244f9`, and overlay patch SHA-256 `d0d603f37abb5274540a54336e1e5352ceda2008ca92b475e6b8a972c14ad53b`.

For all 165 entries, each current file existed and its exact relative path, byte count, and SHA-256 equalled Root’s keyed tuple: 0 missing, 0 mismatched. The pinned paths exactly equal `git ls-files` (165/165); actual changed paths exactly equal Root’s 19 `changed_paths`; staged paths are empty. `Cargo.lock` is present and its actual SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd` matches the pin. No discrepancy was found; nothing was repaired or restored.

## Makefile reading, actual command surface, and chronology

Before any new command in this iteration, I read the actual pinned SOURCE `Makefile` at the complete assigned extents: 1–60, 196–202, 203–215, 239–251, 303, and 304–313. This reading is new correction-phase evidence. It does **not** alter the original chronology: the first A Cargo commands ran before the assigned Makefile reading; Root and CDC confirmed that the original “Before own commands” requirement included Cargo. That historical miss remains, and no late read makes those earlier attempts compliant.

The current Make definitions show:

- Lines 1–60: project/mode/target variables, a `rustc --version` shell expansion if Make is evaluated, configured remotes, and help text. Reading this file did not evaluate Make or execute that expansion.
- Lines 196–202: `test` runs `cargo test --all-features --workspace` without `--locked`, so it includes workspace integration tests; this is not the scoped A library selector.
- Lines 203–215: `lint` runs `cargo fmt --all -- --check`, then default-feature and all-feature workspace Clippy with `--all-targets -- -D warnings` / `--all-targets --all-features -- -D warnings`.
- Lines 239–251: `coverage-check` pipes `cargo llvm-cov --workspace --all-features --summary-only` through `grep TOTAL`, `awk` and `tr`, then compares the extracted value with 90 via `bc`. It is a fragile shell wrapper, distinct from the required direct `cargo llvm-cov ... --fail-under-lines 90` final gate. The already-resolved project floor remains 90% native lines with no ignores or weakened tests; the asset’s broad 95% campaign is not substituted.
- Lines 303–313: `docs` sets `RUSTDOCFLAGS="-D warnings"` and runs `cargo doc --workspace --no-deps --all-features`, then prints the docs path.

No Make target, Cargo command, formatter, build, `cargo --version`, `rustc --version`, or other tool-version command has been run in this phase0. The Make read therefore precedes all iteration01 validation commands if Root later authorizes those commands.

## Newly loaded review and correction guidance

These actual text extents were read during this phase0, after the complete new prompt and before any command:

- `skills/testing/guides/03-validation-gates.md`, full lines 1–132.
- `skills/work-verification/guides/02-evidence-strength.md`, full lines 1–72.
- `skills/work-verification/guides/05-independent-verification.md`, full lines 1–147, including the complete “Evidence During Correction Review” section at lines 80–105.
- `skills/project-management/guides/03-planning-top-down.md`, “Issuing and executing an iteration,” lines 202–256.
- `skills/project-management/guides/02-canonical-planning-worktree.md`, “Slice iteration filenames and preservation,” lines 302–334.

Earlier initial-read, owner, and before-close guidance keeps its actual original chronology and attribution; it is not represented as newly loaded or as a native-reading receipt. The source correction changes no product bytes, so no reimplementation or source replay is part of this intake.

## Historical evidence limits and attribution

The original command/result table in `production-handoff.md` is the implementer’s attributed summary from the earlier conversation/tool trace. No original raw stdout/stderr logs, per-attempt start/end UTC timestamps, or raw exit-code receipts were saved as files. I have not reconstructed or relabelled that history as a transcript. The historical failed compile/unit attempts and unscoped 234 integration compile errors remain as recorded there. Root’s later independent CHECK, 89 library-unit and 12 private-unit results, with Root-owned raw evidence, are Root-attributed current observations; they are not my old raw receipts and do not satisfy my original Make-before-own-commands chronology. Prior 89/12 counts are not prefilled for the new iteration.

## Corrective validation duties and failure policy

Only after Root/CDC review this intake and Root sends a separate explicit **build-only** transfer may I use `CARGO_TARGET_DIR=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target`, with CWD SOURCE, for exactly these three fresh A validators:

1. `cargo check --workspace --all-features --locked`
2. `cargo test -p music-comp-mt --lib --all-features --locked`
3. `cargo test -p music-comp-mt --lib --all-features --locked core_sound_contract -- --nocapture`

The explicit `--lib` keeps the still-unmigrated B integration tests outside the private selector. For each command, preserve the original stdout/stderr and a durable receipt containing argv, CWD, absolute target, actual observed UTC start/end, process exit, actual selected/completed/passed/failed/ignored/filtered populations as applicable, log path and SHA-256. Capture the process exit rather than a logging pipeline’s exit. Preserve failure output too. If any command fails, stop immediately, report the exact blocker and do not edit or weaken source/tests, run extra checks, or retry without a further Root/CDC decision. Verify the observed check really covers library and CLI and inspect unit/test names and counts rather than infer them from exit zero. Do not claim these A checks prove final S08, integration/README consumers, isolated feature states, release profile, docs/lint, or coverage.

## Scope, nine-row readback, and stop

The product overlay is static and Root-owned throughout this correction, including after the later build-only transfer. No source edit, formatter, Make execution, target use, lock/dependency change, Git/index change, external action, or new product test is authorized. This phase writes only this new iteration01 intake under `artifacts/stage-a/iteration01/`; original prompts, the initial intake/checkpoint, handoff/evidence account, and prior failed observations remain untouched.

- **S01:** original complete intake/transfer history remains recorded; this correction’s new read-only receipt is complete, but its build-only transfer has not been issued.
- **S02–S07:** the frozen A production overlay and its API/caller/wire behavior remain the prior doer-attested state. This correction changes no production or test bytes and does not re-prove semantic acceptance.
- **S08:** only the three specified new A validators are pending the separate Root build-only transfer; all B/final feature/native/public/coverage gates remain outstanding.
- **S09:** all nine rows remain open. CDC must independently review/reproduce the original criteria; Root alone controls source pin/integration and later acceptance.

A future stage B remains unissued. It must freshly intake Root’s exact accepted A pin, complete the assigned integration-test/public-consumer/README/CLAUDE migration and every final prompt gate; no evidence here closes its duties or the remaining Arc/Project/release/Operator gates. Actual context-window telemetry is unavailable; this intake claims no measured model capacity. The next allowed step is Root/CDC review of this receipt. I STOP here with source, index, and every build directory still Root-owned.
