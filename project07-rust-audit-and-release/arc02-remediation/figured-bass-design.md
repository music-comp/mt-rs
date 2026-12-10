# Provisional figured-bass realization repair

Status: stable CDC proposal for root review, 2026-12-08. This resolves recommended contracts for existing RUST-009/A06; it is not a CC assignment, accepted API, source repair or finding closure. No slice directory/prompt is created. CDC is Operator-selected OpenAI GPT 6.1 Sol High; eventual CC remains OpenAI GPT 6 Luna High with independent CDC review. Root owns transport/Git. Source reads use immutable `87f3d086df0ca023aa904a87db2cde8c0ff364da` Git objects only. No live `.7` read/build/source edit, current metadata slice record mutation or new dependency occurred. Stop promptly for root's frozen candidate review.

## Actual source and evidence

Complete owning `crates/mt/src/figured_bass/mod.rs` is 117 lines and its integration test is 130 lines; complete Scale/Mode/ScaleType owners were loaded. The two actual coverage tests were read with their enclosing definitions, including the false assertion that 6/4 implies a third and three upper voices. Current key-resolution/preferred-spelling production bodies were inspected to distinguish a PC spelling preference from a complete letter-based key map. The proposed shared sound, symbolic Note, checked producer and Scale pattern/accessor contracts were reloaded from `core-design.md`; they remain future contracts needing accepted-predecessor revalidation.

`artifacts/figured-bass-design-prerequisites/{query.json,callers.log}` retains the complete immutable lexical query: 32 hits across seven tracked paths, no exclusions. Its POSIX character classes explicitly match Figure literals. Actual public calls are eight integration tests and two coverage tests; no production library/CLI/example caller invokes realize. Module/test exposure already exists. This is a bounded complete caller projection, not a new whole-codebase audit.

Baseline realization truncates unequal lists, adds generic thirds/fifths even to 6/4 and seventh-inversion shorthand, drops compound octaves, approximates a chromatic bass by whole tones and respells targets through pitch class. Its narrow accidental/octet arithmetic can wrap or panic. Root's original theory consumer/output remain once under `../arc01-diagnosis/slice01-oth-representation/artifacts/root-independent-review/theory_oracles.rs` and `theory-oracles.log`: 6/4 adds B to G–C–E; 4/3 and 4/2/2 imply wrong tones; G3 with 10 yields B3 instead of B4; F# bass in C with 3 yields A# instead of A. Those are root's earlier baseline observations, not new CDC executions. This proposal supplies mathematical expected values, not a fresh Rust/candidate result.

The independently calculated `artifacts/figured-bass-design-prerequisites/literal-oracles.json` contains 18 selected public literal cases with spelling, register and sound, including reversed physical order and equal upper sounds. These are semantic expected fixtures, not library JSON wire records or Rust execution results.

The existing numeric realization feature is the boundary. No historical glyph parser, suspension/cadence interpreter, voice-leading/continuo solver, doubling policy, harmony-quality filter, MIDI-only restriction or new scale family is added. Figures refer to the supplied bass, not a reconstructed chord root. The useful output is the exact requested spelled tones in their specified register, or a recoverable error; it is not an optimized keyboard texture.

## Theory basis and numeric data meaning

OMT specifies the triad forms 5/3, 6/3, 6/4 and seventh forms 7/5/3, 6/5/3, 6/4/3, 6/4/2, with customary abbreviations. It also distinguishes accidental notation from interval numerals. [Open Music Theory: Inversion and Figured Bass](https://pressbooks.nebraska.edu/openmusictheory/chapter/inversion-and-figured-bass/), Triads and Figured Bass / Seventh Chords and Figured Bass / Other Figured Bass Symbols, checked 2026-12-08. The expansion table below implements those relationships; the numeric API choices around custom lists and accidental deltas are explicit software contracts, not a new claim about every historical notation convention.

Keep `Figure { pub interval: u8, pub accidental: i8 }` as a raw numeric request DTO. The interval is one whole interval number: a 10 means a tenth and a 53 means a fifty-third. The label “5/3” in this document means two records with intervals 5 and 3, never one record with decimal 53. No textual number/glyph parser is introduced.

Define accidental as a **relative chromatic semitone delta from that target letter's supplied key/mode default**. Zero retains that default; +1 raises it and -1 lowers it. This preserves the existing raised-third test, but corrects the field's misleading shorthand “1=sharp/-1=flat.” In D major an F-default third above D is F#: delta 0 gives F#, delta +1 gives F double sharp, delta -1 gives F natural. A natural sign is not generally delta 0, and a literal historical sharp/flat/natural glyph cannot be losslessly encoded by treating it as this integer without first considering the key. An orphan accidental can be represented explicitly as Figure 3 with a delta; no distinct glyph kind/state is invented.

Retain the exact target letter and final signed accidental, including doubles and larger representable alterations. Do not canonicalize E# to F or F double sharp to G. Explicit figured intervals have a written-letter meaning; the more limited spelling preference used elsewhere is not permission to erase it. Symbolic spelling, pitch class and absolute sound remain distinct.

## Public input, Result and exact errors

Recommend retaining the existing function arguments and changing only its result:

```rust
pub fn realize(
    bass_notes: &[Note], figures: &[Vec<Figure>], key_tonic: Pitch, key_mode: Mode,
) -> Result<Vec<Realization>, FiguredBassError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiguredBassError {
    LengthMismatch { bass_notes: usize, figures: usize },
    UnsupportedKeyMode(Mode),
    InvalidInterval { bass_index: usize, figure_index: usize, interval: u8 },
    DuplicateInterval { bass_index: usize, figure_index: usize, interval: u8 },
    AccidentalOutOfRange { bass_index: usize, interval: u8, accidental: i16 },
    OctaveOutOfRange { bass_index: usize, interval: u8, octave: u16 },
    NotAboveBass {
        bass_index: usize, interval: u8,
        bass_semitones: i16, upper_semitones: i16,
    },
}
```

Implement concrete Display/std::error::Error, with Send+Sync+'static; no nested source is needed for these scalar errors. All indices are zero-based. The raw figure_index refers to the original unsorted request. Physical errors identify the resolved interval, including an implied tone. No panic-only alias, String error, partial-result variant or new dependency is needed. The deliberate 0.7 migration is `let realized = realize(...)?;` or match the exact error; never replace failure with an empty or truncated line.

Binding proposed validation order:

1. Require equal outer lengths first. One empty side is LengthMismatch, and unequal nonempty lists are not analyzed as a prefix.
2. Validate supported key_mode even for two empty inputs. A supported mode with both lists empty returns Ok(empty); an unsupported mode returns UnsupportedKeyMode. All symbolic key tonics are legitimate numeric inputs; there is no MIDI check.
3. Before physical realization, validate every figure list in bass-index order. Within one list check all raw interval values first (0 is InvalidInterval; 1..255 are supported), then reject the second occurrence of any repeated interval number in original order, regardless of whether deltas agree. Do not combine conflicting/duplicate requests. Thus a later raw invalid figure is detected before an earlier physical-register failure. Keep full usize lengths/indices, never narrow vector sizes to u8.
4. Expand the complete shorthand list, then process bass positions in order and resolved intervals in numeric ascending order. For each tone compute in wide integers, validate final accidental range first, written octave range second, then strict sounding-above-bass. Return the first such error, never a partial Vec; borrowed inputs remain unchanged.

Every positive u8 interval is allowed as a compound numeric interval; no arbitrary octave/figure cap is added. A 256-entry list necessarily contains a zero or duplicate and reports the actual raw fault/index, not a wrapped length. Large absolute sound is not itself an error when the chosen symbolic Note fits its i8 accidental/u8 octave and sounds strictly above its bass.

## Exact whole-list expansion

Use the complete set of distinct supplied interval numbers to recognize shorthand, independent of input order. Explicit deltas stay attached to their supplied intervals; each newly implied interval receives delta 0. Sort resolved intervals numerically. Do not normalize a compound interval to its simple number before matching. Recommended cases:

| Complete supplied numbers | Resolved numbers | Meaning |
| --- | --- | --- |
| empty; [3]; [5]; [5,3] | [3,5] | Root-position triad; singleton3 preserves the existing raised-third/implied-fifth behavior, singleton5 retains its existing triad behavior |
| [6]; [6,3] | [3,6] | First-inversion triad |
| [6,4] | [4,6] | Second-inversion triad, **no implied third** |
| [7]; [7,5,3] | [3,5,7] | Root-position seventh |
| [6,5]; [6,5,3] | [3,5,6] | First-inversion seventh |
| [4,3]; [6,4,3] | [3,4,6] | Second-inversion seventh |
| [4,2]; [2]; [6,4,2] | [2,4,6] | Third-inversion seventh |
| Any other positive distinct complete list | Exactly that list, sorted | Custom/compound requests, no generic implied 3/5 |

For example [10] realizes only a tenth; [3,10] realizes both distinct requested intervals, even though their unaltered pitch classes match. [3,4,10] is not a 4/3 shorthand with an extra request: its complete unrecognized list means exactly 3/4/10, with no implied 6. A singleton4 likewise means exactly a fourth. This intentionally replaces the old indiscriminate fallback while preserving the common shorthand and existing singleton3/5 intent. A caller needing additional tones supplies them explicitly; there is no new custom-mode switch or parser ambiguity for CC to settle.

## Key defaults from actual supported seven-letter patterns

Support the seven diatonic Modes, HarmonicMinor and **ascending** MelodicMinor. Explicitly reject PentatonicMajor, PentatonicMinor, Blues, Chromatic and WholeTone: those current Mode patterns do not define one default for each of seven consecutive diatonic letters. There is no Octatonic Mode variant. Do not silently turn an unsupported mode into a chromatic scale or use a six-/five-note vector as seven diatonic degrees.

Reuse the accepted core Scale constructor and immutable interval pattern, not a duplicate production theory table. For supported Mode, select its existing ScaleType, Some(mode), Direction::Ascending; no Scale::notes call or physical scale register is required. The closed supported mapping has seven positive steps summing 12: seven diatonic rotations of [2,2,1,2,2,2,1], harmonic minor[2,1,2,2,1,3,1], ascending melodic minor[2,1,2,2,2,2,1]. Current Scale::new can fail only on its interval construction here, all values 1..3 are supported; the proposed core compatibility check also accepts these exact type/mode pairs and arbitrary symbolic tonic. A narrowly documented internal expect may use that finite proof, tested across all nine mappings. It is not an expect on user-selected physical register, and there is no silent Err-to-chromatic fallback. If the actually accepted predecessor changes those constructor conditions, resolve it before issue rather than inventing an unhandled key error.

Build a private letter→default-accidental map in a wide signed type, before choosing any output register. Anchor a symbolic Note(key_tonic,0) and use the proposed shared `absolute_semitones` helper. For degree j=0..6, the existing prefix distance selects a tone and j consecutive letters from tonic select its intended letter; that reference letter's octave is0 or1 depending on the letter wrap. Compare anchor sound+prefix with the corresponding natural-letter Note's shared sound to obtain its signed key accidental. This uses one sound formula and the actual Scale pattern, not a pitch-class lookup, a whole-tone approximation or KeySignature's preferred canonical PC spelling.

Keep this private map wide: a theoretical key may require an accidental outside i8 on an unused letter. Reject only when a requested output tone's final key-default+delta cannot fit i8; do not silently respell it or globally reject a usable numeric key merely because an unrequested letter would be unrepresentable. No public Key type is added. Harmonic/minor defaults mean the supplied named pattern, including harmonic minor's raised seventh and ascending melodic minor's raised sixth/seventh; this API does not separately model a historical key signature plus subsequent contextual alterations.

Independent expected prefixes for mode tests are Ionian[0,2,4,5,7,9,11], Dorian[0,2,3,5,7,9,10], Phrygian[0,1,3,5,7,8,10], Lydian[0,2,4,6,7,9,11], Mixolydian[0,2,4,5,7,9,10], Aeolian[0,2,3,5,7,8,10], Locrian[0,1,3,5,6,8,10], HarmonicMinor[0,2,3,5,7,8,11], MelodicMinor[0,2,3,5,7,9,11]. These are test oracles derived from the source patterns, not a competing production table.

## Exact letter, register, strict sound and output order

For bass written staff coordinate `L_b=7*bass.octave+letter_index` and resolved interval k, use `L_t=L_b+(k-1)` in i32. The target letter is L_t%7 and its **written octave** is L_t/7. Obtain that letter's key default, add the figure's signed delta in i32, then check i8 range before conversion; the complete computed value fits the proposed i16 error payload. Check written octave 0..255 before narrowing (the full raw request domain reaches at most 292, so u16 preserves the rejected value). Construct that exact Pitch/Note only after both checks. Use the shared sound helper on bass and result to require upper_sound > bass_sound.

Do not reduce a target to PC before assigning its written octave. Do not simplify its spelling, change its accidental modulo12, clamp, choose another register or add an octave to satisfy the above condition. If a key-default tone with the requested written interval is below/equal in sound because the bass or requested alteration is chromatic, return NotAboveBass. This is exactly where automatic lifting would conceal a false register/interval contract. Figure 1 is allowed numerically but passes only when its actual altered tone is strictly above: C4 in C with 1/delta 0 fails; 1/delta +1 gives C#4. B#3 in C with2/delta 0 asks for C4 at the same sound60 and fails, rather than returning C5 or treating the bass as PC0 in octave3.

Preserve each bass Note verbatim. Return one Realization per input position. `upper_voices` is ordered by resolved **numeric figure number**, not by sounding pitch/MIDI order, root stack, chord inversion traversal or an optimizer. Every successful tone is individually above its bass, but large independent deltas can reverse the order between upper tones or give them equal sounds. Preserve distinct requested intervals/tones; do not sort acoustically or deduplicate coincident sounds. For C4 in C, explicit3/delta +12 then5/delta 0 yields E with accidental+12 in octave4 at sound76, then G4 at67. Both are above60 and the vector is intentionally not physically ascending. [3/delta +12,10/delta 0] gives sounds[76,76] with different written records and is allowed. These facts must be stated on the public Realization field, not hidden in implementation prose.

## Literal public expectations

All ordinary rows below use C Ionian and zero deltas unless a different context is named. Names/octaves and sounds must both be asserted; a PC-contains test alone cannot establish spelling, register, ordering or absence of extra voices.

| Bass / figures | Exact ordered upper Notes | Absolute sounds |
| --- | --- | --- |
| C3 / empty or5/3 | E3,G3 | [52,55] |
| E3 /6 or6/3 | G3,C4 | [55,60] |
| G3 /6/4 | C4,E4 | [60,64], exactly two tones |
| C3 /7 or7/5/3 | E3,G3,B3 | [52,55,59] |
| E3 /6/5 or6/5/3 | G3,B3,C4 | [55,59,60] |
| G3 /4/3 or6/4/3 | B3,C4,E4 | [59,60,64] |
| B3 /4/2,2 or6/4/2 | C4,E4,G4 | [60,64,67] |
| G3 /7, existing positive | B3,D4,F4 | [59,62,65] |
| G3 /10 custom | B4 only | [71] |
| F#3 /3 (implied5) in C | A3,C4 | [57,60], chromatic bass preserves diatonic A letter |
| C3 /3 delta +1 | E#3,G3 | [53,55], no enharmonic respelling |
| D4 /3 delta 0,+1,-1 in D Ionian | F#4,F double sharp4,F4 respectively, each with implied A4 | Third sounds66,67,65; fifth69 |
| Cb4 /empty in Gb Ionian | Eb4,Gb4 | [63,66], bass59 |
| B#3 /empty in C# Ionian | D#4,F#4 | [63,66], bass60 |
| C10 /empty in C | E10,G10 | [136,139], legitimate symbolic Notes outside MIDI |
| C0 /255 custom | E36 only | [448], no raw-interval modulo reduction |

Add exact negative controls: length mismatch in both directions including one-empty; unsupported modes even with empty lists; raw 0 and duplicates with source indices; interval1/delta 0; equal B#3→C4 via2 in C; C4 figure2/delta-2 gives D double flat4 equal60, delta-3 below59; D-major default F# plusdelta127 reports accidental128; F-major B-flat target plusdelta -128 reports accidental-129; B255 with2 reports octave 256 and with255 reports 292. No debug/release wrap, alternate spelling/register or partially successful line. A later raw 0 must win over an earlier physical error under the stated preflight order. Include different permutations of shorthand/full lists, deltas on explicit vs implied tones, and nonrecognized compound lists that must not acquire generic3/5.

## Caller, report/wire and future delivery

Keep Figure and Realization public raw/request/report fields and existing optional serde keys/derives. Figure decoding may legitimately hold interval0 or a duplicate-containing request list; realize is the semantic validation boundary. Out-of-u8/i8 JSON values still fail ordinary serde. Realization is an editable report DTO, not a constructor-certified voicing: its deserialization does not prove that tones were produced by this function. Do not blanket privatize it or invent a validated Realization factory. No serialized FiguredBassError protocol is added; a caller handles Err before serializing the Ok Vec. Document those limits and the numeric order/strict-above guarantee of actual successful returns.

The future bounded edit scope is figured_bass/mod.rs, its existing integration test, the two owning figured-bass coverage tests in coverage.rs, and precise README/rustdoc Result/schema/ordering explanation. Public module/test wiring already exists. Migrate all ten actual test calls to handle Result and strengthen meaningful literal assertions. Replace coverage's false 6/4 implied-third count 3 with exact C4/E4 count 2; this is a required correction, not a coverage-only assertion that can survive unchanged. Retain positive empty, ordinary triad/inversion/seventh and raised/flat-delta intent, adding actual sound/spelling checks. There is no current CLI migration or new runtime dependency.

The actual eventual prompt must revalidate accepted core and metadata source, including the real Note sound helper, symbolic field/accessor policy, Scale constructor/pattern getters and optional serde. Core may already replace old physical Scale::notes plumbing, but the complete RUST-009 shorthand/key/letter/register/error repair remains this increment's duty. It removes the old PC-lookup/whole-tone fallback rather than commissioning a shared theory framework. No accepted current helper/API is invented here.

Applied current installed Rust rules in the ongoing planning context: API-39 validates raw lists before physical work; EH-01/04/10/19 uses typed recoverable errors; AP-09 permits only the proved closed Scale mapping expectation, never forced physical output; API-18 keeps optional serde while distinguishing passive DTOs; TD-05/AP-06 allows explicit raw request/report records; DC-01/04/05 requires precise public numeric/relative/error examples. Existing testing/work-verification rules require actual candidate public tests, all nine supported mode patterns/unsupported controls, both profiles and native feature/lint/docs/coverage gates in the eventual slice. Required reading/source context and application must be reloaded before issue; no candidate execution, acceptance or new global investigation is claimed by this proposal.


## Root adoption and public-error policy — 2026-12-09

Root read the COMPLETE canonical proposal and complete immutablecf6d5dd figured_bass owner, including its truncation/implied-tone/PC-approximation/narrow-register behavior. Root adopts the exact numeric-interval/relative-key-delta/whole-list-shorthand/written-letter-and-octave/strict-sound-above-bass/figure-order contracts, Result API and seven specified scalar error families/precedence. Figure and Realization stay passive public request/report records with existing optional serde; no serialized error protocol or unrelated validated carrier is introduced. New public FiguredBassError is #[non_exhaustive], with wildcard handling in external matches, matching the adopted extensible09 error policy; the separate07 VoiceLeadingError remains intentionally exhaustive.

Validation is per bass list: all raw values in that list before its duplicates, then next list; every list finishes before physical realization. This preserves earlier-list duplicate precedence over a later-list raw zero, while a later raw error still wins over an earlier physical failure. Physical output checks accidental range before written octave before strict sounding-above-bass; no clamp, enharmonic respell or acoustic sort hides the chosen written interval. The wide key map may contain out-of-i8 defaults for unused letters and rejects only requested final tones that cannot fit.

Root independently evaluated the nine stated literal prefix patterns with a literal natural-letter integer table over all7tonic letters/256signedaccidentals/7degrees:112,896 key-default entries, range[-129,128], combined with Figure deltas[-128,127] giving[-257,255]. This is integer design evidence, not Rust execution or future10 acceptance. It confirms i16 diagnostic accidental and u16 rejected-octave payload adequacy; symbolic Note results need not fit MIDI.

Actual accepted09/source/Scale-pattern/getter/error/README/consumer reconciliation remains required before any10 issue. Fresh selected CDC author is preparing the bounded four-path packet using immutable blobs, retained actual mandatory guidance and complete18 literal records. Root must fully inspect that final packet before publication/explicit transfer. No Source/native ownership, Source API change, new mode/notation parser, feature/dependency, partial semantic stage or higher acceptance is created by this adoption.

2026-12-09 Root completed full text review of the unissued10 prompt/plan/ledger in `/tmp/mt-rs-slice10-draft/`. Their respective SHA256 identities are `6ee31c8c6ab455d927ce27f683ec7de9c0b6ca0c1742ff1035359564fdff4fe1`, `8d742f46baeb67427d6ee953e7836eaccbccf684a49f6c83d8d0b118607ecf24`, and `ffd3a00c0f9c425209ffee78c8c8d9b6da63eff80d6cb0d3959fb7633c255f6c`. Root adopts the historical-baseline implementation/proof recipe: four-path guards, exactly seven scalar error families, per-list range/duplicate preflight before any physical work, whole-number shorthand, wide requested-letter defaults and exact written-register/numeric-order output, all18 literals/nine-mode/precedence/representability/passive-wire controls. Actual accepted09 and other predecessors, owning APIs/callers/full query population/README fences/lock, execution context and exclusive custody remain promotion holds. This is author-packet adoption, not formal10 issue, Source ownership, native execution or implementation acceptance.


## Root correction of future-prompt simultaneous-boundary witness —2026-12-10 UTC

The unissued10 prompt's E255/keyD/figure2 delta127 explanation mistakenly called its target octave256. E255+written2 is F255, accidental128 from F# plus127; only accidental range fails. To discriminate the already binding accidental-before-octave precedence, use B255/keyD/figure2 delta127: its target is C256 with accidental128, so return AccidentalOutOfRange {bass_index:0,interval:2,accidental:128} before octave failure. Root independently recomputed the D-major defaults and exact staff arithmetic after the static guide author caught the failed witness assertion. No API, error variants, precedence, source scope, canonical18positive fixtures or accepted-source behavior changes. The original unissued draft and its wrong sentence remain attributed history; Root-adopted current10 append supersedes that one claim before issue. No native result is claimed.
