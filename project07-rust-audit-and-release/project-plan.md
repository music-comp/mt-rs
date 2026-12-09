---
project: project07-rust-audit-and-release
status: active
depends-on: []
blocks: []
related: [project06-harmonization-and-quartal-analysis, release/0.7.x, https://github.com/music-comp/mt-rs]
---

# Rust audit, remediation and release 0.7.0

Deliver a thoroughly audited and remediated music-comp-mt library and music-comp-mt-cli, preserve their useful theory/geometry/example behavior, and publish the accepted 0.7.0 release. The Operator authorized the entire codebase and project endpoint, historical migration, reviewed source changes, GitHub branches/tag/release and publication. No new Lykn port implementation is in scope.

## Definition of done and boundaries

Every first-party source, test, example, manifest, build/release target and CI workflow has a named audit disposition. Diagnosis precedes repair. Findings identify concrete files/lines, observed behavior, severity, scope, evidence and proposed disposition. Correctness, public API invariants, mathematical edge cases, serde/feature behavior, CLI errors, examples, MSRV, packaging, dependencies and release automation are all covered. Confirmed defects are repaired in usable, independently reviewed increments; justified deferrals identify owner, rationale, residual risk and concrete re-entry. No finding silently disappears.

The final integrated candidate passes the complete applicable feature, test, lint, rustdoc, coverage, package and declared-MSRV gates, including meaningful new regressions for repaired behavior. The versioned library and CLI packages must install and work from packaged bytes. GitHub CI is observed on the actual published/integrated candidate. The dependency order is library then CLI; publication and tag/GitHub release identity must reconcile with the reviewed source. Source acceptance, package acceptance, integration, publication and Operator project acceptance are separate states. Project completion retains the explicit framework Operator acceptance gate; already authorized routine mutations/publication need no repeat confirmation.

Do not create CHANGELOG.md: commit3907ee1 establishes Git history and GitHub release notes as the release record. Retain MIDI feature support and runnable MIDI-export examples; the removed historical playback system is not revived. Do not add an async runtime, logging framework, edition migration or dependencies merely because a guideline defaults to them. Existing library edition2021, workspace resolver2 and empty default features remain facts to assess; changes need an evidence-backed reason. External ai-music-theory/MCP plans are context, not this project's delivery obligation. New product features and Lykn port work remain out of scope.

## Binding Open Tone Harmony acceptance (Operator addition, 2026-12-08)

The lowest-level public API must clearly and correctly separate an unordered pitch-class set from notes in chord/stack traversal order. This is a highest-priority0.7.0 acceptance requirement because music-theory MCP clients and LLMs currently confuse those representations. `PcChord` is a canonical sorted set of four distinct pitch classes; sorting loses input root/order and must never be presented as a harmonic stack. Ascending MIDI storage, directed pitch-class traversal, root-relative stack order and a derived complementary reading are separate contracts. Constructors, public accessor names, interval structures/readings, serialization and caller-facing examples must make that distinction usable by machine clients.

Binding example oracles: an upward perfect-fifth stack C–G–D–A has pitch-class traversal[0,7,2,9], set[0,2,7,9] and a possible ascending MIDI realization[48,55,62,69]. An upward perfect-fourth stack C–F–Bb–Eb has traversal[0,5,10,3], set[0,3,5,10] and possible MIDI[48,53,58,63]. These are different sets. For the SAME C–G–D–A set, reversing its directed pitch-class traversal gives A–D–G–C, whose upward mod12 steps are fourths[5,5,5]; reversing the original MIDI pitches instead gives a descending physical traversal[69,62,55,48] with signed steps[-7,-7,-7]. Those arrays describe different traversal/lift choices and must not be conflated. Explicitly document directions, positive/modular/signed intervals and octave lifts where supported.

The real legal ranges are quintal 6..=8 and quartal 4..=6, not only perfect7/5. For a selected quintal traversal with intervals(i1,i2,i3), the reverse pitch-class traversal has upward modular intervals(12-i3,12-i2,12-i1). Use asymmetric altered structures (e.g[6,7,8] mapping to[4,5,6], and[7,7,8] mapping to[4,5,5]) to reject accidental reversal/complement mistakes. A set may admit several legal stacks; reversal of one explicitly selected stack and independently canonical selection in the other perspective must have named, distinct contracts. Do not promise identical root choice across those policies. Rendering/accessors must either use the same named selection or disclose their distinct selection. Derive semantics from source plus preserved higher-precedence designs before prescribing repair.

A root-authored baseline probe reproduced an incompatible quartal reading from native fourth-stack construction, and a separate difference between root-constructor and renderer stack selection. These are evidence leads for formal diagnosis, not permission to assume every associated function is defective. CDC owns the explicit API/data/direction/canonical-selection design after diagnosis and before CC implementation; unresolved choices hold affected repair work. The first diagnosis slice now prioritizes this contract. A dedicated usable remediation increment will include affected types/construction/readings, serde validation/shape, accessor and rendering guidance, all consumers and meaningful tests/docs, rather than merely renaming output labels.

## Roadmap and usable increments

| Arc | Outcome and destination | Prerequisite | Status |
| --- | --- | --- | --- |
| arc01-diagnosis | Complete diagnosis package in planning, source map and finding dispositions ready for remediation | Preservation/cleanup now verified by root; source baseline 30e9aaf is code-equivalent to 12dc43f; root pins the actual audit worktree | Closed; five slices and root independent arc gate accepted |
| arc02-remediation | Corrected usable library/CLI increments on release/0.7.x, each with focused regression, docs and independent review | Accepted diagnosis findings and CDC-authored concrete repair design | Active; A01 committed c5b8af8, A02 committed 87f3d086 and A11 independently accepted at metadata candidate2/tree1a2bc4ec..., root integration pending; remaining increments open |
| arc03-release | Independently accepted integrated 0.7.0 candidate, verified packages, GitHub CI/tag/release and publication evidence | Accepted repairs, all unresolved findings explicitly dispositioned | Planned |

Diagnosis is a real dependency: the Operator explicitly requested the full audit before fixes. Arc02 is organized by user-visible repaired capability, not a separate batch of implementation, then tests, then docs. Each slice includes affected tests, docs, feature behavior and integration needed to use the repair. Likely clusters are validated theory/value invariants, geometry/harmonization contracts, and CLI/package quality, but these are planning hypotheses, not authorized unsupported changes. CDC writes detailed repair slices only when source evidence justifies them. A large finding cluster is split to retain one-context implementation and fix-loop headroom. Final release testing checks composition and remaining gaps, not deferred ordinary validation.

## Workflow, authority and ownership

Autonomous Mode with Expedited Mode is Operator-selected for this whole project through 0.7.0; no mandatory spending/budget questionnaire is added. The agreed investigation limit is the bounded entire repository and deliverable above, not an open-ended research programme. Diagnosis stops when each mapped input has a supported disposition and the findings can direct responsible repairs. Missing evidence is disclosed and blocks only dependent claims; extensions beyond repository audit require discussion.

| Role / context | Operator-selected provider/model/settings | Authority |
| --- | --- | --- |
| CDC, `/root/cdc` | OpenAI GPT 6.1 Sol, High | Historical reconstruction, source-grounded audit/planning, implementation design and independent review of CC repairs |
| CC, assigned by root when a durable prompt is issued | OpenAI GPT 6 Luna, High | Implement approved repair increments, tests, self-review and proposed closure |
| Root chat | Transport and Git/source mutation coordinator; selected backend identity is not inferred here | Worktree/index ownership, source cleanup/integration, commits, authorized external actions, baseline checks and independent preservation review |
| Operator | Duncan | Scope/architecture decisions and final explicit project acceptance |

CDC's diagnosis is diagnosis-only; root or a separate review context checks its coverage, evidence and disposition package before repair. CDC independently reviews CC source changes and reproduces required evidence. CDC does not implement a repair and sign its own independent acceptance. Any root-authored substantive integration repair also needs a different verifier. Use cdc-verification.md for actual two-contributor slice verification, with real context attribution; arc/project composition requires a distinct independent review/witness and the project Operator gate. Retrospectives, ledgers, silent-drop checks and bubble-up remain mandatory at slice, arc and project close. Five actual refinement iterations remain the limit; model/context transitions do not reset it.

Planning mutations belong to CDC in `.worktrees/planning` on orphan branch`planning`; root exclusively owns its Git index and commits. Source mutations belong on `.worktrees/release-0.7.x`, branch`release/0.7.x`, created/revalidated by root from the preserved 0.6 baseline plus reviewed planning cleanup. The retained `.worktrees/release-0.6.x` baseline at12dc43f2648333edff2a89a9b57052ee8cd56202 stays available. Do not edit main during diagnosis/remediation; root handles accepted integration. Root establishes explicit target/build directory ownership before running concurrent checks. Preserve unrelated feature branches and pre-existing changes.

GitHub source pushes can trigger CI and Codecov uploads on main; the observed workflow has no automated crates.io publish job. Root inspects current workflow effects before each external action, rather than assuming this remains true. Do not use make push indiscriminately: it targets macpro, GitHub and Codeberg and pushes tags. The Operator's current external authority specifically includes GitHub; failures/ambiguity for other remotes are reported without guessing. Release credentials remain outside planning artifacts.

## Current preflight and retained baseline evidence

Historical source baseline:12dc43f2648333edff2a89a9b57052ee8cd56202. Migration manifest: `../migration-manifest.json`,71 preserved sources (65 current filesystem inputs,6 Git-recovered removed MIDI plans). Root independently verifies exact bytes and semantic grouping before source removal. Historical wrapper acceptance is separate from historical implementation acceptance, which remains unknown unless supported by actual attributed records.

Root reports reproduced baseline gates in the immutable0.6 tree: workspace all-feature suite (886 total including doctests), default/midi/serde matrix, native make lint/docs, coverage96.63% against existing 90% floor, and exact Rust1.91 all-feature tests. These are root's observations, not CDC's re-executions. Temporary logs are `/tmp/mt-rs-baseline-test.log`, `-lint.log`, `-docs.log`, `-coverage.log`, `-msrv.log`; metadata is `/tmp/mt-rs-baseline-metadata.json`. Preserve useful logs into the first audit slice's artifacts before temp cleanup and qualify exact source/input state. Passing baselines do not prove correctness.

Inspection leads, not yet accepted findings: library declares rust-version1.91 while CLI declares1.80 but depends on the library and resolved clap requires1.85; coverage-check uses a shell pipeline; publish-dry-run currently lists packages rather than compiling registry-shaped archives. Audit these with actual behavior and discrimination checks before severity/disposition. Exact CLI/public policy decisions belong in repair designs after diagnosis.

## Required method and evidence

Use the Operator-supplied rust-guidelines skill2.0.0 and every SKILL/guide file under its owning directory as the current Rust authority. The repository assets/ai/rust symlink is available, points to `/Users/oubiwann/lab/billosys/ai-engineering/knowledge/rust`, and differs from the installed skill; compare versions and classify it as complementary historical local guidance where necessary. Never claim its full content was loaded merely because the link resolves. Code-auditing requires full Rust knowledge loading before findings. Use bounded contiguous reads, recover truncation, and retain exact extents in the existing audit record. Headings, hashes and another context's receipt are not reading. Recovered contexts reload consequential contracts before dependent work. The full guide set is large; use named staged passes and document the coverage actually achieved. Do not silently substitute sampling for the full source audit.

The diagnosis output home is the owning slice's artifacts, overriding code-auditing's legacy workbench output default under the Operator-confirmed planning convention. Use a date actually read from the clock for report names. Reuse one language report and index when adding pass results, preserving observations/identity; do not create competing current reports. Reports distinguish audit observations, retained doer claims, reproduced checks, and unresolved uncertainty. Baseline observations remain revision-scoped.

## Version history

- 2026-12-08 v1.0 — Whole-project Autonomous Mode authority and explicit selected models recorded. Historical migration is an entry dependency, followed by diagnosis-only coverage, finding-derived repair increments and independently gated0.7.0 release.

- 2026-12-08 v1.1 — Operator elevated OTH set/stack representation to explicit release acceptance; root probe supplies starting observations, first diagnosis pass prioritized and later repair design held until semantics are resolved.

- 2026-12-08 v1.2 — Full diagnosis independently accepted:162inputs/145Rust,14findings (11High/3Medium), nine finding-derived remediation increments. P01 satisfied; source unchanged, all repair/package/release/Operator gates remain open.

- 2026-12-08 v1.3 — First Arc02stack-contract increment independently accepted after one refinement; exact frozen source candidate/tree3907de60...awaits root commit. P02/P03/P08remain open for complete checked operations/storage/metadata and later repairs. Root-owned prior P01/P02ledger misassignment corrected by exact criterion identity; diagnosis alone does not accept remediation.

- 2026-12-08 v1.4 — Root committed/pushed bounded OTHslice01 as c5b8af857c3bfff3639cb44eff716b249dd5ce48; clean source all164-file tree matches accepted candidate. Next checked-operations design revalidates this predecessor. Projectrow readback confirms only P01done; P02–P08open.

- 2026-12-08 v1.4 — Detailed checkedOTHslice02 prepared from acceptedc5b8af, not issued; root-approved dated High015joins existing core delivery and current inventory15(12High/3Medium), preserving original14finding diagnosis. P02/P08andrelease remain open.


Remediation progress2026-12-08: slice02 checked storage/finite operations/caller Result migration independently closes all nine rows at candidate 3/tree d6efbf4c..., following two preserved failed reviews and two actual refinements. Root integrates exactly the accepted bytes; metadata03 must revalidate that actual accepted commit before issue. Project P01 remains done and P02–P08 remain open, with bounded A01/A02 proof attached to the correct criteria. Full findings, useful integrated behavior, package/publication/CI, later framework closes and explicit Operator acceptance remain distinct. See arc02-remediation/slice02-checked-oth-operations/{cdc-verification.md,cdc-retrospective.md}.

Root integration/publication readback2026-12-08: accepted slice02 tree d6efbf4c... is source commit `87f3d086df0ca023aa904a87db2cde8c0ff364da`, pushed to GitHub release/0.7.x; actual remote refs/heads/release/0.7.x readback equals that exact SHA. All164 reviewed source hashes match the clean source checkout; lock unchanged. This closes no additional project/arc/finding or release/Operator criterion.

- 2026-12-09 v1.5 — Slice03 A11 independently accepted at candidate2/tree1a2bc4ec... after one preserved refinement and exact nine-row reconciliation. Fresh 929 workspace tests, four feature TEST states/46 docs, lint/docs/profile proof pass; candidate-1 coverage/public evidence retained only at its original identity under actual equivalence. Integration pending root. P01 remains done; P02–P08 remain open for complete repairs, preservation/composition, package/MSRV/CI/publication, framework and Operator/OTH acceptance.
