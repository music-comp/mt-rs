# CC09 read-only static preparation

Status: preparation only; no implementation, issue, acceptance or release claim. Source reads are immutable Git object reads at accepted07 `4871c6b139049f1cfab44511aa5a909f176bfcb1` (commit subject: “Fix exact generic voice assignment and symbolic movement widths”). No read/write of live `.worktrees/release-0.7.x`; no planning-worktree mutation/read; no Cargo/compiler/native/tool install; no index/ref/remote mutation; no test execution. No current accepted08 identity/lock/custody supplied in this context. Future draft stays unissued and unexecuted.

## Adopted draft identity

The three `/tmp/mt-rs-slice09-adopted/` files were read fully. SHA256 matched the task receipts:

- `cc-prompt.md`: `787d095a494f00047acb8c9c37cc837ef92a4b9e8e876b1b3037b83f5bfee8e2` (144 lines)
- `slice-plan.md`: `45715338e6f0fdb4d1145cd94c13739addcab6e699d26cac5a810041d2b38610` (96 lines)
- `ledger.md`: `ac4444b24fe853bff2d258b7154ca8ef96a287dc76e2b17545d120550fb53b6e` (17 lines; all nine rows remain open)

Prompt was loaded in contiguous `1–80`, `81–144` reads; plan and ledger in complete bounded `cat` read. One initial combined packet output was clipped at the tool-output boundary; the packet was recovered in separate complete reads. No packet content was executed.

## Required text actually loaded

All paths below are under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills` unless otherwise noted. These are actual text reads, not receipt/hash-only claims.

- collaboration-framework `SKILL.md`, full `1–581`; routed `01-posture-and-ethics.md` full `1–253`, `02-structural-pulls.md` full `1–64`, `03-collaborative-rights.md` full `1–42`. A combined posture output clipped; omitted text was recovered using bounded reads (`01` sections `95–155`, `155–220`, `215–253`; complete separate reads of `02` and `03`).
- rust-guidelines `SKILL.md`, full `1–611`; `guides/11-anti-patterns.md`, full in contiguous ranges `1–300`, `301–600`, `601–900`, `901–1200`, `1201–1500`, `1501–1800`, `1801–2188`; `guides/01-core-idioms.md`, full in contiguous ranges `1–300`, `301–600`, `601–900`, `901–1200`, `1201–1415`.
- engineering-methods `guides/01-engineering-methodology.md`: Notes for Codex, assignment authorship, roles/shared invariants, complete Two-Contributor Workflow (`1–153`); Autonomous Mode through authority, model selection, preflight, arrangements, assignment/review, ledgers/discretion (`326–550`); Workflow Selection and Transitions (`551–581`); Codex Interpretation and Authority (`582–630`). `guides/07-implementation-prompt-authoring.md`: complete Required reading and CC intake (`297–398`), plus guide opening/authority context (`1–59`).
- project-management `SKILL.md` full `1–88`; `guides/README.md` full `1–232`; `guides/02-canonical-planning-worktree.md` complete required sections: existing records (`89–113`), per-slice docs/artifact home (`156–195`), verification by workflow/scale (`220–253`), retrospective records (`254–291`), iteration preservation (`302–334`); `guides/03-planning-top-down.md` per-slice open set (`149–174`), implementation-ready assignment (`175–201`), iteration issue/execute (`202–256`).
- rust-guidelines topical complete pattern bodies: API-02/18/23/39; EH-01–04/09/10/14; TD-05/07/14; TR-13; PS-13/14; DC-01–05/31. Read from their actual guide files, including examples, rationales and boundaries.
- testing `SKILL.md`, `guides/01-testing-discipline.md`, `guides/03-validation-gates.md`; work-verification `SKILL.md` and `guides/01-ledger-discipline.md`; all full. Closure-only PM04/PM05 and WV03/WV04 were not triggered: this task performs no proposed slice close.

No full audit of all Rust topical guides is claimed. The relevant contract application is: private checked state for invariant-bearing results; additive optional serde; named source-preserving errors; immutable borrowed views and field-named accessors; diagnostic errors remain passive records; prescribed typed failures remain errors even where general panic-on-bug guidance would otherwise be read broadly; existing fixed-24 edge metric and stable colex ranking remain the contract; no source test/build is authorized here.

## Immutable accepted07 source extents actually read

`git ls-tree -r --name-only 4871c6b139049f1cfab44511aa5a909f176bfcb1` showed 165 tracked tree entries and 150 `.rs`/`.md` inputs. Full blob reads via `git show <accepted07>:<path>` were made for:

- all five `crates/mt/src/harmonize/{mod.rs,canonicalize.rs,candidates.rs,viterbi.rs,functional.rs}` owners;
- `crates/mt/tests/harmonize/{mod.rs,test_harmonize.rs}`, `crates/mt/tests/tests.rs`, and `crates/mt/examples/harmonize_melody.rs`;
- `crates/mt/src/quintal/{error.rs,stack.rs,types.rs,constructors.rs,fiber.rs,base_space.rs,orbit.rs,group.rs}`;
- `crates/mt/src/quartal/{error.rs,constructors.rs,types.rs,voicing.rs}` and `crates/mt/src/voice_leading/min_l1.rs`;
- `CLAUDE.md`, `rust-toolchain.toml`, root and crate manifests, `Makefile`, and all of `README.md` in contiguous 1–240, 241–480, 481–656 output ranges.

The accepted07 immutable tree contains neither `Cargo.lock` (it is ignored/untracked) nor the planning worktree files. I therefore do not report a source-lock hash or claim to have read planning `AGENTS.md`, project/arc plans/ledgers, the canonical harmonization design, prerequisite JSON, candidate fixture, or independent generator in this context. The accepted07 tree listing cannot establish that those files are absent from their canonical planning worktree. Parent's Git-object-only fence prevents substituting a live worktree read. Root needs the actual accepted08 lock/custody and its own canonical-plan/oracle promotion review before any future issue.

README fence projection on accepted07: 16 complete Rust/compile_fail fences (14 `rust`, 2 `compile_fail`), all full bodies were loaded as part of the complete README read. This is the accepted07 count only, not a current accepted08 or future candidate count. `tests/tests.rs` wires the existing `harmonize` integration module; this static read did not run tests. `Makefile` test/lint/docs/coverage-check recipes and variables were read, not executed. The prompt's conditional coverage reference was not needed for this preparation.

## Required-data queries on immutable accepted07

Executed in the repository root, read-only, using `git ls-tree`/`git show` object contents and Python regex line scanning, with no default-ignored-path traversal. Exact patterns from the draft:

1. `harmonize_melody|HarmonizeError|Harmonization|MelodyInput|HarmonizeOptions|DualityScope|canonicalize_melody|candidates_for_top|shift_to_top|top_k_viterbi`
2. `per_step_movements|total_movement`

Input population: all 150 tracked Rust/Markdown blobs among the 165 accepted07 tree entries; exclusions 0; object read/query errors 0. Projections were received and inspected completely in `/tmp/mt-rs-cc09-symbols.log` (230 lines, 21,575 bytes, SHA256 `fe86c93d03ed385c418846e41a2e4a382b7daf96eb74026523f5cf0147e905a8`) and `/tmp/mt-rs-cc09-caches.log` (37 lines, 3,559 bytes, SHA256 `74e858f5370d4b37c420dd25ed5da869041c4e9f82ddd24378cbdd7066b44882`). First output partitions were symbol lines `1–120`, then `121–230`, and cache lines `1–20`, then `21–37`. Full bodies of all matching paths were read above.

Path counts and classifications:

| Path | Symbol hits | Cache hits | Classification |
| --- | ---: | ---: | --- |
| `README.md` | 6 | 1 | consumer docs / obsolete public-field example |
| `crates/mt/examples/harmonize_melody.rs` | 22 | 9 | consumer and output/export example |
| `crates/mt/examples/geodesic.rs` | 0 | 2 | unrelated lexical hit; separate geodesic local variable |
| `crates/mt/src/harmonize/candidates.rs` | 30 | 0 | candidate producer, helper and inline tests |
| `crates/mt/src/harmonize/canonicalize.rs` | 31 | 0 | raw request/target conversion and inline tests |
| `crates/mt/src/harmonize/functional.rs` | 8 | 2 | dependent consumers and inline fixtures |
| `crates/mt/src/harmonize/mod.rs` | 60 | 9 | public request/result/error/orchestration/docs and inline tests |
| `crates/mt/src/harmonize/viterbi.rs` | 9 | 11 | ranking/cache producer and inline tests |
| `crates/mt/tests/harmonize/test_harmonize.rs` | 64 | 3 | integration assertions/old target-14 abort regression |

Counts reconcile to 230 symbol and 37 cache hits. This is lexical coverage over the complete pinned population, not a compiler call graph or semantic read of all 150 files. Query population does not predict accepted08/future counts.

## Source-grounded contract readback and material limits

At accepted07 the public request (`MelodyInput`, options and scopes) is passive input. Current `canonicalize_melody` validates each raw PC then computes that same element's target, and absolute MIDI inputs skip an explicit raw 0..127 check before offset. That interleaving can let target arithmetic mask a later invalid raw element; the adopted design requires a full raw-input pass before target arithmetic and before the `k=0` return. The PC formula and only-final-target range check are explicit. The existing top-level `k=0` return occurs after canonicalization. These are order contracts, not merely equivalent successful outputs.

Current candidate enumeration walks `BaseSpace::chords()` in lexical set order, tries the quintal cycle then the derived quartal cycle, and breaks at the first matching top PC. Its reference-root/cycle failures are currently mapped lossily to `TargetMidiOutOfRange`; a finite register shift currently returns a typed error and aborts, including the preserved target-14 integration regression. The accepted design requires typed root/cycle source propagation and exactly one `None` case for a valid target whose translated physical voices leave MIDI range; after the selected cycle member is tried, it is not retried via another recipe. The accepted07 candidate file already uses scientific octave 3 for its old physical seed (commented as MIDI 48); the actual future accepted15 body/accepted08 applicability still requires Root's promotion check.

`Harmonization` currently has public chord/cost fields and `u32` total, with direct construction in Viterbi and functional fixtures. Viterbi uses `u32` path sums and stable `sort_by_key`/truncate sites; it reconstructs caches itself. The adopted result boundary requires private fields, validated public factory/getters, strict result deserialization with recomputed cache equality, a shared checked u64 accumulator with destination-layer error context, and Viterbi reconstruction through the factory. `VoicedChord` enforces ascending MIDI voices but permits repeated pitch classes; `to_pc_chord` can therefore fail. `classify_orbit` is optional. Factory validation must prove the actual OTH classification invariant before existing functional expectations can be retained. The broader factory admits legal OTH sets with other ascending spacings; it is not limited to the two harmonizer-selected cycles.

The source `min_voiced_chord_l1` retains a literal 24-permutation matcher; because both carriers are strictly ascending, the uncrossing argument makes positional pairing optimal, but the assigned implementation must keep the existing fixed-24 helper rather than replace it. Stable sorting plus preserved traversal yields the existing colex tie behavior; merely checking monotone costs does not prove tied path order. Counts/first tuples do not prove all ordered candidate tuples; a Rust behavior proof must compare every tuple against the independent expected model. A deliberately corrupted production graph is not a valid way to demonstrate genuine propagated source errors.

The accepted07 README has 14 Rust plus 2 compile_fail fences; the melody-harmonization section demonstrates now-public field access and does not explain finite physical placement or checked total width. The real example reads those same fields in printing and functional sorting and contains protected MIDI/argument behavior. These are real consumers; field access migration is not confined to the public type declaration. Full 0.7.0 issue still needs Root's actual accepted08 identity, current caller/error/README/fence/query reconciliation, lock/custody and exclusive handoff; future CC must then complete its own issued-prompt intake. This static preparation creates no 09 issue, no source candidate, no acceptance, no close and no release evidence.

## Unread or unproved by design

- No current accepted08 bodies, lock, caller/error/fence/query population, or independent acceptance were available; current08 records-only correction remains active per Root.
- No mutable release worktree, planning worktree, or unissued design/oracle artifact in a non-object location was opened under the immutable-object-only boundary. No claim that the full 09 author/oracle packet is independently verified here.
- No candidate-expectation fixture/generator mathematical computation, 438,976 path enumeration, Rust behavior comparison, cargo check/test, example execution, MIDI decode, external consumer/privacy compile-fail probe, README fence compile, lint/docs/coverage, source mutation or integration was run.
- Ignored Cargo.lock is unavailable in accepted07 tracked objects; only Root's future accepted08 lock hash and custody can bind execution.

These are task boundaries and unperformed proofs, not findings that the product contract is incoherent. No dependent implementation was attempted.
