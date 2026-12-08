# Independent diagnosis review

Reviewer: root coordination context, separate from the CDC audit author `/root/cdc` (OpenAI GPT 6.1 Sol High). This filename follows the selected two-contributor convention; it does not attribute this review to the audit author. Date: 2026-12-08.

Current verdict: accepted for the bounded OTH diagnosis slice after the final gate below. The complete audit, API repair design, implementation and release remain pending. Earlier partial-review observations are preserved below.

## Reviewed candidate and evidence

Source: `release/0.7.x`, HEAD `30e9aaf14a8663bb00b085672ca579e27daad944`, independently checked clean. Rust/Cargo/Make/CI contents match retained source `12dc43f`. Independently derived source inventory: 162 tracked inputs, including 145 Rust files. The audit index presently distinguishes discovery from pending semantic review.

Reviewed the provisional shared Rust report's RUST-001 through RUST-004, the cited type/constructor/conversion/fiber/centrality sources, relevant existing quartal tests, the CDC public-consumer probe and its mathematical oracle. Root inspected the method before rerunning it, using a separate build directory `/tmp/mt-rs-root-review-target`; CDC retains ownership of the release worktree's target directory.

## Reproduced observations

- **RUST-001 supported:** native perfect and asymmetric quartal stacks report complementary fifth intervals; both namespaces' `quartal_reading` operations have incompatible meanings. All 228 native roots reproduce the interval mismatch. Separate independent enumeration confirms that the 13 canonical-order differences are compatible with distinct legitimate selection policies, so those differences alone are not classified as invalid stacks.
- **RUST-002 supported:** low-register inversion returns `[253, 2, 12, 19]`; octave-22 roots wrap into successful low-register outputs; native construction accepts pitches above MIDI 127; large transposition and interval complement have different debug/release failure behavior and incorrect release arithmetic.
- **RUST-003 supported:** public storage/derived deserialization bypass the documented invariants; malformed graph adjacency panics, and descending serialized pitches panic in debug or produce wrapped interval values in release.
- **RUST-004 supported:** independently reran the endpoint-pair oracle against root-produced API output. All 228 returned centralities are twice the documented normalization, within floating-point tolerance. The independently enumerated graph has 228 vertices and 600 edges. Inspection confirms that the source combines ordered accumulation with an unordered-pair denominator.

Exact root debug/release observations and centrality results are preserved in `artifacts/root-independent-review/`. The diagnostic harness catches and reports expected suspect panics, so exit zero alone is not its acceptance oracle. Results were inspected individually. The root mathematical set/traversal oracle is separate in `artifacts/oth-exhaustive-root-probe/`.

## Disposition and remaining gate

These four diagnosis findings and their stated root causes are independently reproduced. Their suggested repair classes are reasonable; concrete API design and source implementation have not been accepted. No source repair occurred during diagnosis.

S01 and the tracked population portion of S02 have direct root evidence. The CDC's complete guideline-reading extent record is an attributed process attestation, not a claim that root repeated all reading. Source-grounded contract readback and the inspected methods support the reviewed conclusions. First-pass file coverage/dispositions, remaining feature/consumer questions, final row reconciliation, bubble-up and the actual closing retrospective remain for the slice's complete verification. No whole-codebase or release acceptance is implied.

## Initial pre-close correction review — resolved by the final gate

Root compared the required-reading manifest with the installed population: all 37 paths and complete line extents match. The source map accounts for all 162 tracked inputs. Root independently ran the four isolated library feature configurations in a separately owned target; all passed, with exact commands/results in `artifacts/root-independent-review/library-features.log`. The nine-row proposed close, actual retrospective and arc tracking correction were inspected.

Closure remains pending one concrete invariant gap discovered during this final review: `OthMode::new` accepts rotation 255 and its formatter panics in debug or prints M0 in release. `ParentScale::new` accepts root 255 and empty pitch data; 256 entries also truncate cardinality to zero. Both parent cases report infinite coverage and ratio `(4, 0)`. Root reproduced both profiles and preserved the consumer and logs in `artifacts/root-independent-review/`. CDC must account for these constructors and related metadata deserialization within existing S04/S06 before final first-pass acceptance. Previously reproduced RUST-001 through RUST-004 remain supported; no source or oracle inputs changed.

## Final nine-row gate — 2026-12-08

CDC incorporated the metadata constructor and deserialization correction into RUST-003, updated its source citations and repair direction, and reconciled the closing report and retrospective. The redundant copy of the same root observation was removed; the original independently generated evidence remains. This addresses the pre-close correction without changing source or acceptance scope.

| Row | Verdict | Independent evidence and limits |
| --- | --- | --- |
| S01 | done | Direct branch/SHA/clean-state checks at the pinned candidate; target/index ownership respected. |
| S02 | done | Independently counted 162 tracked inputs/145 Rust files; all tracked paths occur in the map; manifests, six examples, three integration targets and excluded ignored inputs reconcile. |
| S03 | done | Independently compared all 37 required paths and full line extents with installed files and inspected the applied contract readback/recovered-truncation account. Actual reading remains attributed to CDC; root does not claim to have repeated that reading. |
| S04 | done | Inspected the per-file OTH/caller dispositions and actual representative source/tests, including constructors, views, metadata, mappings, modes and voice-distance arithmetic. The audit author's full textual-reading account is attributed; root independently assessed the cited semantic contracts and failures. Other passes remain pending. |
| S05 | done | RUST-001 through RUST-004 independently reproduced and source-inspected, with explicit limits on clean checks and correct severity/root-cause direction. Later appended findings are outside this slice verdict. |
| S06 | done | Independently reran the four isolated library feature configurations, all exit zero; inspected each diagnostic result in debug/release, including invalid serde and numeric inputs. Passing suites are not treated as proof that the diagnosed bugs are absent. |
| S07 | done | Nine-row close, scope diff, artifact groups and arc tracking correction reviewed. No historical acceptance, source repair or whole-audit closure is inferred. |
| S08 | done | Reviewed the actual CDC retrospective, including truncation recovery, compositional test gap, review correction and next-close follow-through. This is a process record, not independent source acceptance. |
| S09 | done | Independent finite set/traversal enumeration, native/converted/asymmetric runtime cases, canonical-selection distinction and pinned clean external consumer establish the requested diagnosis. Project-level implementation acceptance P08 remains open. |

All nine opening rows are accounted for; none is silently dropped or deferred. The first pass delivered the map and supported OTH diagnosis promised by the arc. A07 adds tracking for the already authorized OTH pass, and A01 points to the subsequent core pass; five-pass scope is retained. RUST-001 through RUST-004 and the metadata correction are carried into remediation planning, with explicit API semantics required before CC implementation.

Previously reproduced evidence is retained because the source revision, criterion, dependency inputs, probe source and oracle method for those claims are unchanged; metadata cases and the isolated feature reruns add separately attributed observations. The source remains unchanged. Accept this diagnosis slice only; complete audit composition and Operator project acceptance remain separate gates.
