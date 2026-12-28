---
project: project10-harmonics
version: '1.10'
status: closed
depends-on: ["project09-dyad-space-and-remaining-maths", "music-comp/discrete-maths project04-acoustics, by paired increment"]
blocks: []
related: ["project08-discrete-maths-migration", "music-comp/discrete-maths project03-groups-fibres"]
---

# Project10 · Acoustics and the harmonic series

[Acceptance ledger](ledger.md) · Paired with `~/lab/music-comp/discrete-maths/.worktrees/planning/project04-acoustics/project-plan.md` · [Cross-project handoff](#coordination-and-release-boundaries)

Play A2 at 110 Hz. Its seventh harmonic sounds at 770 Hz. On an equally tempered keyboard, G5 is 783.990872 Hz. A player matching that harmonic would lower the written G by about **31.17 cents**. Give the player a readable table and the composer enough structured data to reconstruct both pitches.

## Outcome and scope

Ship a public `music-comp-mt` acoustics API and `mt harmonics` in `music-comp-mt-cli`. Model the ideal harmonic series. Given a frequency, the physical series is fixed. Choosing a temperament or reference pitch changes the comparison. Given a written note, the tuning also determines the starting frequency. Preserve both cases throughout the API.

Target `crates/mt/src/acoustics/` for the musical model, `crates/mt/src/note/` for shared registered names and `crates/mt-cli/src/cli/` for the command. Preserve the [Project09](../project09-dyad-space-and-remaining-maths/project-plan.md) API. Project04 owns all reusable arithmetic. Here we define the musical meaning of its inputs and results. Keep model validation in the library, command parsing and rendering in the CLI. Use typed errors and checked constructors, Rust 2021 and the current 1.91.0 floor. Preserve the default library build and independent `serde` and `midi` features. Keep JSON support feature-gated in the library. Enable the MIDI support required by the shipped CLI explicitly.

The initial named temperament is 12-EDO. Historical temperaments, arbitrary tuning-file imports, waveform synthesis, amplitudes, inharmonic instrument models, pitch-bend messages and a survey of the 228 OTH sets remain future decisions. A tuning extension must fit without changing partial numbering or the physical series.

## Paired delivery order

| Pair | discrete-maths supplies | mt-rs adopts | Prerequisites and handoff |
|---|---|---|---|
| 01 · The sounding series | **D1** · Checked integer multiples and exact ratios reduced into one period. | **M1** · A library user can request the ordered series from a frequency, with partial numbers and exact octave-reduced ratios. | D1 has no transport dependency. M1 takes the reviewed D1 crate and tests 110 Hz through partial 16. |
| 02 · Find the nearest note | **D2** · Signed logarithmic intervals, equal divisions and nearest registered degree. | **M2** · Named or Hz input, reference pitch, 12-EDO comparison and conditional MIDI through the library and `mt harmonics`. Table, Markdown and JSON v1. | D2 uses the validated quantities of D1. M2 needs M1 and the D2 package. This is the first complete CLI. |
| 03 · Check the temperament boundary | **D3** · Nearest member of an explicitly spaced repeating collection, with period carry. | **M3** · Use the comparison interface for a caller-supplied periodic table in a Rust example and test fixture. Verify the 12-EDO CLI and a pure fifth stack through the same pipeline. | D3 uses D2. M3 needs M2 and D3. Only 12-EDO ships as a named temperament here. |

D and M identify the provider and consumer in these two plans. Work in pairs. After reviewing Dn, hand its **unpacked crate** to Mn immediately. Close the pair on one tested combination before advancing to the next. A provider change that affects an adopted result reopens its consumers for replay. No dependency from the maths crate back to mt-rs.

**Acceptance boundary.** Project04 is a standing acoustics project. D1–D3 describe the initial harmonic-series work. After independent D3 package review, M3 can adopt that pin and finish musical testing. Close M3 on the paired evidence. Record an independently verified **harmonics checkpoint** at D3 close in its report, the Project04 ledger and version history. Only the Project10 project gate waits for this checkpoint. Include the exact provider revision and the range of evidence covered. Project10 can then seek its own acceptance. Keep Project04 open for later capabilities. There is no dependency on a future Project04 close.

## User-facing design

### M1 · A series has a fundamental

Use the [acoustics definition of harmonics](https://asastandards.org/terms/harmonic-2/) and [the first-partial convention](https://jontalle.web.engr.illinois.edu/Public/BOOKS/KinslerFreyCoopSanders.00.pdf#page=69). In this ideal series the fundamental is **partial 1**. Partial 2 is the first overtone. With `--max-partial N` return exactly N items, including the fundamental. Default 16 spans four octaves. One is valid. Reject zero, invalid numeric input, unrepresentable products and requests beyond the documented resource bound. Set and justify that bound before implementing allocation or CLI output.

Offer a checked frequency-based API first. Each harmonic retains its integer index, actual frequency and the exact reduced ratio from D1. Consumers must be able to use it without a temperament, MIDI or serialization. Use a positive finite frequency, including off-grid values, without rounding it to a keyboard note.

### M2 · Notes, comparison and output

Proposed commands, to become runnable examples in the source README and help tests:

```text
mt harmonics C2
mt harmonics A2 --max-partial 7 --format json
mt harmonics --frequency 256 --max-partial 1 --format md
mt harmonics A4 --reference-pitch 415 --temperament 12-edo --with-midi
```

Require exactly one registered written note or `--frequency HZ`. Reject missing or conflicting inputs, octave-free names, trailing junk, unknown temperaments, nonpositive or non-finite frequencies and reference values. Treat `--reference-pitch` as the frequency in Hz of A4, default 440. Explicitly supplying the defaults yields the same behaviour as omitting them. Preserve the original written spelling in input metadata. Resolve accidentals across octave boundaries and use signed octave arithmetic even outside MIDI. A raw Hz input is never retuned when the reference changes.

For each physical frequency, ask D2 for the nearest registered degree in log space. Multiply the signed log₂ residual by 1,200 for cents. Positive means the harmonic is sharp relative to the comparison note. Keep the original frequency, the chosen note’s own frequency and the difference. Resolve exact ties toward the lower frequency. Use the library’s spelling facilities consistently and pin enharmonic examples during M2. The current `Pitch::from_u8` uses sharps. Retain that convention for MIDI labels and document how comparison-note spellings are chosen.

**MIDI policy.** Include MIDI automatically when both 12-EDO and A4 = 440 Hz are effective. Else include it only with `--with-midi`. Independently project the physical frequency onto conventional 12-EDO at 440 Hz with C4 = 60. The [MIDI Association’s tuning table](https://midi.org/microtuning-and-alternative-intonation-systems) illustrates the importance of specifying the octave convention. Round to the nearest unbounded degree before checking the range 0–127. Keep out-of-range harmonics with `midi: null` and an em dash in the column. When disabled, omit the key and column. Keep the MIDI residual distinct from the selected tuning’s residual.

**Existing code to reuse.** Inspect [note and MIDI conversion](https://github.com/music-comp/mt-rs/blob/99dfc2d3467dce4cdadc79dd3065912e9bc434d5/crates/mt/src/note/mod.rs), `Pitch::from_u8` and [registered names in identify](https://github.com/music-comp/mt-rs/blob/99dfc2d3467dce4cdadc79dd3065912e9bc434d5/crates/mt-cli/src/cli/identify.rs#L126-L133). Extract the shared MIDI-to-name formatter into the library. Reuse existing checked number conversion and pitch spelling. Factor out the signed registered coordinate before the MIDI range check where needed. `Note::midi_pitch` is gated, `Note.octave` is unsigned and `Note` display currently omits the octave. Avoid changing those existing behaviours. Test all 128 round trips including C−1 and preserve existing `mt oth identify` output.

### JSON v1 and the table

Use `--format table` by default, plus `md` and `json`. Follow the [existing structured output](https://github.com/music-comp/mt-rs/blob/99dfc2d3467dce4cdadc79dd3065912e9bc434d5/crates/mt-cli/src/cli.rs#L158-L181) and use Serde. Render every format from one ordered result. Keep stdout exclusively for successful output, errors on stderr with a nonzero exit. Validate before emitting rows. Never silently truncate a series.

This complete one-row example for `mt harmonics A2 --max-partial 1 --format json` fixes the nesting and units. Integer-valued ratios stay exact. JSON preserves round-trippable floating values.

```json
{
  "metadata": {
    "schema_version": 1,
    "fundamental": { "name": "A", "octave": 2, "frequency_hz": 110.0 },
    "tuning": {
      "reference_note": "A4",
      "reference_frequency_hz": 440.0,
      "temperament": "12-edo"
    },
    "max_partial": 1,
    "midi_included": true
  },
  "series": [
    {
      "partial": 1,
      "frequency_hz": 110.0,
      "reduced_ratio": { "numerator": 1, "denominator": 1 },
      "note": { "name": "A", "octave": 2, "frequency_hz": 110.0 },
      "midi": { "number": 45, "name": "A2", "deviation_cents": 0.0 },
      "deviation_cents": 0.0
    }
  ]
}
```

For raw Hz, omit the fundamental’s name and octave. Each row still includes the nearest comparison note and signed octave. A present MIDI object always contains its own deviation so its meaning survives an alternate reference. When the MIDI projection agrees with the selected tuning, both deviations agree. No separate overtone counter.

The table and Markdown share these columns. This is the expected content of `mt harmonics A2 --max-partial 3`. The Note column shows the selected pitch name and MIDI shows the registered name only. Display Hz to three decimals and cents to two, with an explicit sign for nonzero deviations. Normalise display negative zero. No MIDI numbers, ratios, comparison Hz or secondary cents in the table.

```text
Partial  Frequency (Hz)  Note  MIDI  Cents
      1         110.000  A     A2     0.00
      2         220.000  A     A3     0.00
      3         330.000  E     E4    +1.96
```

### M3 · Extensibility and the musical demonstration

Keep physical partials independent of the comparison operation. Exercise D3 with an explicitly spaced collection [1, 3/2] repeating at 2, anchored at 100 Hz. Supply degree labels from the caller. At 180 Hz choose the next period’s 200 Hz and at 76 Hz the previous period’s 75 Hz. Run an explicit equal-division table against D2 as a second check. Keep the public named CLI surface at 12-EDO.

Show how to take partials 1, 3, 9 and 27 of C3 and lower them by 0, 1, 2 and 3 octaves. Their ratios to C3 are 1, 3/2, 9/4 and 27/8. The audible result is a stack of three pure fifths. The last A is approximately 441.493141 Hz at A4 = 440 tuning. Keep these chosen octave shifts distinct from reduction into one octave. Include a runnable Rust example, with its derivation and interpretation, and show why merely rounding to MIDI would hide the result.

## Final acceptance

Project10 is a finite delivery. Its dependency is the **D1–D3 harmonics checkpoint**, never the closure of Project04. Record that checkpoint with its provider pin, reconcile scope and obtain Duncan’s explicit Project10 acceptance. The [project ledger](ledger.md) owns the final replay on the same unpacked provider and consumer candidates. Test standard builds and each feature combination independently, the installed CLI, both compilers, doctests, README, warnings, malformed input, existing behaviour and all output formats. Use a Rust client that reads actual JSON and compares it with independently computed examples. Compare exact fields exactly. For ordinary numerical examples use `1e-12` relative frequency tolerance and `1e-8` cents absolute against unrounded reference calculations. Test displayed precision separately.

## Coordination and release boundaries

**For the Project03 coordinator.** Acoustics needs no edits to groups, traversal, fibres, graphs or transport. Project03 keeps `release/0.2.x` and its scheduled work. At planning snapshot `d875995`, Arc05 on integral cycles and holonomy has opened after Arc04 at `9bcd2ff`. The published provider baseline is `1f81cad` (0.1.0), used by mt-rs `99dfc2d` (0.8.0). The active branch still declares 0.1.0 too. A version string alone cannot identify a candidate.

- Recheck the two live roadmaps, worktrees, source tips and declared versions at kickoff. Agree dedicated source worktrees and integration bases with Duncan and the Project03 coordinator before implementation. Prefer an isolated acoustics branch from an agreed stable base while Project03 is active. Leave existing release lines untouched. No new version or release line has been assigned.
- Coordinate edits to `src/lib.rs`, README, manifests, lockfiles, CI and planning indexes. Compare against the latest accepted Project03 baseline before combining. Run both sets of regressions on the combined revision. Escalate a shared API, dependency floor, release-order or branch collision before integrating. Neither project can silently adopt the other's unreviewed tip.
- Record the provider commit, tree, crate version and archive digest, consumer commit and tree, toolchains, dependency resolution and results together in the owning arc records. Reference that same pair in the sibling close. Send failures back to the owner with the smallest reproducible Rust case. Record changes to this agreement in **both** project histories.
- Build the packaged provider in isolation. In a disposable consumer copy use a version-compatible Cargo override to that unpacked archive, regenerating only the disposable lockfile as required. Check `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths` for the actual path and a single provider. Fail a rehearsal that silently selects the published crate. Use no personal Cargo overrides or local paths in shipped manifests.
- Local acceptance can use that verified pair. Keep an unreleased consumer off shared release branches until its dependency can resolve in clean CI or an explicit candidate CI arrangement is agreed. If releasing, publish and verify the maths crate first. Resolve its registry version and checksum without overrides, rerun the consumer checks, then release the library before the CLI. Verify clean registry installs separately. Local results do not establish hosted CI or publication.

## Authority and evidence

[Arc03](arc03-comparison-and-pure-fifths/closing-report.md) is on GitHub. The [project review](closing-report.md) and [independent verification](cdc-verification.md) are complete. Duncan [formally accepted Project10](closing-report.md#ma13) on 28 December 2026. All 13 criteria are complete. Project04 remains open.

Use the confirmed `planning` branch at `.worktrees/planning/project10-harmonics/`, sibling ledgers, dated histories and the owning slice’s `artifacts/`. Open detailed plans and prompts when their arc starts. Require `closing-report.md` and attributed `cdc-verification.md` with independent reproduction. At arc and project close, use a fresh reviewer or Duncan for composition and reconcile every finding. Include `cdc-retrospective.md` at each scale if Autonomous Mode is selected. Bring material contract changes back to Duncan. Keep all custom tests, generators and verification tools in Rust.

## Project acceptance run · 28 December 2026

Duncan commissioned the final Project10 review in Autonomous Mode using the same OpenAI Codex team. The coordinating chat owns integration, approval of the evidence and the planning records. A fresh GPT-6.1 Sol High reviewer directs the technical review, independently reproduces MA01–12, reconciles the three arcs and DA10, and supplies the verification and retrospective. GPT-6 Luna High exercises the public interfaces as a composer and handles any assigned corrections. Each contributor uses a separate scratch directory. Only the coordinator may change canonical records. All custom executable checks are Rust. A product issue requires a recorded assignment, independent review and a fresh replay of the affected gates.

Use `feature/acoustics` at `7b48ba9fde71018741b0deab995296160a6f10f1` and `feature/harmonics` at `6f99e5e01ee041ab087848878579f2e09ae17cd0`. GitHub planning baselines are `8712b93` and `7205cb0`. The Project04 DA10 record is `cf10a51`. Check the public library, packaged examples and installed command on one selected stable provider extraction with both Rust toolchains. Compare the original scope to the current ledger and record limitations. Retain this work locally in `.worktrees/planning/project10-harmonics`.

The technical review ended with a recommendation to Duncan. He then accepted Project10 and authorised the planning closeout and push. Integration and release remain separate.

Duncan authorised local review while the hosted Mac job waited for a runner. All ten local Mac suites passed. The fourth hosted Mac attempt passed on both architectures, completing all eight hosted jobs across the two repositories.

## Version History

- **1.0 · 27 December 2026** — Plan the harmonic-series library and CLI with the three Project04 handoffs. Planning baseline `cb57e2a`. Duncan selected `project10-harmonics`. Source branches and release numbers remain undecided.
- **1.1 · 27 December 2026** — Open Arc01 in the paired local run. Preserve the Project03 branch and use an isolated Cargo override for unpublished package checks.
- **1.2 · 27 December 2026** — Confirm feature/acoustics from 0.1.0 and feature/harmonics from 0.8.0. Keep Project03 isolated.
- **1.3 · 27 December 2026** — Close the first pair locally at `e4bae9d`. Carry this evidence into the eventual harmonics checkpoint.

- **1.4 · 28 December 2026** — Open the paired Arc02s after the hosted Arc01 checks. Correct MA02 to 103.75 Hz at A2 when A4 is 415 Hz. Preserve the 207.5 Hz A3 witness.
- **1.5 · 28 December 2026** — Close Arc02 at `04e9fb7` after independent paired verification. Carry its evidence forward to the harmonics checkpoint.
- **1.6 · 28 December 2026** — Open the paired Arc03s with the approved hosted Mac capacity exception. Close the consumer arc before recording the independently reproduced D3 harmonics checkpoint.
- **1.7 · 28 December 2026** — Close Arc03 on D3 `7b48ba9` and M3 `6f99e5e`. Project10 awaits the separate project gate and Duncan’s acceptance.
- **1.8 · 28 December 2026** — Open the independent final review on the pushed Arc03 pair with the approved Mac capacity exception. Preserve Duncan’s decision for MA13.
- **1.9 · 28 December 2026** — Record MA01–12 after independent reproduction. Submit the [recommendation](closing-report.md) for Duncan’s decision under MA13.
- **1.10 · 28 December 2026** — Close Project10 after Duncan’s formal acceptance. Record MA13 as done on the reviewed D3 and M3 commits.
