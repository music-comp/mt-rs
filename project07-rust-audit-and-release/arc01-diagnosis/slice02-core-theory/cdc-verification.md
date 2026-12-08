# Independent core diagnosis verification

Reviewer: root coordination context, separate from CDC audit author `/root/cdc`. Date: 2026-12-08. Source: clean `release/0.7.x` at `30e9aaf14a8663bb00b085672ca579e27daad944`, code-equivalent to retained `12dc43f`.

Verdict: accepted for this bounded diagnosis increment after the corrections below. No source repair, remaining audit pass, or release is accepted by this verdict.

## Four-row reconciliation

| Row | Disposition | Independent review |
| --- | --- | --- |
| S01 | done | Core source/test paths reconcile to the complete pinned 162-input map; source extents and remaining pass boundaries inspected. CDC's full reading is attributed rather than represented as root rereading every line. |
| S02 | done | Inspected owning interval, pitch, note, chord, scale and movement code. Confirmed numeric domains, parser offset mismatch, extension precedence and constructor/data-ingestion boundaries. Core Chord serde and MIDI conversion corrections are included in the report and close. |
| S03 | done | Independently ran the core and analysis consumers in debug/release, inspected the absolute-pitch subtraction oracle, and reproduced the 90/300 descent failures, parse and numeric cases, and valid-MIDI total 432 versus 255. Also independently reproduced serialized inversion 255 causing `notes()` to panic and actual MIDI-feature C10 conversion clipping to 127. Exact inputs and outputs are retained in the existing root-independent-review artifact group. |
| S04 | done | Four opening rows and close walk reconcile. Closing report, stated limits, actual retrospective and parent pass boundaries inspected. RUST-005 through RUST-007 plus the core extension of RUST-003 remain assigned for remediation. No silent deferral or source mutation. |

## Corrections preserved before acceptance

The first proposed close omitted a demonstrated core ingestion case: a valid C-major triad serialized with inversion changed to 255 deserializes successfully and then panics on unchecked rotation. Root inspected `Chord::with_inversion` and `Chord::notes`; CDC added the case to RUST-003 and reconciled S02/S03.

The proposed clean assertion that `Note::midi_pitch` returned `None` was false. Root inspected pinned `note/mod.rs:37–40`: the function returns `u8`, computes in `u16`, and silently applies `min(127)`. A separate actual-MIDI-feature probe confirms C9 returns 120 while C10, C11 and C127 return 127. CDC acknowledged cross-contract recollection, reread the owning implementation, corrected the close and RUST-007, and checked the other clean assertions against their actual source. The earlier unsupported assertion is not retained as a passing check.

## Evidence and bubble-up

The shared first-slice artifact home is the recorded audit-arc convention. Independently generated evidence is in `../slice01-oth-representation/artifacts/root-independent-review/`: core/analysis profile logs, core serde probe, MIDI boundary probe and the observation record. Source and accepted method inputs have not changed, so previously reproduced arithmetic/parser evidence remains applicable with its original attribution. The extra serde and MIDI observations remain distinct.

This increment supplies the core diagnosis promised by the arc. It reveals composed API failures that existing isolated tests missed, including a validation-record error caught by review. Remediation must use checked numeric/conversion paths, correct parser coordinate systems, complete data-boundary tests and independent musical expected values. It must preserve intended spelling and accepted representational scope. Geometry, remaining analysis, CLI/package synthesis, audit composition and project acceptance remain separately gated.
