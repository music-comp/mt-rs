---
project: project05-quintal-and-quartal-geometry
status: historical-reconstructed-unverified
depends-on: []
blocks: []
related: [release/0.5.x]
---

# Quintal and quartal geometry

Quintal fiber-bundle geometry, dual quartal facade, Open Tone Harmony modes and geodesic distribution across 0.5.0–0.5.2.

## Historical identity and boundaries

Release-line association: `release/0.5.x` at `503441c03b2efc0401185c2769e15fd6a7395b7d`. These project IDs and slugs are migration-era identifiers, not claims that the original work used this framework. No historical project/arc/slice acceptance is fabricated. Original metadata authors, dates, paths and references remain unchanged. The source manifest records current mtime only as grouping evidence, never as proof of authorship, sequence or acceptance.

The surviving planning material is decomposed below. Original `Final` labels and implementer reports remain historical assertions/attestations. Independent acceptance and later publication are separate questions.

## Historical definition and roadmap

- [Core types and enumeration](arc01-quintal-core/arc-plan.md) — historical scope extracted from surviving plans.
- [Metric space algorithms](arc02-quintal-metrics/arc-plan.md) — historical scope extracted from surviving plans.
- [Extended space and fiber bundle](arc03-quintal-fibers/arc-plan.md) — historical scope extracted from surviving plans.
- [Quartal dual facade](arc04-quartal-facade/arc-plan.md) — historical scope extracted from surviving plans.
- [Open Tone Harmony modes](arc05-oth-modes/arc-plan.md) — historical scope extracted from surviving plans.
- [Geodesic distribution and rendering](arc06-geodesic-distribution/arc-plan.md) — historical scope extracted from surviving plans.

Scope spans 0.5.0, 0.5.1 modes and 0.5.2 distribution. Quintal Phase4 is external ai-music-theory planning, retained at the final fiber leaf. It is not proof of implementation here.

## Git lineage witness

The following first-parent commit records were read from the local repository during migration. They prove recorded history, not correctness or independent acceptance.

```text
503441c 2026-05-01T15:11:55-05:00 test(quintal): clean up Q787 render test — pin "D–A–F–C" exactly
e104a6b 2026-05-01T14:35:52-05:00 refactor(quintal): apply outstanding §6 revision MUST-FIX items
fcba86d 2026-05-01T14:00:56-05:00 docs(readme): document renderers + per_chord excludes-source convention
d2ce453 2026-05-01T13:59:54-05:00 refactor(quintal): per_chord excludes source, lift renderers into library
e6e3f41 2026-05-01T13:02:54-05:00 fix(examples): silence `clippy::unnecessary_sort_by` on 1.95+
9819f40 2026-05-01T12:00:04-05:00 docs(readme): document the §6 geodesic-distribution feature
073c5a3 2026-05-01T11:56:32-05:00 feat(quintal): add §6 geodesic-distribution profile
9f47891 2026-05-01T11:41:38-05:00 chore: bump version to 0.5.2
9e0cb32 2026-05-01T11:39:37-05:00 feat(examples): add `farthest` and `oth_ridge_verify` runnable examples
b36937f 2026-05-01T11:39:23-05:00 docs(design): add §6 geodesic-distribution spec + implementation plan
17870a9 2026-05-01T11:39:05-05:00 refactor(quintal): rename `crossroads_chords` to `saddle_chords`
1bf3540 2026-05-01T11:38:14-05:00 chore: align ai-rust skill paths in CLAUDE.md and .gitignore
4fe6d16 2026-04-13T12:10:41-05:00 Don't abbreviate Open Tone Harmony so much.
c498109 2026-04-13T11:48:22-05:00 chore: bump version to 0.5.1
5c6735d 2026-04-13T09:25:03-05:00 docs: update README with OTH modes module and CLI commands
0733fbb 2026-04-13T09:16:20-05:00 test(cli): add 19 unit tests for OTH CLI subcommands
457873d 2026-04-13T09:10:41-05:00 test(quintal): add unit tests for modes.rs to boost coverage to ~99%
577d324 2026-04-13T08:34:28-05:00 style: fix formatting and clippy warnings
f80a8b9 2026-04-13T08:32:43-05:00 feat(cli): add 'mt oth export' with full JSON output
98d3b8f 2026-04-12T18:50:05-05:00 feat(cli): add 'mt oth' subcommands for modes, orbits, parent-scales, verify
cb6ee5d 2026-04-12T17:55:29-05:00 feat(quartal): add quartal-native mode computation delegating to quintal
2271858 2026-04-12T17:54:14-05:00 feat(quintal): add parent-scale analysis with pentatonic and whole-tone detection
5ee9232 2026-04-12T17:51:33-05:00 feat(quintal): add verification functions for multiset and fiber-mode
846a385 2026-04-12T16:53:20-05:00 feat(quintal): add all_modes, modes_by_opening_interval, modes_in_cluster
a0c54f2 2026-04-12T16:52:11-05:00 feat(quintal): add step_vocabulary_cluster with classification tests
aa7ccd9 2026-04-12T16:50:01-05:00 feat(quintal): add OrbitModes, ParentScale types and orbit_modes function
7b1e8ca 2026-04-12T16:26:35-05:00 feat(quintal): add orbit_step_sequence and step_size_multiset
4ce3c91 2026-04-12T16:24:32-05:00 feat(quintal): add StepVocabularyCluster enum with Display
a0024eb 2026-04-12T16:23:35-05:00 feat(quintal): add OthMode type with constructor and accessors
44d8a89 2026-04-12T16:22:23-05:00 feat(quintal): add ModeError type and modes module skeleton
aa48836 2026-04-03T20:34:58-05:00 ci: remove automated crates.io publish workflow
81fc41e 2026-04-03T18:44:02-05:00 docs: update README with quartal module and dual perspective
bb076a5 2026-04-03T18:40:51-05:00 feat: quartal constructors and exhaustive duality verification (Milestone 3.5.3)
e21204c 2026-04-03T17:30:57-05:00 feat: quartal traversal, orbit labels, and shared re-exports (Milestone 3.5.2)
8d6cfc8 2026-04-03T17:17:17-05:00 feat: add quartal module with types and interval vocabulary (Milestone 3.5.1)
ca6228b 2026-04-03T16:45:37-05:00 Added dev docs for quartal support.
cc84e27 2026-04-03T14:59:48-05:00 refactor: move crates into crates/ directory
c4cf2ca 2026-04-03T14:55:43-05:00 fix: escape [6,8] in doc comment to fix rustdoc link warning
011f3a6 2026-04-03T14:50:38-05:00 docs: update README with quintal fiber bundle module
478a563 2026-04-03T14:46:19-05:00 feat: quartal/quintal duality as fiber orientation reversal (Milestone 3.3)
fbd7cd0 2026-04-03T14:31:05-05:00 feat: Universal L1 Law and fiber classification (Milestone 3.2)
f723791 2026-04-03T14:24:11-05:00 feat: Tymoczko inversion operators and chord-scale (Milestone 3.1)
7ec728e 2026-04-03T13:46:24-05:00 feat: Brandes' betweenness centrality and crossroads chords (Milestone 2.3)
57fab14 2026-04-03T11:54:10-05:00 feat: enumerate geodesics and passing chords (Milestone 2.2)
1ab8433 2026-04-03T11:37:58-05:00 feat: add BFS distance, eccentricity, diameter, and center (Milestone 2.1)
90dce44 2026-04-03T11:23:25-05:00 feat: classify 228 chords into 14 T/I orbits (Milestone 1.3)
ae7796a 2026-04-03T10:55:17-05:00 feat: enumerate 228-chord base space with adjacency graph (Milestone 1.2)
04617a1 2026-04-03T10:34:20-05:00 feat: add quintal module with core types (Milestone 1.1)
fc5d275 2026-04-02T22:32:50-05:00 Added some dev docs.
d107591 2026-04-02T20:32:39-05:00 Formatting.
c9d8104 2026-04-02T20:30:25-05:00 Updated docs.
118767e 2026-04-02T14:47:15-05:00 Release notes weren't supposed to be committed.
e942426 2026-03-21T15:31:20-05:00 Fixed incorrect count.
ab1d390 2026-03-21T13:09:00-05:00 fix: add version to music-comp-mt dependency for crates.io publishing
1606808 2026-03-21T13:08:00-05:00 fix: make help now lists all targets
3319355 2026-03-21T13:03:03-05:00 fix: publish workflow triggers on numeric tags (no v prefix)
```

## Workflow and authority

Historical contributor models/settings and independent verification are unknown except where originals state them. Do not backdate the current Autonomous Mode arrangement. Current migration: Operator-authorized canonical planning reconstruction; CDC authors planning, root chat independently checks preservation and owns Git/source cleanup. Source bytes are archived once per input because the Operator intends removal from source; no originals are removed by this script.

## Version history

- 2026-12-08 v1.0 — Evidence-derived migration; historical scope and acceptance unknowns preserved.
