# Slice01 · Read and compare

[Arc](../arc-plan.md) · [Arc ledger](../ledger.md) · [Slice ledger](ledger.md) · [Assignment](cc-prompt.md) · [Mathematics](../../mathematics.md)

Prepared 31 December 2026. Open for CC implementation after root installs and issues this packet. This is the first increment of Arc01, not arc acceptance.

## Useful result and authority

A Rust reader can run `one_key_two_names` and distinguish entered spelling, structured pitch, written octave, pitch class and registered sound. B3, Cb4 and C♭4 sound at 59. F4 sounds at 65. B#3, B♯3 and C4 sound at 60. The example asks for a prediction, reveals these answers and explains what a sound-only conversion loses.

Duncan commissioned CDC design and later independent review at GPT-6.1 Sol High. Root coordinates implementation, installs this packet, applies candidate patches and owns every live index, commit and external action. CC works only in `/private/tmp/mt13-kickoff.Bcc4cT/cc01` and its own `.worktrees/planning`. Source starts at `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`. Integration targets `feature/one-key-two-names`. Planning starts at `5f020a0e2ef3ba149acda7f66870cd828bb7fcd9` plus this installed open set. No provider upgrade or release is selected.

The candidate is reviewable implementation. It becomes integrated only after root applies it and CDC verifies the integrated result. Arc00 independent acceptance remains separate. CC must preserve its APIs and studies without treating this slice as their acceptance.

## Scope and delivery

Deliver `crates/mt/examples/one_key_two_names.rs`, focused public tests in `crates/mt/tests/one_key_two_names.rs`, precise rustdoc at the affected note definitions and one short entry in `docs/examples.md`. Keep the complete lesson in the runnable program. README and the existing introductory lesson already have their own roles. No new parser, public type, conversion API or spelling policy is needed.

Preserve complete-note parsing, pitch-only parsing, maximal-prefix parsing, aliases, error categories, feature availability, serde shape and existing `Display` output. In particular, `Note` prints its pitch without its octave. `RegisteredNote.name` retains the trimmed input's pitch substring, not the whole untrimmed input. `Pitch` retains letter and alteration, not the original lexical token. `RegisteredNote` structural equality is not a sound-equality operation. Use explicit `absolute_semitones` comparison.

The provider adoption includes the exact coordinate and parsing paths below, their existing registered-note tests and literal new tests. No interval semantics change is authorized. Signed-octave narrowing ergonomics, the B♯2 teaching variation, both MIDI boundary lessons and new fallible conversion design remain Slice02. Retain existing boundary regression tests while migrating coordinate ownership.

## M1 implementation design

The inspected registry provider is `music-comp-discrete-maths 0.2.0`, corresponding to tag revision `8aa82260acb8352100c041dd85f25df7531a9b37`. Its public `cyclic::translate_with_carry`, `traversal::PeriodicScale`, `traversal::integrate` and `traversal::differences` cover this slice. Keep the current registry requirement and lock entry. Verify actual resolution and checksum at intake and return.

The following choices are binding in behavior and ownership. Their private organization is recommended and may change without changing the contract.

| Existing location | Adoption recipe | Observable preservation |
|---|---|---|
| `note/mod.rs`, `absolute_sound` | Keep a private static `LazyLock<CyclicSet>` made by `CyclicSet::new(12, [0])`. Borrow it with `PeriodicScale::new(&set, 12)`. Call `shift(12, i64::from(octave))` to obtain the C of that written octave. Use `integrate` with the literal natural-letter offset and signed alteration, then checked conversion to i32. Do not reconstruct octave multiplication locally. | C0 is 12, C4 is 60, Cb4 is 59, B#3 is 60. Existing signed i16 and u8 domains remain unchanged. |
| `note/mod.rs`, `sound_name` | Use `translate_semitones(0, i64::from(absolute))` for carry and canonical position. Use `integrate(carry, [-1])` for the musical octave-origin adjustment. Retain sharp spelling and Unicode rendering. Use checked conversions. | `midi_name(61)` is C♯4. Existing signed helper callers retain their octave and sound. |
| `note/mod.rs`, `note_from_spelling_and_absolute` | Obtain the natural-plus-alteration offset through `integrate`. Use `differences` for target minus offset. Reuse `translate_semitones`. Use `integrate` for the minus-one written-octave adjustment. Retain residual and checked-u8 rejection. | Existing `UnrepresentableNote` values, target sound and spelling remain unchanged, including i32 extremes. |
| `note/pitch.rs`, `Pitch::from_u8` and `from_u8_with_scale_context` | Replace each local `% 12` with `super::transpose_pitch_class(0, i64::from(val))`. Keep the existing sharp, flat, mode and direction tables. | Literal 61 gives C# through the sharp route and Db through descending direction. 255 retains D#. |
| `note/pitch.rs`, `Pitch::try_parse` | Preserve grammar, lexical validation and aliases. Accumulate the token's literal alteration increments using provider `integrate`, checking the i8 representability limit after each token. Reject mixed directions as before. Do not add a second parser. | Repeated accidentals, double-sharp aliases and overflow rejection retain their existing results. |
| `note/register_tests.rs` | Replace local octave assembly, remainder, additions and subtraction in active expected-value calculations with public provider calls. Preserve the exhaustive input population and musical failure checks. Record these as correlated provider-consumer checks. | No new mathematical reference algorithm remains in mt-rs. Independent expected results come from literal musical cases. |

`natural_semitone` and spelling tables are music-domain policy. Checked integer conversions and MIDI eligibility checks are representation and musical bounds. Existing `Pitch::as_u8` already delegates wrapping to the provider. Reuse it. Do not audit or rewrite unrelated interval, tuning, sorting, scale or chord algorithms. Record a newly encountered dependency gap and stop the affected path before installing any local general calculation, including a test-only substitute. Root owns any separate discrete-maths commission. Adoption can resume only with an accepted provider contract, revision, verification and actual consumer artifact recorded under [the ownership rule](../../mathematics.md#when-a-gap-appears).

Static initialization and bounded provider calls may use explanatory `expect` for fixed validated invariants. Caller-controlled malformed tokens and range failures must retain their existing `Option` or `Result` outcomes. No public failure mode is added. No concurrency or mutable lifecycle is introduced. The singleton set avoids reconstructing a heap-backed collection per parsed note.

## Lesson and comparison

Use `parse_registered_note` once per complete input and `Pitch::try_parse(&registered.name)` to inspect its pitch. Show `name`, letter, signed alteration, written octave, `Pitch::as_u8`, `absolute_semitones` and checked MIDI. Compare B3 with both C-flat tokens. Compare B#3 and B♯3 with C4. Show that lexical inequality and structural spelling inequality can coexist with equal sound. A pitch-only C is valid for `Pitch::try_parse` but lacks a register for `parse_registered_note` and `parse_midi_pitch`. Explain the difference without calling the pitch itself invalid. Show one malformed complete input such as H4. Keep the example runnable with default features and no external files.

The Slice01 variation changes Cb4 to C♭4. Predict which fields change. The name changes, while structured pitch, octave, pitch class and sound stay the same. State that a canonical MIDI name returns B3 and cannot recover either original C-flat token. This is the information-loss case. Slice02 will extend this same lesson with B♯2 and range/narrowing cases.

Record the opening [Tonal inventory](../../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md) in `artifacts/findings.md`. Cover exactly N01–02, N06–12, N16–17, U01 and L01. Split subcontracts when their dispositions differ. Each record gives reference, public Rust call, input/options/features, literal expected answer where available, actual result, revision and disposition. Use the preserved Tonal 6.20.2 evidence rather than running JavaScript or fetching another reference.

N01–02, N06–08 and L01 use the public parsing and comparison tests. For N09 and N16 check MIDI 61 through `midi_name` and through `Pitch::from_u8_with_direction(61, Direction::Descending)`, giving C♯4 and Db respectively. Recover the written octave from `parse_registered_note(&midi_name(61)?)` if composing a complete flat name. The existing policy is direction-based and the flat formatter is not a dedicated MIDI API. Record that client work and the sharp default difference. Integer-only signatures do not establish a decimal conversion policy.

For N11 check B and Cb pitch-class equivalence and the registered B3/Cb4 comparison. A general requested-destination enharmonic respelling API remains unverified. For N10 and N17 inspect existing harmonic-analysis calls and their documented tuning/projection contracts only. For N12 and U01 inspect whether an existing public sorting and duplicate-policy operation answers the named tasks. Record exact existing routes or honest unverified/missing subcontracts. Do not invent frequency formulas, sorting algorithms, rounding rules, list utilities or new APIs to close these comparison rows. Route unresolved tuning to the existing acoustics work and sorting/respelling policy to later scoped design. These are coverage findings, not parity claims.

## Proof and evidence

Use literal musical answers in the new public integration tests. Assert all fields for the opening inputs, ASCII/Unicode token preservation, pitch structural equality where appropriate, enharmonic equality, separate registered sound equality, C versus C4 parsing and H4 rejection. Include `Note::new` for the matching nonnegative registered notes and its documented pitch-only display. Under `midi`, also compare `Note::midi_pitch`. Under `serde`, retain existing serialization tests without changing representations. Add small literal regressions for migrated coordinate seams and extreme existing domains rather than writing a mathematical oracle.

Run focused tests, the example and doctests on default, midi, serde and combined features. Run full workspace default and all-feature suites, formatting, Clippy for all targets/all features and rustdoc. Run the focused tests and example on Rust 1.91.0 and stable. Use locked offline Cargo when the cache supports it. A missing cache/toolchain is a disclosed blocker for that check, not a pass. Preserve a genuine baseline failure with its command and revision, then have root decide any changed gate.

Package `music-comp-mt` with Cargo, inspect the package file list, run the packaged example from Cargo's extracted verification directory and run a fresh external Cargo client against that extracted package. The fresh client repeats the literal opening cases and variation and confirms one registry provider resolution without a workspace patch. Record commands, working directories, toolchains, features, exits and important output in `artifacts/results.txt`. `--allow-dirty` is appropriate for this uncommitted candidate and must be recorded. Do not publish. Check the new index/source links and existing packaged README links in the repository and packaged view. Preserve baseline release-branch links and report any candidate-only link limit honestly.

Use `artifacts/findings.md` for intake coverage, contract readback, provider adoption inventory, Tonal dispositions and material limitations. Use `artifacts/results.txt` for actual execution evidence. Preserve `artifacts/readiness.md`. No new validation framework is needed. CC writes the closing report when it has results and leaves independent acceptance to CDC.

## Applied guidance and author readiness

| Guidance read | Applied decision and check |
|---|---|
| Project-management, Planning top down, Plan for usable increments and The per-slice open set | Ship the runnable comparison with contracts, package replay and its own ledger. Keep Slice02 obligations visible. |
| Engineering-methods, From Slice to Implementation Prompt, sections 1–7 | Inspected the source and pinned provider, resolved private recipes, bounded the manifest and mapped concrete outputs below. |
| Rust guidelines, Anti-patterns AP-09, AP-24 and AP-25 | Reserve `expect` for fixed provider invariants. Preserve caller error results and test malformed tokens. |
| Rust guidelines, Documentation DC-05, DC-06 and DC-09 | Specify parser errors and real panic conditions at definitions. Use `?` in the lesson and focused doctests. |
| Testing, Validation Gates, Proportionate Proof | Reuse native tests and Cargo packaging. Add literal musical checks and external replay, without a new checker framework. |

Source reconnaissance checked the exact baseline, clean source state, registry provider definitions and relevant note tests. This packet makes no claim that the candidate is implemented or verified. The design is ready for the bounded CC assignment. Missing provider capability, source drift that changes contracts or a required unavailable input blocks dependent work and returns to root.

## Assignment history

| Assignment | Date | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| `cc-prompt.md` | 31 December 2026 | none | First usable reading comparison and M1 adoption | Issued to CC and preserved at `6f3cad5d`. [Integrated on the feature branch](artifacts/integration.md). |

The [issued assignment](cc-prompt.md) remains as sent. A corrective pass uses the next numbered iteration prompt.
