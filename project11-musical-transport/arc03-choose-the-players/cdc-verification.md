# Arc03 fresh assembled-package review

28 December 2026. Reviewer: fresh independent OpenAI Codex assembled-arc context, assigned Sol High. This context authored its own mt-only Rust client and independent replay/evidence auditors. It did not implement or repair the product. All reviewer writes stayed under `/private/tmp/mt11arc3.qg42G7Qe/gate`; no Git mutation, other agent creation or external action was performed.

**Verdict: A1–A5 pass for local Arc03 acceptance at `d5015f2db839213179fa506d898fb026d529c8d8`. No blocking source, composition, package or evidence finding remains.**

## Reviewed pair and archives

The exact mt-rs baseline is `f97ecc4ea15c2dd42a04fb4216e6299572131034`. Candidate `d5015f2db839213179fa506d898fb026d529c8d8`, tree `407d412545e27ff2fdb51c5b825c76302576e4ce`, was independently checked at the live integration checkout. The complete five-file change consists of README, the OTH re-export, `voicing_space.rs`, its integration tests and shipped example. All were read in full.

The intended provider remains discrete-maths 0.2.0 at `7d2507691a6cfa6af33d0adceab5d98521df3576`, tree `3672b6170f17bfc718697ec7142c0e0a8a2d97ee`. I independently recomputed the stable provider archive digest, extracted it again into the gate directory, and compared its full payload with the active staged provider. There are no byte differences. Its VCS record identifies the accepted provider pin, and its original dependency manifest contains only petgraph.

Independently recomputed SHA-256:

| Archive | Stable | Rust 1.91.0 |
|---|---|---|
| mt library | `888239a23bda7b3b27b342ab50a4b6b44c441e972174b474ade448efbbc6ac54` | `e40382fa52b425c94da7084a521037987db6992869dc65147807e0a7bea07afb` |
| mt CLI | `53f6e22e663112cf508e035ff846a5e69a27c057876ff6acfb4022357d6d87fc` | `f155e7bb1911d15d3f092b7d850f728842a26b3057245ea2ff0856e790677a05` |
| Staged provider | `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd` | Same stable extraction used by both |

The tested public libraries are the actual `/private/tmp/mt11arc3.qg42G7Qe/{stable,msrv}/dist/music-comp-mt-0.8.0` extractions. The complete library payloads have **193 byte-identical files** across compilers, despite different archive digests. All **187 source/test/example files**, README and original manifest match the exact frozen candidate for both extractions. Both VCS records identify `d5015f2`. The complete CLI extracted payloads also match each other. The shipped manifests request registry maths 0.2.0 and Rust 1.91.0 and contain no local patch/provider path. The staging override is in the parent Cargo configuration outside the package.

`replay.rs` created two separate external mt-only manifests, generated their locks, ran their clients with `--locked`, saved `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths`, and executed each extraction's shipped `voicing_space` example. `provenance.rs` checked the actual metadata package entries and inverse trees: each has precisely one provider package at the intended staged manifest and binds the corresponding actual mt extraction. There is no registry fallback or second maths provider.

## Reproduced musical and finite checks

`main.rs` imports only `music_comp_mt`. Its independent oracle enumerates possible player orders and scans physical semitones to realize each preserved order; scalar movement scans semitones until the next collection member, in either direction. It does not import provider arithmetic or call the product's rank/relative operations to derive expected states.

The same client passes on stable Rust 1.101.0 and minimum Rust 1.91.0:

- **228 chords, 456 family fibres, 1,824 distinct selected states and all 7,296 within-family relative moves.** Both pitch-set and family projections agree. Quintal native rank follows successors, quartal native rank follows predecessors, and the explicit successor conversion is checked separately. Every relative result is checked against independently predicted signed steps and several equivalent finite lifts. Changing each state to zero recovers the target's exact ordered physical notes at its retained bass.
- The independent traversal search confirms **252 legal stacks per family**, with 204 chords admitting one and 24 admitting two. All **504 supplied stack origins** retain their exact original stack and signed sounding tuple. All 13 independent quartal selections that differ from the selected-quintal dual occupy nonzero selected-family rank. For example, chord `[0,1,6,7]`, supplied quartal order `[1,7,0,6]`, has native rank 2 and exact origin `[37,43,48,54]` at scientific octave 2.
- **9,120 signed common-octave projections**, **29,184 individual-player octave/family membership checks**, **14,592 altered-player membership checks**, and **19,456 MIDI placements/bounds checks** pass. Individual player modifications are compared with independently enumerated full ordered-tuple membership rather than assumed accepted/rejected from their pitch set. Every state also realizes and projects valid near-minimum and near-maximum i64 representatives. Invalid bass classes, wrong chords/families, duplicate pitch classes, reordered players, off-family spacing, MIDI overflow and signed overflow return errors. Private validated state fields prevent callers from manufacturing invalid ranks.
- The actual composition starts with C–G/E–B, enumerates seven connectors, selects the actual unique two-pure-parent D–A connector and takes its parent stack/chord into the Arc01 T0/I9 action check. The preserved stack order derives `[48,55,62,69]`. Arc02 shifts that actual chord to `[50,57,67,72]`; Arc03 projects both actual results, finds their relative move, reorients with the second as zero and recovers the original registered players by signed -1. Signed +3 reaches the same finite state one octave higher; signed +4 from the opening preserves finite identity at `[60,67,74,81]`. Downstream inputs are derived values rather than hard-coded replacement chords or tuples.

Both shipped examples reproduce native quartal ranks 0/1/2/3 as successor ranks 0/3/2/1, the opening/new zero, exact placed return, the -1 versus +3 register distinction, and the independent quartal example at native rank 3. Their outputs agree with the independent oracle.

Raw independently executed records: `stable-client.log`, `msrv-client.log`, `stable-metadata.log`, `msrv-metadata.log`, `stable-tree.log`, `msrv-tree.log`, `stable-example.log`, `msrv-example.log`, compiler records, `byte-audit.txt` and `provenance.txt`. Environment: `CARGO_HOME=/private/tmp/mt11arc3.qg42G7Qe/cargo`, `CARGO_NET_OFFLINE=true`, separate gate target directories; stable uses `/private/tmp/dmgroups.E4KfaAGP/current`, minimum uses `/private/tmp/dmgroups.E4KfaAGP/rustup`.

## Source, ownership and compatibility evidence

The new surface is additive. It owns its musical catalogue and stable state/projection data without self-references. Existing root constructors select the two families. RegisteredScale supplies scalar movement; provider geometry supplies pitch-class projection, common-octave representatives and checked placement. Provider Projection, Section, FiniteAction and Torsor supply the finite mathematics. The only local rank conversion is the explicit musical predecessor/successor convention. No generic projection, coordinate, graph or tuning engine was copied. No dependency or CLI source changed.

I inspected the coordinator's `stable.log` and `msrv.log`, including exact-final source pin, formatting, warning-denied Clippy/docs checks, debug/release all-feature workspace suites, source/installation metadata, packaged README examples, installed CLI and harmonics baseline replay. The records reproduce the existing 736-row harmonic comparison, 128 MIDI round trips, packaged acoustics examples in both profiles and nine installed CLI parity cases against the accepted Arc02 baseline. These are **inspected coordinator evidence**, distinct from my own package/client executions.

I also read the independent slice matrix driver's commands and used `matrix_audit.rs` to inspect **all 20 test configurations, 12 all-target Clippy records, two warning-denied docs records and six Arc01/02/03 example records**. Stable and 1.91.0 agree in both debug and release: 1,172 passed for default workspace and combined features, 1,069 without defaults, 1,075 MIDI, and 1,092 serde. All have complete final summaries and zero failures. Clippy/docs/examples finish without warnings or errors. The matrix's complete 83-file source, 87-file test and 17-file example trees, plus README, match the final package exactly. There is no stale-snapshot applicability qualification. These are **independently inspected slice execution records**, not a claimed second execution of the full product matrix by this reviewer.

## Child reconciliation and arc dispositions

I read the final canonical slice ledger, complete CDC verification, closing report and retrospective at planning commit `6ccfac4`, together with Sol's returned `done-ledger.md` and arc retrospective. All S1–S8 are independently accepted at the same final source/provider pair. The canonical records account for the pre-freeze signed-register, existing-root/section and documentation refinements. They also preserve both reviewer corrections: an initial client cwd missed the external Cargo override, and a negative control initially mistook a valid altered chord for an invalid input. The corrected source and final package runs distinguish valid altered projection from incompatible comparison with the original fibre. Neither correction required a product repair or scope reduction. The complete source and documentation freeze applies to the audited matrix and packages.

The slice close, findings dispositions and both retrospectives agree with the actual five-file delivery, raw matrix audit and exact pins. No unresolved product finding, deferral, dependency change, new musical convention or scope drop remains. The required higher-scale composition evidence is the separately executed client above; it is not inferred from the child acceptance. The retrospectives retain the useful Arc02 follow-through on isolated compiler logs and identify the physical edge-motion oracle as new work for a separately authorised Arc04.

| Row | Current disposition | Evidence |
|---|---|---|
| A1 | Pass, reconciled | Final canonical S1–S8 ledger, complete verification, slice close at `6ccfac4`, returned decisions and both retrospectives; corrections dispositioned at the same final pair. |
| A2 | Pass, reproduced | Independent catalogue/order oracle, both projections, selected families and 13 quartal policy differences. |
| A3 | Pass, reproduced | All 7,296 moves, native versus successor rank, every changed origin and exact registered recovery. |
| A4 | Pass, reproduced | Actual Arc01→Arc02→Arc03 public data flow, common/individual octave changes, altered players, MIDI/i64 boundaries and typed failures. |
| A5 | Pass, reproduced provenance and inspected compatibility | Both actual package clients/examples, exact source/archive bytes, one provider and independently reconciled complete matrix/legacy/harmonics evidence. |

No confirmed source defect, optional source nit or unresolved musical-contract issue was found. This review is limited to local Arc03 acceptance: it does not close Project11 rows, attest hosted CI or registry availability, authorize publication, or open Arc04. DM-07/08/09 and later-arc obligations retain their existing disposition. No listening conclusion is claimed.

## Coordinator’s archive note

See the [formatted independent client](artifacts/composition.rs), [results](artifacts/composition.txt), [package rehearsal](artifacts/replay.md) and [slice verification](slice01-voicing-space/cdc-verification.md). Working log names above refer to the temporary review directories.
