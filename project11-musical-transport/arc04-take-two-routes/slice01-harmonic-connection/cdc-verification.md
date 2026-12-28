# Slice01 · Independent CDC verification

**Verdict: accepted locally for the slice at 04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8.** S1–S9 are independently supported. No unresolved production finding. Fresh Arc04 composition, coordinator closure, project acceptance and release remain separate gates.

28 December 2026 · CDC Sol · Assigned GPT-6.1 Sol High context. CC Luna authored the production implementation. Sol authored only scratch planning and verification code and independently performed the checks below. The coordinator owns canonical records, integration, Git and package creation.

## Exact pair and reviewed source

- mt-rs baseline d5015f2db839213179fa506d898fb026d529c8d8; final 04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8; tree 718a95f4b1798438be65b445f02c50cdef921e11; dedicated uat/discrete-maths-0.2.0 branch.
- Staged discrete-maths 0.2.0 source 7d2507691a6cfa6af33d0adceab5d98521df3576; tree 3672b6170f17bfc718697ec7142c0e0a8a2d97ee. The actual provider archive SHA-256 is 160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd. provider_check.rs independently compared all 48 staged source/test/example files, README, LICENSE and original manifest with the pinned local Git objects, byte for byte; provider-inspection.txt records the result.
- Read the complete seven-file change: new harmonic_connection.rs, public integration tests and shipped example; README section; oth exports; internal VoicingSpace projection/rank helpers; and internal BaseSpace graph visibility. The final diff is 903 insertions and two deletions. Inspected neighboring Arc03 state invariants and provider Connection/IntegerMap/IntegerConnection contracts. No dependency, CLI, tuning or unrelated source change.
- Read both AGENTS files, Project11 plan/ledger, complete required Arc03 slice Markdown, current Arc04 arc/ledger/assignment and canonical slice terms, collaboration-framework, applicable Rust guidance and change-review/closing/retrospective guidance. Historical memory supplied ownership context only; acceptance below uses current source and executed checks.
- After explicit CC source freeze, snapshot.rs copied the candidate into sol/review. final_compare.rs independently checked the exact integrated pin and **all 226 tracked files**, proving byte equality with the frozen matrix input. final-snapshot-comparison.txt records that result. The extra snapshot file is CC's untracked return, not a source delta.

## S1–S5: independent public client

client/src/main.rs imports music_comp_mt alone, with defaults disabled; its oracle.rs derives representative tuples from pre-Arc04 quintal/quartal root constructors and semitone-by-semitone scalar movement. It independently derives graph adjacency from the unique unordered set differences. Neither expected physical movement nor expected register/rank uses the production connection or a direct maths import.

The client passed on frozen source, then on **both actual extracted mt library archives** using stable and Rust 1.91.0 respectively. The definitive runs are client-package-stable-final-run.log and client-package-msrv-final-run.log. Both assert:

- Exactly 228 chords, independently derived 600 undirected / 1,200 directed edges, both families and all four representatives: **9,600 directed representative cases per rule**. Common-tone results change only the unique source-only player by one semitone and hold the other three slots. Fixed-index results preserve the declared native rank, independently derived in successor coordinates.
- All source-rank signed offsets are reconstructed from actual physical tuples and destination normalization. Reverse checks start at the **mapped destination rank**. There are **100 rank-dependent directed edges for Arc03's bass-normalized representatives**. Fixed-index offsets under the explicit NormalizedBass policy are zero. Its finite operation is usable without playback; missing fixed-index policy and unexpected common-tone policy return distinct typed errors.
- **67,200 shifted register round trips per rule**, at common semitone shifts -1200, -24, -12, 0, 12, 24 and 1200. Every check includes the exact reverse tuple and valid empty-route identity. **53,760 two-step compositions per rule** agree with independently composed physical motion and finite projection; joins agree with sequential execution.
- A real Arc01 C–G/E–B connector selects the actual parent stack; Arc02 derives its successor; Arc03 retains the actual origin; that chord and tuple feed Arc04. The first six forward edges give F=[48,56,65,71], and final six backwards give B=[47,53,60,68]. The destination comparison applies to B's actual tuple to obtain F; swapped routes and inverse recover B, including shifted registers. The comparison property is also checked for every starting rank in both families. Unequal endpoints and application to another chord fail.
- Four prescribed laps are independently replayed slot by slot and matched at **all 49 stops**. Bass visits 48,50,55,57,60. Final [60,67,74,81] has the original finite state and +12 per player. MIDI and unbounded traces agree while in range. This is the Arc04 register-retention regression, not Arc05 group or Arc06 score acceptance.
- Invalid/outside-base/nonadjacent/repeated chords, wrong joins/endpoints, wrong family, duplicated/reversed tuple, absent/unexpected policy, inverted bounds, opening bounds and intermediate bounds fail. A round trip whose endpoint fits but intermediate top reaches 70 fails bounds 0..=69 at stop one. Empty paths still validate the opening. Inputs are passed by value and no partial trace is returned on failure.
- **19,200 signed-extreme physical edge checks per rule** exercise representable and unrepresentable results near both i64 limits. Independent arithmetic predicts **200 common-tone and 1,206 fixed-index overflow rejections**. Valid near-127 MIDI tuples exercise **100 intermediate MIDI overflow rejections** rather than failing before playback.

The coordinator's separate historic DM-08 reconciliation is inspected and attributed, not claimed as a Sol-executed program: ../artifacts/representatives.rs and representatives.txt. For {0,1,4,7}→{0,1,4,8}, its historic quintal section gives permutation [1,2,3,0] and offsets [0,0,0,1], while the bass-normalized section gives zero offsets. It checks all 9,600 physical tuples and reverse offsets under the change of representatives; directed-edge counts are 874 neither varying, 36 bass only, 226 historic only and 64 both. Thus historic 290 and normalized 100 refer to different sections and agree on actual sounding transport. Sol's two package clients independently establish the normalized physical result above.

## S6–S7: ownership and compatibility

HarmonicConnection borrows the existing BaseSpace graph and VoicingSpace projection, stores reusable provider-checked finite maps, and covers both selected families. RegisteredConnection borrows it and delegates lift validation, steps and comparisons to DM-08 IntegerConnection. Provider IntegerMap owns inverse/composition offsets. Musical code derives unique moving pitch classes and family/rank data, reconstructs sounding bass with checked wider arithmetic, and delegates placement to existing VoicingSpace geometry. The provider retains the shared petgraph-backed graph and general mathematics; DM-09's existing Euclidean operations suffice. There is no copied graph/lift engine, self-reference, unsafe code, new dependency or provider request.

Independently ran both compiler lines concurrently with separate targets and compiler-labelled logs. matrix.rs requires an explicit compiler argument, locks each invocation and creates new logs exclusively. Both completed all **23 commands**, 46 logs total. summarize.rs derives the exact test counts in matrix-summary.txt:

| Suite, each in debug and release | Passed per compiler/profile |
|---|---:|
| Default workspace | 1,174 |
| mt no defaults | 1,071 |
| mt midi | 1,077 |
| mt serde | 1,094 |
| Combined workspace features | 1,174 |

Each also passed fmt, six locked all-target Clippy variants with warnings denied, warning-denied all-feature workspace docs, and musical_actions, registered_motion, voicing_space and harmonic_connection examples. Tests cover existing CLI, harmonics/acoustics, OTH symbols/identification, DyadSpace, legacy inversion, actions, MIDI and serde. Actual compiler lines are stable 1.101.0 and Rust 1.91.0. The actual cwd inherits the staged parent Cargo config, and all runs are offline.

## S8: actual archives and provider resolution

Coordinator created the packages. Sol independently compared **all 190 source/test/example files plus README in each actual extracted mt archive** with final 04b4613. Both match byte for byte; the new example is shipped. Original manifests request provider 0.2.0 and contain no patch; normalized shipped manifests contain no local override. package-inspection.txt records the checks. Each independently executed package client resolves the actual stable/dist or msrv/dist library and the single intended staged provider; its tree and complete metadata are in client-package-{stable,msrv}-final-{tree,metadata}.log.

Independently hashed the actual archives:

| Archive | SHA-256 |
|---|---|
| Stable mt 0.8.0 | efdafc4ebd08b93459ccd2a548cdb2a4acc86a0f5f414c970dcfbc7db4aff145 |
| Minimum mt 0.8.0 | 30d81dc35f9469fe20b7db17e72d2a8f4fb4bff3a74bfa7171d43ee6cee89be6 |
| Stable CLI 0.8.0 | 755f9fa28ce2b7226c38a1244439242ffddd9e5d8d97e76b535ce652e5e6764b |
| Minimum CLI 0.8.0 | cc289305507dfb668066271b669c175dbda2bfa455c0fcbd2430dcd4b68e03b6 |

Coordinator stable.log and msrv.log milestones were inspected: package creation/extracted CLI installation, 32 README doctests including the new example, harmonics M2/M3 public clients, installed CLI/model checks, nine legacy CLI parity cases and all four incremental packaged examples pass. These remain coordinator-executed observations; Sol independently executed the two full musical package clients and byte comparisons described above. Registry resolution/checksums, hosted CI and publication are outside this local staged-pair acceptance.

## S9: findings, records and bubble-up

No substantive production defect or post-freeze repair was found. Before freeze, Sol recommended explicit policy semantics, destination-rank inverse checks, shifted destination comparison, empty-path bounds and local-rank documentation. CC incorporated the contract. The approved API adjustment to one connection covering both families is reflected in canonical planning; it did not reduce the two-family acceptance population.

The canonical closing-report.md was read and checked against all nine rows and the actual diff. It additionally records coordinator pre-freeze requests for accessible public return types, widened placement via VoicingSpace::realize, a concrete reversible B-flat example and intermediate MIDI checks. It records a draft test's incorrect rejection of legal [48,55,62,70] and a draft Result/Option lookup error. The frozen source accepts that legal altered chord, rejects the genuine off-family octave alteration, uses the existing placement helper, and passes the required checks. These coordinator-reported draft corrections are dispositioned before freeze; they are not omitted from the finding history or counted as post-freeze production repairs.

The first source-client attempt failed to compile because Sol matched distinct legacy quintal/quartal wrapper types before converting each arm to [i64;4]. This reviewer-only correction is preserved in client-source-stable-frozen-run.log. The corrected source run and both definitive package runs pass. Production source and frozen matrix input were unchanged. No refinement iteration or scope deferral was needed.

done-ledger.md accounts for all nine opening rows. CC's cc-return.md and the actual diff agree with the delivered checked finite/registered connection, joins/comparison, documented errors, tests, README and shipped example. The sole slice delivers its assigned Arc04 increment with no silent omission or new provider gap. Return groups, tree frames, searches, CLI extensions, final score/listening claims, project acceptance and release remain outside Arc04. The coordinator integrates durable scratch evidence under the owning slice's artifacts and performs fresh arc composition. cdc-retrospective.md and arc-cdc-retrospective.md carry the required analysis.

All Sol writes stayed under /private/tmp/mt11arc4.nV2OQlSR/sol. Sol performed no source repair, Git write, network action or delegation. Sandbox symlink failure was handled using the instructed require_escalated execution fallback.

## Coordinator’s archive note

Working log names refer to the temporary review directory. Retained evidence includes the [independent client](artifacts/main.rs), [physical oracle](artifacts/oracle.rs), [observations](artifacts/oracle.txt), [matrix](artifacts/matrix.txt), [source comparison](artifacts/final-snapshot-comparison.txt), [packages](artifacts/package-inspection.txt), [provider](artifacts/provider-inspection.txt), [CC return](artifacts/cc-return.md), [replay guide](../artifacts/replay.md) and [arc retrospective](../cdc-retrospective.md).
