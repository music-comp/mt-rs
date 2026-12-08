---
project: project06-harmonization-and-quartal-analysis
status: historical-reconstructed-unverified
depends-on: []
blocks: []
related: [release/0.6.x]
---

# Harmonization and quartal analysis

Melody harmonization, functional pathways, quartal analytical symmetry and runnable examples; historical MCP plans remain external scope.

## Historical identity and boundaries

Release-line association: `release/0.6.x` at `12dc43f2648333edff2a89a9b57052ee8cd56202`. These project IDs and slugs are migration-era identifiers, not claims that the original work used this framework. No historical project/arc/slice acceptance is fabricated. Original metadata authors, dates, paths and references remain unchanged. The source manifest records current mtime only as grouping evidence, never as proof of authorship, sequence or acceptance.

The surviving planning material is decomposed below. Original `Final` labels and implementer reports remain historical assertions/attestations. Independent acceptance and later publication are separate questions.

## Historical definition and roadmap

- [Melody harmonization](arc01-melody-harmonization/arc-plan.md) — historical scope extracted from surviving plans.
- [Functional regions and pathways](arc02-functional-pathways/arc-plan.md) — historical scope extracted from surviving plans.
- [Quartal analytical symmetry](arc03-quartal-analytical-symmetry/arc-plan.md) — historical scope extracted from surviving plans.
- [Progression examples](arc04-progression-examples/arc-plan.md) — historical scope extracted from surviving plans.

Phases2.6–2.9 remain historical future hardening, with2.9 external. OTH4 T3 likewise targets the MCP repository. The distance_matrix example (`75aec9f`, `e919041`) and0.6.1 MSRV change (`12dc43f`) have Git evidence but no surviving standalone plan; these are recorded in lineage without fabricating historical slices.

## Git lineage witness

The following first-parent commit records were read from the local repository during migration. They prove recorded history, not correctness or independent acceptance.

```text
12dc43f 2026-06-05T13:22:42-05:00 chore(release): prep 0.6.1 — bump MSRV to 1.91 for Rustler 0.38
3907ee1 2026-06-05T13:18:46-05:00 We don't rely on change logs; see git log and release notes on GH.
c42f0d3 2026-06-05T10:26:41-05:00 Updated version reference in README.
e919041 2026-05-12T00:42:11-05:00 fix(test): use range contains to satisfy clippy manual_range_contains
75aec9f 2026-05-12T00:37:07-05:00 feat(example,test): distance_matrix CSV dump with full test coverage
cb83881 2026-05-08T15:05:48-05:00 fix(docs): drop intra-doc link to private quartal::orbit module
c1ef0b4 2026-05-08T15:00:35-05:00 fix(example): iterate slice directly in geodesic to satisfy clippy::needless_range_loop
b81c000 2026-05-08T14:56:10-05:00 Updated docs.
9e591c5 2026-05-05T12:55:55-05:00 docs(oth4): add T2 ledger report
ce1adc6 2026-05-05T12:19:30-05:00 feat(quartal): add functional module — perspective-invariant region/pathway re-exports + quartal helpers (oth4-T2)
bf40d78 2026-05-05T12:17:14-05:00 feat(quartal): scaffold functional module stub (oth4-T2)
3c7eb04 2026-05-05T12:16:02-05:00 docs(oth4): add T2 implementation plan
63318a3 2026-05-05T14:55:06-05:00 docs(claude): refresh test/clippy baselines and lock in topical-submodule re-export convention
9bee8ca 2026-05-04T17:37:57-05:00 Updated docs.
620903e 2026-05-04T13:41:34-05:00 docs(oth4): add T1 ledger report
fa499e6 2026-05-04T12:26:02-05:00 feat(quartal): add centrality module — quartal-labelled betweenness views (oth4-T1)
1ecc886 2026-05-04T12:24:27-05:00 feat(quartal): add display module — quartal-perspective rendering (oth4-T1)
15e1844 2026-05-04T12:22:38-05:00 feat(quartal): scaffold display and centrality module stubs (oth4-T1)
6c9231c 2026-05-04T12:18:59-05:00 Updated docs.
cc958d2 2026-05-04T08:56:26-05:00 style(quartal): cargo fmt on new test files (oth4-T0)
664cd0c 2026-05-04T08:39:45-05:00 docs(oth4): add T0 ledger report
a58463f 2026-05-04T08:37:32-05:00 feat(quartal): add verification module — quartal Universal L1 + fiber classes (oth4-T0)
a118ab2 2026-05-03T20:54:59-05:00 feat(quartal): add duality module — quartal-native readings + re-exports (oth4-T0)
4b2e67f 2026-05-03T20:06:43-05:00 feat(quartal): scaffold duality and verification module stubs (oth4-T0)
eea6e33 2026-05-03T17:23:47-05:00 New docs.
a1325b2 2026-05-04T01:39:25-05:00 Formatting.
06fec42 2026-05-04T00:55:05-05:00 feat(example): geodesic — chord-graph shortest-path progression with MIDI export
ff22944 2026-05-04T00:34:16-05:00 Updated docs.
c1f17b5 2026-05-03T23:28:37-05:00 feat(example): orbit_progression — orbit-sequence to voiced-chord MIDI export
78024a7 2026-05-03T23:23:14-05:00 feat(quintal,note): Orbit::from_str and parse_midi_pitch utilities
37bcc34 2026-05-03T12:42:59-05:00 chore: fix clippy warnings (redundant if-branches, unused vars, redundant closure)
67086af 2026-05-03T12:32:50-05:00 Updated deps.
2d9e08b 2026-05-02T21:29:06-05:00 feat(example): --sort= flag with functional pathway annotations and re-ranking
85319d5 2026-05-02T21:06:13-05:00 feat(quintal,harmonize): functional regions, pathways, and trajectory classification
1287a37 2026-05-02T19:21:26-05:00 feat: Phase 2.5 — runnable example, README section, version bump to 0.6.0
e6f40f3 2026-05-02T19:18:00-05:00 docs(harmonize): Phase 2.4 — rustdoc completeness, intra-doc links, doctests
6f664e7 2026-05-02T16:12:29-05:00 refactor(harmonize): Phase 2.3 — visibility tightening, serde derives, API lock
93d8309 2026-05-02T16:09:04-05:00 fix(harmonize): Phase 2.2 — error refinement (i16 field, drop InsufficientProgressions)
f172006 2026-05-02T16:05:26-05:00 refactor(harmonize): Phase 2.1 — test cleanup and dead code removal
7c89f63 2026-05-02T13:54:57-05:00 feat(harmonize): reference sketch of harmonize_melody (Phase 1)
a0e30c9 2026-05-02T00:42:43-05:00 feat(quintal,quartal,voice_leading): symmetric API surface for melody harmonization
7c143f4 2026-05-01T20:55:41-05:00 test(quintal): verify exactly two T1 orbits per PcChord (1 quintal + 1 quartal)
```

## Workflow and authority

Historical contributor models/settings and independent verification are unknown except where originals state them. Do not backdate the current Autonomous Mode arrangement. Current migration: Operator-authorized canonical planning reconstruction; CDC authors planning, root chat independently checks preservation and owns Git/source cleanup. Source bytes are archived once per input because the Operator intends removal from source; no originals are removed by this script.

## Version history

- 2026-12-08 v1.0 — Evidence-derived migration; historical scope and acceptance unknowns preserved.
