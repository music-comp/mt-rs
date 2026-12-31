# Arc02 Slice01 findings

## Intake

Source `a1f49957bfe28f40a1404d5abdafc0efb839fd08` was clean at intake. Planning base `66f7a5b6cdfb5af608b7ca0c26f3850a96386806` has the issued packet at `4abd0ad8`. Root owns integration and publication. This checkout and the evidence directory are the only write targets.

Both AGENTS files, the issued prompt, slice plan and ledger, arc plan and ledger, and mathematics register govern this increment. The project plan outcome, roadmap and acceptance, project ledger MT13-02 and MT13-09–13, and teaching study opening and textbook guidance set the teaching and evidence boundaries. The source interval definitions, errors and raw tests, note parsing and sound helpers, pitch parsing, directed tests, interval tests, manifest, examples index and stack and recipe APIs establish the implementation surface. Provider finite, traversal, transposition and cyclic definitions establish the available operations. Tonal inventory and comparison N03, N04, N13 and N20–23 supply historical witnesses. Counterpoint private classification and first-species entry point apply only to the N23 disposition. Rust type, API, anti-pattern and documentation guidance, software design units and valid models, and testing proportionate proof support the private invariant and focused checks.

The binding plan requires validating mutable endpoints left to right, measuring signed staff and sound, and retaining staff direction for zero sound. Opposing nonzero motion and unsupported qualities or spans fail with signed differences. Written operations validate all fields including Step. Musical tables supply meaning and the registry provider supplies general arithmetic. Legacy chromatic methods retain their observations. The public recipe bridge and literal tests demonstrate the new contract. Root runs the separate compatibility comparison and CDC reviews the integrated candidate.

Provider `music-comp-discrete-maths` 0.2.0 resolves from the registry with checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`, tag `8aa82260acb8352100c041dd85f25df7531a9b37`. `CyclicSet::new`, `PeriodicScale::new` and `shift` support the seven-letter coordinate. `integrate` and `differences` return checked signed arrays. `translate_with_carry` and `forward_distance` cover cyclic legacy operations. No provider gap identified.

## Candidate contract

The private `interval/written.rs` validates the entered pitch, signed octave and stored sound before measuring. The cached seven-letter scale establishes staff coordinates. The signed differences determine direction and are retained in the result. Opposed staff and sound motions fail. The musical table classifies the magnitude without changing spelling. A written second may sound at zero distance. A same-letter semitone is an augmented unison with sound determining direction.

The canonical constructor checks the quality family and computes the count through the provider. Validation compares the complete existing value, including Step. Written reduction maps the number explicitly and written inversion exchanges number and quality. A8 requires negative diminished-unison magnitude and is rejected. The directed conversion copies signed movement into the existing StackStep. The recipe tests check the rendered spelling and register.

Legacy arithmetic in `interval/mod.rs` uses provider differences, integration and cyclic translation. Its chromatic branches and permissive constructors remain. The targeted raw-count test covers the entire u8 domain with provider-derived expectations. Those expectations share the arithmetic provider and are correlated evidence. Literal tests and the separate root compatibility comparison provide independent musical and historical checks.

## Tonal 6.20.2 dispositions

The historical inventory and comparison are pinned in Project12 `tonal-functions.md` and `tonal.md`. Results below concern the uncommitted candidate on `a1f49957`, default features. The literal client and public tests exercise the Rust side. No Tonal runtime was executed.

| ID | Contract and evidence | Disposition |
|---|---|---|
| N03 | Tonal coordinates, pitch, coordToNote and coordToInterval use fifths and octaves coordinates. No corresponding public coordinate round trip was added or verified. | Gap remains. Route to F02 and the mathematics owner. Tokenization also remains outside this slice. |
| N04 | Root interval, tokenizeInterval and distance. `between_registered(B3,F4)` gives ascending d5 and Cb4–F4 gives A4. C4–E5 gives M10. Invalid endpoints and opposing motion fail. | Partial. Registered measurement is available. String interval tokenization is unimplemented. |
| N13 | Note.distance distinguishes registered descending movement from pitch-class distance. E4–C4 gives signed (-2,-4), descending M3. Legacy pitch-class `between` follows ascending wrap. | Partial. The measured motion and legacy pitch-class result serve different inputs. No Tonal string interface was added. |
| N20 | Interval get/name/num/quality/semitones/fromSemitones/distance/simplify/pitchClass. Measured values expose number, quality and count. M10 reduces to M3 and P8 stays P8. Legacy chromatic construction and reduction remain available. | Partial. Written operations require consistent metadata. Text parsing and full named operations remain outside this slice. |
| N21 | Interval.invert, with B–F and Cb–F. Written d5 becomes A4 and A4 becomes d5. Legacy chromatic inversion returns d5 for both. A8 inversion fails with (0,-1). | The stated written witness passes through `invert_written`. Preserve the legacy discrepancy and the unsupported boundary. |
| N22 | Interval abs/negate/add/addTo/subtract/multiply. Descending E4–C4 preserves signed movement and unsigned magnitude. B#3–C4 preserves (1,0). | Partial data support. General interval arithmetic and negate are uncommissioned. |
| N23 | Interval consonance/isConsonant. `check_first_species([C4],[F4])` reports vertical dissonance. The private classifier rejects a written fourth. Its public two-voice input cannot identify a fourth between upper voices over another bass. | Partial first-species rule check. Context-aware consonance and the upper-voice distinction go to later four-part work. |

No full Tonal parity follows from these witnesses.
