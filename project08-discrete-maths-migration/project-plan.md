---
project: project08-discrete-maths-migration
status: closed
version: 1.17
depends-on: []
related: [music-comp/discrete-maths, project07-rust-audit-and-release, release/0.8.x]
---

# Project08 · Adopt discrete-maths in mt-rs 0.8.x

[Project ledger](ledger.md) · [First arc](arc01-cyclic-baseline/arc-plan.md) · [First slice](arc01-cyclic-baseline/slice01-release-candidate/slice-plan.md) · [Provider project at the first handoff](https://github.com/music-comp/discrete-maths/blob/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/project-plan.md)

## Outcome and authority

**Accepted and closed on 29 December 2026.** Duncan formally accepted Project08 together with discrete-maths Project01. [Closing report](closing-report.md) · [Independent review](cdc-verification.md) · [Ledger](ledger.md). The arc notes below preserve the status at each checkpoint.

**[Arc07 · Full fixes pass](arc07-full-fixes-pass/closing-report.md) closed locally on 24 December 2026.** [Backlog](backlog.md) · [Ledger](arc07-full-fixes-pass/ledger.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). At this checkpoint the hosted checks, registry delivery, historical timing scope and project-level acceptance were still open.

**Arc06 closed locally · 24 December 2026.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) · [Independent verdict](arc06-assignment-and-optimal-paths/cdc-verification.md). The [full fixes pass](backlog.md) followed the two Arc06 assignments.

[Arc06 authority](arc06-assignment-and-optimal-paths/arc-plan.md) · On 24 December 2026 Duncan authorised both local Arc06s in Autonomous Mode with the same roles as Arc05. Sophie (Astra, /root) owns the programme, arc plans, first handoff, slice oversight, integration and all repository writes and Git indexes. CDC (/root/director5, selected GPT-6.1 Sol High) owns slice design and project coordination and independently verifies CC and the assembled arcs. CC (/root/coder5, selected GPT-6 Luna High) implements in private exports. Feedback flows both ways, with Sophie and CDC assessing proposed changes. Duncan retains CTO decisions. Preserve prompts and up to five numbered corrections per slice. Authority includes local commits, reviews and arc closure. No new push, merge, version change, publication or project acceptance. The [full fixes pass](backlog.md) is first after integration.

**Engineering responsibilities, 24 December 2026.** Duncan, as CTO, sets direction and decides changes to scope or public commitments. Sophie (Astra), VP of Engineering, owns programme coordination across the two repositories, project and arc planning, the first handoff and oversight of every slice. CDC (Sol), Director of Engineering, owns project execution and slice design and advises on project and arc plans. CC (Luna) leads implementation and proposes refinements. CDC and Sophie both review the work and assess feedback. Anyone can raise concerns directly, and decisions and their reasons go back to the person who raised them. For example, CDC and Sophie reviewed the order of tied paths with CC before accepting the provider. These responsibilities continue across the paired plans. Each autonomous run still has its own scope.

**Arc05 closed locally, 24 December 2026.** [Results](arc05-graphs-of-musical-relationships/closing-report.md) · [Independent review](arc05-graphs-of-musical-relationships/cdc-verification.md). The integrated pair `8e6cd52` and `24226d8` preserved every ordered graph path against both references. Hosted CI and publication remain separate.

[Arc05](arc05-graphs-of-musical-relationships/arc-plan.md) · On 24 December 2026 Duncan authorised both complete Arc05s locally in Autonomous Mode. The CTO sets technical direction and resolves scope or public-contract changes. Sophie (Astra), VP of Engineering, owns programme and project direction, these arc plans, first handoffs, slice oversight, integration decisions and all repository mutations. CDC (GPT-6.1 Sol High), Director of Engineering, advises on arc design, owns slice planning and project coordination, independently verifies CC's work and the assembled results, and supplies verification and retrospectives. CC (GPT-6 Luna High) implements in isolated exports and can challenge the design directly. Each role can initiate feedback. CDC and Sophie both evaluate proposed changes, recording decisions with the evidence. Preserve issued prompts and allow up to five numbered corrections per slice. Independent acceptance precedes dependent integration. No further contexts, push, publication, tag, merge, version change, project-wide acceptance or Arc06.

The CTO requires petgraph wherever applicable, including compositions for operations without a direct equivalent. Prefer a backend-independent public API in discrete-maths. The priority supersedes the earlier deferral of petgraph. Preserve published mt-rs semantics, including musical selection, pitch order, stable indices, borrowed neighbours, wire shape, ties and errors.

**Arc04 closed locally, 22 December 2026.** [Results](arc04-ordered-stacks-and-voicings/closing-report.md) · [Independent review](arc04-ordered-stacks-and-voicings/cdc-verification.md). The integrated pair `e715c3c` and `974b11e` passed the native and staged comparisons against mt-rs 0.7.3. Hosted and registry checks remain separate. Autonomous Mode ended with Arc04. Sophie owns the next plan and initial handoff when authorised.

[Arc04](arc04-ordered-stacks-and-voicings/arc-plan.md) · On 22 December 2026 Duncan authorised Autonomous Mode through both complete Arc04s after successful Arc03 CI. Sophie plans the paired increments and first handoffs, owns all worktree and index mutations, and decides integration. CC (GPT-6 Luna High) implements in private exports. CDC (GPT-6.1 Sol High) independently verifies the actual revisions and composition and supplies verification and retrospectives. Use the same named contexts through both arcs. No extra contributors. Local source and planning commits only, including scoped repairs. Preserve each handoff, with at most five numbered corrections per slice. Escalate unresolved design, ownership, compatibility or scope issues. No push of Arc04, merge, tag, version bump, publication, project acceptance or Arc05.

**Arc03 closed locally, 22 December 2026.** [Results](arc03-finite-sets-and-transformations/closing-report.md) · [Independent review](arc03-finite-sets-and-transformations/cdc-verification.md). Provider `b6241fa` and adopter `43427eb` passed the paired native and staged checks against 0.7.3. The registry and hosted gates remain separate. This authorisation ended at Arc03. Sophie owns the next plan and initial handoff when authorised.

[Arc03](arc03-finite-sets-and-transformations/arc-plan.md) · Duncan authorised Autonomous Mode for both complete Arc03s on 22 December 2026. Sophie plans both, initiates handoffs, owns every checkout mutation and Git index, and decides integration. CC (/root/cc, GPT-6 Luna High) implements in scratch. CDC (/root/cdc, GPT-6.1 Sol High) independently reproduces each delivery and the assembled results and writes retrospectives. These are Duncan’s selected roles and settings. Use expedited handoffs with at most five numbered corrections per assignment. Preserve prompts. Local commits and scoped remediation are authorised. Stop at the two local arc closes. No external changes, push, tag, publication, merge, version change, project acceptance or Arc04.

Keep the music library, CLI and examples usable while general mathematics moves into the independent library. Duncan chose incremental migration and the `release/0.8.x` line. Sophie plans each arc, opens its first slice and owns the Git indexes, commits and source mutations per the planning branch's [AGENTS.md](../AGENTS.md). Use the same CC implementation and independent CDC review discipline as discrete-maths. CC supplies patches or evidence without writing to the managed checkouts. Sophie applies approved changes and records actual identities before review. CDC reproduces results from those identities. Preserve issued assignments and use numbered correction prompts with a five-refinement limit. Stop on scope, release or compatibility decisions for Duncan.

This kickoff covers the local migration baseline. Later slices need a specific handoff. No permission to publish, push mt-rs, merge to main, tag, bump manifests or change musical behaviour is inferred from the release branch name. Slice01 preserves the original 0.7.2 comparison. Duncan approved integrating the committed 0.7.3 dyads in Slice02 and making that release the new reference. Keep the original planning history, eight pre-existing Project07 untracked build directories and any owner changes on main outside every assignment.

## Arc02 authority

Locally accepted on 22 December 2026 at discrete-maths `26ec9b1` and mt-rs `b932236` against 0.7.3 (`2439924`). [Arc02 close](arc02-coordinates-and-intervals/closing-report.md) · [Independent review](arc02-coordinates-and-intervals/cdc-verification.md). The paired Arc03 plan follows this baseline.

Duncan authorised Autonomous Mode on 22 December 2026 through both Arc02 closeouts, including local commits and remediation. This supersedes the earlier Slice01 limit. Sophie owns arc design, opening handoffs, application and Git indexes. CC (/root/cc, GPT-6 Luna High) returns implementation patches and evidence from private exports. CDC (/root/cdc, GPT-6.1 Sol High) reviews independently and records retrospectives. These are the selected settings, with no substitution. Keep two contributors and expedited handoffs with at most five refinements. Stop at both local closes. No push, merge, tag, publish, version bump or Arc03 execution.

## Paired development

Project01 on the discrete-maths planning branch owns the laws and provider implementation. Project08 owns the adopter diff, tests, remaining musical decisions and compatibility evidence. Track a change once per repository. Cross-reference the same accepted pair, operation keys, caller map and findings. Do not fork the implementation into two tickets. Take only a reviewed provider commit, never a moving checkout. For a provider-only increment keep the last proven pair runnable from Git archives. Do not advance the consumer lock just because the provider branch advanced.

A complete adoption records the old and new caller, inherited source and actual author, mathematical law, narrowings, error/Serde and spelling behaviour, removed formulas and reasons for retention. Check both current source and the original fork at `20c9f2ad846eb3126106c44b4f8b80bb6873fed3`. Preserve original notices. Keep every unresolved site visible until its owner resolves it.

## Delivery sequence

1. [Cyclic baseline](arc01-cyclic-baseline/arc-plan.md). Bring the four reviewed adopter commits onto committed main in the new worktree. Verify the real CLI, isolated build behaviour, package route and unchanged musical transcript.
2. [Coordinates and intervals](arc02-coordinates-and-intervals/arc-plan.md). After provider Arc02 Slice01, adopt signed displacement and decomposition in pitch and register conversion. Retain notation, octave bias and checked MIDI errors. Follow with interval, relative key, scale, chord and harmonizer callers as their operations are accepted. Check every i8 accidental, 12 → 12 inversion and B♯3 / C4 and C♭4 / B3 sound equivalence.
3. **Finite sets and transformations.** Migrate eligible set-class, harmony, identification, orbit and rule arithmetic. Compare all 4,096 pitch-class subsets and keep tie, naming and classification policy.
4. **Ordered stacks and voices.** Migrate eligible traversal, permutations and transport. Compare octave-free and voiced identification, inversion cycles, duals, 2,016 symbols and 5,472 orders. Preserve distinct public types and wire validation.
5. **Graphs and movement.** Migrate suitable graph operations, preserving vertex order, weighted/unweighted semantics, paths, reachability and ties. Compare all 51,984 ordered base-space pairs. Track backend choices upstream.
6. **Optimisation and integration.** Reconcile assignments, harmonisation, CLI and example use sites, historical omissions and drift from main. Exercise the complete final pair against the original baseline. Prepare a release decision and exact remaining registry gates for Duncan.

## Proof and release boundary

Keep the versioned dependency and a disposable Cargo home for the exact provider patch, scoped in a subshell. Inspect locked metadata, normal tree and actual paths. Compare current and prior outputs with independent small or exhaustive tests and negative controls. Use committed CLAUDE.md, Makefile and CI contracts. Run locked stable and exact 1.91.0 workspace all features plus library default, midi, serde and combined. Require lint, warnings-denied docs, 90% line coverage, extracted downstream clients and CLI. Use the archived Four Returns probes on combined candidates. Compare 49 musical rows and all MIDI bytes, then run the strict reader. Keep hosted results separate.

Before registry availability, stage exact archives with only the provider member and versioned local dependency path added in scratch. Check all three normalised packages, checksums, notices, extracted paths and the exact CLI. Run the unpatched gate separately. Prior to any release require the published dependency, registry lock source and checksum, unpatched native checks, downstream installation, version and compatibility review, appropriate 0.8.x CI triggers and actual hosted results. A successful staged test cannot discharge those obligations. No publication is part of this kickoff.

Each slice returns a report, independent verification and retrospective. At each arc close reconcile the ledger against actual paired evidence and have a context independent of the assembly reproduce composition. At project close verify the entire migration, release limitations and residuals, then obtain Duncan's explicit acceptance.

## Paired project acceptance · 29 December 2026

Duncan authorised the [Autonomous Mode review](artifacts/acceptance/assignment.md) through the technical verdict on P07–P09 with discrete-maths Project01. DM-05 and MT-05 move to Project06 · Rhythm and Musical Time. Duncan formally accepted both projects after independent review. P09 is complete. The MT-08 guide correction landed on release/0.9.x in [0b50f666](https://github.com/music-comp/mt-rs/commit/0b50f66674f48339b1c13230216ac80bb2d8be00).

## Version History

- **v1.17 · 2026-12-29.** Recorded Duncan’s formal acceptance and closed all 9 criteria. Preserved the Project06 timing deferral and recorded the verified MT-08 correction.

- **v1.16 · 2026-12-29.** [Technical review](closing-report.md) completed on both release pairs. Original migration proposed for acceptance. Duncan retains the decision. MT-08 records later guide drift.

- **v1.15 · 2026-12-29.** Open the paired review. Preserve the original migration pair and check continuity in 0.9.0.

- **v1.14 · 2026-12-29.** [Reader documentation](arc08-release-documentation/closing-report.md) completed locally at `3003eda0` for [MT-07](backlog.md#mt-07-readme-and-introductory-how-to). Earlier project verdicts stand. Live links and registry verification remain release work.
- **v1.0 · 2026-12-22.** Sophie opened Project08 for the incremental migration and established release/0.8.x as the adopter line.
- **v1.1 · 2026-12-22.** Duncan authorised the 0.7.3 baseline and dyad verification. The 0.8.x release decision remains separate.
- **v1.2 · 2026-12-22.** Opened paired Arc02 after local Arc01 acceptance.
- **v1.3 · 2026-12-22.** Closed Arc02 locally with independent review of the source and staged archives. Recorded the registry and hosted checks still outstanding.
- **v1.4 · 2026-12-22.** Opened paired Arc03 after the hosted Arc02 checks.
- **v1.5 · 2026-12-22.** Closed Arc03 locally with the paired finite-set migration verified and P03 accepted.
- **v1.6 · 2026-12-22.** Opened [Arc04](arc04-ordered-stacks-and-voicings/arc-plan.md) after both Arc03 release workflows passed.
- **v1.7 · 2026-12-22.** Closed Arc04 locally with ordered stacks and physical voicings independently verified. Accepted P04.
- **v1.8 · 2026-12-24.** Opened Arc05 with petgraph required wherever applicable.
- **v1.9 · 2026-12-24.** Closed Arc05 locally and accepted P05 after independent review of the petgraph migration.
- **v1.13 · 2026-12-24.** [Paired repairs](arc07-full-fixes-pass/closing-report.md) closed locally at 2f32bf2 and e048196. Preserve the six extraction verdicts and the open project gates.
- **v1.12 · 2026-12-24.** Duncan authorised the paired remediation pass after green Arc06 CI. Keep the six original arc verdicts and project gates.
- **v1.11 · 2026-12-24.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) · [Independent verdict](arc06-assignment-and-optimal-paths/cdc-verification.md). All six arcs closed locally. Start the [paired fixes pass](backlog.md) before new feature work. Registry, hosted checks on these revisions and independent project acceptance remain open.
- **v1.10 · 2026-12-24.** Opened the final extraction arc. The next priority is the [full fixes pass](backlog.md) across both libraries after integration.
