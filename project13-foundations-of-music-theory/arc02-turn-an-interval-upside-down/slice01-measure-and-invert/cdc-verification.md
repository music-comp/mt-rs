# Arc02 Slice01 · Independent CDC verification

**31 December 2026 · Pass.** All eight slice criteria pass on `af185874dadddce95e4d4b82b4dcd4afa5db6117`. The one ownership finding was corrected and reviewed. No source finding remains. Root may close the slice after preserving this record with the reviewed evidence. Arc acceptance and release integration remain Duncan's decisions.

CDC read both AGENTS.md files, the installed packet and ledgers at planning `4abd0ad8c89f03a1f776651816d5a622c367c1bd`. Reviewed the complete integrated diff from `a1f49957`, including the new module, tests, lesson and documentation. Source was inspected read-only. Fresh Cargo executions used only `/private/tmp/mt13-arc02.z9LVmQ/cdc-target`. CDC made no source edit, Git mutation or package rebuild. Root's supplied package identifies the exact final commit and its interval modules match the checkout.

## Finding and correction

Initial review at `31ba6ba6f166b6988d62cd2ed77c305d04651c00` found a remaining variable negation in the adopted downward-note path. This was an ownership issue, not an observed wrong musical result. CDC requested provider-owned displacement. CDC's first suggested differences argument order was incorrect and was corrected during the exchange.

Root's direct fix at `af185874` obtains the descending displacement with `differences(count, [0])` and shares a private `chromatic_target` with upward motion. Provider integration obtains the target. The same signed displacement drives pitch-class movement. Zero displacement still returns the original Note, preserving its spelling and register. CDC reviewed this full delta and reran the affected tests and released-client comparison on the final source/package. This was one review/repair pass, not a scope or API change. The finding is resolved.

## Independent checks

Rust was 1.95.0 on aarch64-apple-darwin. All commands below exited zero on the final revision. Each Cargo command used `--target-dir /private/tmp/mt13-arc02.z9LVmQ/cdc-target`.

| Check | Result |
|---|---|
| `cargo test --offline --locked -p music-comp-mt --test written_intervals` with default, midi, serde and all features | Five tests pass in every state. Literal measurement, all thirteen inverse pairs, complete metadata validation, errors and real Recipe replay pass. |
| `cargo test --offline --locked -p music-comp-mt --lib note:: --all-features` | Twenty tests pass, including raw-u8 inversion/note targets and registered extremes. |
| Extracted package's `turn_an_interval_upside_down` example | Study inversions, A2 and m3 comparison, descending motion, both zero-sounding seconds, compound reduction and A8 failure print their promised answers. |
| [Released-client comparison](artifacts/release-check/README.md), default mode | Every raw u8 constructor/reduction/inversion result agrees with registry 0.9.0. All ordered pairs of 1792 pitch spellings agree. Every u8 move agrees at its sampled spelling/register boundaries. |
| Package identity and source comparisons | VCS metadata gives `af185874`. Both interval modules match the reviewed source. No repackaging was performed by CDC. |
| Checkout/package Cargo trees and lockfiles | One registry `music-comp-discrete-maths 0.2.0`, checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. No dependency upgrade or provider patch. |

The extracted example command used `--manifest-path target/package/music-comp-mt-0.9.0/Cargo.toml`. The comparison used the manifest in this slice's `artifacts/release-check`. These runs supplement literal musical expectations rather than treating agreement with the old implementation as correctness proof.

## Contract and row review

The new private result cannot be forged through public fields or unchecked deserialization. Endpoints are validated left to right before differences are measured. Staff displacement wins direction, sound breaks same-position ties, and opposing nonzero motions fail. Narrowing occurs only after the supported written domain is established. Written validation compares the complete canonical Interval, including exact optional Step. Legacy methods retain permissive input and chromatic behavior.

General operations in the adopted paths use PeriodicScale, integrate, differences and the existing provider-backed cyclic wrapper. The finite span/quality tables choose musical meaning. The correlated raw-count oracle is labelled correctly. This is a scoped adoption, not certification of every historical mathematical expression in the crate.

| Row | Verdict | Basis |
|---|---|---|
| S01-01 | pass | Literal public cases retain spelling, signed movement, negative register, descending octave, stationary unison and both zero-sounding second directions. |
| S01-02 | pass | Thirteen paired cases cover the supported simple inverse domain with complete-value equality, including Half/Whole/Tritone metadata. Written tenth, diminished ninth and fifteenth reduce correctly. P1/P8 exchange. |
| S01-03 | pass | Invalid names, out-of-domain octaves, forged sounds and left-first error order are checked. Unsupported quality/span/contrary motion, A8 and stale/missing Step fail explicitly. |
| S01-04 | pass | Converted measured values drive the actual Recipe evaluator, reproducing exact pitches, octaves and sound in both directions and through zero-sounding seconds. |
| S01-05 | pass | Provider trace and unchanged resolution are sound. Final-revision native tests and independent default release replay pass. Root separately reports the final all-feature comparison. |
| S01-06 | pass | Exact packaged lesson runs independently. Root reports final workspace default/all-feature suites with 80 doctests each, Clippy, rustdoc, fmt, feature lesson equality, Rust 1.91.0 focused replay, packaging and fresh client. The separately reviewed composition application passes default/all features on the final package. These broader checks retain their stated authorship. |
| S01-07 | pass | [CC findings](artifacts/findings.md) account for N03, N04, N13 and N20–23 with public witnesses and honest limits. No full parity, tokenizer, general arithmetic or context-aware consonance claim is made. |
| S01-08 | pass | [CC results](artifacts/results.txt), candidate row walk and handoff reconcile with the actual integrated changes and this independent review. Candidate evidence is not misidentified as a final-commit run. |

The [separate composition review](artifacts/composition/review.md) was prepared from the public plan without consulting CC implementation. Its appended final-revision replay covers Arc01 parsing → Arc02 interval interpretation → Arc00 Recipe realization. It does not claim the provider audit or this technical review. Root's final workspace/toolchain/package reports are attested evidence, not CDC reruns. Remote link reachability and publication were not checked.

The complete slice result is ready for Arc02 composition and Duncan's decision. Arc03 receives signed staff/sound movement and the StackStep bridge. Placement, spelled transposition, interval tokenization, broader arithmetic, contextual consonance and the double-flat glyph question remain outside this accepted slice.
