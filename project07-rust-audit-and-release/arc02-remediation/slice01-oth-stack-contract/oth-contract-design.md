# Explicit OTH set, stack and physical voicing contract

Status: root-reviewed and approved concrete0.7 design; CC dispatch pending root snapshot. Authority: Operator P08 and RUST-001/relevant003. This deliberately changes ambiguous pre1.0 APIs; no external MCP implementation or archived-reference rewrite. Signatures below are the intended contract, not compiled source.

## Objects and direction

PcChord is an unordered four-element Z12 set, stored sorted/distinct0..11. pcs() gives canonical set order; constructing it from a recipe loses root/order. PcStack preserves an ordered traversal of four distinct PCs and a named kind. All forward intervals are upward modulo12: Quintal6..8, Quartal4..6. VoicedChord stores four strictly ascending absolute MIDI pitches; physical gaps need not form a legal root stack. QuartalVoicedChord selects a fiber traversal convention around that voicing, not a guarantee that every inversion has adjacent fourths.

| Object | Values | Meaning |
| --- | --- | --- |
| Fifth PCstack |[0,7,2,9] | C–G–D–A; upward mod12[7,7,7] |
| Its set |[0,2,7,9] | C,D,G,A; no implied stack intervals |
| Its dual stack |[9,2,7,0] | A–D–G–C; upward mod12[5,5,5] |
| Physical voicing |[48,55,62,69] | Explicit MIDI; upward physical[7,7,7] |
| Same voices descending |[69,62,55,48] | Signed physical[-7,-7,-7], not positive fourths |
| Distinct C-fourth stack |[0,5,10,3] | Set[0,3,5,10], not first set |
| Altered fifth stack |[0,6,1,9] | Steps[6,7,8]; dual[9,1,6,0] steps[4,5,6] |

PCrendering stays sharps-only: the fourth stack's numeric B-flat/E-flat classes print A#/D#. No letter-aware spelling is inferred. Physical reverse of MIDI[48,54,61,69] has signed[-8,-7,-6]; its modular dual is a different upward PCtraversal.

## Public API and validation

Add shared quintal/stack.rs, re-export these types from quintal and quartal:

```rust
pub enum StackKind { Quintal, Quartal }
pub struct PcStack { /* private kind and ordered [u8;4] */ }
pub enum StackError {
    PitchClassOutOfRange(u8),
    DuplicatePitchClasses,
    IllegalStep { kind: StackKind, index: usize, semitones: u8 },
}
impl PcStack {
    pub fn new(kind: StackKind, pitch_classes_in_stack_order: [u8;4])
        -> Result<Self, StackError>;
    pub fn from_intervals(kind: StackKind, root_pc: u8, intervals: [u8;3])
        -> Result<Self, StackError>;
    pub fn kind(&self) -> StackKind;
    pub fn pitch_classes_in_stack_order(&self) -> [u8;4];
    pub fn intervals_upward_mod12(&self) -> [u8;3];
    pub fn to_pc_chord(&self) -> PcChord;
    pub fn dual(&self) -> Self;
}
impl PcChord {
    pub fn quintal_stack(&self) -> Option<PcStack>;
    pub fn quartal_stack(&self) -> Option<PcStack>;
    pub fn quartal_stack_from_quintal(&self) -> Option<PcStack>;
}
impl VoicedChord {
    pub fn pitches(&self) -> [u8;4];
    pub fn pitch_classes_in_voice_order(&self) -> [u8;4];
    pub fn adjacent_intervals_upward(&self) -> [u8;3];
    pub fn pitches_descending(&self) -> [u8;4];
    pub fn signed_intervals_descending(&self) -> [i16;3];
}
impl QuartalVoicedChord {
    pub fn from_voiced(chord: VoicedChord) -> Self;
    pub fn into_voiced(self) -> VoicedChord;
    pub fn adjacent_intervals_upward(&self) -> [u8;3];
}
```

Keep existing PcChord.pcs(), QuartalVoicedChord.pitches()/inner()/as_voiced(), and VoicedChord.interval_structure() as a documented physical-gap compatibility accessor. Generic voiced chords need not have distinct PCs or legal OTHgaps; to_pc_chord remains a legitimate fallible projection. Protection/range validation of existing storage is increment02, not a claim of this increment.

new validates all PCs first, duplicates next, then widened signed rem_euclid12steps and legal kind domain; index0..2. from_intervals validates root and raw supplied intervals in the same domain before accumulating in u16/i16, reducing only the resulting PCs and delegating new. Do not normalize an invalid recipe19into7. Repeated-PC recipes such as6/6/6fail duplicate validation. dual reverses the ordered array and switches kind; reversal/complement proves validity and involution. No partial object or caller mutation on error. Small value types derive Debug/Clone/Copy/Eq/PartialEq/Hash/Ord/PartialOrd. StackError has meaningful Display and std::error::Error. No unsafe constructor, generic trait hierarchy or new dependency.

Under optional serde only, StackKind is exact snake_case "quintal"/"quartal". PcStack has this exact JSON shape:

```json
{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,9]}
```

Private representation plus manual/try_from Deserialize routes through new. Reject unknown fields, invalid kind, wrong length, PCs, duplicates and illegal steps. Never sort a PcStack during ingestion; preserve valid supplied root/order. Do not serialize/store an independent interval copy; accessor derives it. Existing set/voice serialization is distinct, handled in02. The new stack schema has no unchecked raw semantic entry path.

## Selection, compatibility and integration

quintal_stack chooses lex-smallest legal ordered tuple, matching current private legal_quintal_stacking/quintal renderer. quartal_stack independently chooses lex-smallest legal fourth tuple, matching current quartal renderer. quartal_stack_from_quintal is quintal_stack().map(dual), matching quartal_root. Preserve the distinct policies: set[0,2,6,8] gives independent quartal[2,8,0,6] versus reverse-selected-quintal[8,2,6,0]. Exactly13of228sets have this legitimate distinction.

One shared selector/legality implementation replaces the three permutation copies. PcChord.interval_structure and private legal_quintal_stacking delegate to quintal_stack. Renderers delegate to the corresponding stack accessor and preserve sorted-set fallback for valid nonstackable sets. Root constructors use their matching selection accessor. Existing base_octave stays MIDIblock12*block, explicitly distinct from Note scientific C4=60. Do not silently change register convention; finite range protection follows in02.

Remove these ambiguous0.6 names/exports and migrate every in-repository caller/test/doc in0.7:

- quintal::quintal_reading and ::quartal_reading;
- quartal::quintal_reading and ::quartal_reading;
- quartal::to_quartal and ::to_quintal;
- QuartalVoicedChord::quartal_interval_structure and ::quintal_interval_structure.

This supersedes the earlier tentative option of preserving quartal_interval_structure with changed semantics. The final proposed vocabulary makes callers choose physical gaps, modular PCdual or a fiber-direction wrapper. Native fourth construction reads adjacent_intervals_upward()==the supplied intervals. Old to_quartal(quintal_voicing) callers wanting complementary PCintervals use pc.quintal_stack().unwrap().dual(); callers wanting the quartal fiber convention use QuartalVoicedChord::from_voiced(vc). That wrapper conversion moves no notes and promises no fourth-root stack. into_voiced extracts a generic voicing, not a newly created fifth stack.

Keep explicit interval-complement/reversal helpers, orbit/fiber verifiers and pc_chord_quartal_intervals. Correct prose that calls positive reversed physical fifth magnitudes fourths. pc_chord_quartal_intervals delegates to quartal_stack_from_quintal, retaining its selected-root policy. Quartal fiber inversions may have non4..6gaps: do not impose root-stack legality on the wrapper or change the fiber algorithm to make tests pass.

Update crate/module rustdoc and active README with side-by-side set/stack/physical examples and0.7 migration. Include the actual external MCPpattern (sorted pcs mapped to chord_notes paired with stack intervals) as a library caller example, with explicit corrected accessor choice. No external file edits, letter-spelling feature, archived-reference changes or CHANGELOG.

## Discriminating proof

Use public integration tests under existing quintal/quartal test trees, plus serde-gated ingestion tests. Hand-derived table cases above reject sorting a stack, reversal-only or complement-only duals, and false physical-fourths claims. Include[7,7,8]→dual[4,5,5]as a second asymmetric case. Validate all supplied root/order values survive JSON round-trip; malformed payloads use actual serde_json, not direct private construction.

Independently enumerate all495four-PCsets/permutations in a bounded test oracle. Compare accessor legality/order with lex-smallest matching tuples rather than calling the same selector for expected values. Exactly228sets are legal and13independent/reverse-selected quartal choices differ; derive actual counts and assert the known mathematical baseline. Every accessor projects to the same set, intervals meet its kind, and dual is involutive. Native quartal roots agree with their selected stack in safe register. Renderers match their matching policy; nonstackable[0,1,2,3]returns None and preserves sorted fallback.

Test physical MIDI[48,55,62,69]and[48,54,61,69]upward/descending accessors exactly. Test a nonroot quartal fiber inversion whose adjacent gaps are outside4..6as a positive supported carrier, rejecting over-restriction. Existing228sets/600edges, canonical rendering strings, safe-register harmonization and useful examples stay intact. This increment does not accept centrality or finite MIDI boundary defects assigned elsewhere. Baseline audit consumers remain historical revision-scoped evidence; adapt candidate regression tests rather than overwrite their source/logs to fit the new API.

## Applied guidance and bounded discretion

CDC fully read installed Rust2.0.0; relevant sections were reread before design. TD-03(SHOULD) fits a reproduced semantic distinction; TD-05(MUST except plain records) protects the new stack without blanket DTOprivatization. API-39(MUST) routes constructor/serde through validation; API-18 keeps serde optional and does not license unchecked derives. EH-01/03/04/10/14/19 give recoverable concrete constructor errors and explicit domain/panic documentation. API-20/24/27 support inherent intermediate traversal accessors and actual examples. Testing01/03 require real public-path oracles/native gates, not extra permanent verification machinery.

Binding after review: mathematical object/direction, names/signatures, schema, errors, selection policies, removals and proof. Recommended: one shared allocation-free24permutation selector and validated serde helper representation. Local discretion: private helper names/layout and test factoring preserving these contracts. No asynchronous/resource lifecycle is introduced. A change in public semantics/schema/error/removal policy returns to CDC/root before affected implementation; CC must not silently select it.
