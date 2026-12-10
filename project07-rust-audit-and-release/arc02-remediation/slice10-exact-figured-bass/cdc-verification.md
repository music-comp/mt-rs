# Slice10 independent verification

## C1 — changes required, 2026-12-10 UTC

Reviewer: `/root/cdc`, selected OpenAI gpt-6.1-sol/high, independent of CC10. Assignment: initial `cc-prompt.md` SHA256 `6fa65470007ee2a06020810bb77ceceefbc5af35dfa56f157a0c5e5109887393`, issued at planning `09266703ef33ee2dac23696cc920ba9187d4ab4d`; stopped review transfer published `cf1e17ebd05b24a1cbb1c9354330da508e08f2e7`. No numbered refinement has been issued. Root retains all Source/Git/integration authority.

**Verdict: changes required.** The complete four-path source/test/doc review confirms an original phase-contract mismatch, narrow public error/documentation defects and missing prescribed public proof. Existing focused behavior is independently green in both profiles; that does not establish the omitted obligations. All nine rows remain open pending the corrected complete gate. This is a failed C1 review, not source acceptance or higher-scale closure.

### Exact inputs and actual review scope

Source HEAD `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, branch `release/0.7.x`;166-input C1 tree `f0f7faf1faf147afa5bb70f3a890c77dfb4c263e9153a477fac5884c6a3ecbe9`, patch `5b19044b651179b0d4bb9e82046ac840decf3d1aa726995b13f4c14025227ae3`, ignored lock `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, empty index and exactly four allowed modified paths. Every166 keyed byte/hash tuple matched Root's pin; all91 frozen review inputs matched before review. No Source mutation occurred.

Own static intake's complete initial216-line prompt,105-line plan, nine criteria/freeze,145-line design and18 full fixture records remain applicable by exact input hashes. Full current owner367 and integration1088 lines, complete README/coverage deltas, current close47/log58/ledger15, Root preliminary/assignment/incident and relevant protected Note/Pitch/Scale/Interval bodies were inspected. The whole owner is simple finite arithmetic: nine compatible Scale patterns, wide defaults and final-only range checks, full staff octave, signed helper sound and numeric output order are consistent with the adopted contract. This is not a full semantic reread of166 files. Recent own consequential Rust API/error/type/feature/doc and review/testing/WV/closure/retrospective bodies were actually loaded; older complete framework/posture/anti/core loads remain historical, not a new whole-corpus certification. No arbitrary unread-guidance diagnosis of CC10 is inferred.

Independent current query searched the complete explicit150 Rust/Markdown inputs:68 full rows/7 paths, separately reconstructed in Python with exact complete-row equality/no duplicates, and exact equality with Root's separately attributed current result. All rows and complete true caller bodies were read/classified. No extra production caller appears in this lexical projection; it is not a compiler call graph. All162 other inputs equal accepted09; outside the two allowed coverage function bodies is exact. Reversing only the inserted numeric README section restores the complete accepted09 README; all16 original raw fence blocks survive exactly, plus one new example. Both archived consumer README inputs equal Source. See `artifacts/cdc-review-iteration-1/source-query-scope.json` and `query.stdout`.

### Blocking findings and bounded correction

**R1 — complete validation must precede expansion (S01/S08).** `crates/mt/src/figured_bass/mod.rs:151–175` validates one list and then calls `resolve_figures(list)` at174 before validating later lists. That helper allocates and sorts/expands. Initial Binding API says “Complete all lists before expanding/physically realizing any position”; recipe3/4 separate those phases. Current physical Note creation correctly waits, so this is a direct prescribed phase mismatch, not an observed wrong Note or public error-precedence result. Perform one validation-only pass over all lists, preserving per-list range-before-duplicates and list order, then resolve/realize only after that pass succeeds. No public hook, instrumentation test, new algorithm or error family is needed; direct phase inspection plus existing/new public precedence checks are proportionate.

**R2 — exact public failure teaching (S06/S07).** The error enum/function docs at owner34–115 never explain that bass/figure indices are zero-based and `figure_index` refers to the original unsorted request, whereas physical errors identify the resolved numeric interval, including an implied tone. Initial recipe2 explicitly requires those origins. `realize` places Errors before Examples, violating the assigned DC-04 MUST order. The two range Display messages at58/66 state only “resolves to accidental128” or “resolves to octave256”, omitting what failed; the original message contract requires fields/values **and failure**. Add the precise index/interval coordinate clauses, put Examples before Errors, and say the final accidental/written octave is outside its representable range, retaining payloads. Update only corresponding literal Display assertions. No blanket missing-docs campaign, new restriction on symbolic/MIDI values, DTO privatization or source-chain invention follows.

**R3 — complete the original public proof, not count-only coverage (S01/S02/S03/S06/S08).** Whole integration inspection found these exact omissions:

- The shorthand permutation family389–498 executes42 zero-delta permutations. The opposing G3 `[6 delta+1,4 delta−1]` case562–568 runs once. Exercise the promised altered-permutation control in both orders with exact `[Cb4,E#4]`/sounds `[59,65]`, preserving all42 existing zero-delta cases and all old assertions. Other expanded forms/delta fixtures remain meaningful.
- Unsupported modes693–705 are checked on both-empty and raw-zero requests; add the specified otherwise-valid nonempty request (e.g C4 with figure3/delta0) for all five, retaining raw-zero precedence checks. This prevents a rejection test depending on an unrelated raw fault.
- Add the exact raw-zero witness at bass1/figure2 (e.g earlier physically invalid C4/figure1, then `[2,4,0]`) and a later duplicate list beating that earlier physical failure (e.g `[3 delta0,3 delta1]` at bass1). Existing `[3,3,0]`, earlier-duplicate/later-zero and later-zero/earlier-physical cases at715–760 remain intact. These are the expressly prescribed original coordinates/phase categories.
- Ordinary Figure at1025–1028 is deserialized but never serialized/round-tripped. Assert its exact `{"interval":3,"accidental":1}` serialization and roundtrip, preserving primitive width/zero/duplicate boundary tests. The external ordinary Realization already roundtrips exact literal keys at1070–1076 and remains editable/passive; an additional generated-result roundtrip is useful integration strengthening, **not an independently explicit missing literal or a blocker added here**. The real failing boxed `?` path1002–1011 and downcast already exist and pass; do not prescribe a repair for their absence.

These findings do not expand the four-path allowance or create another audit finding. Root owns the preserved numbered correction assignment. The current candidate's initial intent remains usable; correction should retain every meaningful existing assertion and historical attempt.

### Actual independent execution and evidence strength

On C1, from the explicit Source cwd with invocation-only `CARGO_TARGET_DIR=/private/tmp/mt-rs-cdc10-target` and `CARGO_NET_OFFLINE=true`, I ran exactly:

```text
cargo test -p music-comp-mt --all-features --locked figured_bass
cargo test -p music-comp-mt --all-features --locked --release figured_bass
```

Both exited0, selecting2 unit/helper +2 coverage +20 public tests each, zero failed/ignored. Raw stdout/stderr, actual argv/cwd/env/UTC/exits are in `native-results.json` and unique `focused-*` streams. Execution window07:51:11.702083–07:51:29.630515 UTC. This freshly reproduces the existing18 complete literals,63-mode notes, custom/compound/numeric order, strict sound, extreme key/range/B255 controls and actual existing error/passive tests at their true scope. It does not invent missing proof, establish the expansion phase or execute doctests/global gates.

The other nine original native commands—workspace, four isolated TEST/doctest states, release CLI, lint, docs and coverage—and independent whole17-fence consumers were deliberately **not run** once R1/R2/R3 blocked acceptance, as authorized by the review assignment. No gate is waived. Any accepting candidate still needs the complete original11 commands plus all actual final README bodies and newly affected public controls. There is no independent C1 global native/coverage/README result to retain. The two focused runs remain dated C1 evidence only; a future reviewer must assess WV05 applicability and every binding fresh gate rather than relabeling them as corrected-candidate proof.

All63 doer inventory tuples were checked. Independent parsing of existing raw doer logs gives workspace101+86+748+35+11+52=1033; isolated961/967/981/987; focused2+2+20 and CLI11. Named coverage columns are REGIONS10487−380=10107/96.38%, FUNCTIONS721−25=696/96.53%, **LINES6676−235=6441/96.48%**, BRANCHES0 unmeasured. Recalculated Lines96.4799281% agrees within0.0051 points and exceeds90. Those are independently inspected **doer streams**, not my execution or independent proof of historical exit/current-run applicability. Both saved consumer manifests use own `[workspace]`, correct Source path/default versus combined features, and current17/17 logs; I did not execute them.

### Incident, chronology and record qualifications

The complete close/log honestly disclose the interrupted final CC query, two wrong-MAIN-cwd lock-generation invocations and an overwritten initial default-consumer missing-lock failure. Root restored only MAIN's preserved34d575 lock bytes and checked its unrelated docs/HEAD; exact original mtime and per-command historical times remain unknown. I inspected Root's incident record and retained byte sets, not MAIN live state. Source's unchanged bd95283 lock never established MAIN preservation. Do not reconstruct the unavailable raw failure or call “All prior failures remain” literally complete: its specific paragraph qualifies that broad sentence. Existing nested-workspace and two lint failures are preserved and were read.

Root's current query supplies current static evidence under Root attribution; my independent query confirms it. It is not retroactive completion of CC's interrupted personal command. After correction, refresh the actual final projection/classifications after the last edit/fmt and preserve present inputs/failures. Current close's claim “required validation order” is qualified by R1; its proposed statuses are not independent acceptance.

My first Source guard checker failed an assertion because its generic `.strip()` removed porcelain's first leading status space before path slicing. Raw status,166 files/lock/HEAD/index and91 frozen files were exact; the corrected raw-preserving comparison passed. This reviewer checker error and recovery are recorded in `source-before.json`, not misreported as Source drift. An optional final `ps` process snapshot was denied by the sandbox (PermissionError, operation not permitted); no global process-absence claim follows. Both owned serial subprocess calls returned and no reviewer native session remains active; Root/CC stop attribution remains separate.

### All-nine walk and silent-drop disposition

| Row | Current independent disposition | Actual evidence / unresolved original duty |
| --- | --- | --- |
| S01 | open, changes required | Length/mode/per-list/public physical precedence tests pass both profiles; R1 phase ordering and R3 exact missing raw/duplicate controls remain. |
| S02 | open, proof incomplete | Complete-set source and42 zero permutations/custom/compound values pass; add R3 altered-permutation proof. |
| S03 | open, proof incomplete | Actual closed Scale path/default-only checks and63 notes pass; add valid nonempty unsupported-mode controls. |
| S04 | open pending full candidate gate | All18 ordered exact literals plus G3/7, ties/reversals/strict sound pass both profiles; no additional numeric/spelling defect found. |
| S05 | open pending full candidate gate | Full staff/range source inspection and B255/128/−129/256/292/final-only/first-numeric tests pass both profiles; no added arithmetic defect found. |
| S06 | open, changes required | All10 callers preserved/migrated; real typed sourceNone/boxed/error/passive tests pass at actual scope; R2 range failure text and R3 Figure serialization remain. |
| S07 | open, changes required | Useful narrow README/new6/4 example preserved and exact old16 fences; R2 coordinates/DC04 order and fresh independent README execution remain. |
| S08 | open, incomplete independent gate | Four-path/162 preservation and current150/68 query confirmed;2 focused commands reproduced; nine broad gates/whole README unrun, corrective final evidence pending. |
| S09 | open | Failed independent review now preserved. Successful close/mandatory retrospective/accepted bubble-up and dated parent reconciliation remain future duties. |

All nine original first-five cells are retained verbatim. No implicit deferral/no-op, criterion waiver or A06 closure occurs. A06, later11–14, A10/Arc03/package/release and Operator gates remain open with their existing owners. No parent acceptance update is warranted by this failed candidate.

### Failed-review observations and parent accounting

The decisive distinction is that a phase-order contract cannot be proved by final error/output tests alone: existing public results are green while expansion starts too early. Literal review before broad execution avoided unnecessary coverage work. Current corrected B255 arithmetic and full exact Note assertions worked well. The doer cwd incident and my porcelain parser error both show why each boundary needs its own actual path/representation guard; neither implies a new runtime theory defect or an inferred unread chapter. Preserve the missing-log limit and fix future execution discipline rather than recreate history. These failed-review observations remain here; the mandatory successful-close retrospective will assess the eventual complete history.

Current evidence inventory/Source-after freeze will bind this record, ledger and own review artifacts. No Source edit/formatter/Git mutation/integration/remote/publication occurred. All own native processes completed; custody returns explicitly to Root with the stopped frozen handback, not by this prospective paragraph alone.


## C2 independent accepting gate — 2026-12-10 UTC

**Verdict: accepted for bounded Slice10/A06 implementation.** This appends to the complete failed C1 record above; it does not backdate that attempt. Reviewer: `/root/cdc`, selected OpenAI gpt-6.1-sol/high, distinct from CC10 and Root. Initial contract and nine first-five fields remain unchanged. Refinement01 (prompt SHA256 `4cccc4d1627b7e9d51c41c3c8da2b881c40ad05281a832e7cabed07b2f5aa5ff`, issued at planning `e238aadffeb4e3555cb5783f68006e0663e3c824`) used one of five refinements. Current full review transfer/freeze is planning `a2feb61`.

Exact C2: baseline `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, 166-input tree `d004275c43d3750fd818deaa9103d566b81d183de06372db795fc3c98404cdbd`, patch `4e9b6122531128516619009730508d9f73a1232cab83ea6c812cac2cbcfd5772`, lock `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. Index remains empty. Only the allowed figured owner/integration differ from C1; the other 164 inputs, including README/coverage, are exact. Four paths differ from accepted09. Source edits and Git mutations were not performed by this reviewer; Root integration is pending.

### Source, original defects and evidence strength

The complete C1 four-path candidate, complete current two-file delta and affected owning bodies were reviewed; full current README was recovered through line796. Source, input, stream and scope checks are in [review-checks.json](artifacts/cdc-review-iteration-2/review-checks.json). The 158 frozen inputs were exact before authorized closing-record evolution; all 45 doer stopped-inventory tuples were checked. Reliable own prior topical guidance loads were retained. Consequential unavailable foundational material was actually recovered before final judgment, including complete CF/Rust entrypoints, anti-pattern/core chapters, three posture guides and PM README; clipped spans were reread. This is no retroactive claim about CC's original reading or a whole-repository semantic re-audit.

R1 is repaired: `realize` lines154–178 validates every borrowed list before key defaults and the resolution loop at182. Each list retains raw-range-before-duplicate order; list order remains bass-index order. No expansion, sorting or physical-note work occurs in that validation loop. New mixed-list tests distinguish global preflight from early physical work and preserve both inputs. R2 is repaired: attached public docs distinguish zero-based original request positions from resolved numeric intervals, including implied tones; the example precedes Errors, and range messages identify representability failures. No error variant, payload, source behavior or new global key restriction is introduced.

R3 is repaired with literal public observations: both altered G3 orders yield Cb4/E#4 and sounds59/65; all five unsupported modes reject valid nonempty requests; later raw0 uses bass1/figure2; later duplicate uses bass1/figure1 and wins over earlier physical failure, with unchanged inputs; Figure's exact ordinary JSON roundtrip is now explicit. The existing 18 complete literal records, all shorthand permutations, nine-mode63-note controls, custom/compound/strict-above/reversal/tie/extreme/final-only tests, exact seven error variants, actual failing boxed `?`/downcast and passive Realization wire/editability tests remain. Old meaningful assertions and all protected core/OTH/CLI/parser/harmonization/dependency bodies are preserved.

### Fresh native and public proof

All commands below ran on these exact C2 bytes, serially in Source with absolute target `/private/tmp/mt-rs-cdc10-target`; offline was invocation-local. Actual argv, UTC intervals, cwd, target, tools, raw stdout/stderr, real exits and hashes are preserved in [native-results.json](artifacts/cdc-review-iteration-2/native-results.json), [native-tools.json](artifacts/cdc-review-iteration-2/native-tools.json) and [result-summary.json](artifacts/cdc-review-iteration-2/result-summary.json). No C1 runtime/coverage/README result substitutes for this gate. Every test family below has zero failures and zero ignored.

| Fresh command family | Actual result |
| --- | --- |
| Workspace all-features locked TEST | exit0; 101 library +86 coverage +748 integration +35 CLI unit +11 CLI integration +52 doctests =1033 |
| Isolated library no-default locked TEST | exit0; 93+86+730+52 =961 |
| Isolated library MIDI-only locked TEST | exit0; 98+86+731+52 =967 |
| Isolated library serde-only locked TEST | exit0; 96+86+747+52 =981 |
| Isolated library both-features locked TEST | exit0; 101+86+748+52 =987 |
| All-feature focused figured_bass debug | exit0; 2 private helpers +2 coverage +20 public cases |
| All-feature focused figured_bass release | exit0; 2 private helpers +2 coverage +20 public cases |
| Optimized CLI integration | exit0; 11 cases |
| `make lint` | exit0, real format/Clippy checks |
| `make docs` | exit0, warning-denying documentation build |
| Direct workspace all-feature llvm-cov `--fail-under-lines 90` | exit0; actual LINE floor passes |

Coverage header/TOTAL gives **LINES6675−235=6440 covered, 96.4794007491% →96.48%**; REGIONS10482−380=10102,96.37%; FUNCTIONS721−25=696,96.53%. Calculated percentages agree with printed rounding. BRANCH0/0 is unmeasured, not 100%. Coverage finished naturally at08:53:36.917123UTC. Doctests have separate actual52-case execution; coverage's test population is not silently called the workspace doctest total.

Both fresh external standalone consumers used their own `[workspace]`, actual cwd, absolute manifest, own offline-generated lock and the actual Source dependency. Complete current README SHA256 `8024daf0173760813c8b930ec4151218ea9ed774f62f79ab46b1aaf85058909f` is36672bytes/796lines. **All17 full Rust-class bodies passed under actual defaults and under MIDI+serde**, each15 runnable+2 compile_fail. The original16 raw fences remain exact plus the new useful6/4 example. Positive getters execute; separate exact privacy examples reject Chord.root and Scale.intervals with **E0616**, rather than an incidental compile failure. [consumer-results.json](artifacts/cdc-review-iteration-2/consumer-results.json) and archived complete package inputs/raw streams preserve all six commands, including two expected101 exits. No consumer Cargo command ran in MAIN and no MAIN lock was written by this reviewer.

The final query explicitly uses all150 Rust/Markdown inputs from the166 pin: **70 full rows/7 paths**. Real rg, separate Python reconstruction and current doer rows agree exactly, without missing/extra/duplicate rows or read errors. All70 rows and all150 hit/no-hit classifications were read/accounted in [source-query.json](artifacts/cdc-review-iteration-2/source-query.json). This is lexical caller evidence, not a compiler call graph. All ten actual caller migrations and their Result handling remain accounted.

### Complete nine-row walk and silent-drop check

| Original row | Independent current disposition |
| --- | --- |
| S01 | done — direct complete-input phase inspection and both-profile exact precedence/index/unchanged-input controls |
| S02 | done — complete-list shorthand/permutation/custom/compound literals, explicit deltas and numeric order |
| S03 | done — nine actual Scale-derived letter defaults, all63 notes and five unsupported-mode controls, no physical Scale fallback |
| S04 | done — all18 full fixtures, chosen spelling/written octave, strict-above bass, equal/reversed upper sound ordering and exact bass preservation |
| S05 | done — i32 final arithmetic, exact accidental-before-octave-before-sound payload/order, first numeric/position and canceled/unused default controls |
| S06 | done — exact seven non-exhaustive scalar errors, Display/sourceNone/Send+Sync/real `?` and downcast, passive Figure/Realization wire and all caller preservation |
| S07 | done — attached truthful coordinates/#Errors/DC04 example order and both external17-body README configurations, intended privacy failures |
| S08 | done — four-path scope, current full queries/classifications, complete fresh11 native commands and actual nonzero focused populations with direct90 LINE proof |
| S09 | done — distinct current independent gate, mandatory [retrospective](cdc-retrospective.md), exact original first-five guards, dated parent reconciliation and final inventory/handback |

No original row, literal domain, error precedence, passive-wire obligation, feature/profile state, README directive or preservation duty is dropped. Final source/freeze/criteria checks and the frozen evidence inventory are in this review home's `source-after.json` and `review-inventory.json`. Remaining limitations are historical: C1's overwritten initial default-consumer failure output is unavailable and is not recreated; wrong-cwd MAIN lock commands and Root's restoration remain attributed; the reviewer's original C1 porcelain-parser correction remains disclosed. Current C2 fresh streams prove current success, not unknown historical attempts. Root's source/readback checks and doer runs remain separately attributed.

### Three-part bubble-up to Arc02

**Completed:** bounded Slice10/A06/RUST-009 exact numeric realization is independently accepted at d004275c with all nine rows, fresh native/public proof and mandatory retrospective. C1 remains changes-required at its original identity; one formal refinement produced this C2 acceptance. Eleven capabilities are now independently accepted; ten are integrated through99414b6 and this accepted overlay awaits Root integration.

**Problems and resolution:** the original validation phase, coordinate/docs and prescribed-regression omissions are repaired and independently exercised. Green counts alone did not establish the original contract. Missing historical raw output and the MAIN incident are preserved as limits, not repaired by fictional replay. Current all166 product/lock guards and all original ledger first-five fields remain exact.

**Remaining:** Root must integrate/read back this accepted overlay before dependent11 promotion. Counterpoint11, CLI/examples12, package13, full field-manual14, A10/fresh complete finding composition, full003/higher-scale review, Arc03/both package releases/current CI and explicit Operator acceptance stay open. All16 findings/15 capabilities remain owned; this child gate grants no publication or whole-project acceptance.
