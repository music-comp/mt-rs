# Slice05 doer closing report — immutable iteration05

**State:** doer return prepared on 2026-12-09; source candidate remains unaccepted, all S01–S09 remain open pending CDC independent reproduction, verdict, and mandatory retrospective. Root retains Git/index, integration, publication, and all higher acceptance. Source/target ownership is being returned to Root separately before the final arc bubble-up is appended.

## Assignment and exact candidate

This is the same B contributor, selected OpenAI gpt-6-luna/high, under immutable05 (`cc-prompt-iteration05.md`, issued from `ebcf7f7504f65c523b1b1f2553c3240230593bea`, SHA `0d80d063515cf842a75481d807eb79acf4be4cc666d8b19d6896a9b578a1491d`). It is the fifth and final refinement of five. Root's separate transfer authorized exactly two attached rustdoc block replacements: `Notes::notes` in `crates/mt/src/note/mod.rs` and `Scale::new` in `crates/mt/src/scale/mod.rs`. No other product bytes were within this iteration's edit allowance.

The source worktree is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`; Cargo.lock SHA-256 is `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. Root's returned pin contained 165 source inputs, 40 paths changed from HEAD, and an empty index as reported at transfer: tree `4bf8e979e717690dd2eabca723106f3d511a26ea6c362e8dd837fb3a1e4ce41f`, patch `4acf524d9665df358ef9bc2dd78535b29d03effd99aa5e206c0e7c9c570368f9`.

The current source inventory contains the same165 input paths. Exactly the two named documentation files differ from Root's return pin; the other163 inputs, lockfile, and transferred source identity match. Their current hashes are Note `2b5ec8c8dc6098541a9f4e2b0ae2579a2b10d5f50f4124619c410329709c73ab` (18,585 bytes) and Scale `9df364cff7f4ab8410e226bc67170ca838de9181761f5b14fccce685d68e3e9e` (20,378 bytes). Removing each complete new attached block restores its prior exact file hash (`8894766e…d8653` and `7b20bd9b…71ec8`). Current 165-tuple population SHA-256 (canonical JSON) is `d027f10b88392b6f387c8841b30689669fa9d259943e0d4490610b35278c7402`. The full tuple inventory and exact two-block proof are [current-source-inventory.json](artifacts/stage-b/iteration05/current-source-inventory.json), [source-self-review-final.json](artifacts/stage-b/iteration05/source-self-review-final.json), [preservation-proof.json](artifacts/stage-b/iteration05/preservation-proof.json), and [source-pin-check.json](artifacts/stage-b/iteration05/source-pin-check.json).

The Note contract now says that implementors supply the associated error type, `format_notes` propagates it, and `print_notes` distinguishes production failure from writer I/O failure. It distinguishes the built-in Chord/Scale `NoteError` mapping from custom implementations and physical written-octave representability from MIDI range. The Scale constructor contract says that construction checks named mode compatibility and prepares a symbolic recipe without calling `notes()`; later physical note production may fail with `ScaleError::Note`. It imposes no MIDI cap or additional constructor range restriction. The finite Note sound coordinate domain is `-116..=3210`; it is not MIDI-capped.

All previous A/B changes and the exact three production-expression exceptions, private-test repairs, and module relocations from their original numbered assignments remain attributed to their own source pins and receipts. They were not replayed or edited in05. No Git, index, dependency, lockfile, install, publication, or external action was performed by B. All native work used only the transferred absolute target `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target`; the Makefile ranges required by05 were reloaded before the first new native command.

## Current caller queries and public consumers

The final query record [current-query-dispositions-final.json](artifacts/stage-b/iteration05/current-query-dispositions-final.json) reruns every current match and disposition on final source bytes. The exact148-path population has five projections: Notes/absolute197, Pitch operations110, voice assignment20, core models53, and model members865. The narrow CLAUDE projections are separately recorded (4, 1, 0, 0, 1). New API projections record signed sound/views114, Notes output/trait28, getters/setters219, and typed errors153 (150 before the two comments). The three new error-text matches, at the Note and Scale comments, are individually dispositioned. The arrays, populations, current line anchors, and matched source text were programmatically checked against the actual current source.

The whole current README was compiled as an external consumer from the actual included file, using the current all-feature library, and its 13 doctests passed: 11 runnable Rust examples and two compile-fail examples. The README file was 614 lines, SHA-256 `d6347b1e56c8470750372c0b351307e4ea7787fd6752c80d97a1858d6109a3d7`. Generic/dyn Notes and boxed NR error/source-chain consumers passed in both selected debug and release suites. Serde cases passed in the applicable all-feature and isolated feature states. The privacy positive consumer passed with public getters/setters. Its negative companion produced the expected private-field E0616 diagnostics for `Chord.root` and `Scale.intervals`.

A first invocation labeled `privacy-positive` accidentally used the saved negative fixture and exited101 with E0616. The fixture was corrected in the temporary consumer only, the positive case rerun and passed, and the negative case then passed by producing the expected three E0616 diagnostics. Both attempts and their raw logs are retained. Actual CLI process proof [cli-process-proof-final.json](artifacts/stage-b/iteration05/cli-process-proof-final.json) records ordinary Scale and Chord success output, plus the corresponding 128-flat symbolic-constructor controls followed by physical Scale/Chord failures: both failure processes exited1 with empty stdout and a production error on stderr, not panic101 or success with empty output. The debug CLI binary hash is recorded there.

## Fresh final native gates

All eleven required commands completed on the final05 candidate with exit0. Full argv, UTC start/end, cwd, absolute target, complete stdout/stderr files, byte counts and SHA-256 values are preserved in `artifacts/stage-b/iteration05/final-gates/`; [completion-check.json](artifacts/stage-b/iteration05/completion-check.json) verifies receipt/raw-stream identity and summarizes actual harness populations.

| Gate | Actual command family | Result |
| --- | --- | --- |
| 01 | Workspace all-features, locked tests | exit0; actual harness summaries preserved |
| 02 | Library no-default-features tests | exit0 |
| 03 | Library MIDI-only tests | exit0 |
| 04 | Library serde-only tests | exit0 |
| 05 | Library all-features tests | exit0 |
| 06 | `make lint` | exit0 |
| 07 | `make docs` | exit0 |
| 08 | Workspace all-features `cargo llvm-cov`, 90% line floor | exit0; TOTAL 6,289 lines, 267 missed, 95.75% line coverage (9,856 regions/375 missed/96.20%; 693 functions/24 missed/96.54%) |
| 09 | `core_sound_contract` library selector, debug | exit0; 32 selected cases including external generic/dyn and boxed-error consumers |
| 10 | Same selector, release | exit0; 32 selected cases |
| 11 | CLI `cli_tests`, release supplement | exit0; 7 selected cases |

The workspace debug gate supplied the debug CLI integration case; gate11 supplied its optimized release counterpart. The library-specific 32-case selector does not include the CLI target. This distinction preserves the actual populations rather than combining unlike selectors. The output in `completion-check.json` includes the selected test names and harness results; successful stdout is retained in full in the raw files.

## Preserved chronology, failures, and recoveries

This close does not rewrite or backdate A/B evidence. The A initial overlay was a 19-production-path change across165 source inputs; the first timing attempt missed reading the required Make scopes before its native action and historical raw streams were not saved. The numbered corrective work addressed that evidence gap; subsequent fresh CHECK/library runs and the later A02 source pin remain separately attributed, and readiness checks were not treated as source acceptance. CDC found two missing private-test discriminators in A's frozen candidate; the numbered A02 correction added those tests and preserved the original failure evidence. A02 returned its own unaccepted pin (`6f226ab8…a13a5`) and patch; it did not close the nine criteria.

B03 added only the three explicitly allowed production expressions and the specified wire controls alongside its original B scope. During that work a static review found a mixed success-type array in the NR consumer test before compilation; it was repaired after a full owner reload while retaining both error checks and positive result cases. An early expectation for `Cb0` was corrected after checking the actual sound value11; the positive value was retained alongside the negative control. A `test_scale` invocation was a Cargo test-target selection failure (exit101), not an observed CLI behavior; actual CLI process cases are separately recorded. B03's gate06 format/lint attempt exposed allowed private-test placement/syntax issues. Iteration04 made the scoped module moves, `matches!` compatibility wrapper and `from_ref` singleton repair, preserving all original assertions and literal test population.

Iteration04's ten fresh gates and32 debug/release library cases were green on their own bytes, including 6,289/267/95.75 coverage. Its canonical close was never written. CDC's later semantic preload found the two required method-error documentation gaps for `Notes::notes` and `Scale::new`, and the release CLI integration population had not yet been covered by an optimized test gate. Those gaps remained open at04 and were assigned explicitly to05. Current05 supplies the two documentation blocks and separate release CLI supplement; it does not retroactively turn04 into a complete close or acceptance.

During05, the first privacy consumer fixture selection described above produced an expected-looking but misidentified exit101, then was corrected and rerun. Two close-data assembly attempts also failed on local JSON-key/parser assumptions before writing their intended completion artifact; the final validated `completion-check.json` records current receipts and outcomes. The artifact inventory was subsequently validated against every file and SHA on disk. These evidence-assembly hiccups made no product change and did not replace any native command. The long coverage command completed naturally with exit0; there was no process intervention or second concurrent build.

The complete raw histories remain under `artifacts/stage-a/`, `artifacts/stage-b/`, and [artifact-inventory.json](artifacts/stage-b/iteration05/artifact-inventory.json). The inventory lists380 durable files under `artifacts/`, total11,020,276 bytes; every listed file exists and its size/hash matches. It excludes the inventory itself, first-class plans/prompts/ledger/close, and reconstructible target binaries/caches. Its own SHA-256 is `84357bad2c0cd041a3ebedce30f3cc3e207d993285c4c51f68ab33cbb598a0d2`. Issued prompts, prior correction records, historical receipts, raw failed attempts, and Root/CDC records remain preserved in place.

## Nine-row doer disposition

These are **doer attestations**, not independently accepted results. The first five ledger columns and every row status remain unchanged; each status is `open`. Last-three-column evidence pointers have been refreshed in [ledger.md](ledger.md).

| Row | Doer disposition on final05 bytes | Status |
| --- | --- | --- |
| S01 | Required actual guidance, source, owner, Make ranges, pin comparisons, reads-before-action chronology, and Root transfers are recorded across the phase0 intakes, transfer decision, and preservation evidence. Earlier timing/raw-log failure remains explicit. | open |
| S02 | Existing A/B coordinate evidence plus current feature/workspace gates cover signed sound, MIDI/text boundaries, spelling and extreme cases. | open |
| S03 | Current debug/release family covers zero/bounds/sequence/first-error, literal physical intervals and generic/dyn/custom production-vs-I/O error behavior; external error/source consumers pass. | open |
| S04 | Current debug/release family covers chord recipes, ordered pitch-class views, spelling/inversion and strict dependent wire validation. | open |
| S05 | Current debug/release family covers the mode/type matrix, directional views, spellings, terminal behavior and dependent wire validation. | open |
| S06 | Current feature gates and consumers cover dependent serde, cache equivalence, raw PitchClassSet policy and public/private-state boundaries. | open |
| S07 | Old/current query populations are fully dispositioned; all README Rust fences, generic/dyn/NR/privacy/serde consumers and normal/error CLI process cases pass. The two CDC-identified error-contract docs are present. | open |
| S08 | All eleven final commands exit0 on current05 bytes; coverage exceeds the existing90% line floor; selected debug/release populations and release CLI supplement are separately identified. | open |
| S09 | Exact source scope, artifact inventory, evidence chronology, nine-row dispositions and canonical doer close are prepared. Independent CDC reproduction/verdict/retrospective and Root integration are not done here. | open |

### Specified versus delivered; remaining owners

The immutable05 product allowance was precisely two attached rustdoc blocks; both are delivered, and no additional product edit is claimed. The assignment also required all prior B completion duties: final-source proof, all query projections, source/row self-review, eleven fresh gates, complete README and public consumers, retained failures, exact inventory, and canonical close. They are recorded above and linked through the source/query/completion artifacts. The candidate remains unaccepted. CDC still owns full independent source and all-nine-row reproduction, its verdict, and the mandatory retrospective. Root owns the returned Source/target, final pin and any integration/publication decision. A04, RUST-003/007/015, P03/P09, project, release, and Operator acceptance remain separate.

The 06–14 work remains exactly as the initial contract specifies: parser composition (06); movement width/assignment/length/tie rules (07); normal form (08); harmonization (09); figured bass (10); counterpoint (11); CLI/examples (12); package/release work (13); and the field manual/final whole-repository README refresh (14). This close claims no implementation of those deliveries and no waiver of any of the16 findings.

## Bubble-up to the arc

1. **Delivered and current integration state.** Immutable05 adds exactly the two assigned method-error rustdoc blocks to the existing unaccepted candidate; the other163 source inputs and lock remain pinned. All11 fresh gates, complete README/public consumers, query refresh, CLI processes, source self-review and canonical doer evidence are recorded. Source and absolute target ownership have been returned to Root. The candidate is not integrated or independently accepted; all nine criteria remain open pending CDC's full reproduction and verdict.

2. **Unforeseen dependency, scope, or sequence changes.** No new product scope or dependency was introduced in05. The actual sequence needed four numbered corrections before the fifth/final pass: A's Make timing/raw-log gap, CDC's A private-test omissions, B's test placement/syntax and proof refinements, and CDC's later identification of two public error-contract docs plus the release CLI profile gap. Each was retained under its own prompt, pin and evidence; none reset the five-refinement cap. The first privacy consumer invocation and two temporary close-data assembly attempts also failed for fixture/schema reasons and were preserved with their successful corrections. No new algorithmic defect was found during the current doc-only pass.

3. **Specified versus delivered and remaining owners.** This05 assignment's two-block-only product allowance and all carried B close duties are attested above. CDC still owns independent reproduction of all nine rows, source acceptance verdict and mandatory retrospective. Root owns final candidate pin/integration/publication and higher acceptance. The original06–14 owners remain parser composition; movement rules; normal form; harmonization; figured bass; counterpoint; CLI/examples; package/release; and the field manual/final README. A04 and RUST-003/007/015, P03/P09, project, release and Operator acceptance remain open and are not implied by this doer return.


## Root acceptance and integration follow-through — 2026-12-09

The [independent verification](cdc-verification.md) accepts all nine original rows at293e820c; the [mandatory CDC retrospective](cdc-retrospective.md) is complete. Root integrated/pushed exactly those40 reviewed paths as `1923fcf84f366769d9a6cc04210a3a811499d09f`, checked all165 Git blobs against the reviewed manifest, unchanged ignored lock/clean checkout and exact GitHub ref. [Integration readback](artifacts/root-source-integration.json) is later evidence, outside historical380/later88 inventory snapshots. The Operator subsequently requires scientific OTH octave semantics (C4=MIDI60); separate later remediation is mandatory and current OTH constructors do not yet satisfy it. This does not retroactively alter the frozen05 proof or accept A04/full findings/release/project.
