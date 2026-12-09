# Physical-note coordinate prerequisites for the core repair

Status: readiness facts for the accepted RUST-015 finding and its interactions with RUST-005/007/009/010. This is not a detailed CC assignment, a new audit, a source change or an acceptance gate. Public signatures, spelling policy, inversion register policy and invalid-length behavior remain decisions for the later source-specific core design review.

CDC: OpenAI GPT 6.1 Sol High. Date: 2026-12-08. All source inspection in this trace uses immutable Git objects at `c5b8af857c3bfff3639cb44eff716b249dd5ce48`. No changing live `.7` source or target was read or built; CC-owned slice 02 intake, ledger and report were untouched. Root's actual baseline executions are attributed separately below.

## Three different facts

A symbolic `Pitch` has a natural letter and signed accidental; a `Note` adds a written scientific octave. Its structural representation is distinct from both a pitch class and an absolute sounding pitch. For example:

| Written pair | PCs | Absolute MIDI-coordinate values | Physical movement |
| --- | --- | --- | --- |
| Cb4 and B3 | 11 and 11 | 59 and 59 | 0 |
| B#3 and C4 | 0 and 0 | 60 and 60 | 0 |
| B#4 and C5 | 0 and 0 | 72 and 72 | 0 |
| Cb4 and B4 | 11 and 11 | 59 and 71 | +12 |
| B#4 and C4 | 0 and 0 | 72 and 60 | -12 |

With natural-letter offset `L`, signed accidental `a` and scientific octave `o`, the absolute coordinate is `12*(o+1)+L+a`. PC is `(L+a) mod 12`. Equivalently, the absolute coordinate is `12*(o+1+carry)+PC`, where `carry=floor((L+a)/12)`. Cb has carry -1 and B# has carry +1. Reducing before combining the octave discards that information.

This formula is an independent mathematical oracle, not a selected new API. A checked MIDI conversion must additionally respect its documented 0–127 range. Generic symbolic storage and absolute comparisons need a separately reviewed domain policy. `Pitch::as_u8`, PC-only comparisons and key spellings still have a legitimate modular purpose. Its existing extreme-accidental arithmetic defects remain RUST-007; changing it into an absolute-note operation would break the distinction rather than repair it.

`Pitch::is_enharmonic_to` receives no octave and compares PCs. `Note` currently derives structural equality over spelling and octave; physically equivalent Cb4 and B3 need not become structurally equal. Note Display intentionally prints only the pitch spelling, and existing tests assert that behavior. The labels in this readiness note combine the fields explicitly; they are not a proposed change to Display.

## Complete query population and inspection scope

Supporting `artifacts/core-coordinate-prerequisites/identity.json` records the pinned queries. The production query returned 215 hits in 30 files; the test query returned 152 hits in 26 files; the supplemental producer/respelling query returned 35 hits in six files. All returned lines were inspected, including completion of the initial production preview through line 215. Query coverage does not claim that every unrelated test file was reread in full.

Full relevant owning bodies were loaded: Note conversion/parser and Display; Pitch modular conversion/transposition helpers; both absolute-pitch consumers; interval up/down and note-sequence construction; complete Chord and Scale `Notes` implementations; complete figured-bass realization/helpers; key spelling resolution; and the PC-only analysis/harmony/NR bodies listed below. Actual loaded extents are listed at the end. The earlier complete audit remains separate historical evidence for unchanged source. No fresh Rust execution occurred for this trace.

## Direct absolute consumers and note producers

| Owner at the pin | Actual data flow | Readiness consequence |
| --- | --- | --- |
| `note/mod.rs`, `Note::midi_pitch` | Calls `Pitch::as_u8`, adds `12*(octave+1)`, then clamps to 127; gated by `midi` | Preserve accidental carry first; separately settle the public checked-range API under 007. Parser and non-MIDI consumers must not be left behind. |
| `note/mod.rs`, `parse_midi_pitch` | Parses a signed textual octave, combines it with reduced PC, returns `Result<u8, NoteError>` | Same carry defect; current range contract already rejects out-of-MIDI results. Text can express octave -1 although stored Note uses `u8`. |
| `voice_leading/mod.rs`, `absolute_pitch` → `permute` and final movement construction | Uses `12*written_octave+PC` for assignment cost and signed movements | A constant origin offset alone cancels in differences; the missing accidental carry does not. Fixing only the final movement field leaves the chosen assignment wrong. |
| `counterpoint/mod.rs`, `absolute_pitch` → interval class, initial above/below relation and crossing checks | Same reduced-PC-plus-written-octave formula | Shared correct coordinates are a prerequisite to 010's motion/crossing checks. Ordinary octave errors can leave interval class unchanged while changing order or motion. |
| `interval/mod.rs`, `second_note_from` and `second_note_down_from` | Builds a new canonical Pitch and derives octave change from reduced input PC | Couples 015 to 005's negative/compound arithmetic. Even a zero-semitone operation on Cb/B# can lose a whole octave. |
| `interval/mod.rs`, `to_notes` and `to_notes_reverse` | Chains those operations from a stored root Note | Chord/scale producers inherit the coordinate issue; all in-range sequence steps need composition checks. |
| `chord/mod.rs`, `Notes::notes` | Generates interval notes, assigns letter-based spellings, rotates inversion, normalizes octaves and reconstructs rises from PC order | Correcting the final MIDI converter is insufficient. Spelling plus written octave must still describe the intended sound; inversion anchoring needs an explicit later design decision. |
| `scale/mod.rs`, `Notes::notes` | Generates ascending/descending interval notes, then replaces each non-tonic Pitch with key-preferred spelling without adjusting octave | C→B# and B→Cb respelling must preserve absolute sound. Existing preferred spellings can be retained with the correct written octave. |
| `figured_bass/mod.rs`, `realize` | Reduces bass to PC, chooses target PC and adds 0 or 1 to the written bass octave from a PC comparison | Must coordinate with 009's letter/key/compound-figure repair; numeric octave comparison is not proof an upper voice sounds above an altered bass. |

These are all production sites in the pinned query that combine written Note octave with accidental-bearing pitch information, directly or by reconstructing note labels. Note construction/Display and the stored Chord/Scale octave fields are also accounted for. The helper functions inside each row were read in full, rather than classifying a grep hit alone.

## Legitimate PC-only uses and downstream clients

The remaining production files have explicit dispositions:

- `analysis/roman.rs` and `analysis/secondary.rs` compare harmonic roots/degrees modulo 12; their inputs to those comparisons are Pitch values, not written-note registers.
- `harmony/common_tones.rs` documents PC membership and preserves spelling from its first argument. `harmony/diatonic.rs` and `harmony/pivot.rs` compare PC content. They call note producers but intentionally discard register for these harmonic queries; retain their accepted PC results while correcting producer coordinates.
- Chord identification/from-string/from-interval, Scale identification, and `Interval::between(Pitch, Pitch)` operate without absolute Note register. Pitch transposition and preferred-key spelling helpers also return Pitch values. Their modular arithmetic is not itself an 015 error; compound/overflow problems already assigned to 005/007 remain separate.
- `neo_riemannian/mod.rs` transforms a harmonic root PC and constructs a new Chord at the constructor's default register. It does not promise a physical voice-preserving transformation. Do not impose absolute-register preservation on that PC operation without a reviewed behavior change.
- `harmonize/canonicalize.rs` accepts explicit `PitchClasses` or MIDI `Pitches`; the separate `melody_octave` option intentionally lifts a PC to MIDI. There is no written letter/accidental to recover. Its raw-MIDI/range defects remain 008, not 015. `harmonize/{candidates,functional,mod}` hits are MIDI/register handling, reference comments or tests.
- Quintal/quartal constructors, fiber/types/voicing/verification and the ridge example use explicit PC sets or numeric MIDI blocks. Their `base_octave` convention is not the scientific octave attached to an accidental-bearing Note. Preserve the accepted OTH distinction and the in-progress checked-operation scope.
- Geodesic and orbit-progression examples inherit written-pitch parsing through `parse_midi_pitch`. Their MIDI-to-name helpers start with an absolute numeric pitch and produce a canonical sharps-only name plus `midi/12-1`; they are not losing an input accidental. Harmonize-melody's equivalent output helper has the same legitimate role. OTH PC-only renderers remain outside a new letter-aware spelling feature.
- The library example constructs a symbolic Note directly; it performs no absolute conversion. No `mt-cli` source hit combines written octave and accidental in this query. Its chord/scale command paths can consume corrected note producers, but no new CLI coordinate implementation is inferred.

## Producer/consumer composition is independently reproduced

Root's actual public runs against immutable 0.6 are preserved once in `artifacts/root-spelled-register.md` and `artifacts/root-spelled-producers.md`. The core source inputs in this trace are unchanged between that baseline and the c5 pin. CDC performed source tracing and independent literal calculation, not those Rust executions.

The producer witness is especially important. Ascending C# major currently stores B#5 but the old MIDI conversion reports 72, masking the fields' literal value 84. Gb major stores Cb4 and the old converter reports 71, masking its literal value 59. C# major seventh has the same B#5 issue. Cb major triad stores Cb4/Eb5/Gb5. A consumer-only correction therefore exposes, rather than repairs, the wrong producer fields.

Literal root-position/ascending controls, using already existing preferred spellings:

| Object | Required absolute sequence | Relevant written label |
| --- | --- | --- |
| C# major from C#4 | 61, 63, 65, 66, 68, 70, 72, 73 | B#4 at 72 |
| Gb major from Gb4 | 66, 68, 70, 71, 73, 75, 77, 78 | Cb5 at 71 |
| C# major seventh, root octave 4 | 61, 65, 68, 72 | B#4 at 72 |
| Cb major triad, root octave 4 | 59, 63, 66 | Cb4, Eb4, Gb4 |

The supporting literal cases evaluate these fields independently and also compare their sound with the existing major/chord interval recipes. They do not select a new general spelling or inversion policy. A useful test checks fields, PC content and final physical conversion separately, so two wrong operations cannot cancel.

## Existing tests and discriminating follow-ups

The relevant existing tests have useful, bounded proof:

- Note unit MIDI tests cover naturals, C#/Db/F# and ordinary Unicode flats/sharps, plus an explicit clamp test. They do not test Cb/B# register carry; the clamp expectation must be revisited under the reviewed 007 API policy.
- PitchSymbol tests correctly equate B# with C and Cb with B at the PC level. Note tests distinguish structural spelling and test that Display omits octave. These are not evidence that equal PCs with equal written octaves have equal absolute sound.
- Chord and scale helpers commonly assert only `note.pitch`. Existing C# major-seventh and Ab-minor/Cb spelling tests therefore miss the wrong octave labels. Natural-key octave tests and G-major-ninth inversion octave arrays also exist and must be reconciled, not erased when the register design changes.
- Voice-leading tests cover natural-note costs/direction and empty input. `test_min_l1` converts MIDI to Note with `octave=midi/12`, one scientific octave high. Its paired distance comparison still passes because a common origin shift cancels. It is not an independent absolute MIDI round-trip oracle.
- Counterpoint tests exercise natural-note crossing and common consonances; no boundary-spelling physical equivalence is asserted. Figured-bass tests mostly assert upper PCs, plus one weak comparison of octave numbers, not actual sounding heights.
- Interval tests cover simple movement and sequence order, but the test named octave descent uses E→C and G→C within one octave. Existing 005's independent 300-case witness remains necessary, now extended to spelled C/B boundary inputs.

Discriminating future cases, without selecting new public signatures:

1. The three zero-movement pairs above must have equal absolute sound and zero single-voice movement, while their symbolic fields can remain distinct. Include Cb4/B4 and B#4/C4 as same-PC but one-octave negative controls.
2. A zero-semitone operation preserves sound for Cb4 and B#4. An octave up from Cb4 has absolute value 71; an octave down from B#4 has 60. Test compound descent from boundary spellings against signed integer arithmetic, in both profiles, rather than round-tripping through the same defective helper.
3. Textual Cb-1 has absolute value -1 and B#9 has 132; the existing parser's MIDI-range contract rejects both. This does not imply a stored Note can have a negative `u8` octave. Out-of-MIDI symbolic Notes require the later public conversion decision.
4. Counterpoint control: cantus `[C4, C4]`, counterpoint `[B#3, G4]` has exactly the same sounding pitches as counterpoint `[C4, G4]`. Respelling the opening unison must not invent voice crossing. This tests the documented physical rule subset, not a new full-style/Fux policy.
5. Figured-bass interaction: Cb4 in Gb Ionian with implied 5/3 has bass sound 59 and upper sounds 63/66; B#3 in C# Ionian has bass 60 and upper 63/66. Test sounding register alongside the separately reviewed key/letter spelling and implied-figure semantics. Compound figures need separate octave checks; a simple register error can accidentally cancel a compound-interval omission.
6. Combine repaired producer fields with conversion and physical consumers in one public test path. Preserve symbolic input/output spellings according to the eventual reviewed policy; do not replace assertions with PC-only comparisons.

## Consequential decisions still open

- The exact checked MIDI API and migration from `Note::midi_pitch -> u8` clamping: return convention, names, compatibility and feature exposure require review. `parse_midi_pitch` is available without the MIDI feature, while the Note method is gated; shared physical arithmetic cannot accidentally make default-feature counterpoint depend on MIDI.
- The supported symbolic Note domain and recoverable behavior for interval/producer results outside that domain. Current fields allow octave 0–255 and accidental -128–127; a mathematical coordinate spans -116 to 3210, so a pair can differ by 3326. These are conditional bounds from current storage, not a proposed public range policy. Movement widths, checked totals, serde compatibility and arbitrary voice counts must follow the reviewed domain under 007.
- How fallible interval/note generation integrates with the existing infallible `Notes::notes -> Vec<Note>` trait, Chord/Scale callers and serde invariants. Do not choose a new trait/API or a panic fallback in this readiness record.
- Existing key/letter spelling behavior, including Chord's explicit fallback when a double accidental would be required. The current symbolic tests document useful behavior; preserving sound does not automatically authorize a new spelling algorithm.
- Chord inversion register anchoring. The field says root-note octave, but the current method normalizes the rotated bass and existing tests assert specific arrays. This must be settled explicitly before changing those expectations; the literal controls above deliberately use root position.
- Empty and unequal input behavior for voice leading, counterpoint and figured bass. The current methods truncate with minimum length (voice leading also returns zero when only one side is empty). The later core/009/010 designs must settle invalid-length policy, error/result shapes and deterministic assignment ties; no choice is implied here.
- Placement and visibility of shared absolute arithmetic, coordinated through core, figured bass and counterpoint. An internal common calculation may avoid formula drift, but this record does not select new public types/signatures or merge the independently usable repair slices.

## Evidence extent and readiness limit

Current source body reads include Note lines 1–110 and 130–225; Pitch lines 62–244; Interval lines 232–397; Chord lines 1–155 and 250–355; Scale lines 1–110 and 111–215; KeySignature lines 1–205 and 205–400. Voice-leading, counterpoint, figured bass, harmony common-tones/diatonic/pivot, Roman/secondary analysis, neo-Riemannian transformation and melody canonicalization files were read in full. Source input hashes are recorded with the literal calculations.

Fresh test-body reads include complete `test_voice_leading.rs`, `test_counterpoint.rs`, `test_figured_bass.rs`, `test_note.rs` and `test_min_l1.rs` files; Chord test lines 1–83; chord-enharmonic lines 1–220 (relevant complete spelling/inversion/equivalence tests, with a later extension test beginning outside the claimed conclusions); Scale test lines 1–94 and 338–360; key-signature test lines 160–195 and 475–565; PitchSymbol test lines 40–90; interval test lines 1–82 and 155–219; Pitch extreme-octave test lines 190–217. All 152 matching test-query lines were inspected; unrelated files retain only the earlier full-audit reading, not a fresh full-file claim here.

`derive_cases.py` and `literal-cases.json` preserve the independent natural-letter calculation and hand-selected examples. They are not a product test suite, a new benchmark or proof that source now behaves correctly. This trace is ready to inform the future accepted-source core design; actual API decisions and implementation/independent runtime gates remain outstanding. Slice 02 continues under its existing exclusive source/build ownership.
