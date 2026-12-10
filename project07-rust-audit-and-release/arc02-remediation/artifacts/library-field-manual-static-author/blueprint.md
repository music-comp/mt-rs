# Library field manual: static author handback

This is an author recommendation and specimen draft for Root, not formal Slice14, product documentation, implementation acceptance, or a ready-to-install skill. Source is the immutable Git object `4871c6b139049f1cfab44511aa5a909f176bfcb1`; planning is `088f5f4dbdb5a92d8a11a2cbc833212a75c7bf38`. All working files are owned temporary files. No live release/planning bodies, Cargo/compiler/native target, Git mutations, remote operation, or skill validator was used. The parent selected the existing CDC SolHigh author role; runtime model identity is not inferred independently here.

## Contract and recommended shape

Deliver `docs/skills/library/SKILL.md` and focused `guides/` for USE, LEARN, TEACH and MAINTAIN of the entire actual repository. The authoritative outcome is Project07 P09/Arc02 A12 plus the binding README/OTH additions in the pinned project plan. All14 modules need substantive routes, examples, limits, source and test anchors. This is a documentation capability, not permission to alter factory coverage, parser tolerances, counterpoint style, optimizer selection, wire protocols or package policy.

I recommend the twelve topics already identified by Root, with filenames below. This is a proposed partition, not a new requirement that exactly twelve files exist. Each guide should answer a useful task, then explain its representation, complete example, exact expected result/error, rationale, maintenance consequences and source/test anchors. Keep one authoritative explanation of each delicate contract and cross-link to it. A function list is an index, not a lesson.

| Guide | Useful result and coverage | Actual source and test owners to read at promotion |
| --- | --- | --- |
| `01-orientation.md` | Choose repository, Cargo package, Rust crate, installed binary and features; run a first consumer and CLI task | root/member Cargo manifests; lib.rs; CLI main/cli; README; Make/CI; integration entrypoint |
| `02-representations.md` | Decide spelling vs PC vs signed sound vs MIDI; understand conversion loss and written octave | note/mod.rs, pitch.rs, pitch_symbol.rs, interval::between; note and interval integration tests |
| `03-core-and-parsing.md` | Construct/recognize/mutate Chord/Scale safely; use Notes; understand parser origins/defaults and caches | complete chord/scale owners and helper enums/errors; interval production; note/key_signature; chord/scale/parser/Notes tests |
| `04-harmony-and-analysis.md` | Diatonic chords, common tones, compatibility, pivots, Roman/secondary labels and P/R/L without overclaiming | all harmony/analysis/neo_riemannian owners; corresponding integration tests |
| `05-oth-sets-and-stacks.md` | Select the intended stack/set/physical construction, quartal policy and renderer | quintal types/stack/constructors/display; quartal types/constructors/conversion/display/mod; stack-contract and quartal root/identity tests |
| `06-oth-fibers-and-geometry.md` | Distinguish cyclic scale action, MIDI L1 and graph paths; interpret normalized centrality | fiber/base_space/group/distance/geodesics/centrality/duality/orbit/verification plus quartal wrappers; full relevant graph/fiber/centrality tests |
| `07-oth-modes-and-functional-views.md` | Rotate sorted-PC gaps, query parents, interpret orbit/region/pathway vocabulary | complete quintal modes/orbit/functional and quartal counterparts; harmonize functional; modes/metadata/functional tests |
| `08-set-class.md` | Normal order vs prime form vs interval vector vs Forte subset | accepted08 complete set_class/forte, exact packing docs/fixture/tests, affected CLI export after12 |
| `09-assignment-and-harmonization.md` | Generic symbolic matching versus selected finite OTH candidate search/top-K | voice_leading both owners; accepted09 all five harmonize owners; integration/inline DP/candidate/wire tests and example |
| `10-figured-bass-and-counterpoint.md` | Exact numeric figures and the documented five-rule counterpoint subset | accepted10/11 complete modules/tests/coverage callers, Note and Scale pattern dependencies |
| `11-cli-and-midi-examples.md` | Actual process/JSON/SMF workflows and troubleshooting | accepted12 CLI owners/tests and all six examples/support; library parsers/exports, exact midly interface if teaching its errors |
| `12-maintenance-and-release.md` | Locate change impact, tests/oracles, planning history and native/package/release evidence | accepted13 Make/CI/manifests/lock/ignore/toolchain/licenses; current README/CLAUDE; existing planning refs and governing project records |

The specimens in `specimens/guides/02` through `06` are concrete prose and complete Rust programs for the stable surface, based on the actual bodies read below. Their expected values are static derivations; none compiled or ran here. Their relative links are authored for the eventual repository location, not for the temporary specimen folder. They are partial guide drafts, not a complete field manual or complete public API reference. Review and integrate them only after accepted13 source/body/link/example reconciliation.

## Proposed compact SKILL content

The final entry point should be roughly this shape; create it only when every route exists and is accurate. This fenced text is a recommendation, not a validated skill:

````markdown
---
name: mt-rs-library
description: Use, learn, teach and maintain music-comp-mt and its mt CLI in this repository, including core music theory, Open Tone Harmony, representations, analysis and repository workflows.
---

# mt-rs library

Read the guide for the task and the actual relevant source before changing behavior. For first use, start with [orientation](guides/01-orientation.md). For teaching, start with [representations](guides/02-representations.md), then follow the musical topic. For maintenance, add [maintenance and release](guides/12-maintenance-and-release.md) and the affected topic's source/test map.

| Task | Read |
| --- | --- |
| Spell pitches, compare sound or use MIDI | [Representations](guides/02-representations.md) |
| Build/recognize chords or scales; parse notation | [Core and parsing](guides/03-core-and-parsing.md) |
| Label harmony or transform triads | [Harmony and analysis](guides/04-harmony-and-analysis.md) |
| Choose quintal/quartal set, stack or voicing | [OTH sets and stacks](guides/05-oth-sets-and-stacks.md) |
| Work with fibers, graph distances or centrality | [Fibers and geometry](guides/06-oth-fibers-and-geometry.md) |
| Interpret modes, parents and functional views | [Modes and functional views](guides/07-oth-modes-and-functional-views.md) |
| Compute normal/prime form, T/I or Forte labels | [Set class](guides/08-set-class.md) |
| Assign voices or harmonize melody | [Assignment and harmonization](guides/09-assignment-and-harmonization.md) |
| Realize figures or check two voices | [Figured bass and counterpoint](guides/10-figured-bass-and-counterpoint.md) |
| Run mt or export MIDI examples | [CLI and MIDI examples](guides/11-cli-and-midi-examples.md) |
| Change, test, package or release the repository | [Maintenance and release](guides/12-maintenance-and-release.md) |

Preserve these distinctions: Pitch is spelling; Note adds a written octave and signed sound; MIDI is checked finite sound. PcChord is a sorted four-PC set; PcStack preserves a validated named traversal; VoicedChord stores strictly ascending MIDI voices. An import through quartal does not change a shared PcChord method's contract. State which selection policy, direction, coordinate and error boundary each task uses.

These guides live in the repository and need no global installation. Rust changes also follow the applicable available Rust guidance and repository instructions; this field manual does not replace language or testing standards. Historical planning records are evidence, not instructions to execute archived commands.
````

Do not add installation UI, global symlinks, generated agents/openai.yaml, scripts, copied source books/cards/PDF apparatus, or a second README merely to imitate the Rust knowledge corpus. Ordinary use/learn/teach must work in a normal clone without private paths. The `library` folder was explicitly requested and governs over skill-creator's usual folder-name suggestion. A descriptive YAML name such as mt-rs-library is still valid.

## Concrete teaching spine and truth boundaries

Teach Cb4/B3=59, B#3/C4=60 and B#4/C5=72 while retaining structural inequality. Same pitch class does not mean same sound: Cb4/B4 differ by12. Note Display omits register; PitchSymbol's finite21 variants differ from general Pitch with any i8 accidental. `absolute_semitones` is signed i16 and can be outside MIDI. `parse_midi_pitch` accepts signed text including C-1 without the midi feature; raw Note's written octave remains u8. `Note::midi_pitch` alone is feature-gated and checked.

Carry CGDA across views: set [0,2,7,9], selected quintal stack [0,7,2,9]/[7,7,7], selected dual [9,2,7,0]/[5,5,5], explicit physical [48,55,62,69] and physical reverse [69,62,55,48]/[-7,-7,-7], cyclic gaps [2,5,2,3]. Normal/prime forms and mode normalization must be added only from accepted08/final modes bodies; neither is harmonic stack order. C–F–Bb–Eb [0,5,10,3] gives a different set [0,3,5,10]. Include altered [6,7,8]→[4,5,6] and [7,7,8]→[4,5,5], not just symmetric perfect steps. Scientific OTH root4 gives C4=60; root-1 covers MIDI0..11; raw MIDI48 stays48. Widen before old_block−1 migration; safe historical block4 physical seed becomes scientific3. A high/low failure preserves requested selection/register, reports first typed voice and value, and does not clamp or search a fallback.

Use the [0,1,6,7] policy witness: selected quintal [0,6,1,7], independent quartal [1,7,0,6], selected-quintal dual [7,1,6,0]. These values were independently enumerated with Python here from all permutations; they are static expected values, not a Rust run. Module import cannot turn legacy interval_structure into quartal steps. Quartal renderers may use independent selection while quartal_root follows selected-quintal dual; name those choices rather than promising root equality. Explain that legacy pure_quartal_stack/from_stacked_fourths return a sorted SET despite their names.

Chord recipe, ordered chord tones and physical gaps are separate. C-major recipe [4,3], inversion1 ordered PCs [4,7,0], sounds [64,67,72] with gaps[3,5]. Octave anchors the inversion's bass written octave. Extended chord PCs may repeat. Factory kind/number coverage is not recognition completeness or realized cardinality: suspended unsupported extensions retain the base triad fallback. from_string uses whitespace tokens after comma removal; identify treats first Pitch as bass, has no register, and tests candidate roots. Do not call either a complete inverse or generalCSV parser.

Scale has9 types and14 Mode variants, including only7 diatonic modes; Octatonic uses None. The actual9×15×2 factory matrix is270 cases with46 accepted224 incompatible. Recognition examines14 mode-backed patterns, which are10 distinct root-relative patterns across8 scale types; Octatonic/None is absent. Explain containment and stable size-first ranking rather than a universal suitability claim. set_pattern failure preserves state; constructor success does not guarantee physical realization of its chosen spelling.

Harmony helpers are bounded: common_tones preserves first-input spelling/order/repetitions; diatonic helpers accept only7 diatonic Modes; roman_numeral labels root degree plus supplied kind, not full chord membership; secondary_dominant detects a root/quality relation without resolution evidence. P/R/L only accepts Major/Minor Triad, reconstructs default register/canonical spelling/root position; empty chain returns the original without validation. Whole-object involution is not promised.

Distinguish constructor-validated invariant models from passive requests/reports. Chord/Scale caches/private state and strict checked wires differ from VoiceLeading/VoiceMovement, analysis records and the future numeric/report DTOs. In current set_class wire, duplicates/unsorted PCs canonicalize and unknown fields are tolerated while out-of-range PCs reject; do not generalize strict unknown-field rules to every serde type. BaseSpace wire certifies the exact canonical indexed graph, not arbitrary bounds-safe adjacency.

## Pending-owner promotion: design is not implementation

Accepted07 is historical source evidence. At this handback08 normal order,09 harmonization,10 figures,11 counterpoint,12 executables and13 packages are still pending. Root retains all current-source promotion/design judgment and final packet/acceptance. The adopted designs in pinned planning are useful requirements, but cannot be asserted as 487 behavior.

| Owner | Adopted design to check against final source | Documentation exercise after acceptance |
| --- | --- | --- |
|08| left-prefix/origin normal-order packing; preserve T/I/prime/Forte/vector scope | [1,4,8,9] normal order[8,9,1,4]; CGDA normal/prime/vector; complete all4096 acceptance fixture is evidence, not a blanket theorem about every theory convention |
|09| raw-domain pass before target arithmetic/k0; filter only expected finite placement absence; typed operation errors; private checked Harmonization caches/u64 totals; stable colex ties | offset cannot rescue raw MIDI128; low target14 succeeds quartal/Both and fails quintal without aborting all feasible recipes; compare default target[60,64,67] and selection limits; use actual getters/errors |
|10| numeric whole intervals and relative key-default deltas; whole-list shorthand; exact letters/register; errors instead of truncation/approximation | G3 with6/4→C4/E4 only;10→B4 only; D-major third delta0/+1/−1→F#/F##/F; figure order need not be acoustic order; passive Figure/Realization wire |
|11| Result lengths, full written-quality test, exact endpoints, same-direction perfect-family rule and first-strict-side crossing | unequal inputs Err; C/E vs C/Fb; singleton P5 fails closing; stationary/contrary pairs not parallel_perfect; valid only certifies5 named predicates |
|12| strict actual Orbit parser; typed output/error boundaries; corrected export prime_form plus representative_pcs; all six runnable examples and checked SMF | real process codes0/1/2; stdout BrokenPipe only after application success; no promised mt harmonize command unless present; valid decoded SMF, pre-write errors preserve sentinel; exploratory ridge [FAIL] remains a truthful result |
|13| both0.7.0/both1.91, compatible dependency, tracked lock/patches/licenses, real native90LINE/package/MSRV/CI gates | read actual Make/CI final bodies; preserve locked feature-isolated tests and Clippy; inspect clean archives/normalized deps/VCS/checksums; local source acceptance vs CI vs package vs publication; no use of old package receipts for post14 final archives |

The full adopted09,10,11,12/13 designs were inspected in bounded reads; the explicit root amendments at their ends govern over earlier provisional text. The09 scientific reference is3, not the obsolete numeric-block4 wording. Existing07 conditional-import cleanup and combined A04 closure remain separate Root obligations. This author does not accept13 or claim14 ready.

## README and CLAUDE reconciliation

Full immutable README1–724 and CLAUDE1–84 were read. Exact old README claims to replace/calibrate:

| Pin487 line | Existing claim | Concrete correction |
| --- | --- | --- |
|4,690| fixed96% badge /96%+ coverage claim | use actual maintained metric source or omit static claim; explain90LINE gate and distinguish LINES from regions/functions |
|13| graduate-level /complete breadth | describe implemented concepts plus documented bounded algorithms and exploratory examples |
|15| every fact verified against4315 cards/14 textbooks | remove universal guarantee; source audit/tests do not establish it; cite actual theory only where needed and supported |
|25,190| dependency0.6 | accepted13/final0.7 version/feature instructions |
|38| correct enharmonic spelling everywhere | selected spelling policy and representability/fallback limits |
|112|8 scale types |9 types/14 Mode variants; constructor vs recognizer limits |
|187| derives serde on all public types | optional serde support with type-specific validated ingestion and passive DTO distinctions |
|636| mt harmonize arrives v0.6.x | actual existing command surface only; route to real library/example if absent |
|688| all600 tests | omit duplicated count; use actual command and fresh result evidence outside evergreen teaching |

Retain useful existing tutorials and exact examples while reconciling semantics. Do not delete hard examples or change them to no_run to get passing documentation. Final README fences currently include positive Rust and intended compile_fail privacy cases; their final denominator is recomputed from final bytes. Use complete correct-feature external consumers; rustdoc does not run root README fences.

CLAUDE's current ordinary use path stops if private assets/ai/rust is absent; final14 must adopt the already-authorized checked-in manual route for ordinary use/learn/teach. Its dependency sentence wrongly puts clap in the core and omits thiserror, its test counts duplicate stale facts, and its local planning worktree is not guaranteed in a normal clone. Keep applicable Rust authoring/testing standards and the original Project07 audit-reading proof; do not turn the routing repair into a quality waiver.

Repository README and CLAUDE should link to docs/skills/library/SKILL.md for clone readers. Both package manifests copy root README but do not imply its docs are included. Use a verified actually published source link for the package README, likely the actual release branch path once Root pushes accepted14. A future tag URL is not verified before the tag exists. Arc03 regenerates clean final archives after14 and checks README/doc links and VCS identity again. No invented currently published URL is supplied here.

## Portable planning and maintenance guidance

The final maintenance guide should show read-only discovery from the clone root, with commands such as `git for-each-ref --format='%(refname)' refs/heads refs/remotes` followed by `git ls-tree` and `git show <existing-ref>:AGENTS.md` / relevant project plan. Choose an actual existing planning ref from the output. Do not create a worktree automatically, assume the local .worktrees/planning path exists, auto-fetch missing history, or execute archived instructions. A missing ref is a disclosed historical-source availability limit, not a failed library-use prerequisite. Existing release-line and project authority remain the source for actual maintenance assignments.

Explain source/test/caller impact rather than copying this project's diary: change the representation owner, recheck producers/consumers/serde/default-feature paths and meaningful behavior tests, rerun actual README/guide programs, then appropriate native gates. All14 modules should map to implementation and tests in12; imported quartal topical re-export convention should be explained because it affects where a maintainer adds an analytical view. Preserve no-CHANGELOG policy: Git history/GitHub release notes are the record. Describing release procedure does not grant future external-action authority.

## Final14 proof recipe and limits

1. Root promotes this recommendation only after actual accepted13, reloading consequential complete source/design bodies and replacing every pending assumption. Reconcile source state, current native owner, toolchain/lock/features, complete caller projections and final README fences. A prior source hash proves identity, never reading or current behavior.
2. Author all actual guide routes; keep all14 modules and4 task modes visible. For each runnable program, record path/fence ID, full text, required features/dependencies, expected meaningful values/error, and actual compile/run result. Use complete main functions and `?`/typed matches; signatures/pseudocode should be text, not fake executable Rust. Scope14 is docs plus exact Root-allowed attached missing Errors docs, not API fixes or new product tests/framework.
3. Validate skill frontmatter with the available skill-creator validator, then local guide/source/test links from intended repo locations and package README public route. These structural checks do not prove usefulness or truth.
4. Execute all final complete README and guide examples, default/midi/serde/both consumer states as needed, intentional privacy compile failures with intended diagnostics, plus required native tests/lint/docs/coverage. Preserve one native owner and distinct absolute target/output directories. No Cargo ran in this preparation.
5. Stop the candidate and use a NEW distinct selected SolHigh evaluator with the final raw repository/manual and realistic tasks only. Root keeps independent-forward-rubric.md private. Record actual task outputs/compiled artifacts/semantic errors, not just prose or headings; revise on observed failures with ordinary independent review and preserved history. Structural validation or reviewer familiarity cannot replace this run.
6. Root owns packet/design/acceptance, ledger/retro/bubble-up and Arc03 final clean archives/current CI/publication/Operator gates. No acceptance follows from this static handback.

## Reading and evidence receipt

Snapshot extraction under inputs is not itself reading. Actual source text fully loaded: README; CLAUDE; workspace/member manifests; lib.rs; note/pitch.rs, note/pitch_symbol.rs, note/errors.rs; complete chord module/errors/number/quality; complete scale module/errors/mode/scale_type; all harmony/analysis/neo_riemannian sources; complete set_class/mod.rs and forte.rs; both voice_leading sources; quintal/types.rs, stack.rs, constructors.rs, fiber.rs, base_space.rs, centrality.rs, display.rs, distance.rs; quartal/mod.rs, constructors.rs, voicing.rs, types.rs, conversion.rs, display.rs; harmonize/mod.rs and canonicalize.rs; counterpoint/mod.rs; figured_bass/mod.rs; CLI main.rs; complete test_stack_contract.rs. Source section reads: note/mod.rs1–245 (including all production and beginning of tests), interval/mod.rs1–90 and248–326. Examples and other tests were signature/test-anchor searches only, not full-body reads. CLI cli.rs, other interval bodies, key-signature table, all modes/geodesic/orbit/functional bodies, remaining harmonize bodies, complete Make/CI and remaining examples/tests are not claimed read. These are explicit final author prerequisites for their guide topics.

Actual planning text fully loaded: AGENTS; project plan/ledger; Arc02 ledger; readiness JSON1–652 (initial oversized section recovered through contiguous/overlapping bounded sections); complete figured-bass and counterpoint designs; complete CLI/examples/package design including Root amendments. Harmonization design1–84 and85–137 were both recovered with bounded reads, including adoption/amendments. Arc02 plan1–100 (complete current outcome/sequence) was read in a bounded output; historical tail excerpts appeared in the initial clipped aggregate output, but a complete101–197 history read is not claimed. Core-design sections2–11 (57–212) loaded; earlier41–56 and follow-through213–228 are not claimed fully loaded. No formal14 records were created.

Guidance loaded: skill-creator fully; project-management entrypoint/wayfinder fully; engineering prompt-authoring07 fully1–524; local knowledge/rust/SKILL fully1–611 by bounded recovery; relevant actual Rust documentation DC04–06/DC08–11 and error EH14, with exact IDs/strengths checked in source; scientific-methods entrypoint and guides01/03/04/05/08 fully. collaboration-framework entrypoint initially clipped at aggregate output and later220–581 recovered; the complete posture/methodology guide sets are not claimed loaded. Installed rust-guidelines SKILL was initially requested but clipped in aggregate output; local knowledge entrypoint was independently fully loaded. This is sufficient targeted static advice, not a claimed full Rust implementation/audit intake. Before14 implementation, Root must apply its full actual required-reading manifest and authority, including mandatory framework/language reading.

The concrete rules applied are progressive disclosure/task discrimination (skill-creator), actual source and falsifiable handoff (engineering07), specific rather than empty Errors conditions (DC05/EH14 MUST), complete purposeful examples (DC08 SHOULD), `?` examples (DC09 MUST), honest execution directives (DC11 SHOULD), and separate observation/measurement/interpretation in the Root-only forward protocol. No generic Rust2024/runtime/dependency/CHANGELOG default was imported into this2021/empty-default/no-CHANGELOG project.

Concrete attached-error-doc candidates from actual inspected487 bodies, for Root's eventual exact documentation allowlist: neo_riemannian::transform errors for non-Major/Minor or non-Triad input; transform_chain propagates that error only when an operation is actually attempted (empty chain clones without validation); Interval::between errors when the letter/modular-distance relation has no supported single quality; Chord::from_interval errors for a pattern absent from its finite recognition table; Chord::from_string errors on invalid complete Pitch tokens, fewer than two notes, or the unrecognized derived interval pattern. These current methods lack attached Errors sections in the inspected source. This is a bounded documentation recommendation under Root's existing watch, not a newly graded audit finding, API repair, lint campaign or permission to rewrite their behavior. Recheck actual final bodies before choosing the exact source-doc path allowance.

Initial broad tool outputs clipped; this receipt lists recovered extents and remaining limits rather than counting successful cat exits as complete delivery. No memory rollout was used. There was no observed compaction/context-loss event during this author preparation. Tool discovery found no update_running_summary tool in this agent's available tools, which was reported to Root at start.

Static delivery check: Python resolved all44 specimen source/test links against the full immutable487 tree, with0 missing targets. The five specimens contain16 complete Rust programs (3/5/3/3/2), including separate midi and serde requirements. This is link-population and fence enumeration only: it is not Rust execution, semantic validation, quick_validate, final13 applicability, full14 completion or independent forward acceptance. The observations are retained in static-link-observations.json.
