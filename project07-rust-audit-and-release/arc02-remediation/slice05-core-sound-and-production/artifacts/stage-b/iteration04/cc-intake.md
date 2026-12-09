# CC-B correction04 intake — current-source read-only, then STOP

## Identity and authority

This is the existing CC-B receiver `/root/cc05_completion`, selected OpenAI gpt-6-luna/high. The immutable `cc-prompt-iteration04.md` was issued from planning commit `2c67403c591d086d1e7bae6915477d681147dd1c`, is 15,193 bytes / 57 lines, and has SHA-256 `fee4deceeffd60db1c855742740a42a85ba5354fe31b5889366a419c5b562b12`. The planning administration commit is `43b136a881c6655a0e1514907737c1767cf6f89b`. This is the fourth actual refinement of five; no new actor, scope or assignment is introduced.

I re-read the complete active correction04 prompt, the complete original `cc-prompt.md` (31,848 bytes / 93 lines; SHA-256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), complete iteration03 prompt (13,145 bytes / 50 lines; SHA-256 `f5d5265b4a143041317b42a082ecfde6d6fb276965d1cf1ace9cb1968df98f7d`), current complete `slice-plan.md` (24,075 bytes / 85 lines), all nine current ledger rows (4,182 bytes / 15 lines), and the complete structured `reading-and-scope.json` by programmatic traversal. The current structured record covers the 40 production/test/doc path allowlist and required data. Historical prepared extents are not treated as current status. The complete four consequential current owners below were loaded as full text, with byte counts and hashes independently measured.

Root retains all source/build/target, Git/index, commit, and external-action ownership. This phase authorized read-only intake only. I ran no Cargo, Make, rustc/tool-version, formatter, build, test, lint, docs, coverage, install, publish, or network command. I changed no source, test, documentation, manifest, lock, Git index, or target. The only new file is this intake; the companion `source-pin-check.json` records programmatically verified current source tuples, pin comparison, owner extents, query validation, and saved diagnostic byte checks. No native/build process was started by this phase.

## Current source pin and direct comparisons

The source is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`. Root's current iteration04 unaccepted pin is tree `7ae5d41eaea82d139f58ba97c2170d0c1415154da0f0c01e47493a097bb61495`, patch SHA-256 `fe600f75d83e4087afa3de7c9af2a8154e6a620a579c6dfe4d7ac2e95cd2517b`. Cargo.lock SHA-256 remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`; staged paths are empty. I compared all 165 current input path/byte/SHA tuples directly against Root's current pin: 165/165 match. The source tree has 40 changed paths at this intermediate B state.

I also compared all 165 tuples against the original A pin `artifacts/stage-a/iteration02/root-pin/root-candidate-iteration-1.json` (tree `6f226ab8dc3c137f00066b0e901e4f0a40b755b6355002363e8bdaab029a13a5`). The cumulative delta is exactly 24 allowed paths: the original 20 B paths, the two already-authorized production-expression paths, and two affected production-documentation paths; no unexpected or missing path was observed. This does not accept any change or close a criterion. The complete tuple inventory and computation are in `artifacts/stage-b/iteration04/source-pin-check.json`.

Current full owner reads:

| Owner | Extent | SHA-256 |
| --- | ---: | --- |
| `crates/mt/src/counterpoint/mod.rs` | 167 lines / 5,452 bytes | `f165e7e0b1e0e0e64ca7a8bbf10ee13cf79d2bdceba17182ee0f543eafd383aa` |
| `crates/mt/src/set_class/mod.rs` | 178 lines / 5,614 bytes | `b0fb70f313821b0bfba9436766976167bfea075034cde4efb6546c1337f110f6` |
| `crates/mt/tests/scale/test_scale.rs` | 670 lines / 22,009 bytes | `4efbf9254c89b58a31f3e447812ae184cc54e9e83222e2029b8373f5b6e0c09e` |
| `crates/mt/tests/voice_leading/test_voice_leading.rs` | 120 lines / 4,205 bytes | `bb1155071af95373af6eff2c70f615ad267830fe9e09978f954c42d5206bfe25` |

The two protected test blocks were compared byte-for-byte in their current location: Counterpoint lines 42–67, 837 bytes, SHA-256 `68cda5e6b0bcb2d6a4871fa0b7e8edf894f28cb1cb1aff29eac98f8806f9aa71`; SetClass lines 139–170, 1,403 bytes, SHA-256 `66a738626a137ecc2270823e2a9fda9e3bc00a67772b5dda0823653885e0f91b`. These bodies are unchanged from their pre-relocation form. This is a preservation receipt, not permission to move them before separate Root transfer.

## Actual saved lint findings and exact correction04 scope

The saved iteration03 `make lint` receipts and complete stdout/stderr were inspected, including actual stream byte lengths. First `make lint` attempt exited 2 at formatting (stdout 19,172 bytes; stderr 25). The saved post-format `make lint` exited 2 after formatting passed; Clippy reported exactly two protected inline unit-test module placement errors (`clippy::items_after_test_module`) in the Counterpoint and SetClass owners, plus the already-authorized Scale `match_like_matches_macro` and VoiceLeading two `cloned_ref_to_slice_refs` findings. Root's separate all-target/all-feature readiness run exited 101 on the same findings; it is diagnostic evidence and not a B final gate. All saved stream lengths match their receipts; detailed receipt identities and argv/UTC/exit data are in the companion JSON and original native-attempt records. No attempt was run during this read-only phase.

Correction04 authorizes only these four mechanical test-only repairs, after separate transfer:

1. Relocate the unchanged Counterpoint `#[cfg(test)]` block to the end of its module. Preserve the exact block bytes above; only necessary surrounding joins and EOF newline may differ.
2. Relocate the unchanged SetClass `#[cfg(test)]` block to the end of its module with the same preservation rule.
3. In the Scale integration test, replace only the existing compatibility boolean `match` with `matches!` over the exact existing alternatives. Keep the complete 9 scale types × 15 mode options × 2 directions matrix (270 cases), all 46 accepted and 224 rejected outcomes, and existing assertions.
4. In the VoiceLeading integration test, replace singleton clone-to-slice expressions with `std::slice::from_ref`. Preserve all three literal spelling/sound witnesses (Cb4/B3 = 59, B#3/C4 = 60, B#4/C5 = 72) and every movement, source, and destination assertion.

The remaining B completion stays exactly as originally assigned: all17 library integration owners and the CLI integration owner; whole README and CLAUDE updates; affected production comments/rustdoc only in allowed production files; current old/new query dispositions; complete executable boundary/wire/API/error/privacy/generic/dyn/NR/serde/CLI proofs; all actual README Rust fences; complete source review; ten distinct fresh final gates on final bytes; then evidence-preserving close and hand-back. All other production tokens, private unit-test bodies, public API/schema, lock/dependencies, build configuration, and paths remain protected.

## Current queries and full-contract readback

The current iteration03 query-disposition artifact was checked programmatically against the live source: exact 148 unique query paths, all 148 path/hash/byte rows current, all 165 population tuples current, every matching line retained with a disposition, and zero stale match anchors. The separate CLAUDE projection remains distinct from the 148-path population. Five existing projections contain 197 Notes/absolute, 110 pitch operations, 20 voice assignments, 53 core-model and 865 member matches; separate CLAUDE projection counts are 4/1/0/0/1; four newer API/error projections are recorded. Exact rows/counts and validation are in `artifacts/stage-b/iteration03/current-query-dispositions.json` and `artifacts/stage-b/iteration04/source-pin-check.json`; the source-derived matches are not a claim that all final disposition refresh work is complete.

The contracts reloaded from the prompts and current source remain binding: `Note` carries spelling and written octave; signed sound and checked MIDI are distinct, including boundary and overflow cases. Physical Note generation and `Notes` production are fallible; no clamp, partial vector, or silent producer-error-to-empty conversion. `print_notes` must produce before the first write and distinguish production from IO errors. Core Chord/Scale state remains private behind getters/setters; ordered pitch-class views retain duplicates and terminal tonic; invalid pattern setters remain atomic. `DiatonicChord.quality` is a public context DTO field; its nested core Chord uses the getter. Serde must validate complete current facts and inversion wire bounds while preserving constructor modulo behavior. Generic `From<NoteError>` preserves nested/source-bearing errors; parser boundaries explicitly map `InvalidPitch` to `InvalidRegex`. The previously investigated NR constructor Err-to-empty branch is unchanged; this correction grants no production behavior repair.

The full consequences of S01–S09 remain open:

- **S01:** honor the current read/scope plan, source pin, staged arrangement, and exact authority split; no owner transfer or acceptance is inferred from intake.
- **S02:** demonstrate spelling, signed sound, MIDI bounds, arithmetic overflow, normal controls, and written-octave semantics independently.
- **S03:** prove typed production/writer failure order and source preservation, including generic error consumers; no silent failure fallback.
- **S04:** prove chord value/state invariants, checked operations, inversion bounds, spelling, ordered outputs and private-state migration.
- **S05:** complete and actually run the whole scale type × mode × direction compatibility matrix, including positive and negative cases.
- **S06:** demonstrate downstream effects for dependent serde/API consumers, especially malformed wire input and privacy boundaries.
- **S07:** migrate all actual callers/docs/CLI/public consumers, retain current full-match dispositions, and execute the actual README examples and documented processes.
- **S08:** execute the ten distinct final gates on final bytes, including the native line-coverage floor and complete affected-family selections; prior A/iteration03 checks are not substitutes.
- **S09:** return full source/query/artifact inventory and honest failure chronology for independent CDC review and canonical close; all acceptance stays open until reviewed.

The later06–14 boundaries remain unchanged: parser cursor (06), movement assignment (07), normal order (08), harmony (09), figured bass (10), counterpoint policy (11), CLI examples (12), package surface (13), and full field manual/README refresh (14). They are not added to B.

## Required guidance, remaining proof, and STOP

The installed Rust guide sections actually read in full were `guides/15-cargo/07-lints-and-formatters.md`: CG-L-01 lines 12–42, CG-L-03 lines 79–115, CG-L-06 lines 190–222, and CG-F-01 lines 223–262; Testing `guides/03-validation-gates.md`, “Warning, Lint, And Format Gates”, lines 103–109; and Work Verification `guides/05-independent-verification.md`, “Evidence During Correction Review”, lines 80–105. Applied here: keep lint/format diagnostics distinct from final gates, keep test-only changes narrow and assertion-preserving, honor exact target/feature coverage, and preserve each failure with its original state rather than replacing it with a later success. Earlier full guidance and owner reads remain attributed to their original dated receipts, not reclassified as first reads.

Remaining transferred-work duties include the full actual old/new query dispositions and source self-review; all public privacy/generic/dyn/NR/serde/CLI consumers; actual CLI positive and production-failure processes; all actual README Rust fences (11 runnable fences including the original nine plus two new positive controls, and two compile-fail fences); affected crate quick example and production comments; final checks against final bytes after any repair; all ten gates; then complete close records. The known earlier gate01 compile issue has a recorded correction and rerun history in iteration03. Historical gate observations remain qualified to their own candidate bytes. No B final-current acceptance is claimed here.

This intake and `source-pin-check.json` are written only in `artifacts/stage-b/iteration04/`. Root retains all source/build ownership. **STOP: iteration04 phase0 read-only intake is complete. No source edit, formatter, Cargo/native/build command, target write, Git action, or external action is authorized by this assignment. Return to Root for intake review and a separate explicit transfer. All nine criteria remain open.**


## Dated correction and recovery clarification — 2026-12-09

The preceding 67-line intake prefix is preserved unchanged. I reloaded the complete current `crates/mt/src/harmony/diatonic.rs` (110 lines / 3,877 bytes; SHA-256 `c2c77becc1027842d549ef03d7154929e7a84426e1d3d2a6cf647a10b71f32b5`) and `crates/mt/src/neo_riemannian/mod.rs` (78 lines / 2,837 bytes; SHA-256 `b3865c539bf52ccb36e28151a2abbdbe3b5868c4ad236c826efc23832654e535`). Both current owner tuples are present in the recorded 165-input inventory.

Correction to the previous intake’s NR sentence: the constructor `Err(_) => return vec![]` branch is in `harmony/diatonic.rs::build_diatonic_chords`, after the `!mode.is_diatonic()` compatibility guard. The guard returns empty only for modes outside the seven-mode diatonic set. For a compatible mode, the constructor requests `Scale::new(..., Direction::Ascending)`; its existing error branch returns an empty vector. On success, the routine uses `scale.spelled_tones()`, the register-free ordered spelling view, and excludes its terminal tonic when enumerating seven degrees. This is the branch Root’s prior investigation found unchanged; it is not an NR transform fallback.

The complete NR owner confirms `transform` returns `Result<Chord, NRError>` and returns a typed `NRError` for non-triad or non-major/minor input. `transform_chain` propagates a failed transform with `?` and returns `Result<Vec<Chord>, NRError>`; no error-to-empty fallback appears there. This correction is a factual clarification only and authorizes no source change.

The phase0 intake wrote exactly two new files: this `cc-intake.md` and its companion `source-pin-check.json`. No other intake file was created or amended. Before any future native command, the actual Makefile scopes that expand that exact command must be freshly loaded and recorded for the current source, target, and feature selection; prior command receipts or old Makefile reads are not a substitute for that check.

Compaction recovery remains a mandatory STOP boundary: if context compacts or a consequential body is no longer available as full text, stop dependent edits and native commands; reload the complete active correction04 and original/03 prompts, current plan, all nine rows, exact current pin/source identity, and the full consequential next owner plus associated test/failure/ownership sections. Then append an actual-extent recovery readback and STOP for Root’s explicit resume. Do not infer full-text retention from hashes or summaries. There is no trustworthy remaining-context-capacity telemetry available; I make no capacity estimate or retention certification. The two owners above were fully reloaded now. Root retains all source/build/Git ownership; phase0 still ends here.
