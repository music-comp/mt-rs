# mt-rs · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md)

## 1. Full fixes pass across both libraries

**Open · first priority as soon as the extraction and migration are integrated after Arc06.** Duncan requested this on 24 December 2026. Start from the exact paired revisions, before new feature work. Internet publication is not a prerequisite. A defect blocking an active slice still belongs in that slice.

Sophie coordinates both repositories. CDC reconciles each finding with its source, scopes the fixes and independently checks the result. CC reproduces and repairs defects. Bring changes to public musical semantics, scope or release decisions to Duncan.

- [ ] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [ ] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [ ] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Recheck both compilers, all feature combinations, supported platforms, documentation, archive identity, downstream installation, CLI and musical behaviour. Compare against 0.7.3 and the immediate pre-fix pair, including path order, dyads, all Four Returns rows and MIDI bytes. Record final counts and exact revisions in both backlogs.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### MT-01 · Repair the physical distance link

**Open · confirmed documentation defect.** [Guide 06, line 22](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L22) points to fiber.rs line 232. The file ended at 231 and [l1_distance was at 224](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/quintal/fiber.rs#L224). Resolve the symbol again after Arc06, update the reference and check every guide link against its intended symbol. The pre-Arc06 scan found one out-of-range line among 247 local Markdown references.

### MT-02 · Preserve the counterexample to the Q686 hypothesis

**Open · research and teaching check.** The [ridge example](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/examples/oth_ridge_verify.rs#L274) deliberately tests a false uniqueness hypothesis. Verify the tie at two for Q676, Q686 and Q688, retain the visible result and correct any material presenting uniqueness as established. Recheck [Guide 06](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L306). Preserve the distinction between failed hypotheses and broken tests.

### MT-03 · Verify the unpatched consumer

**Waiting for release decision.** [Staging works](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#delivery-checks). After the provider is published, regenerate the registry lock, verify package identity and checksums, and run make package-check plus clean library and CLI installs without a local patch. Reconcile the temporary CI checkout and development guide with the release route. Track progress under [P08](ledger.md). Do not publish either crate as part of a backlog edit.

### MT-04 · Recheck inherited and downstream behaviour

**Open · Arc06 and full pass.** Check remaining callers, historical migrations and omitted helpers against [P06–P09](ledger.md). Include every tied ranking, invalid input, serialized representation, graph view and octave boundary. Rerun the [graph and listening comparison](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#a-listening-check) after the fixes. Match every change in externally observable output to a documented decision.
