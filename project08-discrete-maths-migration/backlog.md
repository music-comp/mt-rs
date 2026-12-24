# mt-rs · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md)

## 1. Full fixes pass across both libraries

**Ready · first priority.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) integrated locally on 24 December at discrete-maths `62ab685055a23771f5e443b04b2fdffa5b18e513` and mt-rs `201904aa3839ca167e4ec9439985611cf7d9b29a`. Run the complete pass against both, including fixes outside the six arcs. Duncan requested this on 24 December 2026. Start from the exact paired revisions, before new feature work. Internet publication is not a prerequisite. A defect blocking an active slice still belongs in that slice.

Sophie coordinates both repositories. CDC reconciles each finding with its source, scopes the fixes and independently checks the result. CC reproduces and repairs defects. Bring changes to public musical semantics, scope or release decisions to Duncan.

- [ ] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [ ] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [ ] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Recheck both compilers, all feature combinations, supported platforms, documentation, archive identity, downstream installation, CLI and musical behaviour. Compare against 0.7.3 and the immediate pre-fix pair, including path order, dyads, all Four Returns rows and MIDI bytes. Record final counts and exact revisions in both backlogs.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### MT-01 · Repair the physical distance link

**Link repaired · wider guide review open.** [Arc06 adoption](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/closing-report.md) repaired the physical distance target at `201904a`. Inspect all earlier line links during the complete pass. For example, Guide 07 links “normal and prime form” to set_class/mod.rs line 57 inside transpose. The intended declarations at this revision are normal_form on line 69 and prime_form on line 74. Update the targets and verify their symbols as well as their ranges.

**Original observation.** [Guide 06, line 22](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L22) points to fiber.rs line 232. The file ended at 231 and [l1_distance was at 224](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/quintal/fiber.rs#L224). The pre-Arc06 scan found one out-of-range line among 247 local Markdown references.

### MT-02 · Preserve the counterexample to the Q686 hypothesis

**Reproduced · teaching review open.** At `201904a`, oth_ridge_verify reported maximum 2 for Q676, Q686 and Q688. The full output matched 0.7.3. The [ridge example](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/examples/oth_ridge_verify.rs#L274) deliberately tests a false uniqueness hypothesis. Retain the visible result and correct any material presenting uniqueness as established. Recheck [Guide 06](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L306). Preserve the distinction between failed hypotheses and broken tests.

### MT-03 · Verify the unpatched consumer

**Waiting for release decision.** [Staging works](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#delivery-checks). After the provider is published, regenerate the registry lock, verify package identity and checksums, and run make package-check plus clean library and CLI installs without a local patch. Reconcile the temporary CI checkout and development guide with the release route. Track progress under [P08](ledger.md). Do not publish either crate as part of a backlog edit.

### MT-04 · Recheck inherited and downstream behaviour

**Open · full pass.** [Arc06 evidence](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile all operation inventories at project level. Check remaining callers, historical migrations and omitted helpers against [P07–P09](ledger.md). Include every tied ranking, invalid input, serialized representation, graph view and octave boundary. Rerun the [graph and listening comparison](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#a-listening-check) after the fixes. Match every change in externally observable output to a documented decision.


### MT-05 · Historical timing scope

**Tracked by DM-05.** [Deleted MIDI timing operations](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/artifacts/files.md#timing-disposition) await a scope decision. Current field encoding stays in the examples. No playback restoration is planned.
