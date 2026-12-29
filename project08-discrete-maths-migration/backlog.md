# mt-rs · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md)

## 1. Full fixes pass across both libraries

**Local pass complete · 24 December 2026.** [Arc07](arc07-full-fixes-pass/closing-report.md) · [Detailed checks and fixes](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). The reviewed release commits are discrete-maths 2f32bf25ec4bca03190626ffd6351d9b56ad703f and mt-rs e0481968d9b093d381e169a0305c89e002a05259. The six extraction arcs remain intact.

[Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/51672662338) and [adopter CI](https://github.com/music-comp/mt-rs/actions/runs/51672666763) passed at 62ab685055a23771f5e443b04b2fdffa5b18e513 and 201904aa3839ca167e4ec9439985611cf7d9b29a before remediation. Neither planning branch has a push workflow. Post-fix hosted checks remain open under MT-06.

Both Rust versions passed all six configurations locally, including 1,114 all-feature workspace results each. Four cold and warm package runs passed. All 55 programs ran on each compiler. The comparison covered 162,663 observation rows, 104 CLI lines, 64 dyad lines, 7,018 graph CLI lines, 2,101,092 ordered paths, 10,668,000 ascending MIDI quartets, 49 Four Returns rows and byte-identical MIDI. See the detailed checks for per-test baselines and artifact digests.

- [x] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [x] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [x] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Complete hosted platform checks on the new pair (MT-06) and ordinary unpatched installation (DM-04 and MT-03). Local source, staged delivery and musical comparisons passed.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### MT-07 README and introductory how-to

**Local reader review complete at `3003eda0`.** [Results](arc08-release-documentation/closing-report.md) · [Lesson decisions](arc08-release-documentation/slice01-reader-path/artifacts/example-decisions.md) · [Independent verification](arc08-release-documentation/slice01-reader-path/cdc-verification.md). Recheck live guide URLs after the documentation push. Repeat package, registry and install checks with the published maths dependency and no override before release.

- [x] **Check the claims.** Read the code, comments, rustdoc, examples and prose together. Reproduce the behaviours described and check versions, defaults, prerequisites and limitations. Replace inflated or unsupported claims with precise statements. Fix errors where they originate. For an implementation defect, add a Rust regression test and rerun affected checks. Check note spellings, octave and MIDI conventions, tuning assumptions, feature flags and CLI output. Keep the original fork credit.
- [x] **Remove duplicate lessons.** Match each README example by learning goal against `crates/mt/examples/`, including `periodic_harmonics`, `pure_fifths` and `borrowed_step`. Note the destination for each snippet. Where a runnable example already teaches the lesson, remove the inline copy and link to the program with its run command. Do not copy it again into the guide.
- [x] **Assess what remains.** For each example, name what a newcomer can now do and what the result teaches. Cut repetitions, unexplained output and examples that add no understanding. Simplify setups that hide the point. Save useful, distinct lessons for the guide.
- [x] **Trim the README.** State who the library helps. Show the dependency and smallest working Rust integration, one or two everyday capabilities and one or two distinctive ones. A single example can cover several goals. Link directly to runnable examples and the introductory how-to. Move extended explanations to the guide and API inventories to rustdoc. Retain essential compatibility, licence and credit information.
- [x] **Write the introductory how-to.** Start with a concrete question in a fresh Cargo project. Give prerequisites, complete runnable steps, expected results and plain-language interpretations. Introduce one idea at a time, then offer a variation, a likely pitfall and links for deeper exploration. A reader might start with a familiar interval and discover why the seventh harmonic of A2 falls about 31 cents below G5 in 12-EDO at A4 = 440 Hz. Let them change the partial and predict the sign of the difference.
- [x] **Local replay.** Both compilers passed the [package and reader checks](arc08-release-documentation/artifacts/package-review.md).
- [ ] **Verify the reader’s path after delivery.** Follow the README and guide from scratch as an external user. Run every retained snippet, command and linked example with the stated features on minimum and stable Rust. Check output, links and anchors on GitHub and in the package preview. Distinguish the `music-comp-mt` dependency from installing `music-comp-mt-cli` and running `mt`. Both crates publish the same README. Check both package previews, the installed CLI, the field manual links and the exact maths dependency. Repeat with the published dependency and no local override before release.

Close with the reviewed revision, links to both finished documents, the example decisions and verification results. Confirm a new reader can reach and explain a first result using only the published instructions.

### MT-01 · Repair the physical distance link

**Repaired and retested at 98aeec4 and e048196. All 255 relative links, 67 line anchors and 41 named declaration labels passed. All 55 programs now run under denied warnings.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

[Arc06 adoption](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/closing-report.md) repaired the physical distance target at `201904a`. Inspect all earlier line links during the complete pass. For example, Guide 07 links “normal and prime form” to set_class/mod.rs line 57 inside transpose. The intended declarations at this revision are normal_form on line 69 and prime_form on line 74. Update the targets and verify their symbols as well as their ranges.

**Original observation.** [Guide 06, line 22](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L22) points to fiber.rs line 232. The file ended at 231 and [l1_distance was at 224](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/quintal/fiber.rs#L224). The pre-Arc06 scan found one out-of-range line among 247 local Markdown references.

### MT-02 · Preserve the counterexample to the Q686 hypothesis

**Teaching review complete at 98aeec4. Guide 06 explains the three-way tie. The original diagnostic remains visible.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

At `201904a`, oth_ridge_verify reported maximum 2 for Q676, Q686 and Q688. The full output matched 0.7.3. The [ridge example](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/examples/oth_ridge_verify.rs#L274) deliberately tests a false uniqueness hypothesis. Retain the visible result and correct any material presenting uniqueness as established. Recheck [Guide 06](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/docs/skills/library/guides/06-oth-fibers-and-geometry.md#L306). Preserve the distinction between failed hypotheses and broken tests.

### MT-03 · Verify the unpatched consumer

**Waiting for release decision.** [Staging works](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#delivery-checks). After the provider is published, regenerate the registry lock, verify package identity and checksums, and run make package-check plus clean library and CLI installs without a local patch. Reconcile the temporary CI checkout and development guide with the release route. Track progress under [P08](ledger.md). Do not publish either crate as part of a backlog edit.

### MT-04 · Recheck inherited and downstream behaviour

**Rechecked at e048196. The CLI spelling test passes before and after delegation at 98aeec4. No musical, ordering or wire change observed.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

[Arc06 evidence](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile all operation inventories at project level. Check remaining callers, historical migrations and omitted helpers against [P07–P09](ledger.md). Include every tied ranking, invalid input, serialized representation, graph view and octave boundary. Rerun the [graph and listening comparison](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#a-listening-check) after the fixes. Match every change in externally observable output to a documented decision.


### MT-05 · Historical timing scope

**Tracked by DM-05.** [Deleted MIDI timing operations](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/artifacts/files.md#timing-disposition) await a scope decision. Current field encoding stays in the examples. No playback restoration is planned.

### MT-06 · Verify the corrected workflow on GitHub

**Open until the corrected commits run on GitHub.** Checkout v6 replaces the deprecated runtime at 2f32bf2 and 98aeec4. The adopter pins that provider in its nested checkout and updates the main-only Codecov action. Local workflow and dependency checks passed. When authorised, push the provider first, confirm its exact SHA and then run the consumer against it. Verify every platform job. The main-only upload remains outside release-branch CI.
