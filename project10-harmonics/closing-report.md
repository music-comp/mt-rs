# Project10 · Harmonic series acceptance

28 December 2026 · [Plan](project-plan.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

**Accepted and closed on 28 December 2026.** Duncan formally accepted the harmonic series library and `mt harmonics` after independent verification of MA01–12. [MA13](#ma13) records his decision. Project04 remains open. Integration and publication are separate decisions.

## What a composer can hear

Consider the seventh harmonic of A2. At A440 it is 770 Hz. At A415 the same written A2 has a 103.75 Hz fundamental and its seventh harmonic becomes 726.25 Hz. Both are approximately 31.17 cents below their respective G5s. A fixed audio frequency behaves differently. With `--frequency 110` the seventh harmonic stays at 770 Hz. The closest key and the signed deviation now depend on which reference the player uses.

```text
mt harmonics A2 --max-partial 7
mt harmonics A2 --reference-pitch 415 --max-partial 7 --with-midi
mt harmonics --frequency 110 --reference-pitch 415 --max-partial 7 --with-midi
```

| Input | A4 reference | Seventh partial | Selected comparison | Conventional MIDI |
|---|---:|---:|---|---|
| A2 or 110 Hz | 440 Hz | 770.00 Hz | G5 −31.17 cents | G5 |
| A2 | 415 Hz | 726.25 Hz | G5 −31.17 cents | F♯5 |
| 110 Hz | 415 Hz | 770.00 Hz | G♯5 −29.90 cents | G5 |

The last row shows why both deviations matter. The 770 Hz sound is also 31.17 cents below conventional MIDI G5. These are two correct descriptions of the same physical sound. Run the [composer’s check](arc02-harmonics-command/slice02-harmonics-command/artifacts/src/bin/composer-check.rs) against the installed command to verify 35 rows.

## What the three arcs delivered

1. [The sounding series](arc01-frequency-series/closing-report.md) supplies the checked physical model, including exact ratios, independent of note names. The first acceptance distinguished two compiler versions explicitly after a duplicate toolchain run.
2. [The harmonics command](arc02-harmonics-command/closing-report.md) adds note and frequency input, the independent MIDI reference and three renderers. The amended A415 example places 103.75 Hz at A2 and 207.5 Hz at A3. A later portability fix scoped a test-only import to Unix. The feature CI Mac job exercises both architectures.
3. [Comparison and pure fifths](arc03-comparison-and-pure-fifths/closing-report.md) adds labelled periodic comparison in Rust. Its two examples separate the chosen octave from a reduced ratio. The third pair supplied the Project04 checkpoint. All three arcs delivered the planned capabilities. Additional named temperaments, audio synthesis, pitch bend, tuning file import and integration with parallel transport work remain outside this scope.

## Candidates and environment

| Component | Branch | Commit | Tree |
|---|---|---|---|
| discrete-maths 0.1.0 | `feature/acoustics` | `7b48ba9fde71018741b0deab995296160a6f10f1` | `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82` |
| mt-rs library and CLI 0.8.0 | `feature/harmonics` | `6f99e5e01ee041ab087848878579f2e09ae17cd0` | `db471c38cff9c280f919f2366dcbd54899899601` |

The governing checkpoint is discrete-maths planning `cf10a51`, `project04-acoustics/arc03-explicit-periodic-grids/closing-report.md`, DA01–10. Both compilers used one newly unpacked stable provider. Its SHA-256 is `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff`. The [Arc03 identities](arc03-comparison-and-pure-fifths/closing-report.md#revisions-and-archive-identities) identify all six archive builds. The fresh review checked those hashes against the actual builds.

[Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52359313804) passed both jobs. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52359413435) passed all six jobs. GitHub cancelled the first three Mac attempts without allocating a runner. Retrying only that job on the same commit completed both architectures on attempt four. No product or workflow change was needed. GitHub planning heads were `8712b93` and `7205cb0` at handoff. Concurrent Project05 work advanced discrete-maths planning through `16a975f` without changing Project04. Duncan explicitly permitted the technical review to proceed during the GitHub Mac queue. Local Mac tests used the exact GitHub provider pin in the feature CI configuration. Both Apple Silicon and Intel passed 1,156 workspace executions plus 1,053 default, 1,059 MIDI, 1,076 serde and 1,082 combined library executions apiece. The first local Intel compiler lacked that target. Selecting the existing cross-target installation of Rust 1.101.0 resolved the environment issue without a source edit.

## Final checks

The review combined Sol’s independent package runs, Luna’s independent development-guide rehearsal, and coordinator checks against the same newly installed packages. The [joint reproduction instructions](arc03-comparison-and-pure-fifths/artifacts/README.md) and [command checks](arc02-harmonics-command/slice02-harmonics-command/artifacts/README.md) preserve the executable witnesses. Exact fields compare exactly. Ordinary unrounded frequencies use 10⁻¹² relative tolerance, residuals use 10⁻⁸ cents absolute, and examples use displayed precision.

### MA01

Partial 1 is the fundamental. Checks cover counts 1, 3 and the default 16, including 110 × 16 = 1,760 Hz and ratios 1/1, 3/2, 7/4 and 1/1 at partials 1, 3, 7 and 16. The independent command and model clients also exercised 65,536 rows. The base series is usable without optional features.

### MA02

Named and raw 110 Hz inputs agree in sound at A440. Their input metadata distinguishes them. Checks at 415, 432 and 440 include alternate spellings, signed octave, accidentals crossing octave boundaries and an unchanging raw fundamental.

### MA03

The [command probe](arc02-harmonics-command/slice02-harmonics-command/artifacts/check-cli.rs) checks 12,288 rows per compiler. The third harmonic of 110 Hz is 330 Hz, +1.955001 cents from E4. The seventh is 770 Hz, −31.174094 cents from G5. A raw 256 Hz fundamental lands −37.631656 cents from C4.

### MA04

With A4 set to 415 Hz the selected A4 deviation is zero. Forced conventional MIDI gives number 68, G♯4, −1.270625 cents. Automatic MIDI follows the effective 440 Hz default. An explicit 440 behaves identically.

### MA05

Round trips cover 0 through 127 with C−1, C4, A4 and G9 at the expected positions. Nearest positions outside the range preserve the sound and return unavailable MIDI. Identification and harmonic analysis share registered spelling.

### MA06

The [installed-model comparison](arc03-comparison-and-pure-fifths/artifacts/m-check.rs) checks schema v1, row order and numbers, metadata, ratios and the two deviation fields. Disabled MIDI omits the key. An out-of-range enabled projection is null. Available notes include number, registered name and cents.

### MA07

Table and Markdown fixtures cover C2 through partial 16 and A2 through partial 3. They check zero display, rounding, omission of the MIDI column, the unavailable marker and the signed offsets of the 11th and 13th partials of C2. MIDI numbers remain in structured output.

### MA08

The library and CLI reject inconsistent roots, malformed names, unsupported options, invalid quantities, count limits and overflow. The command validates before emitting rows. The [nonblocking socket test](arc02-harmonics-command/slice02-harmonics-command/artifacts/full.rs) forced an actual write failure in each format. The suite distinguishes output errors from normal broken-pipe handling.

### MA09

The same physical series survives a change of comparison. A 100 Hz anchor and octave table [1, 3/2] give 76 → 75 in period −1 and 180 → 200 in period +1. Tests include caller label ownership, mismatch errors, exact lower ties, malformed tables and agreement with equal spacing away from ties.

### MA10

The [packaged example](arc03-comparison-and-pure-fifths/slice01-comparison/artifacts/pure_fifths.txt) lowers partials 1, 3, 9 and 27 by 0, 1, 2 and 3 octaves. The three successive 3/2 ratios give C3–G3–D4–A4 with cumulative offsets 0, +1.955, +3.910 and +5.865 cents. The last A is 441.493141 Hz. The reduced 27/16 gives A3. The rising stack needs 27/8. A bare MIDI number hides that tuning difference.

### MA11

Stable 1.101.0 and Rust 1.91.0 each passed the 211 provider and 2,676 consumer test executions of the package runs, including locked debug and release, README and documentation checks. Formatting, Clippy and docs passed with warnings denied where applicable. Each extra five-configuration run passed 5,323 executions covering defaults, no defaults, MIDI, serde and both. These counts include repetitions across profiles and features.

The [legacy checks](arc02-harmonics-command/slice02-harmonics-command/artifacts/legacy-check.rs) compared ten command results to released 0.8.0, including scales, chords, OTH identification, export and graph output. The [49-case comparison](arc03-comparison-and-pure-fifths/slice01-comparison/artifacts/cli-parity.rs) matched Arc02 on stdout, stderr and exit status. Workspace line coverage reached 96.71% against the repository’s 90% gate. The periodic wrapper alone measured 75.51%. The [error-context check](arc03-comparison-and-pure-fifths/slice01-comparison/artifacts/error-context.rs) covers separate error display and source behaviour outside that percentage.

### MA12

Fresh external clients and the installed command exercised the extracted packages on both compilers. Cargo metadata and dependency trees selected one stable D3 path. The [audit](arc03-comparison-and-pure-fifths/artifacts/audit.rs) checks manifest originals, source files, README, VCS and package identity. The historical audit in Project04 Arc03 verified the six earlier stable digests and the corresponding saved dependency graphs. These old records provide provenance. Current behaviour was exercised again.

Consumer packaging used the isolated development override and disposable lockfile, followed by builds from the extracted packages. Versions are unchanged. Fresh registry installs still require publication of a compatible provider and verification without an override before any consumer release.

### MA13

The independent review reconciled the project definition, all three arc closes and the DA10 checkpoint. No technical item was silently deferred. Duncan formally accepted Project10 on 28 December 2026 after reviewing the technical recommendation at mt-rs planning `e2f7c8a`. This closes MA13 on discrete-maths `7b48ba9` and mt-rs `6f99e5e`. All 13 project criteria and all three arcs are complete. The independent verification and retrospective retain their original review dates and scope.
