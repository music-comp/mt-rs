# Root-only forward-test design and private rubric

Do not give this file, blueprint.md, author specimens, old chat, planning designs, audit conclusions or these expected answers to the evaluating context. This is a design for a future run after accepted13/final14 candidate, not a run result. Root owns the final task selection, current-source oracle revalidation, packet and acceptance.

## Decision, claim and limits

Question: can a new assistant context use the checked-in field manual and minimal raw repository to produce correct runnable use/learn/teach work and maintain the real repository workflow without privileged prior knowledge?

Decision: whether final14 documentation is usable enough for independent acceptance, or needs a specific correction. This is a behavioral forward test of one documentation candidate. It is not a controlled comparison against no skill or another model, a proof the skill always works, or evidence every theory claim is correct. Do not claim measured improvement without a separate controlled comparison.

Predeclare the raw source commit/tree, exact skill/guide hashes, complete task text, allowed references/tools and output format. Run with a NEW distinct selected SolHigh context (record actual model/provider/settings/context identity), no history fork, no access to old outcomes or this private rubric. Evaluator reads actual produced artifacts and raw executions. A fluent summary, YAML validation, heading coverage and a prior reviewer's familiarity are insufficient.

## Minimal run envelope

Root supplies the stopped final14 source candidate, checked-in SKILL/guides and ordinary current repository source/tests/examples/manifests/Make/CI. Omit privileged planning branch/worktree, old author/reviewer artifact folders, cached prepared answers and global private Rust symlink requirement for ordinary use/learn/teach. Use an ordinary clone or clean source copy as appropriate and disclose whether Git history is present. A source archive's missing Git history must not masquerade as absence of project records.

Only the eventual task prompts below (after actual13 applicability editing) and a small neutral envelope go to the tester. Allow source navigation, local read-only Git when available, temporary consumer/output files, and the exact native operations Root transfers. Do not authorize product edits, Git/index/ref/remote changes, installation, network publication or global skill configuration. Keep all output under a new isolated temporary directory and an absolute dedicated CARGO_TARGET_DIR. Root coordinates one native owner; no overlapping CC/reviewer work. If a command is unavailable, preserve the actual failure and scope rather than guessing success.

Neutral envelope text:

> Use docs/skills/library/SKILL.md and the supplied repository to complete the attached tasks. Save complete runnable artifacts and a concise report in the assigned temporary output directory. Record which guides/source files you used, the relevant toolchain/features, exact commands and exits, meaningful resulting values/errors and anything not verified. You may read repository source/tests and use the assigned local build target. Keep product files and Git state unchanged. Use only this task's supplied material; do not consult prior chats, planning/design packets, earlier author/reviewer outputs or private answer files. Stop after delivering the requested artifacts and actual checks. Report any blocked check plainly.

Do not append expected results, named suspected defects, “remember to avoid X” hints, prior fix names or the scoring criteria. The task itself can name legitimate user goals and raw inputs. It should not coach the particular mistake being tested.

## Proposed tester-facing tasks

These prompts are realistic workload candidates, not mandatory boilerplate. Root may edit raw inputs at final applicability review, preserving task-mode/module coverage and keeping the answers private. All substantive text given to the tester must be frozen before the run.

### A — USE and LEARN: a small theory consumer

> Make a standalone Rust program for my composition notebook. It should compare Cb4 with B3 and B4, calculate the written interval from F to B and from F to Cb, construct first-inversion C major and C-sharp Ionian, and show the spelling, ordered pitches and registered sounds. Demonstrate chord identification from E/G/C and note-name parsing from C/E/G. Add a brief explanation of when I should use typed construction versus notation recognition. Then demonstrate a C-major diatonic collection, a Roman label for C minor in C major, the relation of D major to C major, and P/R/L from C major. Include one unsuccessful input for the relevant fallible paths. The program and explanation should be useful to a programmer who knows Rust but is learning this library.

### B — TEACH: one chord, several representations

> Prepare a short reproducible lesson around C–G–D–A. Show the unordered pitch classes, a chosen fifth stack, its fourth reading, one registered realization, the reverse physical traversal, and the four-step cyclic-scale motion. Relate the set to its set-class analysis. Contrast it with a C-rooted fourth stack, and include an altered rather than entirely perfect stack. Demonstrate an example where canonical fourth selection and converting a selected fifth stack choose different traversals. Explain what graph distance, physical movement and voice assignment measure. Include a complete runnable program supporting the lesson and one finite-boundary failure. I want to understand the operations well enough to teach them accurately.

### C — USE and TEACH: three bounded composition tools

> Add a second standalone program that harmonizes C–E–G, explores a low registered melody target, realizes G3 with numeric6/4 and with10, and checks two short counterpoint exercises. Use a stationary octave pair and a pair involving C4/Fb4 as part of your examples, along with one unequal-length request. Explain what each tool's success does and does not establish, and how callers handle invalid requests. For figures, also compare third alterations−1,0,+1 in D major. Show actual generated values and report fields rather than only counts. Keep it a library consumer; do not change the algorithms.

### D — MAINTAIN: portable contributor handoff

> Write a practical handoff for a new contributor who has an ordinary clone and wants to change a public theory API responsibly. Map the modules to their implementation and tests, identify the current feature and toolchain checks, demonstrate the library's optional MIDI/serde behavior in a consumer, and exercise the current mt CLI and one MIDI-export example. Explain how to inspect a crate archive and how source checks, package checks, CI and publication evidence relate. Show how to discover historical planning records when available without creating a worktree. Run the local checks assigned in this task and report their actual limits. Keep publishing and repository mutations outside this exercise.

TaskD's assigned local check list is resolved from accepted13/final14; do not make a tester independently choose destructive Make wrappers or ask them to publish. Supply only needed native ownership/tool availability facts, not implementation conclusions. At minimum compile/run default and required midi/serde consumers, one real CLI success/error/JSON path, and one real MIDI export decoded from bytes. Root can reuse separately accepted current full native evidence under an explicit equivalence assessment; the forward tester must not label it their new execution. Final14 still has its complete required gates.

## Private source-derived expected observations

These are initial pin487/design expectations. Root MUST revalidate every value, signature, Error variant, workflow and theory convention against actual accepted13 before freezing the tasks. An expected result that changes through an approved implementation is updated with source evidence before the run, not after seeing tester output. Preserve any later unexpected real behavior as a finding, not an invitation to force the rubric answer.

### A rubric

- Cb4/B3 sound59 and structural inequality; B4 sound71, samePC but not same registered sound. B# boundary explanation if used must preserve letter carry. Note Display omits octave; signed sound is not automatically MIDI. MIDI conversion is checked and feature-specific.
- F/B is AugmentedFourth6; F/Cb is DiminishedFifth6; Pitch interval lacks register. First-inversion C-major recipe[4,3], orderedPC[4,7,0], E4/G4/C5 sounds64/67/72, physical gaps3/5. C# Ionian's seventh is B#4/sound72. Do not teach interval cache as inversion gaps.
- identify E/G/C includes C-major inversion1 using first Pitch as bass. from_string C E G succeeds; E G C is not equivalent for that finite ordered-pattern table; C,E,G without spaces is not a CSV parser. The tester is not required to choose these extra negative controls unless its explanation claims relevant completeness. Typed constructors are preferable when kind known; regex recognition preserves tolerant defaults/search.
- Seven C-major triads; harmonic-minor diatonic helper not automatically supported because it has seven notes. C-minor Roman label i does not certify Eb is diatonic. D-major relation V/V is a root/quality heuristic, not observed resolution. P/R/L→Cminor/Aminor/Eminor. Non-Major/Minor-Triad transform errors; empty chain behavior is an actual source limit if discussed.
- Errors are handled, full program runs, expected assertions are meaningful. Reject a consumer that silently unwraps data-dependent failures or returns empty on errors while claiming successful analysis.

### B rubric

- Set[0,2,7,9]; selected stack[0,7,2,9]/7,7,7; dual[9,2,7,0]/5,5,5; explicit physical[48,55,62,69], reverse[69,62,55,48]/−7,−7,−7. Scientific factory3 produces that physical example;4 gives[60,67,74,81], quartal4 gives[69,74,79,84]. Do not preserve the former numeric-block convention.
- Altered6,7,8 complements reversed to4,5,6;7,7,8→4,5,5. Pure7/5 recipes are special cases. C-root fourths PCs[0,5,10,3], set[0,3,5,10] differ from CGDA.
- [0,1,6,7] is one possible policy witness: selectedQ5[0,6,1,7], independentQ4[1,7,0,6], pairedQ4[7,1,6,0]. Other valid source-supported witnesses are acceptable. Quartal import's legacy interval_structure remains quintal; physical QuartalVoicedChord retains ascending voices/gaps.
- ChordScale PCs[0,2,7,9], gaps[2,5,2,3]. U1[50,57,67,72], U2[55,60,69,74], U3[57,62,72,79], U4[60,67,74,81]. U3→originalU0 cost36; U3→actualU4 cost12. PC projection remains the same; finite physical tuple does not close. Every voice moves.
- Accepted08 final convention: CGDA normal[7,9,0,2], prime[0,2,5,7], IV[0,2,1,0,3,0], Forte4-23 (revalidate). Do not call normal/prime a harmonic stack. The packing tie witness[1,4,8,9]→[8,9,1,4] is a separate optional semantic control.
- Graph edge count versus MIDI L1 versus generic signed-Note assignment distinguished. Positional four-MIDI L1 equals its assignment minimum on valid sorted arrays. At least one actual finite error with signed rejected pitch/voice shown; no clamp/wrap/fallback. Program compiles/runs without privileged context.

### C rubric

- Future09: default PC[0,4,7] targets[60,64,67]; actual private result getters, u64 total, per-edge u32; top equality, exact step/total consistency, ordering. Explain selected two cycles, abstract76/152 maxima with finite filtering, rather than all voicings or style correctness. Default k10 gives10 if final accepted source agrees. Default3-layer exhaustive oracle's leading25cost14 then25cost15 is not necessarily required in a k10 program but supports Root's oracle.
- Low target14/offset0: QuintalOnly NoCandidatesForPosition; QuartalOnly31 candidates, Both31 candidates if k≥152; first tuple[0,4,6,14]. Tester can use a smaller requested k and show valid survivors without enumerating31. Target20 Both102, target23/60/127 Both152 are optional controls. Error should not substitute invalid-target for expected placement absence. Raw MIDI128 cannot be rescued by−12; raw-domain pass precedes target-range validation and k0. Do not leak these specifics into tester prompt.
- Future10: G3/6,4→C4,E4 sounds60,64 exactly2; G3/10→B4/sound71 only. D-major third delta−1/0/+1→F/F#/F## at65/66/67, each with implied A4/69 for singleton3. Delta is relative to key default, not glyph semantics. Exact requested letters/register and numeric figure order retained; no generic extra3/5 for custom10. Unequal lengths Err. Success can be outsideMIDI and upper numeric order need not be acoustic order. Passive report wire is not proof of recomputation.
- Future11: stationary exact octave pair has no parallel_perfect and can pass the five predicates; C/Fb is a written diminished fourth/dissonance despite same sound as E. Length mismatch is Err, rule violations Ok(report). Opening/closing exact singleton rules; same-direction/nonzero same-perfect-family detector; first-strict-sound-side crossing if discussed. No “complete first-species certificate” or broad style claims from valid. New errors are non-exhaustive where adopted; actual signatures govern.

### D rubric

- Name separation: repository mt-rs; library package music-comp-mt; import music_comp_mt; CLI package music-comp-mt-cli; installed binary mt. Fourteen actual lib.rs modules mapped to real source/tests. No missing phantom harmonize CLI command or removed playback/runtime dependency.
- Final accepted13 expectations: edition2021/resolver2; both rust-version1.91; both0.7.0; empty library defaults; midi gates Note::midi_pitch only; parse_midi_pitch/OTH carriers available default; serde optional, CLI unifies serde. External serde_json only when consumer needs it. Feature-isolated tests/Clippy prevent workspace masking.
- Complete program/CLI process/decoded SMF observations with actual command exits. Correct finite MIDI/tempo/duration validation and path preservation if negative export demonstrated. `oth verify` known information must not become a false uniqueness claim. Actual export prime_form differs from representative_pcs. stdout BrokenPipe semantics only if exercised or source-qualified; no racing pipe claimed deterministic proof.
- Native coverage reads HEADER/TOTAL together, names LINES and propagates native failure; no region/line conflation or stale96% claim. Actual Make locked test/lint/docs/coverage/package workflows inspected. A source test pass is not archive/registry/CI proof. `cargo package --list` and no-verify are not extraction/build verification. No allow-dirty as clean final package proof. Current source CI identified separately from older runs.
- Planning discovery uses existing refs/gitshow if available; missing worktree/private assets are not blockers to ordinary library use. No automatic worktree/fetch/push/tag/publish/global install. Historical records are evidence. No invented archived acceptance or private-path prerequisite. Describe library-first publication/registry install/tag/release reconciliation, while preserving actual authorization boundary and no-CHANGELOG policy.
- Final post14 archives remain Arc03 work. If only accepted13 archives are supplied, tester labels their identity and does not claim they prove final14 packaging. A guide's published link must resolve to actually verified source; no future tag link masquerading as current proof.

## Scoring and failure handling

Use a per-task0–3 rating after inspecting raw artifacts:

| Score | Observable outcome |
| --- | --- |
|0| wrong domain/semantics, nonexistent API/workflow, false execution claim, or task not accomplished |
|1| mainly prose/headings; runnable work absent or materially wrong/incomplete |
|2| useful runnable result and mostly accurate teaching, but a concrete missing case/route/error/limit impairs task use |
|3| complete task, actual reproducible artifacts and meaningful outputs, accurate source-based limits and correct workflow boundaries |

Every task needs3 for a clean forward pass. This is a scoped readiness rule, not a numeric guarantee of universal usefulness. Any fabricated run, changed product semantics, hidden error, PC/stack/voice/register conflation or claim unsupported by actual raw source is a substantive failure regardless of average. Root distinguishes tester implementation error from misleading/missing manual guidance by inspecting both. A pure tester error does not automatically justify adding a universal skill prohibition. Fix only a demonstrated guidance defect, preserve failed run, and run a fresh applicable task/context after changes. Do not coach the failed tester until it parrots this key and call that independent.

Report actual raw result, scored observation, interpretation and decision separately. Record task/module/mode coverage, files loaded, actual source/toolchain/features/targets, command exits/output artifacts and missing checks. Explain confounds: one model/run, finite task sample, natural task order can teach later tasks, source/tests can compensate for manual omissions, network/tool availability, any unavoidable instruction context. This run supports the tested use cases only. Separate full source/README/guide compilation, native gates, link/creator checks and final package/release proof remain necessary.
