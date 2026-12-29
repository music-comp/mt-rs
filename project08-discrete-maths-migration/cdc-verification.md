# Project08 · Independent system verification

CDC `/root/cdc`, 29 December 2026. Reviewed P07–P09 under the [paired assignment](artifacts/acceptance/assignment.md), independently of Sophie’s assembly and CC’s proposed evidence. Duncan retains project acceptance. The fuller mathematical, provenance and counting account is in [Project01’s independent verification](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/cdc-verification.md).

**Technical verdict: the released 0.8.0 migration satisfies the migration contract, with the authorised historical timing deferral. Its common musical behavior also survives 0.9.0.** MT-08 remains open for 14 inaccurate newer field-manual source targets. The source has not been repaired or republished. P09 remains open for Duncan’s explicit acceptance; this record does not accept later feature projects by implication.

## Pins and independent execution

I checked mt-rs 0.7.3 `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef`, 0.8.0 `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` and 0.9.0 `f52038140b11a9008de622356bb6ddf3116bdc36`. The paired providers are discrete-maths 0.1.0 `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` and 0.2.0 `8aa82260acb8352100c041dd85f25df7531a9b37`. The original planning reference `f56c915b` and inherited witness `20c9f2a` retain separate historical roles. Dyads added between planning and 0.7.3 explain using the latter as the common API baseline.

All my builds used private Git exports and separate targets in `/private/tmp/cdc-paired-acceptance-0MGTLX`, rather than CC’s rlibs or edited source trees. My adopter builds used normal locked registry dependencies without a patch. I separately tested source and extracted-provider packages. No source checkout, Git index, release, external system or publication was changed by CDC. The coordinator alone assembles the planning records.

My [source and log directory](artifacts/acceptance/cdc-evidence/README.md) records independent Rust-only probes, exact commands, successful runs and initial harness recoveries. [Coordinator methods](artifacts/acceptance/README.md) preserve the other evidence attribution. There are no Python executions.

## Public and musical evidence

- All adopter test configurations passed with warnings denied on Rust 1.95.0 and 1.91.0: workspace/all features, library default, no default features, MIDI, Serde and MIDI+Serde. Both providers passed on both compilers. Twenty-eight overlapping test invocations are recorded in the shared evidence directory.
- I independently compiled ten archived probes against my separately built baseline and both releases. Dyad, coordinate, spelling, finite, action, stack, musical-ranking, graph, assignment/harmonisation and wire outputs match byte for byte. Specified populations include 4,096 subsets, 2,016 names, 5,472 orders with 1,824 accepted, pitch/register boundaries and complete small harmonisations. The dyad probe exercises all 20,736 ordered inputs and returns exactly 1,824 stacks, 696 borrowed dyads and 18,216 rejections on each version.
- The musical graph replay checks all 51,984 endpoint pairs and 2,101,092 complete shortest paths, preserving order and score bits. Graph output SHA-256 is `a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b`; wire output is `c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6` on all three.
- The original check-harmony and transport clients were independently compiled on each version. All 9,600 directed voicing checks and 49 walk rows pass. Fresh Rust rendering from each walk reproduces the original 698-byte MIDI, SHA-256 `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`. The original strict reader validates all four voices, 52 attacks/releases and cutoff 32640. My separate pitch, onset and cutoff corruptions were rejected.
- A fresh provider oracle independently checks 1,024 five-vertex graphs, 1,022 finite subsets over other periods, 15,625 assignment pairs and 65,610 ranked-path cases. It passed against both source exports and both actual extracted registry archives. These expectations use brute-force paths, permutations, Cartesian paths and widened arithmetic rather than calling the algorithm being checked to calculate its expected result.

CC’s [initial report](artifacts/acceptance/cc-verification.md) was incomplete for the original P11/P12 proof populations. I routed the request through Sophie. The preserved [correction](artifacts/acceptance/cc-prompt-iteration01.md) and [addendum](artifacts/acceptance/cc-correction-01.md) explicitly replay those populations. My independent executions reproduce their substantive API/original-score results. CLI status/stdout/stderr, export metadata normalisation, newer musical study and example MIDI evidence are reviewed CC results, not additional CDC executions. The original score and later study remain distinct. Different release version metadata and the added harmonics command are intentional additions.

## Custody, delivery and scope

I inspected the coordinator’s assertions for all six registry archives, manifests, VCS revisions, source bytes, READMEs, licences/notices and checksum/lock chaining. I independently reran the lineage join against the actual Git trees and historical registers. The 65 inherited paths reconcile to 37 successor records, 22 MIDI retirements and six WASM retirements. Rust populations progress from 153 planning paths to 155 at 0.7.3, 161 after migration/fixes, 167 at 0.8.0 and 195 at 0.9.0. Later additions have named owners; a 161-row historical register alone would not cover current delivery. I separately inspected the follow-on operation audit for remaining geometry, finite choice, graph and sequence consumers.

The old chord/scale/pitch bodies were independently traced with blame to Reece McMillin, Ozan Kaşıkçı, Tim van Cann and Henry Sloan, with Duncan’s later correction/move history separate. The complete inherited MIT text survives both provider notices and the shipped adopter licences. See the paired verification for the conservative direct inherited subtotal and normalised destination register; explicit provider-name reference counts are not operation counts.

The coordinator’s named logs establish intended registry-provider identity, fresh installed CLI behavior, literal external reader programs, lint/rustdoc/package gates and exact hosted push jobs. I reviewed these assertions and results rather than claiming to execute each again. Coverage gates passed at 97.10% for 0.8.0 and 97.01% for 0.9.0; eight reviewed push runs passed at exact tag commits. The old workflow’s Windows and Intel macOS coverage and the newer Linux-only decision remain separately visible. Historical package/CI failures retain their original evidentiary limits; later public delivery does not retroactively alter them.

DM-05/MT-05 concern two retired timing calculations with no current caller. Duncan explicitly deferred them to Project06 · Rhythm and Musical Time. Checked ratios, nonintegral tick boundaries, tempo and overflow are future re-entry work; no playback restoration or Project06 start follows from this verdict.

## Row dispositions

| Row | Independent result |
|---|---|
| P07 · One final pair preserves public behaviour | **Verified at 0.8.0, with common-contract continuity through 0.9.0.** Independent source builds, both compiler/feature matrices, exact public/dyad/wire/graph comparisons, original musical replay and adverse controls reproduce the defined populations. Reviewed CC CLI/example results supplement them. New APIs and metadata are scoped additions, not baseline regressions. |
| P08 · Release readiness distinguished from development | **Verified.** Actual registry archives/checksums, dependency manifests/locks, extraction, unpatched consumer builds, fresh installations and exact hosted results are separately recorded. The current documentation qualification below remains explicit. |
| P09 · Independent system verdict and Duncan’s decision | Independent technical review and project retrospective complete. **Open: Duncan’s explicit project acceptance.** No acceptance by assembly, prior arc close or earlier publication is inferred. |

## Current documentation qualification

The 0.8.0 source targets are correct, including the deliberate Orbit declaration improvement. In 0.9.0 I independently checked the 14 shifted targets in guides 06/07: one parent-getter reference lands on the mode count, two wire references land on braces and other targets drift within neighbouring code. All files and line numbers still exist, so the path/line-existence check was insufficient. The supported reader programs continue to pass; the defect is source navigation.

[MT-08 and its tested planning patch](artifacts/acceptance/README.md#guide-targets) stay open. The patch has not changed the released source. This bounded newer documentation follow-up does not block acceptance of the original 0.8.0 migration or negate reproduced musical continuity. It prevents an unqualified assertion of accurate current field-manual links.

I recommend that Sophie present both technical verdicts and retrospectives to Duncan, explicitly retaining MT-08 and the Project06 timing deferral. Stop for his decision. No source change, merge, tag, push, publication or next-project action is authorised by this review.
