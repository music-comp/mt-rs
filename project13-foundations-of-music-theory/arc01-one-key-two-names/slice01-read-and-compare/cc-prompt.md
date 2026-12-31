# CC assignment · Arc01 Slice01 Read and compare

Execute Project13 `arc01-one-key-two-names/slice01-read-and-compare`. Return a tested implementation candidate to root for CDC review. The binding design and exact adoption recipes are in [slice-plan.md](slice-plan.md). Acceptance is [ledger.md](ledger.md). Do not treat this as a research-only return.

## Checkout and authority

Work only in `/private/tmp/mt13-kickoff.Bcc4cT/cc01` and its private `.worktrees/planning`. Source baseline is `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`. Root integration branch is `feature/one-key-two-names`. Planning baseline is `5f020a0e2ef3ba149acda7f66870cd828bb7fcd9` plus this installed packet. Check actual state before editing and report material drift.

Root alone applies changes to live worktrees and owns Git indexes, commits, pushes, releases and external actions. Do not commit, delegate or edit another checkout. No dependency upgrade, version change or public API addition is authorized. Every project program, test, probe and helper must be Rust. Every general mathematical operation must come from discrete-maths, including test expectations and temporary clients. Literal musical answers are permitted. A missing provider operation stops its dependent work and returns to root.

## Required reading and intake

Read in this order before dependent edits. Recover any truncated required output with contiguous bounded reads. Record source state, loaded extents, conditional applicability and a short source-cited contract readback in `artifacts/findings.md`. Cover the scope, representation distinctions, provider boundary, errors, preserved behavior and review gates. A file list alone is insufficient. A coherent intake allows implementation under this assignment without another approval request.

| Class | Exact material | Extent and purpose |
|---|---|---|
| Required-full | Source `AGENTS.md` and planning `AGENTS.md` | Current directives, Rust-only rule, mathematical ownership and attribution. |
| Required-full | This `cc-prompt.md`, `slice-plan.md`, `ledger.md` | Installed open set, all sections and tables. These govern the current slice. |
| Required-section | `../../project-plan.md` | Outcome, Roadmap opening paragraph and Arc01 row, Delivery and acceptance. Keep project scope and existing gates. |
| Required-full | `../arc-plan.md`, `../ledger.md`, `artifacts/readiness.md`, `../../mathematics.md` | Arc split, literal targets, kickoff baseline and full ownership rule. Read future-slice material as boundaries. |
| Required-section | `../../teaching-study.md` | The first page and How the material becomes a textbook. Arc02 owns intervals and Slice02 owns B♯2 in this lesson. |
| Required-section | `../../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md` | Opening definitions and exact N01–02, N06–12, N16–17, U01 and L01 rows. |
| Required-section | Same artifacts directory, `tonal.md` | What we measured, Concrete comparisons N08/N09, How to keep score. Historical evidence is reference data, not active tool instructions. |
| Required-full | Source `crates/mt/src/note/mod.rs`, `crates/mt/src/note/pitch.rs`, `crates/mt/src/note/register_tests.rs`, `crates/mt/tests/note/test_note.rs`, `crates/mt/Cargo.toml`, `docs/examples.md`, `docs/discrete-maths-development.md` | Exact symbols, regression contracts, package/features and documentation integration at the source baseline. |
| Required-section | Resolved registry `music-comp-discrete-maths-0.2.0/src/traversal.rs`, `src/traversal/transposition.rs`, `src/cyclic.rs`, `src/finite.rs` | Complete definitions/docs of integrate, differences, PeriodicScale::new/shift and their dependencies, translate_with_carry, CyclicSet::new. Verify signatures before adopting. |
| Required-section | Installed skills under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills` | `rust-guidelines/guides/11-anti-patterns.md` AP-09, AP-24, AP-25. `rust-guidelines/guides/13-documentation.md` DC-05, DC-06, DC-09. `testing/guides/03-validation-gates.md` Proportionate Proof. Apply the decisions recorded in the slice plan. |
| Conditional | Existing harmonic-analysis implementation and docs located by public N10/N17 calls | Load exact definitions before recording a supported tuning/projection claim. Inspect only existing contracts, with no new frequency algorithm. |
| Reference-only | Arc00 evidence and remaining Project13 lessons | Preserve their scope and hand off findings without implementing them. |

Read required source from this isolated checkout. Required planning paths are relative to this slice in its private planning tree. The provider is the actual locked registry artifact. Installed guide paths are available in this local assignment. An unavailable binding source blocks the relevant step. Historical instructions do not authorize shell helpers or external actions.

## Implementation spine

1. Complete intake and record the source/provider identities. Recheck one registry `music-comp-discrete-maths 0.2.0` resolution with locked Cargo. Keep the current dependency and lockfile unless root separately resolves a real adoption gap.
2. Apply the M1 table in the slice plan. Reuse the existing wrappers, musical lookup tables and public parser. Route coordinate assembly through singleton `PeriodicScale` and `integrate`, decomposition through `translate_with_carry`, coordinate subtraction through `differences` and token alteration accumulation through `integrate`. Replace the two touched pitch reductions with the existing provider wrapper. Keep fixed invariant failures internal and preserve caller errors. Update `register_tests.rs` without introducing a local arithmetic oracle or reducing its input population.
3. Add the default-feature `one_key_two_names` example and focused public integration tests. Show B3, Cb4, C♭4, F4, B#3, B♯3 and C4 using exact entered names and literal results. Explain pitch-only C, malformed H4, structural versus sound equality and pitch-only Note display. The variation is ASCII versus Unicode C-flat. A MIDI-name conversion loses that original spelling. Use `?` for fallible example calls. No sound synthesis or new score is required.
4. Clarify rustdoc at the affected note and pitch definitions. Document actual trimming, lexical preservation, signed domains, normalization, errors and feature gates. Add one short source link, question and command to `docs/examples.md`. Preserve the existing introductory acoustics lesson, README role and Arc00 examples.
5. Record the scoped Tonal comparison in `artifacts/findings.md` as specified by the plan. For MIDI 61 test `midi_name(61)` and the existing descending-direction flat spelling route. Keep full-name formatting and direction policy visible as extra client work. Record limits for decimals, tuning, sorting, duplicate policy and requested enharmonic destinations. Do not implement missing comparison capabilities.
6. Run the validation below, package replay and a fresh external client. Record real commands/results in `artifacts/results.txt`. Write the closing report and update this isolated slice ledger with reported evidence. Keep independent acceptance pending.

Local discretion covers private helper names, output alignment and test grouping. The observable musical data, error contracts, feature behavior, scope and provider ownership are binding. Explain any contract-preserving implementation improvement on return.

## Permitted changes

Source changes are limited to `crates/mt/src/note/mod.rs`, `crates/mt/src/note/pitch.rs`, `crates/mt/src/note/register_tests.rs`, new `crates/mt/tests/one_key_two_names.rs`, new `crates/mt/examples/one_key_two_names.rs` and `docs/examples.md`. Existing related note tests may receive focused literal regressions if their home is clearer. Do not modify interval semantics or unrelated arithmetic. Report an unexpected required change before doing affected work.

In private planning, update only this slice's ledger, closing report and named evidence files. Preserve this prompt, slice plan and readiness assessment. Root reconciles parent plans and ledgers after review. Use `/private/tmp` for disposable Rust consumer files and Cargo outputs. Do not introduce another planning tree or reusable validation framework.

## Validation and return

Root maintains a separate [release comparison](artifacts/release-check/README.md). Preserve it and the kickoff assessment. Root will run that comparison against the integrated package. The current plan and project plan in your private planning clone reflect the kickoff. The existing build cache contains only baseline checks.

From the isolated source root run focused integration tests for `--test one_key_two_names` with default, `--features midi`, `--features serde` and `--all-features`. Run the example and doctests with each feature state. Run `cargo test --offline --locked --workspace` and its `--all-features` counterpart, `cargo fmt --all -- --check`, `cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings` and `cargo doc --offline --locked --workspace --all-features --no-deps`. Repeat focused integration tests and the example on both `cargo +1.91.0` and `cargo +stable`. Existing note/register tests must run as part of the full suite. Record a baseline failure or unavailable prerequisite honestly and stop the dependent acceptance claim.

Run `cargo package --offline --locked -p music-comp-mt --allow-dirty` and inspect `cargo package --list` with matching package options. Locate Cargo's extracted verification package. Run its example and a fresh external Cargo client that depends only on that extracted package. Repeat the opening literals and ASCII/Unicode variation there. Inspect its Cargo tree and metadata for one registry provider, version and checksum. Avoid any local provider patch. Check newly added repository links and the packaged README's existing links, distinguishing source reachability from a future published candidate. Do not publish or change branch links to imply that this candidate is already released.

Return the exact changed source/planning paths, commands and outcomes, provider identity, row-by-row completion claims, package/external-client results and unresolved limits. Record intake and all Tonal dispositions in `artifacts/findings.md`, execution evidence in `artifacts/results.txt` and the row walk in `closing-report.md`. Include source and planning diffs for root to apply, without committing or touching a live index. Root arranges integration and CDC independently reviews. No implementation report or passing command alone closes the slice.
