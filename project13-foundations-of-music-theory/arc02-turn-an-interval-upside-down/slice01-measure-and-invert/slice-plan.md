# Slice01 · Measure and invert

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md) · [M2](../../mathematics.md)

Prepared 31 December 2026 against clean source `a1f49957bfe28f40a1404d5abdafc0efb839fd08` and planning `66f7a5b6cdfb5af608b7ca0c26f3850a96386806`. Root installs and issues this packet. CC works in `/private/tmp/mt13-arc02.z9LVmQ/cc`. Root alone integrates on `feature/written-intervals`, commits or performs external actions. CDC independently reviews the integrated candidate. No commit or delegation is authorized for CC.

## Public contract

Add `interval/written.rs`, re-export its public types from `interval/mod.rs`, and implement these additive methods. This is a design sketch, not exercised code.

```rust
impl Interval {
    pub fn between_registered(from: &RegisteredNote, to: &RegisteredNote)
        -> Result<DirectedInterval, WrittenIntervalError>;
    pub fn simple_written(self) -> Result<Self, WrittenIntervalError>;
    pub fn invert_written(self) -> Result<Self, WrittenIntervalError>;
}
impl DirectedInterval {
    pub fn interval(self) -> Interval;
    pub fn letter_steps(self) -> i16;
    pub fn semitones(self) -> i16;
    pub fn direction(self) -> IntervalDirection;
}
impl From<DirectedInterval> for StackStep { /* copy the signed displacements */ }
```

`IntervalDirection` has `Ascending`, `Descending` and `Stationary`. `DirectedInterval` has private fields, no unchecked public constructor, and Debug/Clone/Copy/PartialEq/Eq/Hash. Its interval is the canonical unsigned magnitude with existing Quality, Number and Step. Its signed getters preserve the actual endpoint differences, including a zero-sounding written second. Equality includes those signed movements. No new serialization contract is added for this validated result. Existing serde contracts remain unchanged. Deriving Deserialize would bypass its invariant and is outside this increment.

Add a concrete non-exhaustive `WrittenIntervalError` with Debug/Clone/PartialEq/Eq, Display and Error. Its variants are `InvalidEndpoint { index: usize }`, `UnsupportedInterval { letters: i64, semitones: i64 }` and `InvalidInterval`. Index 0 identifies from and 1 identifies to. Unsupported fields retain the original signed endpoint differences during measurement or the requested output displacements during inversion. `InvalidInterval` means the supplied Interval metadata is inconsistent with the supported canonical written interpretation.

### Endpoints and direction

Validate endpoints left to right before measuring. Parse each preserved `name` using `Pitch::try_parse`, check its octave fits i16 and recompute sound with the accepted `note::absolute_sound`. Make that existing helper `pub(crate)` for reuse. Reject an invalid name, out-of-domain octave or mismatched stored sound with `InvalidEndpoint`. Do not silently trust the mutable public RegisteredNote fields or reconstruct another parser. No MIDI or u8-octave limit applies.

Direction follows signed staff displacement. When staff displacement is zero, use signed sound displacement. Both zero means Stationary. A descending measurement reverses the endpoints only for quality and magnitude classification. Preserve actual signed displacements in the result. Zero sound with nonzero staff motion retains its written direction. Nonzero staff and sound motions that oppose each other are explicitly unsupported.

Support written numbers Unison through Fifteenth and the existing single Perfect/Major/Minor/Augmented/Diminished quality set. A spelling with several accidentals is allowed when the resulting interval is in that set. Do not respell unsupported qualities into a different number. Same-staff C4→Cb4 is descending A1, not a negative diminished-unison magnitude. Larger spans and multiple augmentation/diminution fail with UnsupportedInterval.

### Written reduction and inversion

Validate all four Interval fields before either written operation. Number, quality and semitone count must agree. Step must be exactly Half at 1 semitone, Whole at 2, Tritone at 6 and None otherwise. Even a missing optional Step is rejected when canonical metadata requires Some. This is a new-method input condition, not a change to the existing permissive constructor or old methods. Do not silently repair malformed metadata.

Reduction retains quality and maps Ninth–Fifteenth to Second–Octave. Unison–Octave stay their written number, regardless of chromatic span. Inversion first performs this written reduction, then applies the musical pairs 1/8, 2/7, 3/6, 4/5 and Perfect/Perfect, Major/Minor, Augmented/Diminished. Construct canonical output fields. P1 inverts to P8 and P8 to P1. A8's inverse would require a negative diminished-unison magnitude and returns UnsupportedInterval with letters 0 and semitones -1. Do not wrap it to eleven semitones.

Double inversion is exact equality of the complete Interval value only for supported canonical simple inputs whose inverse is representable. It restores a compound's simple form, not its removed register. Test optional Step as part of equality. These inverse pairs enumerate that simple domain. Each cell gives quality/number, semitones and Step.

| Input | Inverse |
|---|---|
| P1, 0, None | P8, 12, None |
| A1, 1, Half | d8, 11, None |
| d2, 0, None | A7, 12, None |
| m2, 1, Half | M7, 11, None |
| M2, 2, Whole | m7, 10, None |
| A2, 3, None | d7, 9, None |
| d3, 2, Whole | A6, 10, None |
| m3, 3, None | M6, 9, None |
| M3, 4, None | m6, 8, None |
| A3, 5, None | d6, 7, None |
| d4, 4, None | A5, 8, None |
| P4, 5, None | P5, 7, None |
| A4, 6, Tritone | d5, 6, Tritone |

Written inversion returns an unsigned Interval interpretation. It does not move endpoints or claim to invert the DirectedInterval's direction. This avoids an implicit register-placement policy reserved for Arc03.

## Implementation recipe and M2 ownership

1. Reuse the registry provider `music-comp-discrete-maths 0.2.0`, tag `8aa82260acb8352100c041dd85f25df7531a9b37`, checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. Keep the manifest and lockfile. Its inspected operations cover this design.
2. In the new module, cache a singleton `CyclicSet::new(7, [0])`. `PeriodicScale::new(&set, 0).shift(0, octave)` gives that octave's C staff position. `integrate` adds the literal letter index. Use `differences` for staff and sound displacement. Choose endpoint ordering by the musical direction rule and use another differences call for nonnegative magnitudes. Do not introduce multiplication, quotient/remainder, absolute-value or local subtraction algorithms.
3. A fixed musical table maps staff spans 0–14 to existing Number and major/perfect baseline semitones 0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24. Provider differences compares sound with that baseline. Perfect-kind differences 0/+1/-1 mean Perfect/Augmented/Diminished. Other kinds use 0/-1/+1/-2 for Major/Minor/Augmented/Diminished. Use provider integration to construct semitone counts from that table and quality offsets. Check bounds before narrowing. Tables choose musical meaning and are not substitute arithmetic implementations.
4. Keep the new helpers private. Validate canonical Interval metadata before reducing or inverting. Map written numbers and qualities with explicit musical tables. Preserve signed movement as i16 only after the supported range is established. `From<DirectedInterval> for StackStep` calls `StackStep::new` with its two existing signed getters and needs no fallible conversion.
5. In the old methods migrate only their general arithmetic. `from_semitone` uses provider differences for its compound subtraction. `between` uses provider differences for its existing quality deviation while retaining every legacy wrap case. `simple` and `invert` use provider cyclic reduction, preserving their existing branches and canonical respelling exactly. Do not route legacy methods through the new strict validator. Existing display, error variants and serde bytes remain unchanged.
6. Migrate active formulas in `note/directed_tests.rs::inversion_raw_counts_and_note_targets` to provider cyclic operations, integrate and differences. Retain the entire raw-u8 population and note-target checks. Label provider-derived expectations as correlated evidence. Other historical movement/scale paths are not a new audit and remain Arc03 work. New tests and clients use literal musical answers exclusively.

If an inspected provider contract proves insufficient, record the smallest missing operation and blocked case in findings and stop dependent work. Root owns any upstream commission. No temporary local mathematical implementation is permitted in source, evidence, tests or docs.

## Literal public checks and usable delivery

Add `crates/mt/tests/written_intervals.rs`. The following are literal musical targets. Signed pairs are letter steps and semitones. Step metadata follows the canonical rule above.

| Endpoints | Signed movement | Interval | Written inverse |
|---|---|---|---|
| B3→F4 | 4, 6 | d5 | A4 |
| C♭4→F4 | 3, 6 | A4 | d5 |
| F4→B4 | 3, 6 | A4 | d5 |
| F4→C♭5 | 4, 6 | d5 | A4 |
| C4→D#4 | 1, 3 | A2 | d7 |
| C4→Eb4 | 2, 3 | m3 | M6 |
| E4→C4 | -2, -4 | descending M3 | m6 |
| B#3→C4 | 1, 0 | ascending d2 | A7 |
| C4→B#3 | -1, 0 | descending d2 | A7 |
| C4→Cb4 | 0, -1 | descending A1 | d8 |
| C4→C4 | 0, 0 | stationary P1 | P8 |
| C4→C5 | 7, 12 | ascending P8 | P1 |
| C4→E5 | 9, 16 | M10, simple M3 | m6 |
| C4→Dbb5 | 8, 12 | d9, simple d2 | A7 |
| C-1→E-1 | 2, 4 | M3 | m6 |

Also test descending C5→C4, valid Fifteenth, A8 inversion failure, C4→F##4 unsupported quality, C4→D6 unsupported number and B#3→Cb4 contrary motion. Reject forged endpoint names/octaves/sounds, including left-first error order. Reject mismatched quality/count and stale, missing or wrong Step metadata. Do not replace errors with canonical enharmonic answers.

Use public Recipe/Voice/Note APIs to replay converted steps from B3 to F4, from F4 down to B3 and both zero-sounding written seconds. Compare exact resulting pitch spelling, octave and sound. This tests the bridge rather than just two copied numbers. Keep signed negative-octave measurement separate from Recipe's existing unsigned written-octave limit.

Deliver a default-feature `crates/mt/examples/turn_an_interval_upside_down.rs`. Ask for the two study predictions, show the measured and inverted numbers/qualities explicitly, then compare legacy chromatic invert. Use quality and number fields because the preserved Interval Display calls both tritones T. Extend with the A2 and m3 comparison, descending/zero-sounding movement, compound reduction and one explicit failure. Explain the lost writing in a sound-only complement. Do not copy this lesson into README or the introductory acoustics how-to. Add its question, source link, command and feature requirement to `docs/examples.md`. Specify new API contracts and legacy semantics in rustdoc at definitions.

## Verification and evidence

Run focused public tests and the new example in default, midi, serde and combined feature states. Run doctests, full workspace default/all-feature suites, formatting, all-target/all-feature Clippy and rustdoc. Replay focused tests and the lesson on Rust 1.91.0 and stable. Retain all earlier examples and contract tests. Root separately runs and preserves its exhaustive old-method comparison against registry 0.9.0, including every raw u8 and every representable pitch-spelling pair. Do not create another compatibility harness.

Package with Cargo, inspect contents, run the extracted lesson and a fresh literal Rust client against that extracted package. Replay the opening intervals, direction/tie cases, compound, failure and Recipe bridge. Verify exact package revision, one registry provider/version/checksum, no local provider patch, repository links and packaged README links. Record unavailable prerequisites and unrun checks as gaps. No publish or network action is authorized.

Evidence-home override is `/private/tmp/mt13-arc02.z9LVmQ/evidence`. CC writes `findings.md`, `results.txt`, `closing-report.md` and a proposed row walk in `ledger.md` there. Put a small downstream client there only if needed for reproducible replay. Root preserves findings/results/client under this slice's `artifacts/`, and the closing report/ledger at slice root. CC does not edit live planning. Findings include intake coverage/readback, provider trace, Tonal dispositions and limits. Results include actual commands, exits, features, toolchains and important output.

Compare exactly Tonal N03, N04, N13 and N20–23 using the preserved 6.20.2 inventory. Record public calls, input/options, literal expectations, observed result, revision and disposition per subcontract. N04/N13/N20/N21 have the new measurement/reduction/inversion examples. String tokenization and fifths/octaves coordinates under N03 remain gaps, not new parser or provider work. N22 gains directed data and unsigned magnitude access, not general interval arithmetic. N23's private first-species classifier does not establish a public context-aware consonance API. Route its bass/upper-voice distinction to later four-part work. No full Tonal parity claim is authorized.

## Guidance and readiness

Project-management's usable increments and open-set rules keep source, lesson and package delivery together. Engineering-methods prompt-authoring sections 1–7 govern the inspected recipe and intake. Software-design's Units and valid models supports validating mutable endpoints and all coupled Interval fields. Rust TD-03/TD-05 supports the private directed result, API-17 the From conversion and API-23 the concrete error. Rust AP-09/AP-25 and DC-05/DC-09 keep caller failures fallible and examples idiomatic. Testing's Proportionate Proof supports native gates, literal clients and root's existing compatibility tool. Deferring new serde is a deliberate API-18 SHOULD exception because serialization was not commissioned and unchecked deserialization would bypass the new invariant.

Author inspected actual baseline source, relevant tests, provider definitions and ownership register. The public decisions, rejection cases and source route are resolved. No probe, implementation or new provider proof is claimed by this design. Private helper names, test grouping and readable formatting are local discretion. Contract or scope changes return to CDC/root before affected implementation.

## Assignment history

| Assignment | Date | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| `cc-prompt.md` | 31 December 2026 | none | Integrated registered measurement and written inversion | Integrated at af185874 and independently verified |

Root issued `cc-prompt.md` and clarified that the two legacy note placement methods belonged to the arithmetic migration. [Integration](artifacts/integration.md) records the subsequent direct correction and final source revision.
