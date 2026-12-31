# CC assignment · Arc02 Slice01 Measure and invert

Implement the [binding design](slice-plan.md) and [ledger](ledger.md) as one usable increment. Duncan selected CC GPT-6 Luna High and CDC GPT-6.1 Sol High. Work only in `/private/tmp/mt13-arc02.z9LVmQ/cc`, from `a1f49957bfe28f40a1404d5abdafc0efb839fd08`. Root integrates on `feature/written-intervals` and owns live trees, indexes, commits and external actions. Do not commit, delegate, publish, upgrade dependencies or alter another checkout.

## Intake and required reading

Source paths below are relative to the CC checkout. Planning paths are relative to this prompt after root installs it under `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project13-foundations-of-music-theory/arc02-turn-an-interval-upside-down/slice01-measure-and-invert`. Planning base is `66f7a5b6cdfb5af608b7ca0c26f3850a96386806` plus this installed open set. Record actual state and any drift.

Read in order before dependent implementation, recovering any truncated output with contiguous bounded reads. In `/private/tmp/mt13-arc02.z9LVmQ/evidence/findings.md`, record each required item's identity and loaded extent, conditional applicability and a short source-cited contract readback. Explain scope, API invariants, ties, metadata validation, errors, ownership and acceptance. Do not substitute file existence or another agent's read claim for loading required text. Missing or conflicting material blocks dependent work. Complete coherent intake permits execution without another approval request.

| Class | Exact material | Extent and purpose |
|---|---|---|
| Required-full | Source `AGENTS.md` and live planning `AGENTS.md` | Rust-only, mathematics ownership, documentation and root authority. |
| Required-full | This prompt, `slice-plan.md`, `ledger.md`, `../arc-plan.md`, `../ledger.md`, `../../mathematics.md` | All current decisions, literal tables, provider boundary and acceptance rows. |
| Required-section | `../../project-plan.md` | Outcome, Roadmap opening and Arc02 row, Delivery and acceptance. |
| Required-section | `../../ledger.md` and `../../teaching-study.md` | MT13-02 and MT13-09–13 rows. Teaching first page and textbook guidance. |
| Required-section | Source `crates/mt/src/interval/mod.rs`, `errors.rs` | Complete Interval/Quality/Number/Step definitions, constructors, from_semitone, simple, between, invert, Display and existing raw-count regression tests. Preserve their public observations. |
| Required-section | Source `crates/mt/src/note/mod.rs`, `pitch.rs` | absolute_sound and provider wrappers, Note/RegisteredNote and parser definitions, Pitch/NoteLetter, natural offsets and complete try_parse. Validate the mutable endpoint representation through accepted helpers. |
| Required-full | Source `crates/mt/src/note/directed_tests.rs`, `crates/mt/tests/interval/test_between.rs`, `crates/mt/tests/interval/test_compound.rs`, `crates/mt/Cargo.toml`, `docs/examples.md` | Existing tests, feature/package state and lesson integration. |
| Required-section | Source `crates/mt/src/chord/stack.rs`, `recipe.rs`, `mod.rs` | StackStep definition/new, public exports, Recipe::new/notes and Voice::Start/from_voice with dependencies. Build a real public recipe bridge. |
| Required-section | Resolved registry discrete-maths 0.2.0 `src/finite.rs`, `src/traversal.rs`, `src/traversal/transposition.rs`, `src/cyclic.rs` | CyclicSet::new, integrate/differences, PeriodicScale::new/shift and dependencies, translate_with_carry and forward_distance. Verify exact signatures and bounds. |
| Required-section | `../../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md` and `tonal.md` beside it | Inventory definitions and N03/N04/N13/N20–23. The comparison's How to keep score and N21 witness. Historical material supplies evidence, not active tool instructions. |
| Required-section | Installed skills under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills` | `software-design/guides/05-units-and-valid-models.md` in full. Rust `guides/05-type-design.md` TD-03/TD-05, `guides/02-api-design.md` API-17/18/23, `guides/11-anti-patterns.md` AP-09/AP-25, `guides/13-documentation.md` DC-05/DC-09. Testing `guides/03-validation-gates.md` Proportionate Proof. Read beneath the named skill directories. |
| Conditional | Source `crates/mt/src/counterpoint/mod.rs` | Load private interval classification/is_consonant and public first_species contract before making a supported N23 description. Do not change it. |
| Reference-only | Accepted Arc01 evidence and remaining project lessons | Preserve history and successor boundaries. Do not execute old assignments. |

## Implementation spine

1. Recheck source and one locked registry provider. Follow the complete API and literal behavior in the slice plan. All project code, probes and fixtures must be Rust. All general mathematical operations, even in tests or docs, must use discrete-maths. Do not build an alternative local reference algorithm.
2. Add the private-invariant DirectedInterval, direction enum, concrete error and three additive Interval methods in `interval/written.rs`. Re-export public types. Expose the existing absolute_sound helper only within the crate. Validate mutable registered endpoints left to right. Use the singleton seven-letter provider scale, integrate and differences to measure signed staff/sound, then classify against fixed musical tables. Preserve the staff-first tie rule and zero-sounding seconds.
3. Implement strict canonical metadata validation, written-number simplification and written inversion. Preserve P1/P8 exchange, all thirteen inverse pairs and exact Step metadata in full-value double inversion. Reject malformed metadata and unsupported output. Do not silently use old invert/simple or canonical chromatic respelling.
4. Implement From<DirectedInterval> for StackStep by copying its signed getters. Test a real Recipe in both directions and through the two zero-sounding written seconds.
5. Adopt provider operations in the existing interval arithmetic and targeted raw-count test without changing old semantics. Root owns the separate exhaustive compatibility comparison. Keep existing public fields, error variants, Display and serde unchanged. Do not extend movement, scale or counterpoint behavior.
6. Add public literal tests, the runnable `turn_an_interval_upside_down` lesson and focused rustdoc/index updates. Run the named native gates and package/external-client replay. Record exact scoped Tonal dispositions and complete the row walk for CDC review.

Local discretion covers helper names, test grouping and readable output. Public behavior, errors, supported domain and ownership are binding. Report a provider gap or needed scope change before dependent work. No new API beyond the specified surface is authorized.

## Allowed changes and evidence

Permitted source paths are `crates/mt/src/interval/written.rs`, `crates/mt/src/interval/mod.rs`, `crates/mt/src/note/mod.rs` for helper visibility, the targeted `crates/mt/src/note/directed_tests.rs` test, new `crates/mt/tests/written_intervals.rs`, new `crates/mt/examples/turn_an_interval_upside_down.rs` and `docs/examples.md`. Keep the new error in written.rs. Existing interval tests may receive narrowly related literal regressions if that is the clearer home. No README rewrite, version bump or dependency change is needed.

Evidence-home override is `/private/tmp/mt13-arc02.z9LVmQ/evidence`. Write findings, results, closing-report and proposed ledger row walk there as named in the plan. Root installs durable artifacts and first-class closing records into canonical planning. Do not edit live planning or create another planning tree. A small fresh Cargo client belongs in evidence only when needed for replay. Signal when formatted source is ready for root collection, then complete the remaining validation and records.

## Checks and return

Run `cargo test --offline --locked -p music-comp-mt --test written_intervals` and the new example with default, midi, serde and combined features. Run focused tests/example on Rust 1.91.0 and stable. Run doctests, workspace default/all-feature tests, `cargo fmt --all -- --check`, all-target/all-feature Clippy with warnings denied and all-feature rustdoc. Missing caches/toolchains are explicit gaps, not passes.

Run Cargo package verification and file listing, using allow-dirty only for the uncommitted candidate. Run the extracted example and a fresh literal client against that extracted package, including Recipe replay. Check package identity, one registry provider/version/checksum, no provider patch, new links and packaged README links. Do not claim future release-branch publication from a local package. Root separately runs the released-client comparison on the integrated revision.

Return changed paths and source diffs, actual commands/exits/features/toolchains, provider trace, package/client results, Tonal findings, each ledger row's proposed disposition and the Arc03 handoff. The closing report identifies this assignment and distinguishes the candidate from root integration and independent acceptance. Leave unrun checks and unresolved claims visible. CDC reviews the actual integrated revision. No CC completion claim closes the slice or arc.
