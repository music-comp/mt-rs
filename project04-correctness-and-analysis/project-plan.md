---
project: project04-correctness-and-analysis
status: historical-reconstructed-unverified
depends-on: []
blocks: []
related: [release/0.4.x]
---

# Correctness and analysis

Music theory correctness, computational analysis Tiers 1–3, library/CLI workspace and package quality. The post-0.3 MIDI development was removed before 0.4.

## Historical identity and boundaries

Release-line association: `release/0.4.x` at `d4fbe5785c3e44ce082cddba2bc5c0627e78f304`. These project IDs and slugs are migration-era identifiers, not claims that the original work used this framework. No historical project/arc/slice acceptance is fabricated. Original metadata authors, dates, paths and references remain unchanged. The source manifest records current mtime only as grouping evidence, never as proof of authorship, sequence or acceptance.

The surviving planning material is decomposed below. Original `Final` labels and implementer reports remain historical assertions/attestations. Independent acceptance and later publication are separate questions.

## Historical definition and roadmap

- [Music theory correctness](arc01-correctness/arc-plan.md) — historical scope extracted from surviving plans.
- [Tier1 enhancements](arc02-tier1/arc-plan.md) — historical scope extracted from surviving plans.
- [Tier2 enhancements](arc03-tier2/arc-plan.md) — historical scope extracted from surviving plans.
- [Tier3 enhancements](arc04-tier3/arc-plan.md) — historical scope extracted from surviving plans.

Post-0.3 MIDI export/playback/extensions planning survives only in Git. Six original plans from `352a2b9^:docs/plans/` are preserved under the correctness audit leaf’s `artifacts/removed-midi/` for discoverability. They were removed in `352a2b9` and do not describe 0.4 shipped capability. Workspace/package changes are witnessed by `d906a88`, `cb053f5`, `ea55644`, `c3b821d` and `d4fbe57`; no missing workspace plan or acceptance record is invented.

## Git lineage witness

The following first-parent commit records were read from the local repository during migration. They prove recorded history, not correctness or independent acceptance.

```text
d4fbe57 2026-03-21T12:56:33-05:00 docs: overhaul README for v0.4.0
11e2d76 2026-03-21T12:46:59-05:00 fix: opt into Node.js 24 for GitHub Actions, fix publish for workspace
c4b91e1 2026-03-21T12:46:08-05:00 docs: add v0.4.0 release notes
253c8ce 2026-03-21T12:42:26-05:00 fix: add .PHONY to docs target so make doesn't skip it
ea55644 2026-03-21T12:39:41-05:00 fix: align CI/CD to use make targets, add coverage-check
c3b821d 2026-03-21T12:37:40-05:00 fix: align CI and Makefile lint strictness, add MSRV, fix test warnings
761bd93 2026-03-21T12:30:25-05:00 fix: update Makefile for workspace structure
d906a88 2026-03-21T12:26:48-05:00 refactor: migrate to cargo workspace with mt and mt-cli crates
3be6a9b 2026-03-21T12:20:44-05:00 Fixed binary name.
e47c778 2026-03-21T12:20:09-05:00 refactor: eliminate module_inception by merging into mod.rs
847bc0a 2026-03-21T12:01:48-05:00 ci: add CI/CD workflows for testing, coverage, and publishing
e01ea6f 2026-03-21T11:55:37-05:00 docs: update coverage badge to 96% (green)
cb053f5 2026-03-21T11:54:03-05:00 refactor: move CLI to src/main.rs + src/cli.rs, rename binary to mt
eea820e 2026-03-21T11:51:27-05:00 fix: update Makefile coverage targets to use cargo llvm-cov directly
7c07814 2026-03-21T11:43:09-05:00 feat: achieve 96.5% test coverage, refactor print_notes for testability
2ce388a 2026-03-20T21:24:06-05:00 Added Makefile.
0ce9990 2026-03-20T21:23:58-05:00 Updated index.
3021dbd 2026-03-20T20:31:20-05:00 feat: add figured_bass module, fix serde compat, rename crate to mt-rs
d5add36 2026-03-20T19:54:19-05:00 feat: add counterpoint module with first-species rule checking
8ebcf25 2026-03-20T19:51:47-05:00 feat: add set_class module with PitchClassSet, Forte numbers, interval vectors
801c736 2026-03-20T19:49:55-05:00 feat: add neo_riemannian module with P/R/L transformations
3534692 2026-03-20T19:44:01-05:00 docs: add Tier 3 advanced music theory design spec
a2f3b2f 2026-03-20T19:29:31-05:00 feat: add analysis::secondary_dominant() for V/x chord detection
87956df 2026-03-20T19:01:53-05:00 feat: add voice_leading module with minimal_movement()
b82bf48 2026-03-20T19:00:05-05:00 feat: add harmony::pivot_chords() for modulation analysis
cef872b 2026-03-20T18:58:47-05:00 feat: add harmony::compatible_scales() for chord-scale compatibility
61c0b53 2026-03-20T18:57:49-05:00 feat: add harmony::common_tones() for pitch-class intersection
da8538c 2026-03-20T18:56:21-05:00 feat: add compound interval support (semitones 13-24)
32bac8c 2026-03-20T17:52:09-05:00 Updated docs.
5d3e820 2026-03-20T17:49:56-05:00 docs: add Tier 2 music theory enhancements design spec
db3dc69 2026-03-20T17:43:06-05:00 fix: descending melodic minor, suspended 7ths, chord type cleanup
78e1e9e 2026-03-20T17:39:56-05:00 fix: correct dominant/augmented 7th spelling with letter-based chord tones
db50170 2026-03-20T17:16:13-05:00 Updated index.
1d4b936 2026-03-20T17:13:10-05:00 feat: add Pitch::transpose_up() and transpose_down()
bee9991 2026-03-20T17:01:44-05:00 feat: add serde feature flag for JSON serialization of all public types
4e7fe4d 2026-03-20T16:26:18-05:00 feat: add analysis module with Roman numeral labeling
7839cd3 2026-03-20T16:24:13-05:00 feat: add harmony module with diatonic chord generation
263d1bc 2026-03-20T16:21:38-05:00 feat: add Chord::identify() with inversion detection
1982c1f 2026-03-20T16:18:28-05:00 feat: add Scale::identify() to find scales from a set of pitches
42ece45 2026-03-20T16:16:44-05:00 feat: add letter-aware Interval::between() for correct interval identification
3276314 2026-03-20T16:14:55-05:00 feat: add Pitch::is_enharmonic_to() and NoteLetter::distance_to()
8f457fd 2026-03-20T15:53:19-05:00 fix critical music theory correctness bugs (MCP-verified audit)
352a2b9 2026-03-20T13:39:53-05:00 remove MIDI module, full code quality refactor
548d187 2026-03-20T12:45:51-05:00 Added AI prompts.
c89d49a 2026-03-20T11:57:04-05:00 remove WASM web playground and legacy CI
20c9f2a 2026-01-14T20:35:46+03:00 Merge pull request #46 from ozankasikci/feature/midi-playback
```

## Workflow and authority

Historical contributor models/settings and independent verification are unknown except where originals state them. Do not backdate the current Autonomous Mode arrangement. Current migration: Operator-authorized canonical planning reconstruction; CDC authors planning, root chat independently checks preservation and owns Git/source cleanup. Source bytes are archived once per input because the Operator intends removal from source; no originals are removed by this script.

## Version history

- 2026-12-08 v1.0 — Evidence-derived migration; historical scope and acceptance unknowns preserved.
