# OTH scientific-octave amendment — approved design, not an issued assignment

Prepared for Root by the selected CDC author OpenAI GPT6.1 Sol High, 2026-12-09. This is bounded design/source inspection within the already authorized Project07 audit/remediation/release, answering the Operator's explicit new instruction to correct the discrepant OTH octave convention. No source/native/Git/index action occurred. The delivery06 parser draft remains frozen and unissued.

## Decision and sequencing recommendation

Adopt scientific-octave semantics for the two public octave-taking OTH root factories. Retain their names and change `base_octave: u8` to `base_octave: i8`; place the selected bottom pitch class at `12 * (octave + 1) + bottom_pc`, widening before addition/multiplication. Octave4 therefore places C at MIDI60 and A at69. This aligns positive octave meanings with core Note and the existing textual MIDI and harmonization melody conventions. Negative octave−1 retains the lowest MIDI block without adding negative-octave storage to core Note.

The Operator has explicitly superseded preservation of the old numeric-block convention; compatibility beyond a release-note bullet is not required. The signed-i8 parameter is a concrete CDC recommendation for Root resolution under that instruction, not a claim the Operator selected an exact Rust signature. Root has agreed the recommendation's planned placement: add stable **Slice15** after existing parser06 and before assignment07, with new arc criterion **A14**. Numeric identifiers are stable identifiers, not dependency order. The physical schedule becomes01–06,15,07–14; the original sixteen findings retain their owners, and there are fifteen deliveries. This explicit Operator amendment does not need an invented seventeenth code finding or a new project.

Keep the already prepared parser06 packet frozen for its accepted05-based issue. Its six parser production owners do not depend on these OTH factories. A new Slice15 after06 corrects octave semantics before subsequent assignment/harmonization and documentation work build on them, without renumbering every unissued historical reference. Detail/issue15 from actually accepted06, not today's proposed design. No new Operator permission gate is proposed for routine planning or implementation within the amendment.

## Source identity and limits

Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`. Root now reports independently accepted/integrated/pushed05 commit `1923fcf84f366769d9a6cc04210a3a811499d09f`, with all40 changed paths matching the previously inspected frozen tree `293e820ce546c5fa9f38b107f761b6465ac41618f0503b6e94b71c081761e5da`. This author did not perform Root's Git integration or remote readback. Read-only SHA256 comparison independently found all150 Rust/Markdown entries in Root's existing provisional population still byte-identical; that verifies this inspection's body applicability, not every165 source input or Git identity. Root retains final Git/blob/lock readback ownership.

The observed source is a design baseline, not implementation of this amendment. All example outputs and numerical arrays below are prescribed expectations or independent integer arithmetic, not Rust executions. Delivery05 remains accepted for its original bounded core contract; no scientific-octave implementation is claimed. Its historical block-convention documentation accurately described that prior state and must be superseded prospectively, not erased from historical records.

## Complete bounded impact inspection

The existing population `/tmp/mt-rs-parser-final05-provisional-queries.json` contains150 current Rust/Markdown inputs:147 Rust and three Markdown (`README.md`, `CLAUDE.md`, `assets/ai/CLAUDE-CODE-COVERAGE.md`). There is no checked-in docs Markdown tree in this population; the requested field manual is future14 work. This is a manifest-scoped complete lexical population, not a compiler call graph or a claim to reread every file body. No path exclusion was used.

Applied whole-population query values:

```text
\b(?:quintal_root|quartal_root|base_octave|melody_octave)\b|pub(?:\([^)]*\))?\s+fn\s+\w+[^\n]*(?:octave|oct)
(?:12\s*\*\s*\(?[^\n;]{0,80}octave|octave[^\n;]{0,80}(?:\*\s*12|/\s*12)|12(?:i16|i32)?\s*\*\s*i(?:16|32)::from\(base_octave)
```

The first produced84 lines/21paths and the second15 lines/8paths; all99 rows were inspected. A separate multiline public-function signature pass over source Rust found eight signatures containing an octave name, including getters: the only OTH octave-taking functions are quintal_root and quartal_root. Other hits are core Note/Chord/Scale APIs, protected by this amendment. An additional whole-README/CLAUDE octave/block/formula projection and inspection of the actual OTH fences confirmed their current absolute-MIDI arrays already use correct scientific labels; neither README currently calls these root factories. Later issue must replay the same semantic scopes against accepted06, including new files, derive fresh counts and inspect all results; do not freeze today's counts as a success condition.

Actual bodies loaded for this amendment:

- Full quintal constructors47lines and quartal constructors through220; quintal types1–200 including selection/getters/from_signed; both full OTH error owners. Public module re-export hits were checked; no wrapper taking an octave was found.
- Full quintal root constructor tests, quartal root tests, quartal constructor tests, and quartal/quintal identity tests. Existing stack-contract independent selector oracle1–130 and exact high-register test~360–385 were loaded; related direct-MIDI/source-order cases were located. A guessed test_checked_operations.rs path did not exist; actual mod.rs/files were inspected, and no claim rests on that nonexistent file.
- Full harmonize canonicalize, candidates1–EOF, harmonize public types/default/docs1–175 (recovering a truncated1–80 read), functional test helper/call bodies145–EOF, and the public first-unplayable-target test230–EOF. Core Note/parse_midi_pitch/Notes were already actually loaded in this same retained context during06 preparation; scientific formulas and text boundaries were rechecked in the current formula projection.
- Actual orbit_progression1–205, geodesic1–235, harmonize_melody1–110 and oth_ridge_verify helper1–71, representative loop185–212 and complete affected Layer8 construction/search~465–550. These include all root factory calls and every manual octave formula found by the projections. Unrelated SMF/export/analysis algorithms were not reread or assigned for redesign.
- README core-note/migration prose and complete current OTH fences314–455, actual CLAUDE guidance, and the protected test_min_l1 helper/tests. No blanket full-document or full-audit reading claim follows from query coverage. Subsequent proof-method refinement also loaded actual quintal/fiber.rs1–195 and quartal/voicing.rs1–125, sufficient for the exact independent finite-cycle preservation method below; these reads did not mutate or execute either owner.

## API, coordinate and failure contracts

Proposed signatures:

```rust
pub fn quintal_root(pc_chord: &PcChord, base_octave: i8) -> Result<VoicedChord, QuintalError>;
pub fn quartal_root(pc_chord: &PcChord, base_octave: i8) -> Result<QuartalVoicedChord, QuartalError>;
```

Recommended implementation shape, uncompiled design sketch:

```text
select the SAME existing quintal stack / derived quartal stack, or NoLegalStacking
bottom = 12_i16 * (i16::from(base_octave) + 1) + i16::from(selected_bottom_pc)
compute the SAME cumulative positive selected steps, entirely in i16
validate the SAME first out-of-0..127 physical voice, in index order
construct through existing checked from_signed / quartal wrapper
```

For quintal, change only the signature/formula plus attached docs; existing VoicedChord::from_signed already checks every signed pitch in order and narrows only after validation. For quartal, preserve its explicit ordered physical range loop and wrapper/error conversion; no cleanup is needed to combine loops. NoLegalStacking still wins before register validation. Preserve exact `MidiPitchOutOfRange { voice: usize, pitch: i16 }`, zero-based first-invalid index, concrete error family, Display/source chain and no partial chord. Do not remap to Note/MIDI parser errors. Positive legal steps mean a valid construction remains strictly ascending; no new sort or clamp is needed.

The legal whole signed-i8 input range has safe intermediates: base C coordinate ranges−1524..1536, selected bottom adds0..11, quintal three steps add at most24, so every computed value lies within−1524..1571. Quartal maxima are smaller. **Widen before `+1`**: `(base_octave + 1)` in i8 would overflow at127 in debug and wrap in release. There is no cast to u8 before physical validation and no rem_euclid/modulo reduction of absolute coordinates.

`base_octave` means the scientific octave of the **selected bottom pitch class**, not the minimum sorted PC and not a separately supplied root letter. Existing quintal selection is lexicographically first legal quintal traversal; quartal_root derives the reversed complementary traversal from that same quintal selection. It must not switch to the independently canonical quartal selector. The 13 known selection-policy differences remain unchanged.

Unaffected boundaries:

- `VoicedChord::new([u8;4])`, `QuartalVoicedChord::from_voiced`, `from_stacked_fourths_voiced(root_pitch: u8, ...)` and every raw physical MIDI input retain absolute MIDI meanings. In particular57 still means A3/MIDI57, not octave57 or a pitch class.
- PcChord/PcStack constructors, stack canonicalization/duality, sorted projection, chord scales/fiber/finite operators and their legal/range errors remain unchanged.
- Core `Note { octave: u8 }`, Chord/Scale written octaves, signed spelling carry, typed physical errors and parser policies remain unchanged. Scientific−1 is valid here and in textual MIDI; it does not make a negative written octave storable in core Note.
- HarmonizeOptions already exposes `melody_octave: i8`; canonicalize_melody uses `12*(melody_octave+1)+pc+top_voice_offset`. Keep default5 and offset−12: PCs[0,4,7] still target[60,64,67]. This amendment changes only its internal factory seed declaration/caller documentation, not melody interpretation or the later RUST-008 first-unplayable policy.

Why i8: keeping unsigned scientific octaves would remove representable constructor access to MIDI0..11, contrary to the checked full-MIDI constructor intent. A larger signed domain would require either broader errors/arithmetic or a new restricted input error to report very large absolute values truthfully; no such capability is needed. A block-alias API adds another convention the Operator did not request. i8 covers every MIDI scientific octave and truthful extreme diagnostics using existing i16 errors. Existing typed u8 caller variables will require migration; that deliberate 0.7 API change is covered by the requested release-note bullet. No trait/generic overload, dependency or feature is needed.

## Exact independent numeric oracles

For set[0,2,7,9], selected quintal order is C–G–D–A with cumulative offsets[0,7,14,21]; its derived quartal order is A–D–G–C with offsets from C of[9,14,19,24]. Independent Python integer arithmetic confirmed the following expected arrays/first-invalid pairs; no production call supplied them.

| Scientific octave | Quintal expected / first invalid | Derived quartal expected / first invalid |
| --- | --- | --- |
| −128 | voice0, pitch−1524 | voice0, pitch−1515 |
| −2 | voice0, pitch−12 | voice0, pitch−3 |
| −1 | [0,7,14,21] | [9,14,19,24] |
| 3 | [48,55,62,69] | [57,62,67,72] |
| 4 | [60,67,74,81] | [69,74,79,84] |
| 7 | [96,103,110,117] | [105,110,115,120] |
| 8 | voice3, pitch129 | voice3, pitch132 |
| 9 | voice2, pitch134 | voice0, pitch129 |
| 10 | voice0, pitch132 | voice0, pitch141 |
| 21 | voice0, pitch264 | voice0, pitch273 |
| 127 | voice0, pitch1536 | voice0, pitch1545 |

Migrate the existing exact high-register `quintal_root(chord,22)` witness to scientific21 while keeping error voice0/pitch264. Keep its adjacent direct-MIDI errors unchanged: root250→voice0/pitch250 and root120 with[5,5,5]→voice2/pitch130. Test illegal set[0,1,2,3] at both signed extremes: NoLegalStacking remains the first error. Test successful octave4 results against core Note sound at the selected bottom (C4=60, A4=69) and parse_midi_pitch("C-1")=0, without constructing a negative core Note.

Preserve old actual MIDI fixture arrays by replacing legacy block b with scientific b−1 wherever the fixture's purpose is traversal, finite MIDI behavior, geometry or caller behavior. Do not add12 to every expected array. Add **separate explicitly scientific** octave4/−1 tests and docs that use the new numbers; otherwise migrating all callers to3 could leave an unchanged factory bug undetected. Existing raw MIDI arrays are already absolute and stay byte-identical; an old invalid block above128 has no successful MIDI behavior to retain, and the deliberate parameter-type change need not recreate every formerly representable invalid u8 call.

Meaningful domain test: in existing test_stack_contract.rs reuse its independent oracle_stack (enumerates/sorts legal permutations without calling the production selector). For every existing228 legal PC set and each scientific octave−1..9, derive selected quintal cumulative MIDI using independent i32 arithmetic, derive the quartal sequence by reversing the selected PC walk and complementing reverse steps, and assert either exact array or exact first-invalid typed error. Do not call the other production constructor to derive an expected result. Add both signed extremes separately; the small11-octave meaningful MIDI domain gives5016 factory results and tests every representable MIDI block plus relevant top boundaries. For CGDA, a cheap all256 i8 sweep against its literal offsets catches wrong casts/widening in both profiles without redoing selection for every rejected extreme.

Retain the direct-absolute constructor's exact boundary controls. A focused sweep of root MIDI0..127 for from_stacked_fourths_voiced(root,[5,5,5]) expects[root,root+5,root+10,root+15] when all valid, else its first invalid indexed pitch; this detects accidental application of the new octave formula to raw MIDI. Do not multiply this into a new generic verifier product.

## Caller migration recipe: preserve actual physical behavior

| Actual owner/call | Required concrete migration | Preservation check |
| --- | --- | --- |
| src/harmonize/candidates.rs BASE_OCTAVE:u8=4, both factory calls | Make internal reference constant i8=3, rename/comment as scientific reference octave; the old safe seed at MIDI48 stays identical. Keep inversion enumeration, first match, shift_to_top, error propagation and result order. | Independent domain oracle proves both scientific3 seeds equal the original MIDI48 seeds for every228set; exact source/diff proves all other candidate/fiber/control-flow bytes unchanged, hence input equivalence for every target/scope. Run existing target60 counts76/76/152 and target14 first-error controls; do not claim fresh runtime128×3 proof. No RUST-008 repair here. |
| src/harmonize/functional.rs test-only factory calls | Change old seed4 to scientific3/comment; no production functional algorithm edit. | Existing orbit-degree/pathway fixtures and actual physical seeds remain unchanged. |
| examples/harmonize_melody.rs orbit_and_inversion | Reference calls4→3; update “reference block” messages to scientific3/MIDI48-range seed. Keep PC-cycle matching and rendered MIDI names. | Same inversion labels for literal physical fixtures and same actual example output/SMF notes. |
| examples/orbit_progression.rs place_first_chord | Reference factory calls4→3. Keep lexical root/inversion selection and translate_bottom(target absolute MIDI). | Explicit requested C3/C4/C−1 stay MIDI48/60/0; if no playable requested-register match, same error/skip policy as current caller. |
| examples/orbit_progression.rs pick_next_chord | Convert loop domain coherently as below; reference seed3 remains MIDI48. Compute target absolute bottom in wide signed arithmetic, validate/narrow and use same translate_bottom. | Same candidate set, selected PCs, bottom-pitch and PC-set tie order, finite range and costs. |
| examples/geodesic.rs resolve_endpoint | Reference calls4→3 and comments; selected endpoint pitch remains absolute parsed MIDI. | Start/end exactly match requested physical MIDI when accepted; no implicit +12. Both allow-inversions modes retain current policy. |
| examples/geodesic.rs render_geodesic | Convert loop domain and shift anchor together as below. Reference seed3 remains original MIDI48. | Same intermediate candidate tuples, ties, endpoints and costs; no entire path shift. |
| examples/oth_ridge_verify.rs pc_to_voicing and Layer8 alternate stackings | Change private octave argument/loops to scientific values with wide arithmetic in **both** manual construction sites. Old source calls4→3 and old loop3..=5→2..=4. Keep the existing local stacking/rotation policy; do not replace it with quintal_root. Correct erroneous current C4 comments/messages to actual preserved C3. | Same printed physical witness arrays and structural checks, including the already disclosed falsified research hypothesis. Do not change an oracle to make that hypothesis pass. |
| tests/quintal/test_constructors.rs;quartal/test_root_constructors.rs;quartal/test_quartal_quintal_identity.rs;quintal/test_stack_contract.rs | Migrate prior block literals to b−1 for retained fixtures; retain raw arrays. Add separate new scientific/boundary assertions. | Existing228 selection/interval/projection and finite-cycle contracts remain; new4/−1 catch unchanged conversion. |
| README/constructor rustdoc/CLAUDE | Immediate scientific factory teaching and migration note; retain existing absolute-MIDI examples and labels. | Actual external public consumers, rustdoc, whole current Rust README-fence execution; no stale old block-convention teaching survives in active factory docs. |

The two dynamic example searches currently use **block indices**, despite variable names saying octave. Their old bounds are `max(floor(bottom/12)−1,0)..=floor(top/12)+1`. Recommended scientific bounds preserving the identical blocks:

```text
low_scientific  = max(floor(bottom_midi/12) − 2, −1)
high_scientific = floor(top_midi/12)
for o in low_scientific..=high_scientific:
  # orbit_progression with existing scientific3 reference seed:
  target_bottom = 12*(o+1) + reference_bottom_pc
  # geodesic, reference factory scientific3 and its inversions:
  shift = 12*(o−3)
```

Use i16 for these derived loop bounds/physical calculations; MIDI input guarantees bounds−1..10. The old candidate block b corresponds to o=b−1, so the new geodesic shift12*(o−3) is exactly old12*(b−4). Keep physical0..127 filtering before narrowing. Example APIs cannot call pub(crate) VoicedChord::from_signed: use their existing public checked construction after explicit wide range/narrowing checks; do not expose private APIs. `oth_ridge_verify` currently builds u8 arrays before validation at two locations: the amendment must use wide arrays at both, range-check, then construct, retaining its existing Option/skip convention. These are coherent coordinate migrations, not changes to the example search or theoretical algorithms.

## Proof and documentation obligations for the eventual delivery

Use existing library integration owners/wiring. A common scientific_octave_contract selector should include typed public factory arrays/errors, full meaningful root domain, raw-MIDI preservation, illegal-set precedence, actual signed API consumer and melody convention checks. Run it in debug/release; zero selected tests is a failure. Use actual native TESTS, not check: workspace all-features plus four isolated library states (no-default, midi, serde, all-features), all with --locked and doctests, make lint/docs, direct llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines90 unchanged. No dependency/feature/manifest/lock/Make/CI change, ignored/weakened test or coverage exclusion is justified by this amendment.

For the internal candidate dependency, use the chosen proportionate proof rather than duplicating its full pipeline in a new test oracle. The independent all228×meaningful-octave factory oracle above proves that both factories at scientific3 produce exactly the same per-set physical seeds previously constructed at numeric block4/MIDI48. Review the source/diff to establish that candidates production changes are **only** the BASE_OCTAVE declaration's type/value/comment, both existing factory calls use it, and all subsequent candidate/fiber/target/scope/order/failure bodies are unchanged. Equal physical seed arrays then feed identical operations, in identical order, for every target/scope. This is a source-and-input-equivalence conclusion over the full dependency domain, not an assertion that a new runtime128×3 campaign executed. Retain applicable earlier independent evidence with its actual identity and run existing native candidate/public controls, including target60 counts76/76/152 and target14 first-unplayable failure. The complete128×3 harmonization policy/ranking oracle remains09/A05, unchanged. Root selected this method under testing Proportionate Proof; the earlier unissued proposal to reproduce the whole finite-cycle/candidate pipeline is superseded because it adds testing machinery mirroring unchanged implementation without closing another gap.

Exercise each changed example at its real point of use as well as testing private helper arithmetic where needed. Existing source helpers are private, so inline example unit tests are a viable location without new library API/wiring. Test a block0/negative−1 boundary, a normal C3/C4 request and a near127 failure/skip; retain actual endpoint/root and chosen candidate arrays. Run real example processes including a representative credible MIDI export to an owned temporary path; parse its SMF with already available midly helpers to check emitted note numbers where that directly proves this coordinate migration, rather than merely checking a file exists. This is not a new full MIDI/export audit or permission to repair12-owned issues. `cargo test --example ...` plus actual cargo run are supplements to the workspace gate, which does not execute every example's main. Detailed commands/fixtures must be revalidated when15 opens; do not fabricate successful baseline receipts now or introduce a reusable example-testing framework.

Write attached factory `# Errors` and scientific coordinate docs early before final expensive gates (EH-14/DC-05). Include octave4 and−1 doctests with the literal expected arrays and explain which bottom PC receives the octave. README's current raw[48,55,62,69] example correctly says C3 and stays; add a separate factory4→[60,67,74,81] example and analogous derived quartal4. Keep all set/stack/physical distinctions and asymmetric duality controls. Future14 must teach this corrected convention, negative constructor versus unsigned core Note domains, raw MIDI arguments, and melody_octave/default offset consistently. Never present the old block pitfall as current advice.

Root/Arc03 release-note owner records one migration bullet in GitHub release notes, not a new CHANGELOG.md: “OTH quintal_root/quartal_root now take signed scientific octaves (C4=MIDI60; −1 covers MIDI0–11); use old block−1 to retain the same physical voicing. Absolute MIDI constructors are unchanged.” Active documentation is part of15; release-note publication and final package/README identity remain13/14/Arc03 responsibilities.

## Canonical plan impact and acceptance boundaries

Root should append the actual Operator amendment and current semantics to the project/Arc02 plans with dated version history, preserving superseded rationale and historical source scope. Add A14, “OTH root constructors use signed scientific octaves with coherent existing callers and unchanged physical/set/stack policies,” verified by exact typed boundary/domain/public/real-example proofs. Link it to existing P03/P08/P09 and release-note/package duties; P02's sixteen original findings are unchanged. No original first-five ledger criterion columns or accepted01/02/05 reports are silently rewritten. Current releases must compose the subsequent amendment; historical acceptance is not evidence the new semantics already existed.

The existing delivery table needs an explicit dependency/order column or ordered list showing06→15→07, while14 stays the existing field-manual ID and15 is the added capability. All original obligations remain visible, including the existing A04 combined05/06/07 criterion. The new A14 is not silently absorbed into A04 or retroactively marked done by05 acceptance.

Delivery05 independent acceptance/integration remains valid within its original bounded semantics; it does not implement this amendment, and acceptance must not be described as final release acceptance. Parser06 can proceed from accepted05 unchanged. Before15 issue, revalidate accepted06 source. Before07/09/12/13/14 issue, revalidate this accepted15 API/caller state and retire any stale “block4” instructions where they concern these factories. Generic assignment07 also owns the currently observed test_min_l1::note_from_midi helper's `octave=midi/12`: it constructs core Notes a common octave too high and current distance-only comparisons conceal that shared shift. Report/link that exact existing007 concern; do not repair generic assignment or add negative core Note APIs inside15.

## Applied guidance, sizing and readiness

The author retained actual complete collaboration-framework/Rust SKILL, full anti-patterns2188lines/core-idioms1415lines, full engineering prompt-authoring07 and PM README01/02/03/06 reads from this same un-compacted preparation context. Topic bodies actually loaded earlier include API-02/39, OB-04–07, EH-01–04/07–09/14 and DC-01–07/31. Current applicable decisions: API-39 MUST checks every external physical boundary; EH-01 MUST keeps malformed/range inputs as typed errors; AP-09/AP-25 avoid panics and AP-33 requires explicit existing skip/fallback policies; EH-14/DC-05 MUST put truthful error conditions on changed methods; API-02/OB-07 retain borrowed set input and owned physical result. Scientific signed arithmetic is a coordinate contract, not an allocation/concurrency change. PM02 explicitly permits numeric IDs separate from dependency order and retains historical accepted records; ordinary re-sequencing/amendment follows recorded authority rather than an extra intake approval.

Recommended single usable Slice15 scope is two tiny production factories, the internal safe-seed type/comment, necessary caller-coordinate migrations, focused root/domain/preservation tests and immediate docs. It must not become a broad example/harmonization cleanup. Production factory changes are small; caller loop arithmetic is the error-prone part and must be demonstrated on a low-register case before final gates. Source/test owners above give the eventual exact allowance; signature/seed-only edits to functional tests and harmonize docs must be distinguished from their protected algorithms. No new product module, generic coordinate type, parser, aliases, error width or framework script is required.

Mandatory first-load CF/Rust/anti/core guidance alone was measured206,167characters (~51.5k chars/4 tokens); inherited same-context reading can be retained only when genuinely available and state-appropriate. Relevant new normative amendment/design/current-parent material and changed source/test/caller bodies need a bounded manifest rather than reloading unrelated parser history or the full theory prose. Preliminary source/data needed here is roughly100–130kcharacters (25–33k chars/4) plus design and relevant method/parent text; this is an estimate, not a final executing-context guarantee. Plan for approximately100–125k chars/4 token equivalents of complete necessary intake in a fresh context, then at least30–40k tokens for implementation/native failures/self-review/recovery; measure the actual issued packet after accepted06 and disclose actual model capacity. Do not promise fit, skim mandatory guidance, or turn a reading receipt into comprehension. If the bounded seed-equivalence or changed-example proof would exceed coherent headroom, re-slice with its obligations and dependency owner retained; do not postpone ordinary caller correctness to12.

Ready for Root's design decision and canonical amendment: source/API/error/caller recommendations and discriminating oracles are resolved. Not implementation-ready for dispatch today: source baseline must become actually accepted06; exact source allowance, complete required-reading/data/preservation proof method, native ownership, realistic final packet budget and independent acceptance rows must be authored/revalidated when15 opens. These are normal assignment-preparation duties, not a new Operator approval gate. No implementation, runtime acceptance or source mutation is claimed by this document.


## Root design adoption — 2026-12-09

Root read the complete CDC design and actual constructor/checked-error/candidate bodies, independently accepts the signedi8 API and widened scientific formula, selected-bottom convention, exact finite errors, caller-loop conversions, preservedrawMIDI/CoreNote domains and stableSlice15 after06before07. The Operator's explicit convention/0.x break instruction supplies amendment authority; the particulari8 mechanics are our reasoned implementation choice within that scope. All16 findings retain ownership; newA14 is separate and open. Root selected the source/input-equivalence candidate preservation method recorded above, avoiding a second copy of unchanged candidate logic. Meaningful domain and realchanged-caller proof remain required. Source1923fcf does not implement this design yet; exact15open set must revalidate accepted06 before issue. No implementation/acceptance/registry action follows from adopting the design alone.
