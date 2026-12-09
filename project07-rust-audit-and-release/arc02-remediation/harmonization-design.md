# Provisional finite harmonization repair

Status: stable CDC proposal for root review, 2026-12-08. This proposes the coherent RUST-008 repair and the Harmonization portion of RUST-003. It is not an issued assignment, source change or acceptance. All source reads use immutable Git objects at `c5b8af857c3bfff3639cb44eff716b249dd5ce48`; the changing live `.7` source/target and active slice 02 records are untouched. No new slice directory is created. CDC is Operator-selected OpenAI GPT 6.1 Sol High, CC is OpenAI GPT 6 Luna High, and root owns transport/Git. Stop this preparation when root supplies frozen slice 02 candidate 2 for independent review.

The actual accepted predecessors must be revalidated before any future packet. In particular, checked root/cycle/getter/error interfaces from slice 02 and canonical graph ingestion from slice 03 are prerequisites, not facts inferred from CC's changing implementation. The signatures below are concrete recommendations for root's design review; no public API acceptance is claimed.

## Scope and source trace

The complete tracked-tree symbol query returned 217 lines across eight paths; the separate cache query returned 35 lines across six of those paths. Commands, revision, paths and full inspected results are `artifacts/harmonization-prerequisites/{query.json,callers.log,cache-query.json,cache-callers.log}`. These are complete lexical queries, not a compiler-derived semantic call graph. CDC read all five owning harmonize modules (339/211/123/304/184 lines), all 230 integration-test lines, all 429 example lines, README lines 396–416, and the complete fixed-four-voice L1 implementation. Relevant canonical root, modular stack and successor/predecessor bodies were also inspected at c5.

The only external-to-module callers found are the real README fence, `examples/harmonize_melody.rs`, and `tests/harmonize/test_harmonize.rs`. `functional.rs` consumes result chords; it currently assumes successful OTH projection/classification and can panic on publicly forged results. `viterbi.rs` is the only production result producer. There is no CLI/Cargo/Make/CI harmonization caller in these queries. Future source changes still require a fresh complete query and owning-body read, including all additional callers introduced by accepted predecessors.

The accepted audit's `cdc-public-probe/src/bin/analysis.rs` already checks all 128 MIDI targets in each of three scopes against feasible reference-cycle shifts: quintal targets 18–22, quartal 13–17 and Both 13–22 incorrectly abort; Both/top 20 has 102 feasible voicings. Raw Pitches[128] with offset -12 incorrectly becomes accepted target 116. The separate accepted Viterbi consumer checks top-50 costs against all 438,976 paths through three 76-candidate layers. These are historical diagnosis evidence, not executions against a future repair, and the latter establishes DP ranking over observed layers rather than independent completeness of those layers.

This repair covers input/placement/result boundaries and a checked cost representation. It does not introduce harmonic style rules, smoothing, forbidden parallels, new chord pools, new register/inversion fallback searches, new dependencies or a different optimizer. Functional re-ranking in the example stays an explicit caller choice, separate from the library's least-movement order. Remaining example argument/export failures belong to their existing later finding obligations; getter migration must not silently claim those repaired.

This increment explicitly owns correcting the false conceptual-model and DualityScope prose in `harmonize/mod.rs`: **76 per perspective / 152 combined are abstract maxima**, with up to those counts after finite MIDI placement. The selected quintal and derived quartal **root stacks** have upward modular steps 6..8 and 4..6 respectively; those ranges do not describe every physical inversion's adjacent MIDI gaps. Algorithm results are placements of the two selected cycles, not all possible voicings of a set. The independent public Harmonization factory described below accepts other strictly ascending MIDI spacings of legal OTH sets; its broader construction contract must not be described as algorithm-selected cycle membership.

## Raw input, offset and error precedence

Retain `harmonize_melody(MelodyInput, HarmonizeOptions) -> Result<Vec<Harmonization>, HarmonizeError>`, the two input variants, option fields/defaults and all three scopes. `MelodyInput` and `HarmonizeOptions` remain public request data; no blanket privatization or invented validity restriction on i8 offsets/octaves is needed. Their deserializers can represent requests that the operation rejects. Results, unlike requests, promise dependent invariants.

Use two explicit passes before any candidate generation:

1. Reject an empty input with EmptyMelody. Then validate **every raw element**, in input order: PitchClasses accepts only 0..=11; Pitches accepts only 0..=127. Report the first invalid raw value even if an earlier valid element would produce an invalid shifted target. Preserve the existing `InvalidPitchClass(u8)` shape and add `InvalidMidiPitch { position: usize, pitch: u8 }`. Do not normalize either raw domain modulo 12 and do not let an offset rescue MIDI 128–255.
2. After raw validation, compute targets in input order using signed i16 arithmetic. For PitchClasses use `12*(melody_octave+1)+pc+top_voice_offset`, where melody_octave is scientific octave notation. For Pitches use `pitch+top_voice_offset`; melody_octave is unused. Reject the first target outside 0..=127 with existing `TargetMidiOutOfRange { position, target_midi }`, retaining the full signed value. Only then cast a checked target to u8.

The i8 octave/offset and u8 raw fields make i16 sufficient: even the full storage extrema remain far inside its range. Pitch-class input does not introduce an extra intermediate MIDI-range gate on its implied melody pitch; its raw domain is octave-free PC, and the documented physical constraint is on the final harmony target. For example PC0, octave10, offset-12 gives target120 and remains allowed. Absolute Pitches[132], offset-12 is rejected as invalid raw MIDI. This distinction is deliberate and documented.

Preserve existing k=0 semantics: perform both input/target passes, then return Ok([]) before building layers. Thus empty or malformed input still errors with k=0, but a valid low target with k=0 returns no requested progressions without testing placement feasibility. For k>0, build layers left to right and report the first empty layer. This gives deterministic precedence without inspecting later positions or depending on hash iteration.

Discriminating cases include Pitches[128] with default -12, Pitches[255] with -128, raw PC12/255, Pitches[0,128] with -12 (raw index1 wins over target index0), valid Pitches[0] with -1 (target -1), Pitches[127] with +1 (128), extreme i8 offsets/octaves, and valid/invalid requests with k=0. Expected variants/indices/values must be literal, not reconstructed with the production canonicalizer.

## Candidate-local infeasibility versus real failures

Retain the canonical BaseSpace traversal order. For each chord containing the target PC, visit its selected quintal-rooted four-member cycle and then its derived-quartal-rooted cycle according to scope. The quartal selection remains the reverse of the selected quintal stack; it is not replaced with the independently canonical quartal selector. Retain exactly the unique cycle member whose highest physical voice has the target PC. Do not search additional registers, inversions, alternative legal stacks or arbitrary same-set voicings.

Build roots/cycles at reference MIDI block 4 using the accepted checked APIs. Every root/cycle failure there is a genuine violation of the canonical reference invariant, not evidence that the user's target lacks a playable placement. Propagate it with lossless source information:

- `HarmonizeError::QuintalOperation { position: usize, source: QuintalError }`;
- `HarmonizeError::QuartalOperation { position: usize, source: QuartalError }`.

Use Error::source chaining and preserve nested machine-visible variant/field data under the existing serde feature. No `expect`, `if let Ok` catch-all, error-to-empty conversion or invented TargetMidiOutOfRange substitution is allowed at this layer. Exact error type/derive integration must be checked against the accepted predecessor before issue.

The concrete minimal serde integration is optional derives on the **three diagnostic enums** `QuintalError`, `QuartalError` and `StackError`: add `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` at their existing definitions. Proposed additional source scope is limited to that attribute and its public diagnostic wire documentation in `quintal/error.rs`, `quartal/error.rs` and the StackError portion of `quintal/stack.rs`; do not change conversions, validation algorithms, StackKind/PcStack schemas or feature declarations. Immutable c5 confirms none of these three error enums currently derives serde; StackKind already does and uses snake_case. After accepted slice 02 revalidation, include all its new diagnostic variants, especially QuartalError::StackValidation(StackError), without a lossy string conversion or a duplicate private error hierarchy. HarmonizationError receives the same optional derives; the existing HarmonizeError derive then composes directly with all nested sources. Error objects are diagnostic records, not validated musical carriers: deserializing a reported out-of-range value is legitimate and must not attempt to construct a chord from it.

Keep Serde's existing externally tagged HarmonizeError convention and variant spelling. Do not introduce rename_all or new tags on these error enums; retain StackKind's already established snake_case. A concrete nested wire expectation after the approved checked-error predecessor is `{"QuartalOperation":{"position":2,"source":{"StackValidation":{"IllegalStep":{"kind":"quartal","index":1,"semitones":19}}}}}`. A quintal boundary source preserves signed `pitch` and `voice`, for example `{"QuintalOperation":{"position":0,"source":{"MidiPitchOutOfRange":{"voice":3,"pitch":129}}}}`. These shapes are proposed new error variants, not changes to existing HarmonizeError variant encodings. Error::source must still reach the same typed inner errors after round-trip; serde does not replace the Rust source chain.

Proof must compile all isolated no-default/midi/serde/all-feature library states, round-trip every variant of each diagnostic enum under serde, and round-trip HarmonizeError through both operation variants and the nested InvalidHarmonization variant. Assert exact literal JSON for the two examples above and typed matches for source kind/index/raw semitones19, signed pitch-1/129, voice index and position. Verify Error::source downcasts reach QuartalError then StackError, or QuintalError as appropriate; include outer result-construction Projection nesting too. Tests must not manufacture a genuine invariant failure in production by corrupting a canonical graph merely to obtain an error object: constructing diagnostic enum values in focused tests is sufficient. Revalidate accepted source bodies and all variants before issuing, but the integration choice and proposed path scope are settled here.

Recommend the private helper contract `shift_to_top(&VoicedChord, target: u8, position: usize) -> Result<Option<VoicedChord>, HarmonizeError>`. It checks target≤127 defensively and returns TargetMidiOutOfRange for an invalid target supplied internally. It checks that the top PC matches target%12; a mismatch returns `CandidatePitchClassMismatch { position, target_midi: u8, actual_top_pitch_class: u8 }`, identifying a programming/invariant failure in both debug and release instead of relying on debug_assert. Calculate signed delta and all four prospective pitches before casting.

For a valid matching target, prospective voices outside 0..=127 mean **Ok(None)**: this one selected recipe cannot be placed, and enumeration continues. In an ascending chord translated to a valid top only the bottom can underflow, but validate all prospective values rather than encoding the false claim that any u8 is MIDI. Ok(Some(chord)) requires the checked VoicedChord constructor. An unexpected constructor rejection after those checks propagates QuintalOperation, never candidate filtering. This Result<Option<_>> makes the only allowed skip explicit and avoids selectively swallowing a broad error enum that may acquire new variants.

Retain the public `NoCandidatesForPosition { position, top_midi }` variant. Rewrite its meaning/prose: the entire selected layer has no **playable finite placement**, not no abstract chord containing that PC and not an unreachable case. `candidates_for_top` returns an ordered vector, possibly empty; `harmonize_melody` returns this error at the first empty layer for k>0. TargetMidiOutOfRange is exclusively an invalid final target, not a valid target whose first recipe reaches below zero.

No public candidate API is added. Given target≤127 and ascending translated pitches, high target127 is safe when the bottom is nonnegative. Root/cycle reference construction remains safe-register modular preparation; final MIDI lifting is a separate exact physical operation.

## Independent finite candidate expectations

CDC's fresh pure-Python `artifacts/harmonization-prerequisites/derive_candidates.py` enumerates the 495 PC sets and legal modular fifth permutations, selects the lexical quintal traversal, reverses it for the paired quartal root, and uses integer nearest successor/predecessor on the infinite periodic scale. It imports no production implementation and runs no Rust. It derives 228 legal sets and complete per-target counts in `candidate-expectations.json`. The first playable target is 18 for quintal, 13 for quartal and 13 for Both. Each surviving tuple remains distinct.

| Exact target | Quintal | Quartal | Both |
| --- | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 |
| 13 | 0 | 12 | 12 |
| 14 | 0 | 31 | 31 |
| 17 | 0 | 72 | 72 |
| 18 | 4 | 76 | 80 |
| 20 | 26 | 76 | 102 |
| 22 | 64 | 76 | 140 |
| 23 | 76 | 76 | 152 |
| 60 | 76 | 76 | 152 |
| 127 | 76 | 76 | 152 |

For target14, the first quartal/Both surviving tuple is [0,4,6,14]. QuintalOnly legitimately has no candidates. This future increment explicitly **owns updating/removing slice 02's temporary target14 retained-abort regression**: QuartalOnly and Both must succeed with those finite candidates; QuintalOnly must return NoCandidatesForPosition, not the earlier TargetMidiOutOfRange. Preserve that prior regression/report as history of its bounded scope; do not rewrite its issued prompt or claim the policy was already repaired in slice 02.

At future verification, compare all 128×3 public single-note results (k≥152, offset0) against independently derived ordered tuples, not merely these selected counts or the implementation's own reference cycles. The saved script exposes the derivation and selected literals; the eventual consumer/oracle should compare complete candidate tuples from that derivation as well as counts, strict MIDI order, distinctness and top equality. No proof claims all conceivable OTH voicings are enumerated: this is exactly the two selected cycles.

## Valid result construction and wire ingestion

Make only the dependent result fields private. Recommend:

```rust
impl Harmonization {
    pub fn new(chords: Vec<VoicedChord>) -> Result<Self, HarmonizationError>;
    pub fn chords(&self) -> &[VoicedChord];
    pub fn per_step_movements(&self) -> &[u32];
    pub fn total_movement(&self) -> u64;
}
```

`new` rejects an empty progression, rejects any chord whose PC projection fails, and rejects any projected set outside the canonical OTH family. It accepts generic ascending MIDI spacings of a legal OTH set; it does not falsely require one of the harmonizer's eight selected reference representatives. This preserves a useful public progression constructor without weakening what functional classification assumes. Request-specific melody length/top matching belongs to harmonize_melody, since the independent result does not retain the original request.

The constructor derives every edge cost using existing assignment-optimal four-voice L1, then a checked total. Recommend public `HarmonizationError` variants `EmptyProgression`, `Projection { position: usize, source: QuintalError }`, `NotOthChord { position: usize }`, and `MovementOverflow { position: usize }`. Preserve lossless source chaining. These do not privatize unrelated raw result-like records such as MatchedPathway/Trajectory, whose fields have no mutation-dependent cache in their present use.

Keep per-edge u32 (four MIDI voices bound it by 508); widen total and DP PathState/final cost to u64, with checked addition returning MovementOverflow through `HarmonizeError::InvalidHarmonization { source: HarmonizationError }`. This is an intentional 0.7 return-type break replacing unchecked u32 accumulation. It preserves every currently representable correct cost and ranking; no wrapping, saturation, fixed arbitrary melody limit or discard of an expensive path is introduced. Test the overflow helper using literal near-u64 values rather than allocating an impossible melody. The existing fixed-four-voice distance function and its public u32 return stay unchanged. This choice does not depend on the separate generic symbolic-note voice-leading repair.

Wire output retains exactly `{"chords":[...],"per_step_movements":[...],"total_movement":...}`; total remains a JSON nonnegative integer but may now exceed u32. Under the optional serde feature use checked VoicedChord ingestion followed by Harmonization::new, and reject supplied cache arrays/totals that differ from the computed values. Reject empty, non-OTH, malformed carrier, unknown/duplicate fields, wrong per-step length/value and wrong total. Do not silently overwrite dishonest supplied caches. Valid historical result objects preserve their shape and round-trip. Do not add a melody field, perspective label or new schema dependency.

All internal Viterbi production and functional unit fixtures must use this checked constructor. Current functional tests fabricate zero costs for changing chords; replacing these with actual constructor-derived facts is necessary, not a weakened invariant. Public functional signatures remain infallible because every reachable Harmonization has validated OTH chords. Remaining `expect` uses, if retained, must be justified solely by that private construction/checked wire invariant, with a proof test that external callers cannot mutate fields into an invalid state. No public unchecked constructor or mutable slice accessor is added.

## Preserve dynamic programming, ranking and ties

Retain the current k-best layered DP and four-voice edge definition. Do not replace them with a new search/optimization or generic assignment framework. Preserve iteration order, stable cost sorting and truncation points; filter only the infeasible candidate placements described above. With canonical lexical chord enumeration, quintal-before-quartal visits and survivor order preserved, safe-register inputs retain the same ordered candidates and returned paths.

The actual tie behavior follows stable incoming enumeration by previous-candidate index then previous retained-path order, and final enumeration by last-candidate index then retained-path order. Equivalently, among equal-cost paths the existing order compares candidate-index sequences from the final layer backwards (colexicographic order). Preserve this rule deliberately; do not substitute forward lexical MIDI tuples, add a random/hash ordering, or collapse equal-cost distinct paths. Candidate indices refer to the surviving ordered layer, not to abandoned recipes.

Prove this claim with small literal layers that have differing nonzero edge costs and ties, enumerate all paths independently, and sort by `(total_cost, reversed_candidate_indices)` for expected exact path order. Also retain the accepted exhaustive three-layer 76³=438,976 path comparison at targets [60,64,67], k50: expected costs start with 25 paths at14 followed by25 at15, with distinct returned paths and exact per-step/total facts. Check more than monotonicity. For low targets use independently derived filtered layers and a bounded complete path oracle to prove filtering composes with the unchanged optimizer. Include k1, k larger than all available paths, repeated identical melody targets, single layers, k0 and no feasible layer.

Internal `top_k_viterbi` becomes Result-returning only for checked cost/result construction; the path recurrence and stable tie policy do not change. Retain its existing harmless empty-layers/k0 return of Ok([]); public empty melodies are rejected earlier. The public builder never passes an empty individual layer. Do not claim success if an invariant failure is mapped to an empty result.

## Caller migration, proof and future usable boundary

`mod.rs` owns request/errors/private result factory/checked serde and public docs; canonicalize owns the two-pass raw/target contract; candidates owns reference checked propagation and explicit optional placement; viterbi owns checked cost widening and construction; functional migrates getters and honest fixtures. The real example migrates all field reads, comparators and MIDI traversal to getters, retaining its explicit functional sorting. README and all doctests migrate actual expressions and public error examples. The complete integration suite preserves safe-register behavior and adds the finite boundary cases. No unrelated source/manifest/Make/CI/dependency/lock or historical planning edits are needed.

Recommend one coherent usable increment: input/finite candidate correctness plus result invariants and checked DP costs, with all callers migrated together. A partial catch-and-ignore patch without raw validation/result repair is not the endpoint. If accepted predecessor drift makes this exceed one contributor context with a fix loop, subdivide before issue into checked result/caller construction followed by request/candidate filtering, preserving all obligations and making each intermediate contract explicit; do not create those slice directories or issue either packet now.

Future validation must include independent complete 128×3 tuple comparisons, literal low-target and raw/offset precedence cases in debug/release, the two DP oracles above, valid/invalid wire objects and actual public mutation-privacy compilation, functional pathway/trajectory preservation, full real README fences and actual example movement/functional/MIDI routes. Parse exported SMF to compare the valid expected physical pitches rather than trusting printed text or u7 masking. Residual example argument/tempo errors remain separately tracked until their own repair. Then run prescribed native workspace tests, isolated library feature states, lint/docs and truthful direct coverage floor against the exact candidate; a successful metric does not replace the mathematical/error tests.

Applicable current Rust guidance: API-20/EH require distinct recoverable invalid-request, expected placement absence and nested invariant failures; API-39/TD require valid private dependent result storage and validated serde; API-18 preserves optional serde; DC-01/DC-04/DC-05 require precise public domains, fallible conditions and complete executed examples. Testing/work-verification require independent expectations and pinned candidate provenance. Engineering-methods guide 07 requires accepted-source API/caller revalidation before the future exact prompt. No source/API acceptance, runtime candidate result or new framework gate is asserted by this design. Root review must settle this proposal, especially the explicit total-width migration and preserved tie rule, before any implementation assignment.
