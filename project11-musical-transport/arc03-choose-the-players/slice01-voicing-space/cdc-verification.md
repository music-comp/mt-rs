# Slice01 · Independent CDC verification

**Verdict: accepted locally for the slice at d5015f2db839213179fa506d898fb026d529c8d8.** S1–S8 are independently supported; no unresolved production finding. This accepts the implementation slice. The fresh Arc03 composition gate, coordinator closure, eventual project review and release decision remain separate.

28 December 2026 · CDC Sol · Assigned OpenAI Codex Sol High context. CC Luna authored the production implementation. Sol authored only the assigned scratch verification and planning records and performed the independent checks below. The coordinator owns canonical planning, source integration, Git and package creation.

## Exact pair and change coverage

- mt-rs baseline f97ecc4ea15c2dd42a04fb4216e6299572131034; final d5015f2db839213179fa506d898fb026d529c8d8, tree 407d412545e27ff2fdb51c5b825c76302576e4ce; UAT branch uat/discrete-maths-0.2.0.
- Staged discrete-maths 0.2.0 source 7d2507691a6cfa6af33d0adceab5d98521df3576, tree 3672b6170f17bfc718697ec7142c0e0a8a2d97ee. Independently rehashed current staged archive SHA-256: 160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd. Source/compiler clients actually resolve the extraction at /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/uat-discrete-maths-0.2.0/music-comp-discrete-maths-0.2.0 through the external parent configuration.
- Reviewed all five changed files: README voicing section, oth re-export, complete voicing_space.rs, complete integration tests and complete shipped example. Final change is 724 inserted lines. Inspected neighboring PcChord/PcStack/VoicedChord, existing quintal and quartal root/cycle implementations, catalogue, RegisteredScale and provider representative/alignment and fibre/group contracts. No legacy source was modified.
- Read both AGENTS files, Project11 plan and MT11-06/14–16, Arc03 plan/ledger/handoff, Arc02 plan/evidence precedent, collaboration-framework and applicable Rust review/error/invariant guidance. The memory quick pass supplied no relevant Project11 evidence.
- After explicit CC freeze, snapshot.rs copied the source to sol/review. final_compare.rs independently checked the final commit pin and **all 223 tracked files**, establishing byte equality with that snapshot. Both full matrices therefore apply directly to the exact final source; no post-matrix code or documentation delta is being retained by inference.

## S1–S4: independent public musical client

client/src/main.rs imports music_comp_mt alone; its sole direct dependency has defaults disabled. It derives expected representatives from pre-Arc03 quintal_root, quartal_root and legacy inversion APIs. Its independent scalar oracle walks semitone by semitone until meeting the next collection member. Expected native cycles, family membership, registration and relative differences do not use the production torsor or provider coordinate engine.

The client passed on the frozen source and then on **each actual extracted mt archive**, using stable 1.101.0 and minimum Rust 1.91.0 respectively. clients.rs records the commands in compiler/mode/run-specific logs. The two final package clients contain the same oracle source and passed:

- Exactly **228 chords, 456 fibres and 1,824 selected states**, checking chord and family projections, normalized full ordered tuples, native rank and explicit common successor rank.
- Every **7,296 within-family relative move**, checking the expected successor displacement independently, apply/relative round trips, changed zero and exact physical recovery at a retained bass. Signed apply offsets include both i64 extremes and ordinary positive/negative multiples of four.
- **12,768 signed common-octave checks** across positive and negative registers, with exact realize/project round trips. **14,592 single-player octave alterations** were compared to independently derived full-tuple family membership. Wrong-family tuples and comparisons across families or chords were rejected.
- Every legal four-class set, including altered stacks. All **267 noncatalogue four-class sets** were rejected. Duplicated classes, reversed/invalid tuples, an independently shifted upper player, incompatible bass, MIDI placement limits and extreme signed coordinate/degree overflow were checked. A valid near-i64-minimum tuple projected and realized correctly. Failures return typed Results without caller mutation or partial results.
- All **504 legal supplied traversals** (252 per kind) preserved their supplied PcStack, exact sounding pitches and selected-family state. Independent quartal versus selected-quintal-dual root differences numbered **13**, at successor ranks 1:2, 2:9, 3:2. The two identities remain distinct while their physical states belong to the same selected family.
- Every existing quintal and quartal legacy inversion-cycle entry was normalized independently and agreed with native rank. Registered recover was compared with adjacent stepping from every state for offsets -5 through +5. This separately checks octave carry and the finite state.
- The existing client independently confirms relative degree patterns [0,2,5,7] and [0,2,3,5] on all 1,824 states. The coordinator's separate proof/research note was read; its larger population and listening results are not claimed as Sol-reproduced evidence.
- An actual Arc01 connector was derived from C–G/E–B, with its actual parent stack passed into origin selection. Arc02 then produced [50,57,67,72] from [48,55,62,69]. Arc03 recovered the original physical tuple after calling the successor zero. The data flow contains no replacement chord after connector selection.

## S5–S6: ownership and compatibility

VoicingState has private chord, family, native-rank and normalized-tuple invariants. Finite identity and sounding register are separate. The selected root constructors and RegisteredScale produce the musical family data; provider geometry preserves complete relative registration. Provider Projection implements both catalogue maps and its first_section selects roots. The provider's regular cyclic action and Torsor own relative/apply computation. mt-rs adds musical selection, family tags, explicit rank-direction conversion and MIDI presentation. There is no unsafe code, self-reference, copied group/projection engine, duplicate graph engine, extra dependency or new tuning convention.

The standalone clients' actual trees and complete metadata show one provider. The old API and CLI sources remain byte-unchanged. Independently ran the complete matrix on both compiler lines, concurrently with separate targets and unique compiler-labelled logs. Each compiler completed 22 commands with exit zero:

| Suite, each in debug and release | Passed per compiler/profile |
|---|---:|
| Default workspace | 1,172 |
| mt no defaults | 1,069 |
| mt midi | 1,075 |
| mt serde | 1,092 |
| Combined workspace features | 1,172 |

Each also passed formatting, six locked all-target Clippy variants with warnings denied, warning-denied workspace docs, and musical_actions, registered_motion and voicing_space examples. The test suites include existing CLI, harmonics/acoustics, symbols/identification, DyadSpace, inversion, actions, serde and MIDI behavior. matrix.rs requires exactly one compiler argument, creates a per-compiler execution lock and refuses existing log names. No overlapping invocation wrote the same label. summarize.rs validates all 44 logs and derives the totals in matrix-summary.txt.

## S7: actual packages and pins

The coordinator created the packages. Sol independently compared **all 187 source/test/example files plus README** in each extracted mt library with final d5015f2. Both match byte for byte, including the new example. The original manifest requires music-comp-discrete-maths 0.2.0 and has no patch; the normalized shipped manifest contains no local path. package-inspection.txt records the checks. The independently executed package clients resolve the intended extracted library and one staged provider, shown by client-package-{stable,msrv}-final-{tree,metadata}.log.

Independently hashed actual archives:

| Archive | SHA-256 |
|---|---|
| Stable mt 0.8.0 | 888239a23bda7b3b27b342ab50a4b6b44c441e972174b474ade448efbbc6ac54 |
| Minimum mt 0.8.0 | e40382fa52b425c94da7084a521037987db6992869dc65147807e0a7bea07afb |
| Stable CLI 0.8.0 | 53f6e22e663112cf508e035ff846a5e69a27c057876ff6acfb4022357d6d87fc |
| Minimum CLI 0.8.0 | f155e7bb1911d15d3f092b7d850f728842a26b3057245ea2ff0856e790677a05 |

The coordinator's stable.log and msrv.log show packaging, extracted CLI installation, regression checks and all three examples. Those observations were inspected and remain coordinator-executed evidence; Sol does not claim to have independently recreated their entire package/CLI replay. Registry checksum/resolution, hosted CI and publication are outside this local unpublished-pair acceptance.

## S8: findings, row reconciliation and bubble-up

No substantive production defect was found. During design review Sol requested signed registered projection/realization beside the MIDI bridge, explicit successor rank and clearer direction/carry documentation. CC incorporated these before freeze. One draft rustdoc marker typo was corrected during ordinary implementation. No post-freeze production repair or refinement iteration was needed.

Two reviewer setup/oracle corrections are preserved honestly. An initial client launch from the surrounding chat cwd did not inherit the staged parent Cargo configuration and failed offline provider resolution; clients.rs now establishes the actual client cwd. The first source oracle also wrongly expected the altered tuple [48,55,62,70] to be globally invalid. Its gaps form a legal altered quintal chord. The corrected check accepts its actual [0,2,7,10] projection and rejects comparison with the original fibre. client-source-stable-run.log retains that failed assertion; client-source-stable-corrected-*.log and both final package runs provide the accepted observations. A deliberate repeat attempt confirmed existing logs cannot be overwritten. These are reviewer corrections, not production findings or weaker acceptance.

done-ledger.md accounts for all eight opening rows. The implementation delivers the sole Arc03 slice promised by the arc plan: two selected musical families, both projections, relative moves, changed zero, exact register and distinct root selection. Every promised source/doc/example element is present. No new provider request or roadmap change is needed. Independent quartal selection is a change of origin in an existing family, and the explicit supplied stack identity remains available. Later connection, return, search and listening claims remain open.

CC's completion return is cc/cc-return.md; its source decisions and focused evidence reconcile with the independently inspected delivery. The coordinator integrates that return into the canonical closing report and integrates the scratch evidence into the owning slice artifacts. cdc-retrospective.md and arc-cdc-retrospective.md carry the required analysis. All Sol writes stayed under /private/tmp/mt11arc3.qg42G7Qe/sol; Sol performed no Git write, source repair, remote action or delegation.

## Archived evidence

The coordinator preserved the [client](artifacts/oracle.rs), [results](artifacts/oracle.txt), [compiler summary](artifacts/matrix.txt), [snapshot comparison](artifacts/final-snapshot-comparison.txt), [CC return](artifacts/cc-return.md), [package record](../artifacts/replay.md) and [arc retrospective](../cdc-retrospective.md). Working log names elsewhere in this record refer to the temporary verification directory.
