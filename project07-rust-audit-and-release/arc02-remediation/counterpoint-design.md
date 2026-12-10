# Provisional counterpoint subset repair

Status: stable CDC proposal for root review, 2026-12-08. This recommends concrete contracts for existing RUST-010/A07; it creates no slice directory or CC assignment and accepts no source/API. CDC is Operator-selected OpenAI GPT 6.1 Sol High; eventual implementing CC remains OpenAI GPT 6 Luna High, independently reviewed by CDC. Root owns transport/Git. All source inspection uses immutable `87f3d086df0ca023aa904a87db2cde8c0ff364da` Git objects. No live `.7` source/target read, build, mutation or active metadata slice record change occurred. Stop this preparation for root's frozen candidate review.

## Evidence and exact scope

Complete owning source `crates/mt/src/counterpoint/mod.rs` is 141 lines, SHA256 `b448e1d4608df3131faca1f2d7cd053e02c2342718593139695bbfe17a9ee155`; complete integration test is 118 lines. The complete Note owner and NoteLetter/Pitch definitions were loaded, along with the relevant shared-coordinate/consumer sections of `core-design.md`. The complete immutable query has 44 hits across six tracked paths, retained in `artifacts/counterpoint-design-prerequisites/{query.json,callers.log}`. It includes source, tests, public module exposure, wiring and README descriptions. No in-repository production caller invokes the checker; its current actual calls are the ten existing integration tests. This is a complete lexical projection, not a compiler call graph or new whole-codebase audit.

The unchanged baseline owner truncates unequal inputs; uses a PC-reduced octave formula and narrows differences before modulo; accepts P4 and enharmonic augmented/diminished intervals; treats any successive same perfect PC class as parallel without motion; allows a final P5; skips final checks for one-note inputs; and arbitrarily fixes an initial unison to the upper side. Existing accepted audit observations remain historical. Root's additional actual public observations are preserved once in `artifacts/root-counterpoint-prerequisites/{consumer.rs,actual-debug.log,readiness.json}`: contrary-motion closing P5 is accepted, and middle C4/Fb4 is accepted like C4/E4. These are root's default-feature debug executions at `.6`; owner bytes match 87f, but no new 87f Rust run is claimed. The repeated-octave root control correctly fails for parallel octaves and is not a positive ending proof.

The delivery remains the documented five-rule subset: vertical consonance; bounded same-family perfect-motion prohibition; opening; closing; no voice crossing. `valid` means no violations of **these five predicates**, not complete first-species style correctness. No rhythm/key/mode/cantus-quality input, cadence-approach test, maximum spacing, melodic leap/repetition rule, voice overlap, interior-unison ban, direct/hidden perfect rule, all-consecutive-perfect rule or antiparallel prohibition is added. Do not infer such guarantees from the function name or absence of a violation. Existing finding count and ownership stay unchanged.

## Primary theory and deliberate policy boundary

The OMT introduction classifies fourths involving the bass as dissonant in two voices, distinguishes consonant qualities from augmented/diminished intervals, and separates similar, parallel, contrary and oblique motion. [Open Music Theory: Introduction to Species Counterpoint](https://viva.pressbooks.pub/openmusictheory/chapter/species-counterpoint/), sections Consonance and dissonance / Types of motion, checked 2026-12-08.

OMT's first-species chapter distinguishes upper P1/P5/P8 from lower P1/P8 openings and ends on P1/P8. Its broader consecutive-perfect rule includes compound equivalents and goes beyond a motion-only detector. [Open Music Theory: First-Species Counterpoint](https://viva.pressbooks.pub/openmusictheory/chapter/first-species-counterpoint/), Beginning and Ending / Intervals and Motion, checked 2026-12-08. Music21's parallelFifth explicitly includes octave displacement and antiparallel motion; this is a broader software convention, not authority to silently import all its behavior. [music21 voiceLeading reference](https://music21.org/music21docs/moduleReference/moduleVoiceLeading.html#music21.voiceLeading.VoiceLeadingQuartet.parallelFifth), checked 2026-12-08.

The recommendations below make our narrower predicate explicit. Root has corroborated this direction against the primary chapters; the full proposal and eventual APIs still require review and accepted-predecessor revalidation. Exact endpoint spans differ deliberately from octave-equivalent interior and consecutive-motion families. Keeping a bounded promise is essential: a stationary or contrary same-family pair may violate broader species rules while producing no `parallel_perfect` here.

## Complete input and public Result

Recommend:

```rust
pub fn check_first_species(cantus_firmus: &[Note], counterpoint: &[Note])
    -> Result<CounterpointResult, CounterpointError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterpointError {
    LengthMismatch { cantus_firmus: usize, counterpoint: usize },
}
```

Check equality before any empty/index rule. Two empty slices retain their existing meaning: `Ok(CounterpointResult { valid: true, violations: vec![] })`. Either one empty, or any unequal lengths, returns the exact LengthMismatch lengths; no prefix analysis, truncation, padding or hidden missing-note policy. Every equal-length pair of symbolic Notes is analyzable, including non-MIDI coordinates and extreme signed accidentals. Musical violations return Ok with valid=false; an input shape failure is Err. No new InvalidNote/MIDI error is needed when the planned core Note sound helper is total over the symbolic domain.

CounterpointError is public through the already-public counterpoint module, with concrete Display and std::error::Error, naturally Send+Sync+'static. There is no nested source because its only payloads are lengths. No new dependency, public Motion/Interval type, options builder or unchecked alias. The deliberate 0.7 migration is `let report = check_first_species(&cf, &cp)?;`, handling lengths before consuming or serializing the report. Revalidate the actual accepted core helper and all callers before issuing this later increment; the helper named below is still a proposal, not current 87f API.

## Shared sound, written span and exact harmonic family

Depend on the proposed default-feature `Note::absolute_semitones() -> i16` from the coherent core repair. Its signed scientific formula is `12*(octave+1) + natural_letter_offset + signed_accidental`, widened before arithmetic. Do not duplicate this formula in production, call feature-gated MIDI conversion, clamp, or use Pitch::as_u8 to combine a written octave. The full proposed symbolic sound range is -116..3210. Motion/crossing compare those actual sounds; enharmonic structural equality remains separate.

For harmonic quality retain the entire written staff coordinate `L(note)=7*octave+letter_index`, with C=0 through B=6 as already represented by NoteLetter. Compute coordinates/differences in i32. Order the two notes by L; for equal L order by sound. Let `D=L(upper_written)-L(lower_written) >= 0`, and **signed** `C=S(upper_written)-S(lower_written)`. If extreme accidentals reverse the sounding order, C may be negative; do not take its absolute value and accidentally turn an altered interval into an ordinary one.

Decompose only the nonnegative **full staff span**: `q=D/7`, `r=D%7`. Let `base=12*q+[0,2,4,5,7,9,11][r]`. Match the full C against the expected distance before naming a simple family. A minimal private classifier can return UnisonOctave, Fifth, Third, Sixth or Dissonant while retaining full `(D,C)` for endpoints/descriptions:

| Written remainder | Full chromatic test | Family for this subset |
| --- | --- | --- |
| r=0 | C=12*q | Perfect unison/octave family, including proper compounds |
| r=4 | C=12*q+7 | Perfect fifth family, including proper compounds |
| r=2 | C=12*q+3 or +4 | Minor/major third family, including compounds |
| r=5 | C=12*q+8 or +9 | Minor/major sixth family, including compounds |
| Otherwise, or any unmatched exact distance | No match | Dissonant, including P4 and every augmented/diminished/multiply-altered form |

This recognizes quality before octave-family reduction; independently taking D%7 and C%12 is forbidden. The helper is symmetric in its two input Notes because its written ordering is canonical. It need not expose a public full-quality taxonomy or reuse a raw u8 Interval descriptor for arbitrarily large spans. Descriptions may report full staff/semitone spans without manufacturing an inaccurate interval name. The maximum staff span is 1791 and sound difference 3326; i32 makes all intermediate arithmetic straightforward without truncation or profile differences.

Discriminating literal expectations, mathematically derived rather than runtime observations:

| Dyad | Full `(D,C)` in written order | Expected family |
| --- | --- | --- |
| C4 / E4 | (2,4) | Major third, consonant |
| C4 / Fb4 | (3,4) | Diminished fourth, dissonant despite the same sound as E4 |
| C4 / F4 | (3,5) | P4, dissonant in either input order |
| C4 / E5 | (9,16) | Compound major third, consonant |
| C4 / E with accidental +12 in octave4 | (2,16) | Multiply augmented third, dissonant; no false major third from modulo |
| C4 / E with accidental -8 in octave4 | (2,-4) | Altered/reversed sounding relation, dissonant; abs(C) would falsely accept M3 |
| C4 / G5 | (11,19) | P12, interior perfect-fifth family |
| C4 / C6 | (14,24) | P15, interior unison/octave family |
| C0 / E255 | (1787,3064) | Compound major third, consonant under this subset; no MIDI/maximum-spacing promise |
| B#3 / C4, or B3 / Cb4 | (1,0) | Diminished second, dissonant as a written harmonic interval despite equal sound |

The boundary-spelling sound equalities Cb4/B3=59, B#3/C4=60 and B#4/C5=72 still govern motion and crossing. Those acoustic equalities do not relabel a written diminished second as P1. Conversely a respelling with no actual sound change does not become a melodic step. Test these two contracts separately.

## Opening, closing and one-note inputs

Use exact full spans, not family alone. A perfect unison is `(D,C)=(0,0)`, a perfect fifth `(4,7)`, and a single perfect octave `(7,12)`. At the opening, if CP sounds above CF allow exact P5/P8; allow exact P1 at equality; if CP sounds below CF allow exact P8 only (P1 at equality is already allowed). A lower P5 fails opening. Nonconsonant/incorrectly spelled enharmonic intervals cannot pass an endpoint merely because sounds or PCs match.

At the final position require exact P1 or single P8, above or below. P5, P12, P15 and larger compounds fail closing even though some are consonant in the interior. This is an endpoint rule, not a new global spacing restriction. Apply **both** endpoint checks for every nonempty input, including length one: singleton P8/P1 passes; upper P5 passes opening but fails closing; lower P5 fails both; M3 fails both but is not a dissonance. Two empty inputs bypass endpoints explicitly.

The existing `test_valid_counterpoint` ends on F4/C5=P5. Retain those actual Notes as a negative closing-fifth regression, rather than weakening the new final rule. Replace its positive role with CF `[C4,D4,E4,D4,C4]`, CP `[C5,B4,C5,B4,C5]`: vertical intervals P8/M6/m6/M6/P8, no crossing or same-family perfect transition, final contrary semitone/whole-step approach. Its input-swapped counterpart also passes this subset. These are complete positive reports, unlike a two-beat parallel-octave pair used merely as an endpoint control.

Separate upper/lower opening controls: CF `[C4,D4]`, CP `[G4,D5]` opens above with P5 and closes P8 without a parallel violation; CF `[C5,D5]`, CP `[F4,D4]` has a lower P5 and should produce opening only. Use exact singleton C4/C5 and C5/C4 octave positives, C4/C4 unison positive, C4/G4 closing-only failure and C5/F4 opening+closing failure. An initial compound P12 or P15 is consonant but not a valid exact opening here.

## Motion, octave displacement and crossing

For transition i-1→i compute actual signed sound changes `d_cf`, `d_cp` using the shared helper. Both zero is stationary; exactly one zero is oblique; opposite nonzero signs is contrary; equal nonzero signs is similar. Strict parallel motion additionally preserves the exact interval size; document that distinction rather than calling every similar motion strictly parallel.

For compatibility keep rule ID `parallel_perfect`, but define its bounded detector explicitly: both changes are nonzero in the same direction, and the previous/current exact-quality families are the **same** perfect family (UnisonOctave or Fifth). This includes octave-displaced P5→P12 or P8→P15 in similar motion. It excludes oblique, stationary and contrary/antiparallel motion; it excludes P8→P5, imperfect→perfect direct motion and altered→perfect lookalikes. It is intentionally narrower than OMT's all-consecutive-perfect rule or music21's antiparallel convention. Documentation must say “same-direction successive perfect-family intervals, including octave displacement”; absent `parallel_perfect` does not establish complete style correctness.

Literal transitions, tested by the named violation predicate rather than assuming the whole two-beat exercise is otherwise valid:

| CF / CP transition | Sound changes / interval families | parallel_perfect |
| --- | --- | --- |
| C4→D4 / G4→A4 | +2,+2; P5→P5 | Present at1 |
| C4→D4 / C5→D5 | +2,+2; P8→P8 | Present at1 |
| C4→D4 / G4→A5 | +2,+14; P5→P12 | Present at1, explicitly displaced similar motion |
| C4→C4 / G4→G5 | 0,+12; P5→P12 | Absent, oblique |
| C4→C4 / C5→C5 | 0,0; P8→P8 | Absent, stationary; full subset report valid |
| C4→D3 / G4→A4 | -10,+2; P5→P12 | Absent, contrary/antiparallel despite same family |
| C4→D4 / C5→A4 | +2,-3; P8→P5 | Absent; closing P5 is independently reported |

Determine the intended side from the **first strict sounding separation** anywhere in the equal-length input; leading unisons do not arbitrarily choose above. Retain that side for the complete analysis. Equal sound at any beat is touching, not crossing; report crossing at each later beat whose strict sign opposes the established side. Do not reset the side after a crossing, and do not add voice-overlap comparisons against previous beats. An all-unison sequence has no side/no crossing. After initial unison, a lower CP is allowed just as an upper one is. Written order/accidental spelling cannot override actual sound order.

Crossing controls should assert positions independently of unrelated endpoint failures: CF `[C4,C4,C4,C4]`, CP `[C4,E4,C4,A3]` has only crossing position3; its inverted-side analog CP `[C4,A3,C4,E4]` also crosses only at3. CF `[C4,D4]`, CP `[C4,B3]` establishes below after the unison and has no crossing, although closing fails. Enharmonic same-sound touch pairs must not establish or flip side. Preserve borrowed inputs unchanged.

## Reports, callers, wire and deterministic output

Keep public Violation fields position/rule/description and CounterpointResult fields valid/violations, derives and existing optional serde shapes. These are passive editable/deserialized report DTOs, not input Notes/active invariant-bearing graph state. Do not blanket privatize or invent semantic report validation: only values returned by the checker promise `valid == violations.is_empty()` and in-range generated positions. A deserialized report is an external report, not a certificate that these rules were recomputed. No new serialized CounterpointError/Result protocol is needed; callers handle Err before serializing an Ok report. Changing this policy later would be a separate explicit API/wire decision.

Keep generated rule IDs `dissonance`, `voice_crossing`, `opening`, `closing`, `parallel_perfect`. Human descriptions may become more accurate, including spelling/full interval and motion context; do not promise old PC-only descriptions. Preserve deterministic category order: chronological vertical dissonance/crossing checks first (dissonance before crossing at the same beat), then opening, closing, then chronological parallel checks. A beat may legitimately receive multiple distinct rules, including both opening and closing for a singleton. No deduplication that hides a violated predicate.

Implementation can remain O(n) time with constant auxiliary state apart from the output violations: first establish side, then vertical rules/endpoints and successive-motion pass. No assignment/permutation algorithm, new performance experiment, shared interval framework or dependency is necessary. A private harmonic-family helper plus exact endpoint predicates and the typed length error are sufficient.

Actual future edit scope is the owning counterpoint module, its existing integration test and the README module description/new small public Result example. Public module exposure and test wiring already exist; no new re-export/module path is required. The complete current query has no other production migration. Requery the actual accepted core/metadata predecessor before issue; new callers must be accounted for then. Core owns the shared sound helper and symbolic Note/Display correctness. This increment owns the five rule, shape and report semantics; it cannot claim all first-species style or discharge unrelated RUST-009/011/012/014.

## Meaningful future proof and readiness

The eventual bounded assignment should prove the complete contract with actual public calls, not only private helper assertions: exact length errors in both orders including one-empty; both-empty compatibility; singleton/upper/lower/compound endpoints; the full positive five-beat pair and its swap; root's closing-fifth/diminished-fourth witnesses; all motion rows and crossing positions; exact written-quality controls including E accidental+12, reversed-sound E accidental-8, wide C0/E255 and acoustic spelling boundaries. For predicates affected by other violations, assert exact relevant IDs/positions and separately include full clean positives. A small independent test formula/table is an oracle, not a second call to the production classifier.

Retain current tests' valid intent while correcting the demonstrably false “valid final fifth” expectation; no ignored/weakened tests. Add public rustdoc Result/Errors and a README example that actually compiles/runs; say what valid promises and excludes. Test existing report JSON shape/round-trip and intentionally retain its passive nature. No current or future test should label musical invalidity a length error or silently discard shape failures. Exercise debug/release extremes and feature-gated serde plus fresh native workspace, four isolated library TEST states, fmt/lint/docs and truthful coverage gates in the eventual slice, selected from its actual accepted baseline. No such candidate execution is claimed by this proposal.

Applied current installed Rust guidance, loaded in the ongoing planning context: API-39 checked length boundary; EH-01/04/10/19 typed recoverable input error; API-18 optional serde without inventing an error protocol; TD-05/AP-06 explicit passive DTO exception; DC-01/04/05 precise public examples/Errors/guarantees. Existing testing/work-verification contracts separate source-derived expectations, root's historical runtime evidence, future doer attestation and independent acceptance. This proposal settles recommended choices for root review; an actual source-specific prompt must reload accepted core interfaces, all current callers and those consequential guide sections before issue. No unresolved musical choice is delegated to CC.

## Root adoption and current-source reconciliation — 2026-12-09

Root has read this complete proposal, the complete immutable accepted06 `cf6d5dd554926b692d4f4f22f234d4321f616f54` counterpoint owner and integration owner, and the actual primary OMT consonance/motion and first-species beginning/ending/interval sections. Root adopts the exact five-predicate subset and its explicit limits, length-first Result boundary, signed shared sound plus full written-staff quality comparison before octave-family reduction, exact opening/closing spans including both singleton checks, same-direction nonzero same-perfect-family detector, first-strict-sounding-side crossing and deterministic report order. OMT's broader style rules remain outside this deliberately bounded API; absence of violations is not a complete first-species certificate. The source already uses the accepted shared `Note::absolute_semitones` helper; its remaining PC-only quality, truncation, endpoint and motion defects are still this increment's responsibility.

New `CounterpointError` is `#[non_exhaustive]`, with the prescribed known `LengthMismatch { cantus_firmus: usize, counterpoint: usize }`, Debug/Clone/PartialEq/Eq/Display/std::error::Error and Send+Sync+'static; source is None and external matches allow a wildcard. This leaves room for future request-shape extensions without creating any new present failure family. It adds no error serde protocol, report validation factory or request options. Existing Violation/CounterpointResult remain editable passive wire records; only actual successful checker returns guarantee valid iff violations is empty. The separate07 VoiceLeadingError remains exhaustive as already adopted.

Preserve all eleven current integration test intents, strengthening exact outputs and migrating Result handling; preserve the original final-fifth example as an explicit negative instead of dropping its Notes. The accepted05 private core regression also migrates meaningfully: its wide C0/C22 comparison becomes a full-quality octave-family control rather than retaining the obsolete PC-only helper solely for a test, and its enharmonic touch/no-crossing assertion remains. No extra product test file or wiring is needed. Three existing product paths remain the complete allowance: counterpoint owner, existing integration owner and narrow README teaching/example. Actual accepted10/predecessor source, all callers/query/README/lock/current guidance and execution context/custody must be reconciled before formal11 issue. This adopts a design for an unissued future packet, not Source mutation, native proof, implementation acceptance or a new finding.

2026-12-09 Root completed full original11 prompt/plan/ledger review in bounded reads, then received and inspected the COMPLETE revised three-file diff against those still-available original bodies. The revised recipe is byte-identical below Outcome apart from the explicitly approved exact prerequisite artifact prefixes; all other new text is current assessment/status and preserved history. Root adopts this exact revised historical-baseline packet: `/tmp/mt-rs-slice11-adopted/cc-prompt.md` SHA256 `e505e18c76f4efce3e6c7e48d9f0185edfa528b2fcd57ff0dfed073ac897d14e`, plan `b52db6954796b37aec996c3803640a501dc31fea29aa17389bf87f56abbee80e`, ledger `f99121886ac1853d48bb599a1f48edab2352d0da5f89840abc8c82aedd7f031d`. Fresh selected /root/cdc11_adoption recovered the preceding author's actual context-loss gap through new complete input/source/data loads and independently checked all44 literal reports, both late controls and the whole symbolic Note range. These are mathematical/author facts, not Rust results or implementation acceptance. The prior incomplete author's work and failure remain intact; revised assessment supersedes its recovery hold only at immutablecf6d5dd. Root retains actual accepted07/08/09/10 source/callers/README/fences/lock/features/context/custody promotion and formal11 issue. Scientific15 is now actually integrated7b265370; that fact alone issues no dependent11 work.


## Root continued adoption at accepted09 and retained static proof —2026-12-10 UTC

Root completely recovered/read the latest unissued185-line prompt/129-line plan/19-line ledger in /tmp/mt-rs-slice11-root-adopted (hashes78c33c767f7dbdb8c7e0aa8eefdcaae65bff1faf74c6842437ef4b1bf2149921 / f5eb0b30c90f2ea3a3953c8083ce085b78160b45ff048ca783c27ff5dd1d97b6 / f99121886ac1853d48bb599a1f48edab2352d0da5f89840abc8c82aedd7f031d), this complete132-line prior design/adoption and the actual accepted99414b6-equivalent167-line owner/144-line integration owner. Current source still needs exactly the adopted three-path/five-predicate repair; no new caller, musical choice or shared dependency repair was found. Allnine proposed11criteria remain unchanged/open. Latest explicit coverage total-minus-missed clarification is adopted, without threshold/scope changes.

The selected continuing CDC's bounded static supplement is preserved under artifacts/counterpoint-design-prerequisites/accepted09-author. Root fully read its README, complete nonduplicative readback fields and whole checker body; verified all five inventoried artifact bytes/hashes, complete150-file population/full159argv and all50rows/6paths against Root's independently rerun explicit whole-input query, all14 cited source identities and current packet identities. All44 complete cf/cp/expected/actual reports and11 dyads were loaded and agree; Root replayed the reviewed independent Python checker in its own scratch copy with byte-equal result. Exact underlying expected input is retained once as root-retained-expected-input.json with attribution, because the actor's original six-file bundle referenced it outside that bundle. Original inventory/script/history remain unchanged; reproduction setup is explicit in root-transport-readback.json. These are static arithmetic/query/author checks only: no Rust/native behavior, new full mandatory receiver load or acceptance is claimed. The full458752 Note-coordinate enumeration is not an enumeration of every Note pair or possible line.

This continues Root adoption/applicability at actual accepted09 Source99414b62886a6a4f0dcb4482c72cf6cd4ac967b2/tree1f0a0f6d only. Actual accepted10/current Source/callers/query/README/fence/feature/lock/headroom/custody reconciliation and durable formal11 issue remain explicit Root holds. CC10 still exclusively owns mutable Source/native/target; this static supplement has stopped. All implementation, native gates, independent review/retrospective/integration/A10/Arc03/release/Operator obligations remain pending. No formal11 directory or permission stage is created.

## Root actual accepted10 promotion —2026-12-10 UTC

Source10 is now independently accepted at C2d004275c and integrated/pushed/read back as2debcad7c29e5db19b9aa35f7b7b8bb0c90446bb. Root rechecked all166committed inputs and unchangedbd95283ignoredlock, fully recovered the complete141-line prior design, latest11packet and actual167-line counterpoint owner/144-line integration owner/Note-Pitch contracts, complete796-line17-body README and all50current query rows over150explicit inputs. Current counterpoint/source dependencies remain byte-equal accepted994; only protected figured-bass/coverage/README changed at10. The exact adopted five-predicate/signature/error/passive-wire/oracle policy remains applicable without a new music or architecture decision.

The formal initial11 set is arc02-remediation/slice11-counterpoint-predicates, with its Current-source promotion governing actual baseline/roles/intake/gates. Root initial tuple/query/fence/firstfive records serve current-state verification and reproducible assignment; static author/CC receipts remain separately attributed. Prior full44report/11dyad mathematical adoption is retained at its original date, not relabelled as native11 evidence. Historical UNISSUED/future10/custody statements above remain provenance; current Source/native remains Root-owned until explicit post-publication transfer to existingCC11LunaHigh. Distinct SolHigh CDC verifies actual implementation, mandatory retrospective/dated parents and Root accepted integration follow. No Source11 code/native/acceptance or later12–14/A10/release/Operator closure is claimed by this promotion.
