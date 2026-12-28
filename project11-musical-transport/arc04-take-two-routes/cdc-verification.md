# Arc04 independent assembled-arc gate

**Verdict: PASS for local Arc04 closure at mt-rs `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8` with staged discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`.** No unresolved production finding, missing Arc04 capability, scope reduction or new provider gap was found. This verdict does not accept the whole project, open Arc05, authorize remote actions or publication, or establish listening claims.

28 December 2026. Fresh assembled-arc reviewer, separate from CC Luna and slice reviewer Sol. All reviewer writes were confined to `/private/tmp/mt11arc4.nV2OQlSR/gate`; no source repair, Git mutation, network operation or delegation was performed. The sandbox failed before process launch because a configured writable root traverses a symlink. Standard commands were retried using the assigned `require_escalated` fallback. Rust was used for the client, helpers and audits.

## Exact reviewed inputs

- Baseline mt-rs: `d5015f2db839213179fa506d898fb026d529c8d8`.
- Final mt-rs: `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8`; tree `718a95f4b1798438be65b445f02c50cdef921e11`.
- Provider: staged `music-comp-discrete-maths 0.2.0`, VCS pin `7d2507691a6cfa6af33d0adceab5d98521df3576`. Its active directory is byte-identical to this reviewer's independent extraction of the actual provider archive.
- Canonical slice closure inspected after coordinator commit `ef64439`: one planned slice, all nine S1–S9 rows done, closing report, independent CDC verification, CC return, slice retrospective and arc retrospective.
- Read Project11 plan and full ledger, Arc04 plan and ledger, all opening slice Markdown, both AGENTS files, collaboration-framework and Rust guidance. Inspected every final changed file: README, new connection implementation, public tests, shipped example, exports, internal voicing helpers and graph visibility. Final diff is seven files, 903 additions and two deletions. Inspected neighboring VoicingSpace invariants and provider finite/integer inverse, composition, comparison and step contracts.

## Arc ledger decision

| Row | Decision and evidence |
|---|---|
| A1 Reviewed delivery | **PASS.** Sole slice and S1–S9 reconcile with actual seven-file delivery and final pair. Child records distinguish independent runs from coordinator package replay. No hidden deferral or post-freeze repair. Scope still excludes return groups, trees, search, CLI extensions and final Borrowed Step score. |
| A2 Physical transport | **PASS, independently reproduced on both actual extracted libraries.** The mt-only client derives exactly 600 undirected / 1,200 directed edges from pitch-class set differences, independently enumerates stack traversals and semitone-scanned representatives, and tests 9,600 cases per rule. Both families, all native ranks, finite projection, exact physical slots, three octave shifts, target-rank inverses, empty identity, joins, non-return two-edge compositions and invalid boundaries pass. Fixed-index finite use is independent of sounding policy; missing/unexpected policy errors and reversible NormalizedBass playback pass. |
| A3 Musical composition | **PASS, independently reproduced.** Actual seven-connector result selects D–A and its parent stack; T0/I9 and ordered reversal are checked; Arc02 derives the scalar successor; Arc03 changes origin and recovers the actual registered opening. That recovered tuple and derived parent feed Arc04. F is [48,56,65,71], B is [47,53,60,68]. Destination comparison carries B to F; inverse and swapped routes recover B. Comparison also agrees with an independent reverse-second-then-first physical oracle for every destination state in both families, three registers and both rules. Wrong destination and unequal endpoints fail. |
| A4 Signed carry | **PASS, independently reproduced.** All 9,600 normalized physical transitions and target-rank reverses pass; 100 directed edges have varying offsets in this section. A separate raw-seed oracle in the same gate client reproduces all 9,600 historical transitions over 1,200 directed edges, the exact DM-08 [1,2,3,0] / [0,0,0,1] witness, and 290 varying edges. Every transition satisfies `raw_carry = normalized_carry + source_representative_octave - destination_representative_octave`. Both conventions produce identical ordered playback. Four laps match all 49 supplied tuples, bass 48,50,55,57,60 and final [60,67,74,81]; all eight states in both rules also agree with independent four-lap playback. |
| A5 Compatible packages | **PASS.** Independently checked final tracked source equality, all shipped library source/test/example bytes, README and original manifest, both actual package clients, metadata/inverse trees, archive digests and provider archive equality. Independently inspected all 46 real Sol matrix logs and recomputed test totals. Coordinator's actual package/installed CLI/README/harmonics replay was inspected and is attributed separately below. No shipped provider override or second provider. |

## Independently executed package clients

`main.rs` imports only `music_comp_mt` for musical calls. Its oracle scans adjacent semitones and independently enumerates player orders; it neither imports provider mathematics nor uses HarmonicConnection as the expected-physical-motion oracle. `run_client.rs` generates isolated mt-only manifests, copies exactly this client and retains command output. All Cargo invocations run offline from the **actual client cwd**, inheriting the parent staged-provider configuration.

Definitive commands:

```text
/private/tmp/mt11arc4.nV2OQlSR/gate/run-client stable
/private/tmp/mt11arc4.nV2OQlSR/gate/run-client msrv
```

They invoke locked `cargo run` against these actual extracted packages, with independent target directories:

```text
gate/stable-client -> stable/dist/music-comp-mt-0.8.0
gate/msrv-client   -> msrv/dist/music-comp-mt-0.8.0
```

Current stable uses `/private/tmp/dmgroups.E4KfaAGP/current`, Cargo 1.101.0; minimum uses Rust/Cargo 1.91.0. `stable-run.log` and `msrv-run.log` both end with `Independent assembled Arc04 mt-only gate PASS`; corresponding `*-version.log`, `*-metadata.log`, `*-tree.log` and `*-lock.log` retain exact execution identities and resolution.

Each definitive run includes:

- 9,600 independent representative transitions **per rule**, with one uniquely changed player for common-tone transport and preserved native family rank for fixed-index transport.
- 28,800 shifted forward/inverse/empty/two-step checks and joins **per rule** at shifts -36, 0 and +48, plus a non-returning two-edge composition for each representative transition.
- All eight arbitrary destination states, three octave shifts, both rules: finite and registered comparison, inverse and swapped routes agree with literal reverse-second-then-first movement.
- Exact historic DM-08 edge and 9,600 raw-seed transitions, with explicit section-change equation and 290-versus-100 reconciliation.
- Invalid/self/nonadjacent/outside routes, wrong joins/endpoints, wrong family, duplicate pitch classes and one-player octave changes, absent/unexpected policy, inverted bounds, empty-opening bounds and an intermediate-only lower-bound violation. Signed i64-limit source tuples are first accepted as empty identities; mathematically overflowing physical arrivals are rejected through typed errors. No input mutation or partial trace is exposed.

The coordinator's separately retained `artifacts/representatives.rs` and `representatives.txt` were read. Their [874 neither, 36 normalized-only, 226 historical-only, 64 both] directed-edge counts reconcile exactly with the two totals independently reproduced here. This reviewer did not execute that coordinator program and does not claim its execution.

## Source, provider and archive audit

`audit.rs` reads the final Git objects and checks all 226 tracked files against CC's frozen export, Sol's frozen matrix snapshot and both actual packaging input directories. Every file is byte-identical. In each extracted library, all 190 source/test/example files, README and original manifest match final source; the archive VCS pin matches the final revision. Both complete stable/minimum library payloads are byte-identical, as are both complete CLI payloads. Archive container digests differ, so the report records actual archive identities rather than inferring container identity from payload equality.

The actual client metadata contains exactly one `music-comp-discrete-maths 0.2.0` package at the intended staged manifest; inverse trees bind it to each exact extracted library. Original manifests preserve the registry 0.2.0 requirement and Rust 1.91.0 floor; shipped manifests have no local override. `provenance.txt` records the successful audit and full paths.

| Actual archive | SHA-256 |
|---|---|
| Stable library | efdafc4ebd08b93459ccd2a548cdb2a4acc86a0f5f414c970dcfbc7db4aff145 |
| Minimum library | 30d81dc35f9469fe20b7db17e72d2a8f4fb4bff3a74bfa7171d43ee6cee89be6 |
| Stable CLI | 755f9fa28ce2b7226c38a1244439242ffddd9e5d8d97e76b535ce652e5e6764b |
| Minimum CLI | cc289305507dfb668066271b669c175dbda2bfa455c0fcbd2430dcd4b68e03b6 |
| Staged provider | 160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd |

Ownership is appropriate: BaseSpace supplies its shared petgraph-backed graph, VoicingSpace supplies the eight-state projection, Connection handles finite transport, IntegerMap handles inverse/composition at the correct rank, and IntegerConnection handles registered steps/comparison. The musical layer derives slot motion and selected rank, retains signed coordinate and uses existing checked geometry for placement. No second graph, copied generic transport engine, new dependency, unsafe/self-referential implementation or tuning abstraction was introduced.

## Child and coordinator evidence reconciliation

This reviewer inspected `sol/matrix.rs`, then independently parsed every required real matrix log using `matrix_audit.rs`. `matrix-audit.txt` records 46 inspected commands: 23 per compiler, all successful. Each compiler/profile has these passing test/doc-test counts: default workspace 1,174; no-default mt 1,071; midi 1,077; serde 1,094; combined workspace 1,174. Both debug and release pass. Six locked all-target warning-denied Clippy variants, fmt, warning-denied all-feature docs and all four incremental examples complete successfully. Test suites retain CLI, harmonics, symbols/identification, dyads, inversion, MIDI and serialization coverage. These full matrix executions belong to **Sol**, rather than this gate reviewer.

Read the canonical child closing report, S1–S9 ledger, CDC verification, both retrospectives and CC return. Child results use the same final pair and source bytes as this gate. Sol's larger 67,200 shifted round trips, 53,760 two-step compositions and 19,200 signed-extreme edges per rule are correctly attributed to Sol's oracle, rather than substituted for this gate's separate populations. The original altered-chord negative fixture was corrected before source freeze, and the final production regression accepts that valid voicing. Child reviewer wrapper-type compile correction did not alter production. No unresolved child finding remains.

Inspected coordinator `packages.rs`, successful `stable.log`/`msrv.log` completion and actual milestones for 32 packaged README doctests, harmonics M2/M3 clients, installed CLI/model checks, nine legacy CLI parity cases and four packaged incremental examples. Package creation/installation and these replay executions belong to the **coordinator**. This gate independently executes the assembled package clients and provenance checks above; it does not relabel coordinator observations as its own execution.

Both retrospectives retain the useful follow-through: actual cwd, explicit compiler identities, separate targets, source freeze/byte comparison, independent physical tuples and named representative convention. They require no roadmap, dependency, release or scope change. The single slice composes into the exact Arc04 promise. Project MT11-07–09 and supporting MT11-14–16 gain this local arc evidence; project ledger rows and explicit project acceptance remain open.

## Reviewer corrections and limits

Rehearsal failures were reviewer/harness issues, not production findings: [48,55,62,68] is a valid altered selected voicing, so the negative fixture was replaced by duplicate-PC and one-player-octave tuples; a signed overflow can use the public nested Voicing/Geometry typed error rather than only top-level Overflow; a metadata text matcher initially counted a dependency reference as a second package; and the matrix parser initially selected the token after the numeric failure count. Each was corrected and its real check rerun. The first supplemental stable rehearsal used the host's 1.95 installation; definitive stable package runs were repeated with the required current-stable 1.101 installation. An early MSRV package attempt stopped before Cargo because its extraction was not yet ready; the definitive run uses the completed actual package.

No hosted CI, registry resolution or publication was performed or inferred. Supplied Four Returns tuples and seeds are musical input from the local staged provider, not fetched media. Four laps validate Arc04 register retention only; group analysis, arbitrary coordinate changes, route search, the final score and listening interpretation remain later authorized work. **All five Arc04 ledger rows are supported for local closure.**

## Coordinator’s archive note

The retained [independent client](artifacts/composition.rs) takes the path to the historical catalogue as an argument. Its [results](artifacts/composition.txt) matched the two package runs. See also [provenance](artifacts/provenance.txt), [matrix audit](artifacts/matrix-audit.txt), [replay instructions](artifacts/replay.md) and the [slice review](slice01-harmonic-connection/cdc-verification.md). Other working filenames refer to the temporary review directories.
