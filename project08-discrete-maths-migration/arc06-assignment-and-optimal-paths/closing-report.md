# Project08 · Arc06 · Assignment and optimal paths · Closing report

[Plan](arc-plan.md) · [Ledger](ledger.md) · [Adoption](slice01-optimisation-adoption/closing-report.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Local acceptance

Both libraries now share the same rules for minimum absolute movement and ranking complete paths. In mt-rs a chord has a register, spelling and musical eligibility. In discrete-maths the corresponding inputs are ordered coordinates and weighted choices. The distinction matters when notes sound alike, or when different progressions tie.

| Repository | Entry | Integrated | Installed child records on planning |
|---|---|---|---|
| discrete-maths | `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` | `62ab685055a23771f5e443b04b2fdffa5b18e513` | `7ce574570f91d2ad047554e3cafff17de27a866d` |
| mt-rs | `24226d8cda266404ed5bc38cf1ba947bc31a769c` | `201904aa3839ca167e4ec9439985611cf7d9b29a` | `7a2ea5779e47504bbf5f24ec307c042fb0a2194f` |

I verified the installed slices and matched their source, package, ledger and replay evidence. CDC reviewed the combined result separately. CC's work and the independent verdicts are recorded in the children. Local and remote mt-rs main still agreed on 0.7.3 at `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef` at the integration check. Both published release branches remained at the entry commits.

| Criterion | Integrated evidence |
|---|---|
| A01 | Signed rank assignment preserves spelling and input order. Ascending voices let the four-note adapter use positional distance. Compare 4,369 note pairs and all 24 assignments on 26,244 chord pairs. |
| A02 | The bounded provider ranks equal totals by candidate positions read backwards, preserving repeated positions. Independent Cartesian products, overflow precedence and consumer ties passed. Petgraph supplies directed weighted incidences. |
| A03 | Musical validation, typed errors, wire caches and examples stay local. Replayed 108 melody cases and 228 paths and checked greedy and globally ranked examples separately. |
| A04 | [Owner decisions](slice01-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) · [File map](slice01-optimisation-adoption/artifacts/files.md). All 65 inherited paths, 153 project entry paths and 161 current Rust paths accounted for. Historical timing still needs a scope decision. |
| A05 | [Delivery](slice01-optimisation-adoption/closing-report.md#delivery-checks). Stable and 1.91.0 matrices and staged packages passed. Matched all 2,101,092 ordered graph paths, 49 Four Returns rows, 52 attacks and MIDI bytes. Ordinary registry resolution remains blocked. |

## What to listen for

The fifths C3 G3 D4 A4 return as B2 F♯3 C♯4 G♯4. Total motion through the intermediate chords is 14 semitones. The four voices finish only one semitone each below their starting notes.

[Listen to the nine chords](slice01-optimisation-adoption/artifacts/return.mid) · [Follow the voices](slice01-optimisation-adoption/closing-report.md#a-listening-check) · [Repeat the comparison](slice01-optimisation-adoption/artifacts/replay.sh)

## Record clarification

The original CC proposal attached some delivery evidence to Project08 S04. The paired child retrospective described that label as already corrected. The proposal remains verbatim for attribution. Read Project08 S04 as ownership and history, and S05 as independent delivery, following the issued ledger and CDC verification. Project01 has a different row order.

## Remaining decisions

Close P06 locally. The [full paired fixes pass](../backlog.md) is first before new features. Review remaining guide targets, the ridge counterexample, coverage and cache reproducibility, and the historical timing question there. Keep public API decisions with Duncan. The six arc verdicts supply evidence for project review. Cross-arc accounting, independent system verification, final acceptance, hosted CI for these new commits and registry delivery remain open. No remote update or publication in Arc06.
