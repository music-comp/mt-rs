# Core arithmetic, note production and parsing proposal

Status: stable provisional CDC proposal for root review, 2026-12-08. These are concrete recommendations, not accepted public API decisions, a CC assignment, source changes or finding closure. Revalidate the accepted slice 02 and 03 interfaces before issuing dependent work. No new slice directories are created by this proposal.

CDC: OpenAI GPT 6.1 Sol High. Source pin: `c5b8af857c3bfff3639cb44eff716b249dd5ce48`, read through immutable Git objects. No changing live `.7` files or target were read or built. CC-owned slice 02 records remain untouched. Root owns transport, Git and acceptance coordination; the eventual implementation contributor remains the selected OpenAI GPT 6 Luna High, with CDC independently reviewing.

## Purpose and evidence boundary

Repair RUST-005, RUST-006, RUST-007, the core portion of RUST-003, and RUST-015. Preserve the original accepted fourteen-finding audit as historical evidence; the current inventory is fifteen findings. Supplemental root executions are the existing `artifacts/root-spelled-register.md`, `root-spelled-producers.md` and `root-parser-edges.md`, not CDC runs. The earlier `core-coordinate-readiness.md` records the complete physical-note trace and literal oracles. This proposal resolves its open choices for review.

The repair must make a stored spelling and its written octave describe the same sound that conversion, interval generation and physical consumers use. A consumer-only MIDI fix would leave C# major storing B#5 at sound 84 while expecting 72. A producer-only fix would leave Cb4/B3 incorrectly twelve semitones apart in physical consumers. They must land together.

The OTH stack API and its sharps-only PC rendering stay under their accepted contracts. An OTH `base_octave` is an explicit numeric block, not a scientific octave attached to a written letter. This proposal does not add enharmonic spelling to OTH rendering, broaden counterpoint into a full stylistic validator, or implement an external MCP migration.

## Source and caller coverage

`artifacts/core-design-prerequisites/query.json` contains the revision, complete population and exact regex projections. Every tracked Rust/Markdown file under `crates/`, plus root README, was queried from Git. Complete first-query results were inspected: 150 source lines across 17 paths, 150 integration-test lines across 21 paths, and six example/README lines across three paths. Supplemental model construction/member queries yielded 137 source lines across 15 paths, 510 test lines across 26 paths and eleven documentation/example lines across two paths; these complete results were also inspected. Overlap is intentional. These are lexical overapproximations, not a compiler-derived call graph or a claim that every unrelated test was reread.

Full relevant owning bodies were read in the preceding readiness trace. For this proposal, the full Interval implementation through note production, Pitch modular/parser/Display bodies, Chord constructors/table/parser/Notes, Scale constructors/parser/Notes/absolute intervals, Note/Notes/parser, counterpoint, voice assignment, figured bass, harmony compatibility/diatonic/pivot, and parser quality/number/mode bodies were reloaded. Chord regex fixtures and all five G-major-ninth inversion arrays were checked. The query results include declarations, documentation, output records and OTH methods with coincident names; their dispositions appear below rather than being treated as changed core callers.

| Actual caller at c5 | Recommended migration and failure policy |
| --- | --- |
| `note/mod.rs`: MIDI method, textual parser, Notes defaults | One signed formula; checked MIDI; fallible producer/format/output defaults. |
| `interval/mod.rs`: up/down and chained note production | Signed target arithmetic; only final chosen spelling is converted into a Note; no octave wrap or partial sequence return. |
| `chord/mod.rs`: identify and slash-bass parsing | Use register-independent spelled chord tones/PCs for identification; do not call a physical producer and discard its octave or hide a producer error. |
| `scale/mod.rs`: identify | Build the PC view directly from the validated pattern and tonic, preserving candidate order and existing smallest-fit ordering. |
| `harmony/compatibility.rs` | Use the new chord PC view, then existing Scale identification; preserve its infallible PC query signature. |
| `harmony/diatonic.rs` | Use register-independent spelled scale tones from the same spelling helper as the producer; preserve Vec return, existing seven-mode restriction and degree/quality order. No `Err -> []` fallback for a new physical generation call. |
| `harmony/pivot.rs` | Compare chord PC views; retain its infallible PC matching behavior and original root spelling. |
| `figured_bass/mod.rs` | Replace its key-PC acquisition through `scale.notes()` with the PC view now. Its own sound/letter/figure and fallibility repair remains RUST-009; shared arithmetic is mandatory there. |
| `counterpoint/mod.rs` | Replace its duplicated absolute formula and reduce absolute differences modulo 12 before narrowing. The remaining rule/motion/length contract stays in RUST-010's independently usable repair. |
| `voice_leading/mod.rs` | Replace the duplicate absolute formula now; widened results and exact assignment land in the later bounded voice increment below. |
| `analysis/{roman,secondary}.rs`, `neo_riemannian/mod.rs` | Migrate private Chord field reads to getters. Preserve their PC/root operations; NR still constructs a new default-register chord rather than promising a physical inversion transformation. |
| `mt-cli/src/cli.rs`: run_scale/run_chord | Propagate the actual `format_notes()` error into the existing CLI error result. Keep usage/output handling under the separate CLI increment; no panic or successful empty result. |
| `lib.rs` crate example and README core examples | Show actual `?`/explicit handling and compile the real README fences as public consumers, including the MIDI-feature case. |
| `examples/{geodesic,orbit_progression}.rs` | Existing textual parse errors continue along their existing recoverable application path; corrected Cb/B# and typed MIDI errors must survive. Revalidate accepted slice 02 register handling before issuing. |
| Tests listed in both complete query logs | Add explicit `.unwrap()` only for fixtures whose representability is asserted, add negative/error assertions separately, and replace field reads with getters. Preserve positive theory, spelling, octave and feature tests. |

The complete earlier absolute-coordinate query additionally covered key signatures, common tones, harmonization MIDI canonicalization and OTH explicit numeric code. Their PC-only use is legitimate. New helpers must not route those operations through MIDI range checking. No production call to a changed method may be waived because its current grep hit is inside a comment or a test; the final implementation must rerun the complete queries and compiler checks against its actual baseline.

## 1. Symbolic storage and shared signed sound

Recommend retaining `Pitch { pub letter: NoteLetter, pub accidental: i8 }` and `Note { pub pitch: Pitch, pub octave: u8 }` as explicit symbolic records. Every combination is a representable written object. Do not restrict Notes to MIDI, change structural equality into acoustic equivalence, reject accidental -128, or change Note Display's existing pitch-only output. Adding an absolute helper is sufficient; a new generic coordinate type is unnecessary.

Recommend this default-feature API:

```rust
impl Note {
    pub fn absolute_semitones(&self) -> i16;
}
```

It returns `12 * (i32::from(octave) + 1) + natural_letter_offset + i32::from(accidental)`, widened before every operation, then safely narrows to i16. The complete Note domain is -116 through 3210, so i16 is sufficient. This is the MIDI coordinate origin, with no MIDI-range promise. `Pitch::as_u8()` remains `(natural + signed_accidental).rem_euclid(12)` in a widened signed type. It cannot be used in place of signed natural-plus-accidental when combining a written octave.

Use one crate-private helper to construct a chosen spelled Note from `(Pitch, target_absolute: i32)`. Solve `q = (target_absolute - natural - accidental) / 12 - 1`. Require exact divisibility and `q in 0..=255` before narrowing. Return `NoteError::UnrepresentableNote { pitch: Pitch, absolute_semitones: i32 }` otherwise. Do not silently simplify the spelling, shift the register or clamp. Infallible symbolic construction `Note::new` remains unchanged.

`Note::midi_pitch`, still behind the existing `midi` feature, becomes `fn midi_pitch(&self) -> Result<u8, NoteError>`. Return `NoteError::MidiPitchOutOfRange { absolute_semitones: i32 }` outside 0..=127. The textual `parse_midi_pitch(&str) -> Result<u8, NoteError>` remains available without that feature and uses the same formula with its signed textual octave widened before adding one. It can parse C-1 without requiring a stored negative-octave Note. Syntax failures retain InvalidPitch; a parsed, mathematically valid coordinate outside MIDI uses the new range variant.

Preserve existing natural/ordinary accidental controls. Required literal pairs: Cb4/B3 = 59, B#3/C4 = 60, B#4/C5 = 72. Preserve structural inequality and PC equality; same-PC negative controls Cb4/B4 and B#4/C4 differ by a full octave. C10 gives Err at 132, not 127; Cb-1 gives Err at -1; B#9 gives Err at 132. C32767 must return Err without an intermediate i16 overflow in either profile.

## 2. Modular Pitch operations and accidental extremes

Keep all existing Pitch-only operation names and signatures. Widen before addition/subtraction, use Euclidean remainder before narrowing, and preserve the existing canonical spelling/context choice. This covers `as_u8`, `transpose_up/down`, `from_interval`, `from_interval_down` and both contextual variants. A two-octave PC transpose of C is C in both directions. Raw Interval semitone_count can be any u8, so validate arithmetic over all 256 values rather than relying on `from_semitone`'s narrower constructor domain.

Keep `Interval` as a public descriptive record: semitone_count drives its chromatic action; quality/number/step describe the caller's interval interpretation. This supports the actual augmented-fourth/diminished-fifth uses and arbitrary explicit interval metadata without gratuitous privatization. `from_semitone` remains the canonical named-interval factory for 0..=24 and rejects 25; correct its stale twelve-semitone documentation. Physical generation need not assert that every custom metadata record matches the factory's preferred label. `invert` must use Euclidean modular arithmetic even for a raw 255 value. Preserve the existing special octave inversion convention. `simple` must produce a genuinely simple canonical distance for counts above twelve, with positive multiples of twelve represented as octave; do not subtract twelve only once for arbitrary raw counts.

Pitch parsing must accumulate in a wider signed type and reject immediately when a same-direction accidental run leaves i8 range. Exactly 128 flats (-128) is valid; 129 flats and 128 sharps are not. Repeated double-sharp tokens count by two. Mixed sharp/flat runs remain rejected. Display uses an unsigned magnitude obtained without `i8::abs`; -128 renders the letter plus 128 ASCII `b` characters in both profiles. PC conversion must return 0..11 for every NoteLetter × i8 accidental combination; test all 1792 pairs against independent integer remainder.

## 3. Checked physical interval and Notes production

Recommend changing these physical methods to `Result` while retaining names and collection order:

```rust
Interval::second_note_from(self, first: Note) -> Result<Note, NoteError>
Interval::second_note_down_from(self, first: Note) -> Result<Note, NoteError>
Interval::to_notes(root: Note, intervals: impl IntoIterator<Item = Interval>)
    -> Result<Vec<Note>, NoteError>
Interval::to_notes_reverse(root: Note, intervals: impl IntoIterator<Item = Interval>)
    -> Result<Vec<Note>, NoteError>
```

For a single step compute target S ± raw semitone_count in i32. Preserve the exact input Note for zero distance. Otherwise keep the method's existing canonical Pitch selection, but compute its written octave by the helper above. Do not derive octave carry from input PC. If that chosen output spelling cannot fit u8 octave, return the typed error; do not search for exotic alternate spellings to force success. Chained methods preserve the root and current forward/reversed interval order; return the first error without a partial Vec. The input values are immutable, so failure leaves caller-owned state unchanged.

Recommend the trait shape:

```rust
pub trait Notes {
    type Error: std::error::Error + Send + Sync + 'static;
    fn notes(&self) -> Result<Vec<Note>, Self::Error>;
    fn format_notes(&self) -> Result<String, Self::Error>;
    fn print_notes(&self) -> Result<(), NotesOutputError<Self::Error>>;
}
```

`NotesOutputError<E>` has `Production(E)` and `Io(std::io::Error)` variants with truthful Error::source. Formatting first completes generation; it retains exactly the current numbered pitch-only string. Printing writes that complete formatted value using a fallible stdout write. It does not declare all I/O failures successful; BrokenPipe policy belongs to an application caller. This avoids adding a new panic convenience method or silently swallowing Result. `Chord::Error = ChordError`; `Scale::Error = ScaleError`. Their nested Note variants and From conversions preserve the whole source, rather than flattening it into an unrelated parse error. This is a deliberate 0.7 trait break and downstream implementations must choose their one associated error and return Result.

## 4. Chord invariants, spelling and inversion anchoring

Recommend private Chord fields because its interval cache and inversion depend on its musical kind. Keep the existing six wire fields and their names. Expose copy getters `root`, `octave`, `quality`, `number`, `inversion`, plus `intervals(&self) -> &[Interval]`. Preserve `new(root, quality, number) -> Chord` and `with_inversion(root, quality, number, inversion) -> Chord`, including the latter's current explicit modulo-cardinality normalization for programmatic callers. All existing enum combinations have a table recipe, including suspended-extension fallback; retain that table rather than adding new unsupported harmony.

Provide `set_root(Pitch)`, `set_octave(u8)`, `set_kind(Quality, Number)` and `set_inversion(u8)`. All are infallible: root/octave are symbolic, kind recomputes the cache and renormalizes inversion, inversion normalizes modulo the new nonzero cardinality. Do not expose a mutable interval slice. Deliberately remove struct-literal/custom-cache construction; a caller who needs arbitrary note intervals uses Interval sequence generation, not an internally inconsistent named Chord. This is a concrete proposed break for root review, not a previously accepted requirement.

Recommend preserving established **bass-octave anchoring** for inversions. Correct the field/accessor documentation to say that octave anchors the first sounding bass's written octave; it is the root's octave only in root position. This agrees with the existing implementation and all five G-major-ninth octave arrays. Changing to root-anchored inversions would create an unnecessary voicing convention change.

Generate root-position cumulative absolute targets from the literal root formula and the existing step recipe. Choose each tone's existing letter offset (thirds, sus2/sus4) and its existing single-accidental-or-canonical fallback. Pair each chosen Pitch with its actual target S; respelling must not change S. Retain the original root spelling. Do not first construct an unnecessary canonical temporary Note that can fail before final valid respelling.

For inversion, rotate the spelled tones in the existing tone order. Set the first tone's written octave to the requested bass octave. For every following tone, retain its original unshifted relative target and add the least number of whole octaves necessary to put it strictly above the previous tone after the shared anchoring translation. Convert final chosen spelling/target pairs only after this wide calculation. Compound chords retain their existing third-stack order across rotation; this is not a new close-position compression or global voice optimizer. A zero inversion retains exact root-position cumulative targets. Finite symbolic register failure is a nested typed Note error, without wrap, clamp or register fallback.

The G-major-ninth controls remain, by inversion 0 through 4: `[4,4,5,5,5]`, `[4,5,5,5,6]`, `[4,4,4,5,5]`, `[4,4,5,5,6]`, `[4,5,5,6,6]`. Add actual sounding sequences as well as octave arrays: `[67,71,74,78,81]`, `[71,74,78,81,91]`, `[62,66,69,79,83]`, `[66,69,79,83,86]`, `[69,79,83,86,90]`. For inversion 2, rotate the original absolute targets to `[74,78,81,67,71]`, translate by -12 to anchor D4, then lift G3/B3 by octaves above A4; the result is D4/F#4/A4/G5/B5, with no pitch-class-based octave inference. The Cb major root-position result must be Cb4/Eb4/Gb4, with S 59/63/66. C# major seventh must include B#4 at 72. Keep the existing explicit double-accidental simplification policy, rather than adding a new spelling feature.

Add `Chord::pitch_classes_in_chord_order(&self) -> Vec<u8>` in the chord-tone order selected by its current inversion, not sorted-set order. Inversion rotates this ordered view; it does not change set membership. Retain duplicate PCs from extensions rather than deduplicating them; no terminal octave is appended beyond the actual chord tones. Build it from the same pattern and spelling helper without a register-dependent producer. Name/document it as ordered chord tones, not an OTH stack or set. Provide a crate-private spelled-tone view for identification and PC-only harmony helpers. It must be independently checked against actual successful note generation modulo 12, including inversions and boundary spellings.

## 5. Scale invariants and spelling-preserving register correction

Recommend private Scale fields for its dependent type/mode/direction/interval cache, with existing wire names. Expose tonic/octave/type/mode/direction getters and an immutable intervals slice. Retain the existing `Scale::new(...) -> Result<Scale, ScaleError>` signature. Provide infallible tonic/octave setters and a fallible `set_pattern(scale_type, mode, direction) -> Result<(), ScaleError>` which computes/validates before replacing any field; failure preserves the original object. Rebuild rather than expose mutable cache writes.

Recommend validating named mode/type compatibility explicitly: Diatonic permits None or its seven named rotations; each named HarmonicMinor, MelodicMinor, PentatonicMajor, PentatonicMinor, Blues, Chromatic and WholeTone type permits None or its identically named Mode; Octatonic currently permits None because there is no Octatonic Mode. Return `ScaleError::IncompatibleMode { scale_type, mode }` otherwise. Thus a pentatonic Locrian request is an error rather than a rotate panic or a silently normalized different scale. Retain None defaults and melodic-minor descending natural-minor intervals. Do not invent modal variants for unrelated scale types.

Compute cumulative signed targets in the existing ascending or reversed descending interval order. Retain the tonic spelling and key-signature preferred Pitch choice for the other tones. Recompute each written octave for that chosen spelling while preserving S. C# major must store B#4 at 72; Gb major must store Cb5 at 71. Ascending/descending production may fail at a symbolic register boundary, independently of constructor success. No MIDI check is involved.

Add `Scale::pitch_classes_in_traversal_order(&self) -> Vec<u8>` in the scale's ascending or descending traversal order, including the terminal octave duplicate of the tonic. Preserve repeated PCs rather than sorting or deduplicating this ordered sequence, and share a crate-private spelled-tone helper with physical generation and diatonic harmony. Preserve existing ordering, direction, key spelling and identification results. `absolute_intervals()` can retain its infallible Vec signature: private canonical patterns sum to twelve, so prefix distances remain factory-supported. Replace the raw mutable cache escape rather than adding a new panic path; keep its existing ascending-distance interpretation even for a descending scale, documenting that distinction.

## 6. Validated core serde without blanket DTO changes

All serde remains behind the existing optional `serde` feature. Note, Pitch, Interval and genuinely passive output records keep their legitimate scalar/enum shapes. In particular, symbolic Notes outside MIDI are valid serialized data; do not impose MIDI bounds on them. Their operations must be safe for the complete declared domain.

Chord decoding reads the existing root/octave/intervals/quality/number/inversion fields into a temporary wire struct. Recompute the canonical interval Vec from quality/number, require exact cached equality, and require inversion less than the nonzero tone count. Then construct the private value without physical note generation. Valid high symbolic octaves still decode and can later produce a recoverable range error. An otherwise valid C-major wire value with inversion 255 must fail deserialization, not normalize silently and not survive to rotate_left panic. Reject inconsistent/missing fields and unknown fields in these validated Chord/Scale wire records; valid old wire values retain the same serialization shape.

Scale decoding similarly validates mode/type compatibility, recomputes the direction-dependent pattern and compares the complete supplied interval cache before constructing. Do not accept a valid-looking cache paired with a contradictory mode/type or direction. Parent/graph serde belongs to slice 03 and must be revalidated there; this is the separate core boundary.

PitchClassSet already has private set storage. Keep `new(&[u8])` as its documented modular raw-pitch constructor and preserve deduplication. Manual Deserialize reads existing `pcs` values, requires each 0..=11, then collects into the set; do not silently normalize forged PC 255 on the wire. Duplicate/unsorted legitimate PC wire entries still become the same mathematical set. Its T/I parameters reduce modulo 12 before addition/subtraction so transpose/invert are total for every u8 parameter. Preserve Forte/normal/prime/vector behavior. Validate these semantics through public serde and existing set-class controls, not a private unchecked fixture.

Output-only VoiceMovement/VoiceLeading records are not inputs to the calculation. Their public fields are not blanket privatized merely to validate an attestation supplied by someone else. Document them as records of a calculation; their numeric field width changes below. Do not claim deriving Deserialize proves cached distance truth. The canonical calculation must generate truthful values.

## 7. Parser grammar, precedence and UTF-8 ownership

Recommend keeping existing public parser method names and `regex::Match` return shapes for compatibility. Prefix helpers return matches into the exact borrowed input they received, with byte offsets in that input. They must not trim inside and return offsets into a different subslice without the caller carrying that same subslice. Top-level Chord/Scale/MIDI parsers trim once and advance an explicit borrowed cursor. Slice only at char_indices or actual regex match boundaries. All malformed input returns Result/None without panics in debug or release.

The shared Pitch grammar is a case-insensitive A–G letter followed by a homogeneous run of existing accidental tokens: sharp `#`, `s`, `S`, `♯`, double sharp `x`, `𝄪`; or flat `b`, `♭`. `try_parse` and FromStr require the entire token and reject mixed accidental directions or any trailing nonaccidental text. `from_regex` instead recognizes the maximal anchored letter/accidental prefix and validates that captured prefix; trailing text outside that prefix does not itself invalidate recognition. Concretely, `try_parse("C#b")` returns None and `from_regex("C#b")` returns Err: both accidental characters belong to the maximal captured prefix, whose mixed directions are invalid, and the helper does not retry a shorter C# prefix. In contrast, `try_parse("C#minor")` returns None while `from_regex("C#minor")` returns C-sharp with byte span 0..2, leaving minor to the composed caller. The proposed prefix lexer recognizes the already documented S and ♯ tokens and checks the same numeric range, rather than silently stopping before an omitted Unicode token.

Recommend preserving the existing public **recognition/search** contract rather than turning these methods into whole-input validators. At c5, Pitch is an anchored prefix; Quality searches its anchored alternatives after leading trim; Number tries its ordered, unanchored regex alternatives; Mode mixes anchored and unanchored alternatives after leading trim. The helpers return the matched fragment, not proof that their entire input was consumed. Chord defaults an unrecognized quality/number to Major/Triad, and its slash parser defaults an unrecognized/nonmember bass to root position. Existing tests reject empty/nonnote roots but do not establish that arbitrary trailing text is rejected. A strict whole-input grammar would therefore be an additional behavior change without an audit witness requiring it. It is **not recommended in this repair**.

Keep the helper signatures and return Matches referring to their original borrowed argument. For Quality and Mode leading whitespace, use a capture of the actual token in the original input (or a position-aware equivalent); do not return a Match into an internally trimmed string and later apply it to an untrimmed caller. Preserve the existing anchoring/search policy and alternative order except the specific major-seventh precedence correction below. Number's unanchored search remains public behavior, including text preceding its recognized phrase. Do not silently add new token-boundary/full-consumption restrictions to those wrappers.

A composed parser owns the exact root, quality and number substrings it passes to each helper, then advances relative to that same substring. In Chord, the number search starts in the suffix of the *quality input* after its Match end, not at that byte number in the original full chord text. In Scale, the root is matched and sliced from the same once-trimmed input. Keep searches within the text before the first slash. Do not change accepted grammar merely to fix the origin bookkeeping.

Root accidental consumption remains maximal, as the current anchored prefix lexer does. Thus `CSminor` is C-sharp minor and `Dsm Eleventh` is D-sharp minor eleventh. The alias `s` can consume the start of an unseparated suspended word: preserve that existing lexical choice rather than inventing contextual root backtracking; document the unambiguous existing `C sus2`/`C sus4` forms. The newly repaired lexer adds the already documented `S` and `♯` alternatives consistently with try_parse. A caller wanting exact full Pitch consumption uses FromStr/try_parse, as before.

Retain the actual quality vocabulary: M/m are case-sensitive shorthands; maj/major, min/minor, diminished, augmented, half diminished/halfdiminished, dominant, sus2/suspended2 and sus4/suspended4 have their existing word forms and case rules. Preserve the remaining Number alternatives and their public search behavior, but place `major seventh` before the overlapping `seventh` alternative. `Number::from_regex("major seventh")` must select MajorSeventh. `Chord::from_regex("C minor major seventh")` is Minor/MajorSeventh after correct cursor advancement. Preserve tested `C Major Seventh` as Major/Seventh: its first major is the quality token and its remaining seventh is the number. Do not add an unrequested commercial chord-symbol vocabulary.

Preserve existing slash recognition policy in this correction: the first slash introduces a separately trimmed bass/inversion substring; a u8 numeric index uses the existing constructor's modulo-cardinality convention; a recognized Pitch selects the existing first exact symbolic chord-tone match, otherwise root position remains the historical fallback. A failed numeric parse, out-of-u8 text, empty/nonmember suffix or later garbage does not newly become a structured syntax error here. This proposal does not endorse that tolerant interface as a strict validator; its limitations must be stated. Root may commission a separate strict parser if desired, but it is not smuggled into fixing the proven UTF-8/offset/precedence defects. No new InvalidBass/InvalidInversion error variants are needed for this retained behavior.

Preserve Mode's existing recognized phrases, aliases, alternative order and per-pattern search anchors: major/ionian, minor/aeolian, the other five diatonic modes, har minor/harmonicminor/harmonic minor, mel minor/melodicminor/melodic minor, pentatonic/pent major/maj/minor/min, blues, chromatic and whole tone/wholetone. Derive the existing ScaleType from the recognized Mode. C♯ and CS must reach the same root PC as C# in composed inputs. Leading/trailing Unicode whitespace is trimmed at the top level, while a standalone helper's Match remains indexed into the exact original argument it received.

Keep legacy parse errors for unrecognized roots/modes. Add nested Note errors for physical production and IncompatibleMode for typed construction as specified above, with truthful sources; do not map those new failures into unrelated InvalidRegex variants. Public tests must assert the actual Match source/byte span and preserve examples of unanchored Number/Mode search and tolerant composed suffix behavior. Those positive controls distinguish an offset repair from an accidental grammar tightening.

## 8. Exact scalable voice assignment and widths

Recommend `minimal_movement(from: &[Note], to: &[Note]) -> Result<VoiceLeading, VoiceLeadingError>` with `LengthMismatch { from: usize, to: usize }` and `DistanceOverflow` variants. Check equality before handling empty inputs. Two empty slices return Ok with no movements and total zero. One empty side and every unequal length return LengthMismatch; no truncation, padding, insertion/deletion penalty or hidden register shift.

Recommend `VoiceMovement.semitones: i16` and `VoiceLeading.total_distance: u64`. The complete symbolic Note domain gives a maximum single difference of 3326, safely within i16. Accumulate each unsigned distance into u64 with checked_add; propagate DistanceOverflow rather than saturating, including for arbitrary voice counts. No hard four-voice limit is introduced.

Replace unbounded factorial permutation with exact monotone matching: sort `(absolute_semitones, original_index)` for each side, pair corresponding ranks, and place each resulting movement into its original source index. This is O(n log n) time and O(n) additional storage. Preserve the original from/to Note values including spelling. Sorting never mutates caller slices. Pair ordering is deterministic for equal sounds by original index; returned movement order stays the original from order.

The exact optimality reason is the uncrossing inequality for a≤b and c≤d: `|a-c|+|b-d| ≤ |a-d|+|b-c|`. Repeatedly uncrossing an assignment cannot increase L1, so rank matching attains the global minimum without enumerating n! candidates. This is an exact problem-specific algorithm replacement, not a wall-time speedup claim. Do not benchmark a factorial hang or introduce a benchmark suite to rediscover the inequality. The selected PF-01 contextual exception is explicit below.

Tie mapping deliberately becomes rank-stable, rather than the old incidental first permutation visited. For source [C4,C#4] and destination supplied as [D#4,D4], both possible assignments cost four; the recommended result maps C4→D4 (+2), C#4→D#4 (+2). For identical absolute sounds with distinct spellings, source/destination original-index ties remain stable. This affects mapping, never minimum cost, and must be documented as a 0.7 behavior change.

Required literal sums include four octave shifts from C0/C#0/D0/D#0 to C9/C#9/D9/D#9: four +108 movements, total 432, using valid MIDI notes throughout. Include the three boundary-spelling zero-distance pairs and same-PC/octave negative controls. Use an independent brute-force test oracle only for small bounded n, e.g. all selected cases through six voices, comparing costs rather than requiring a different tie policy. A larger deterministic twelve-voice public case plus algorithm/source review establishes that no factorial loop remains; it is not a timing benchmark or an unrun complexity measurement. Fix the existing test_min_l1 helper to use scientific `midi/12 - 1` where representable; do not retain a common-origin mistake as a claimed MIDI round trip.

## 9. Interactions that remain owned by other findings

The shared coordinate and fallible producer contracts must be used by RUST-009 and RUST-010, but their own rules are not silently accepted by this proposal. Figured bass must later preserve written bass carry, degree letter, key defaults and compound figures together: Cb4 in Gb Ionian with implied 5/3 has bass 59 and upper sounds 63/66; B#3 in C# Ionian has bass 60 and upper 63/66. Its existing shortest-length truncation and malformed figures require its explicit later Result policy. Replacing its scale-PC helper now must not waive that work.

Counterpoint uses the shared sound and wide difference modulo 12 immediately, so B#3 and C4 cannot acquire different crossing positions. Its P4/motion/parallel/unequal-length policy remains the dedicated 010 design; do not treat a fresh coordinate pass as closure of those rule defects. The actual subset of five documented rules remains the scope boundary.

The MIDI-related examples keep their own later 012 input/error/SMF obligations. No shared change may mask their invalid-128 behavior or claim all MIDI output is repaired. Likewise, core typed output errors do not replace CLI BrokenPipe/exit-code verification under 011. External MCP changes are outside this repository implementation.

## 10. Recommended delivery boundaries

Do not issue this complete proposal as one CC packet. The source reading, parser grammar, coordinated producer repair, serde and exact assignment exceed a comfortable single-contributor context with recovery headroom. Recommend three independently usable increments, detailed only after prior accepted interfaces are revalidated:

1. **Signed sound and checked production.** Shared Note sound and checked MIDI; total Pitch arithmetic/Display/extreme parsing guard; fallible interval/Notes production; coordinated Chord/Scale invariants, physical register correction, core serde and PC-only caller plumbing. This is the smallest coherent increment that avoids exposing the two cancelling producer/consumer errors. It includes CLI formatting propagation and actual README examples, not a library-only island. Covers 005, the numeric/serde portion of 007/core003 and 015. C# major/Gb major/Chord public composition is the difficult first proof. If source revalidation shows that full reading plus migrations cannot fit, split implementation mechanics within the same coordinated deliverable, but do not publish a consumer-only intermediate as a completed repair.
2. **Composed parser grammar.** Root/quality/number/mode/slash cursor ownership and preserved recognition/search semantics, major-seventh precedence, UTF-8 boundaries and documented accidental aliases. Uses accepted checked producers and errors, retaining all existing useful parser fixtures. Closes 006 and parser portions of 007. The accidental accumulator guard from the preceding increment remains in force; this does not repeat a full arithmetic repair.
3. **Exact voice assignment.** New Result/width/tie contracts and rank matching; all public callers/tests/docs migrated; independent bounded-cost oracle and wide literal cases. Closes remaining generic movement obligations in 007 and rechecks 015 at the real physical consumer. No changes to OTH fixed-four-voice L1 or harmonization register search are implied.

These are recommendations within existing A04 core work, not new accepted arc IDs or slice numbers. The project/arc ledger must not be marked done until the combined finding dispositions and independently reproduced gates actually support it. The remaining 009/010 interaction obligations stay explicitly open in their existing increments.

## 11. Proof, guideline application and issuance prerequisites

Fresh runtime acceptance is not claimed here. On eventual implementation, each increment runs its focused debug and release witnesses; library-only no-default/midi/serde/all-feature checks prevent workspace feature unification from hiding gaps. Preserve existing full workspace tests, lint, docs and the required direct coverage gate with actual results on the relevant candidate. Compile the *actual* edited README fences and crate examples; the first OTH slice already showed native rustdoc alone does not exercise a root README fence. Independent review must inspect source and literal fields, not compare two calls sharing the same defective formula.

| Reloaded authority | Applied recommendation and rationale | Observable proof |
| --- | --- | --- |
| engineering-methods 2.0.0, guide 07, full lines 1–524 | Resolve signatures, error and ordering choices before issue; preserve this as provisional until root assesses; separate coherent increments and revalidate caller baselines. | Complete per-increment manifest/intake/recipe with actual source identity before CC dispatch. |
| rust-guidelines 2.0.0, AP-06 AVOID / TD-05 MUST | Private dependent Chord/Scale caches; retain Note/Pitch/Interval and passive output records as explicit records rather than blanket privatization. | External construction/mutation surface and hostile core serde cases; unchanged legitimate symbolic data. |
| API-39 MUST, EH-03 SHOULD | Validate representation and register at the correct boundary, without imposing MIDI on all Notes or treating input errors as panics. | Low/high finite failures in both profiles; valid symbolic out-of-MIDI serde and typed MIDI rejection. |
| EH-04 MUST, EH-09 MUST, EH-12 SHOULD; AP-09/AP-54 AVOID | Named matchable errors, nested Note sources, no hidden empty-vector/panic fallback. Reuse the repository's manual Error style; adding thiserror solely for this repair is unnecessary. | Match exact variants/values and inspect Error::source; CLI and producer propagation tests. |
| TR-07 SHOULD | One associated producer error per Notes implementation, rather than a generic trait parameter that lets callers ambiguously choose errors. | Public generic Notes consumer and Chord/Scale implementations compile with actual `?` handling. |
| API-18 SHOULD | Keep optional serde feature and default-feature arithmetic independent of MIDI/serde. | Isolated library feature matrix plus malformed wire tests only when enabled. |
| DC-01/DC-04 MUST | Document symbolic/PC/absolute distinctions, bass anchoring, fallibility, recognition/search boundaries and exact tie behavior. | Compiled public examples plus source prose review; no claim that a doc-only render proves arithmetic. |
| PF-01 MUST, contextual exception proposed for review | Do not make a measured speedup claim or introduce benchmarking in this authorized scope. Exact uncrossing proof, n log n algorithm inspection and bounded independent cost comparisons justify eliminating an unbounded n! implementation. | Small exhaustive cost oracle and deterministic twelve-voice behavior; no hang benchmark. |

Current reload extents: engineering prompt-authoring guide 1–524 fully loaded in bounded outputs; engineering entrypoint fully loaded. Rust entrypoint and targeted current guide text were reloaded, including AP-06 152–186, AP-09 247–281, AP-54 1621–1653; TD-05 168–209; API-18 537–564 and API-39 1221–1260; EH-03/04 90–166, EH-09 329–369 and EH-12 444–493; TR-07 266–304; documentation 1–130; performance PF-01 1–42. The prior full audit's complete all-guide reading is retained historical evidence, not represented as another fresh complete audit. No unavailable or truncated text is counted as loaded; initial oversized reads were recovered through bounded sections.

Before any detailed CC assignment, root must review this proposal's recommended breaks and contracts; CDC must revalidate against the actually accepted 02/03 source, rerun complete caller projections there, and supply the concrete per-increment reading budget, allowed paths, nine-step execution spine and independent acceptance rows. Current source/target ownership remains with CC for slice 02. This file creates no new permission gate beyond the existing design and independent-acceptance workflow.

Author readiness: the proposed contracts and caller dispositions above are stable for root review. This is not an issued packet, accepted API or implementation attestation. Review can change these recommendations before any future CC assignment. CDC is holding this proposal while root prepares the frozen slice 02 source for independent review.


2026-12-09 Operator octave amendment: earlier numeric OTH MIDI-block preservation is superseded prospectively by project-plan.md Binding OTH scientific-octave correction and Arc02 A14/stableSlice15 (after06before07). Public octave4 must meanC4/MIDI60; direct MIDI arguments remain absolute. Existing source observations/accepted proofs retain historical identity. Revalidate this design's actual constructor/caller/example assumptions against accepted15 before dependent work; no present source correction or final gate is claimed by this note.
