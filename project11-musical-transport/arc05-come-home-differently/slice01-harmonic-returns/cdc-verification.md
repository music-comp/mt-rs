# Slice01 · Independent CDC verification

**Verdict: accepted locally for the slice at `5bdc38433090e2375f3b4682b96a2e8eb004b6fe`.** S1–S9 are independently supported. No unresolved production finding. Fresh Arc05 composition, coordinator closure, project acceptance and release remain separate gates.

28 December 2026 · CDC Sol · Assigned GPT-6.1 Sol High context. Luna implemented production source. Sol planned the slice and authored only scratch verification code. The coordinator owns canonical records, integration, Git and packages. Execution attribution is preserved below.

## Exact pair and reviewed source

- Baseline mt-rs `04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8`; final `5bdc38433090e2375f3b4682b96a2e8eb004b6fe`; tree `4a6c9b161eab8f877456e00318733cc32049b88f`, on `uat/discrete-maths-0.2.0`.
- Staged discrete-maths 0.2.0 source `7d2507691a6cfa6af33d0adceab5d98521df3576`; provider archive SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. provider_check.rs independently compared all 48 staged source/test/example, README, LICENSE and original-manifest files with the pinned Git objects, byte for byte. Gate's separate raw-archive comparison was inspected and agrees.
- Read the complete six-file increment: new harmonic_return module, public integration tests, shipped example, README addition, OTH exports and internal harmonic_connection bridges/errors. The final diff has 916 insertions and eight deletions. Inspected neighboring Arc04 playback/state invariants and provider cycle, tree-frame, reframe and holonomy contracts. Internal bridges remain pub(super). No dependency, provider, manifest, CLI or unrelated source change.
- Read both AGENTS files, Project11 plan/ledger, required Arc04 slice Markdown, current Arc05 plan/ledger/issued prompt/slice terms, collaboration-framework and applicable Rust/review/ledger/closing/retrospective guidance. Current source and executed checks supply acceptance; no historical memory claim supplies a gate.
- After CC explicitly froze source, snapshot.rs copied 230 files, including CC's untracked return. final_compare.rs subsequently checked the exact integrated SHA and **all 229 tracked files**, byte for byte against the frozen matrix input; it passed again after both matrices completed. final-snapshot-comparison.txt records the result.

## S1–S5: independent musical client

client/src/main.rs imports music_comp_mt alone with defaults disabled. oracle.rs derives adjacency from unordered pitch-set differences, representative voices from pre-Arc04 quintal/quartal root constructors and semitone scalar walking, and its own BFS/stems/fundamental walks. No expected answer imports the provider or calls production transport/return algorithms. Small test-call adapters merely forward to public checked registered/framed constructors; they produce no expected answers.

The definitive source run is client-source-stable-frozen-run.log. The same full client then passed on **both actual extracted mt library archives**, using stable and Rust 1.91 respectively: client-package-stable-final-run.log and client-package-msrv-final-run.log. Each asserts:

- Exactly 228 chords and 600 undirected/1,200 directed edges. Independent BFS at roots 0 and 227 gives genuinely different undirected 227-edge tree sets. Every production tree edge and all **373 fundamental walks per tree** equal the independently reconstructed chord-level result. Verifier-local row indices are not exposed as public musical identifiers.
- **11,936 full return cases** = two trees × 373 walks × two rules × eight representatives. The actual registered trace matches independent physical slot motion at all **137,664 forward steps**, and reverse playback recovers the exact opening. Both families/all four successor ranks are checked against signed semitone sum divided by twelve modulo four. The full signed change in the sum of sounding pitches is checked before reduction. Root 0 has signed cycle sums {0,12}, with 49 nonzero cycles; root 227 has {-12,0,12}, with 58. Fixed-index traces use the explicit NormalizedBass policy and preserve native rank.
- All checked return maps act on actual Arc03 states, their inverse recovers the source, and images() is tested in documented native-rank order, including quartal predecessor numbering. **35,808 shifted ClosedHarmonicWalk playbacks** at -24, 0 and +24 semitones retain the physical endpoint. Finite and registered results agree without inferring register from reduced rank.
- Independently close the physically derived generator set under composition. Both trees' exact public element sets are the same diagonal rotations of the two families, giving common-tone order four; fixed-index has exactly the identity/order one. Verify all public-element products and inverses remain in the exact expected set.
- Arbitrary family-preserving labels at all chords give **4,800 directed-family edge equations** across both rules, checked against q_target composed with physical edge composed with inverse(q_source). Independently replay each root-to-vertex physical stem to derive every tree frame, then check **9,600 directed-family tree-frame edge equations**, including non-tree edges. All tree edges additionally become identity in both directions. **2,984 family-local loop maps** equal independently conjugated physical returns; tree-root coordinates retain the original return.
- A dedicated order-three q=[1,2,0,3] and noncommuting C4 generator distinguish q H q^-1=[3,2,0,1] from q^-1 H q=[1,3,0,2]. Both families match the former and reject the latter. Labels have a coordinate-only API; the registered musical route and pitches remain unchanged.
- Real public data flow starts with the C–G/E–B dyads, selects the actual pure-parent connector, derives its chord/stack and registered origin, obtains the Arc02 scalar successor and passes those values through Arc04 into Arc05. One lap's finite and registered result equals that actual successor. Four laps match **all 49 ordered stops**, bass C D G A C and [60,67,74,81]. The finite map is identity while registered displacement is +12 per player. The +12 result is also checked from every rank of both families.
- Empty identity; inverse/reverse; missing or inappropriate playback policies; wrong root/rule/family; outside chords, nonedges, repeated chords and open walks; invalid/duplicate/outside local labels; group limits; opening/inverted/intermediate bounds; and signed overflow all fail or succeed at their declared checked boundaries. Legal [48,55,62,70] is accepted as a neighboring altered chord and rejected only when applied at the wrong return root. A two-edge return whose endpoint fits but intermediate top reaches 70 fails bounds 0..=69.

## S6–S7: ownership and compatibility

HarmonicReturn borrows HarmonicConnection and its existing graph/projection. The provider owns CycleBasis, loop_map, holonomy, finite permutation/group operations, tree_frames and reframe. mt-rs owns musical chord/family names, checked local label inputs and physical state presentation. ClosedHarmonicWalk playback accepts an already-checked reusable RegisteredConnection and uses Arc04's IntegerConnection lift and bounds. There is no copied graph/group/lift engine, self-reference, unsafe code or new provider request. DM-07 and DM-08 remain implemented provider inputs; DM-09's existing Euclidean composition still suffices.

matrix.rs ran **both compiler lines simultaneously**, with explicit compiler arguments, isolated targets, compiler-labelled logs, exclusive log creation and execution locks. Actual cwd was sol/review, inheriting the external parent provider config; CARGO_HOME was ../cargo and all commands were offline. Both processes exited successfully after all **24 commands each**, 48 logs total. Cargo identities are stable 1.101.0 and 1.91.0. summarize.rs mechanically derives:

| Suite, each in debug and release | Passed per compiler/profile |
|---|---:|
| Default workspace | 1,178 |
| mt no defaults | 1,075 |
| mt midi | 1,081 |
| mt serde | 1,098 |
| Combined workspace features | 1,178 |

Each compiler also passed fmt, six locked all-target Clippy variants with warnings denied, denied-warning all-feature workspace docs, and musical_actions, registered_motion, voicing_space, harmonic_connection and harmonic_return examples. Existing CLI, harmonics/acoustics, OTH symbols/identification, DyadSpace, legacy inversion, MIDI and serde remain covered. matrix-summary.txt preserves the per-log counts.

## S8: actual archives and local overrides

The coordinator created the archives; Sol independently checked their payloads and executed both extracted-library clients. final_compare.rs verifies exact file populations as well as bytes for **all 193 source/test/example files plus README in each library extraction**, against final source. Original manifests request provider 0.2.0; normalized shipped manifests contain no local paths or patches. metadata_check.rs verifies the actual stable/dist and msrv/dist library manifest paths, exactly one intended staged provider manifest, and single-provider inverse trees. Complete metadata/tree logs and metadata-inspection.txt retain those observations.

Sol independently hashed the actual raw archives:

| Archive | SHA-256 |
|---|---|
| Stable mt 0.8.0 | 2760e901cb778f11539287e4b9a19a8156a36ee9ca0cea99ab05782f35fd0625 |
| Rust 1.91 mt 0.8.0 | 57979e172b6f60f6e46ea52892d2187aaf71d74cfa7a221a63955c33ab363181 |
| Stable CLI 0.8.0 | 54e1aae327027bb08e195bddbbd4d0b4338dde4ee4a68467300f97b4954651f7 |
| Rust 1.91 CLI 0.8.0 | 9f99d90b017514fd272dfe338e5170c556eb11e1ba2c128ed42d39bb6b5b1e86 |

The fresh gate's provenance.txt and exact stable/msrv CLI lock diffs were inspected. Its independent raw extraction confirms all 199 library payload files and all 12 CLI payload files, with one explicit distinction: the **raw CLI Cargo.lock** retains mt's registry source and checksum, exactly equal to that compiler's library .crate digest above. The **tested CLI distribution tree** drops only those two lockfile lines when the declared external local-library override is resolved. All other CLI payload bytes agree. No local override is shipped in either manifest. This local staged-pair installation is distinct from registry validation; do not claim the tested CLI lockfile is byte-identical to the raw CLI archive.

Coordinator stable.log and msrv.log were inspected for actual package, CLI install, README/client, acoustics and all five packaged example commands and final ALL PACKAGE CHECKS PASS markers. Sol's Rust coordinator-summary helper derives **2,724 passed/zero failed test executions per compiler** and 36 explicit RUN commands from those logs. The installed CLI parity observations are nine cases per compiler; M2/M3 typed and JSON/model checks also pass. Those are coordinator-executed checks, not Sol-executed ones. The coordinator additionally reports recursively identical stable/msrv payloads (199 library/12 CLI files) and census/quartet/MIDI/WAV parity. These supplementary study observations remain attributed; they do not close Arc06 or a listening claim. Registry checksums/resolution, hosted CI and publication remain outside this local acceptance.

## S9: findings, close and bubble-up

No substantive production defect, post-freeze source change or refinement iteration was needed. Early exchange resolved reusable playback/framed views, sparse labels defaulting to identity, native-rank images versus successor labels, observable interior edge maps, and noncommuting conjugation tests. These are concrete API refinements within the full eight-state/two-rule acceptance population.

CC's cc-return.md records draft corrections to native rank ordering, cross-family comparisons and reversed routes without a repeated root. The coordinator's supplied slice-close.md records moving the README section from after the licence into OTH, correcting an initially misstated pitch, explicit label/rule errors and observable framed edges. Final source/docs and both package runs confirm their disposition. Sol's first public adapter attempt failed to compile because it targeted the preceding draft API while Luna was refining reusable playback/framing; that pre-freeze failure is retained in client-source-stable-public-preflight-run.log. The updated adapter and all definitive source/package runs pass. This is not a production failure or a post-freeze repair.

Read and reconciled the issued cc-prompt.md, canonical slice-plan/ledger, CC return and coordinator-supplied slice-close.md draft against all nine rows, the complete diff and actual pin. The draft's source identities, capability claims, populations and correction history are supported. done-ledger.md accounts for nine opening/nine done rows without deferrals or no-ops. Slice and arc retrospectives are supplied for canonical integration. This sole slice delivers the assigned Arc05 capability; no provider gap, silent omission, changed musical convention or roadmap amendment arose. The fresh reviewer owns the separate arc composition verdict. Search, final three-phrase score, project acceptance, CI/registry and release remain later gates.

All Sol-authored files stayed under /private/tmp/mt11arc5.OKq0F7YJ/sol. Sol performed no production repair, Git write, network action or delegation. The instructed require_escalated fallback handled the executor's configured symlink-root failure. Durable independent sources/logs/comparisons are returned for coordinator integration under the slice artifacts/ home.

## Coordinator’s archive

The following files preserve the reproducible parts of the review. Scratch paths identify the original runs. The [replay instructions](../artifacts/replay.md) use local paths of your choice.

- [CC return](artifacts/cc-return.md), [frozen input](artifacts/final-snapshot-comparison.txt), [provider](artifacts/provider-inspection.txt), [package comparison](artifacts/package-inspection.txt) and [resolved dependencies](artifacts/metadata-inspection.txt)
- [Public client](artifacts/main.rs), [independent physical model](artifacts/oracle.rs), [matched results](artifacts/oracle.txt) and [48-command matrix](artifacts/matrix.txt)
- [Fresh review](../cdc-verification.md) and its [archive checks](../artifacts/provenance.txt)
