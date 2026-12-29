# mt-rs · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md)

## Open follow-up

### MT-08 · Restore 14 source targets in field manual guides 06 and 07

**Open on 0.9.0 · 29 December 2026.** The mt-rs maintainer should apply or refresh the [tested proposal](artifacts/acceptance/MT-08.patch) when the next documentation change is authorised. All 67 paths and line numbers resolve. Three references in Guide 06 and eleven in Guide 07 now land away from their 0.8.0 targets. For example, the parent scale accessor points inside the mode count method. The [target audit and reproduction](artifacts/acceptance/README.md#guide-targets) show 14 changed lines on the release and zero in scratch after the proposal. Recheck the declarations, all 67 targets and affected guide examples against the actual merge candidate. No released source changed during review.

## 1. Full fixes pass across both libraries

**Local pass complete · 24 December 2026.** [Arc07](arc07-full-fixes-pass/closing-report.md) · [Detailed checks and fixes](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). The reviewed release commits are discrete-maths 2f32bf25ec4bca03190626ffd6351d9b56ad703f and mt-rs e0481968d9b093d381e169a0305c89e002a05259. The six extraction arcs remain intact.

[Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/51672662338) and [adopter CI](https://github.com/music-comp/mt-rs/actions/runs/51672666763) passed at 62ab685055a23771f5e443b04b2fdffa5b18e513 and 201904aa3839ca167e4ec9439985611cf7d9b29a before remediation. Neither planning branch has a push workflow. Post-fix hosted checks remain open under MT-06.

Both Rust versions passed all six configurations locally, including 1,114 all-feature workspace results each. Four cold and warm package runs passed. All 55 programs ran on each compiler. The comparison covered 162,663 observation rows, 104 CLI lines, 64 dyad lines, 7,018 graph CLI lines, 2,101,092 ordered paths, 10,668,000 ascending MIDI quartets, 49 Four Returns rows and byte-identical MIDI. See the detailed checks for per-test baselines and artifact digests.

- [x] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [x] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [x] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [x] Verify the corrected GitHub workflows on the paired migration commits (DM-06 and MT-06).
- [x] Verify the published maths crate in an unpatched workspace (DM-04) and install both public packages (MT-03).

## Release checklist for mt-rs 0.9.0

**Published 29 December 2026.** [GitHub release](https://github.com/music-comp/mt-rs/releases/tag/0.9.0) · [Library](https://crates.io/crates/music-comp-mt/0.9.0) · [CLI](https://crates.io/crates/music-comp-mt-cli/0.9.0) · [API](https://docs.rs/music-comp-mt/)

- [x] Verify [Linux CI](https://github.com/music-comp/mt-rs/actions/runs/52591299981) at `49149090` and audit the staged lockfile. The registry dependency was initially blocked until the [discrete-maths release](https://github.com/music-comp/discrete-maths/releases/tag/0.2.0).
- [x] Edit the README, documentation and twelve field guides. Run 60 Rust programs as external consumers on stable and Rust 1.91 with the local maths candidate (54 default, one MIDI, five Serde). Check the C major, spelling and MIDI examples separately against the published library. Preserve historical capability dates.
- [x] Resolve discrete-maths 0.2.0 from crates.io once. Verify checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. Removed the temporary CI patch. The unpatched clone passed locked all-feature tests, audit, a fresh CLI install and the A2 example.
- [x] Set both packages and the CLI’s library requirement to `0.9.0` at [f5203814](https://github.com/music-comp/mt-rs/commit/f52038140b11a9008de622356bb6ddf3116bdc36). The lockfile diff contains the two version changes and the registry source and checksum for discrete-maths.
- [x] Use `music-comp-mt = "0.9"` for the README and harmonic study, and `cargo install music-comp-mt-cli --locked` for the CLI. Removed the maths overrides from CI, installation, examples and guides.
- [x] Built and extracted both packages with `make package-check`, checked both VCS revisions, compared both packaged READMEs and matched the CLI’s library checksum to the local archive. The library dry run and dependency audit passed.
- [x] All four [release CI jobs](https://github.com/music-comp/mt-rs/actions/runs/52597701135) passed. The line coverage gate measured 96.68% (324 missed lines out of 9,767). The GitHub release includes upgrade guidance and runnable examples.
- [x] Published the library, verified its registry archive, then ran the CLI dry run and published the CLI. Each public download matched the corresponding tested archive byte for byte. Both recorded the release revision. The CLI lockfile matched the published library checksum.
- [x] Ran all 60 Rust programs on Rust 1.91 and stable against both the packaged library and the registry. A fresh tutorial project resolved one copy of discrete-maths 0.2.0 and printed partial 7 at 770 Hz, ratio 7/4 and G5 at −31.17 cents. All 15 runnable studies passed from a fresh public clone.
- [x] Installed the published CLI with `--locked` into an empty prefix. Verified `mt 0.9.0`, C Ionian, the A2 series, the 415 Hz JSON comparison and the D3–A3–G4–C5 identification. Checked both rendered READMEs and the live Rust API pages for harmonic analysis and transport.
- [x] Fast-forwarded main, verified all four [main CI jobs](https://github.com/music-comp/mt-rs/actions/runs/52598477865) and published the annotated tag and GitHub release. Both branches and tag `0.9.0` resolve to `f52038140b11a9008de622356bb6ddf3116bdc36`.

| Crate | SHA-256 of the 0.9.0 archive |
|---|---|
| `music-comp-mt` | `8e491275dea9a9cc9a6e189b4c9cec258f64965ba5a927b20006da0c88951cba` |
| `music-comp-mt-cli` | `0fae88b377df93b7a9fc1c0837925871e19a0cc6c8c43930191477e3de712021` |

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### MT-07 README and introductory how-to

**Public documentation verified at `6594ae0e`.** [Explore review](arc08-release-documentation/closing-report.md#explore-navigation--29-december-2026) · [Results](arc08-release-documentation/closing-report.md) · [Lesson decisions](arc08-release-documentation/slice01-reader-path/artifacts/example-decisions.md) · [Independent verification](arc08-release-documentation/slice01-reader-path/cdc-verification.md). [Delivery evidence](arc08-release-documentation/closing-report.md#public-delivery--29-december-2026).

- [x] **Check the claims.** Read the code, comments, rustdoc, examples and prose together. Reproduce the behaviours described and check versions, defaults, prerequisites and limitations. Replace inflated or unsupported claims with precise statements. Fix errors where they originate. For an implementation defect, add a Rust regression test and rerun affected checks. Check note spellings, octave and MIDI conventions, tuning assumptions, feature flags and CLI output. Keep the original fork credit.
- [x] **Remove duplicate lessons.** Match each README example by learning goal against `crates/mt/examples/`, including `periodic_harmonics`, `pure_fifths` and `borrowed_step`. Note the destination for each snippet. Where a runnable example already teaches the lesson, remove the inline copy and link to the program with its run command. Do not copy it again into the guide.
- [x] **Assess what remains.** For each example, name what a newcomer can now do and what the result teaches. Cut repetitions, unexplained output and examples that add no understanding. Simplify setups that hide the point. Save useful, distinct lessons for the guide.
- [x] **Trim the README.** State who the library helps. Show the dependency and smallest working Rust integration, one or two everyday capabilities and one or two distinctive ones. A single example can cover several goals. Link directly to runnable examples and the introductory how-to. Move extended explanations to the guide and API inventories to rustdoc. Retain essential compatibility, licence and credit information.
- [x] **Write the introductory how-to.** Start with a concrete question in a fresh Cargo project. Give prerequisites, complete runnable steps, expected results and plain-language interpretations. Introduce one idea at a time, then offer a variation, a likely pitfall and links for deeper exploration. A reader might start with a familiar interval and discover why the seventh harmonic of A2 falls about 31 cents below G5 in 12-EDO at A4 = 440 Hz. Let them change the partial and predict the sign of the difference.
- [x] **Local replay.** Both compilers passed the [package and reader checks](arc08-release-documentation/artifacts/package-review.md).
- [x] **Verify the reader’s path after delivery.** Follow the README and guide from scratch as an external user. Run every retained snippet, command and linked example with the stated features on minimum and stable Rust. Check output, links and anchors on GitHub and in the package preview. Distinguish the `music-comp-mt` dependency from installing `music-comp-mt-cli` and running `mt`. Both crates publish the same README. Check both package previews, the installed CLI, the field manual links and the exact maths dependency.

- [x] **Registry follow-up complete.** Verified both rendered READMEs and tested the published application and CLI without overrides. See the [0.9.0 release record](#release-checklist-for-mt-rs-090).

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

**Complete.** The [0.9.0 release record](#release-checklist-for-mt-rs-090) covers the verified public packages, clean installation, dependency checksums and CI without overrides.

### MT-04 · Recheck inherited and downstream behaviour

**Rechecked at e048196. The CLI spelling test passes before and after delegation at 98aeec4. No musical, ordering or wire change observed.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

[Arc06 evidence](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile all operation inventories at project level. Check remaining callers, historical migrations and omitted helpers against [P07–P09](ledger.md). Include every tied ranking, invalid input, serialized representation, graph view and octave boundary. Rerun the [graph and listening comparison](arc05-graphs-of-musical-relationships/slice01-graph-adoption/closing-report.md#a-listening-check) after the fixes. Match every change in externally observable output to a documented decision.

### MT-05 · Historical timing scope

**Deferred by Duncan on 29 December 2026 to discrete-maths Project06 · Rhythm and Musical Time.** [DM-05](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md#dm-05--historical-rhythm-calculations) owns this single follow-up. [Deleted MIDI timing operations](arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/artifacts/files.md#timing-disposition) have no live callers. Revisit adoption if a checked timing API is commissioned there. Current MIDI field encoding stays in the examples. No playback restoration or new project starts here.

### MT-06 · Verify the corrected workflow on GitHub

**Verified.** [The provider run](https://github.com/music-comp/discrete-maths/actions/runs/51811031814) passed both jobs at `2f32bf2`. [The mt-rs run](https://github.com/music-comp/mt-rs/actions/runs/51811038408) passed all six jobs at `e0481968`. That commit contains the workflow from `98aeec4` unchanged and its checkout action selects exactly `2f32bf2`. These historical results cover the migration workflows. The main-only Codecov upload and the next release candidates require separate checks.
