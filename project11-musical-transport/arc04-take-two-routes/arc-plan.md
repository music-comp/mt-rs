---
arc: arc04-take-two-routes
version: '1.1'
status: closed
---

# Arc04 · Take two routes

28 December 2026 · [Project](../project-plan.md) · [Ledger](ledger.md)

## Musical question

From C3 G3 D4 A4, play the two six-edge routes to the midpoint of *Four Returns*. Why does one quartet arrive on C3 A♭3 F4 B4 and the other on B2 F3 C4 A♭4? Give the players a way to turn the second arrival into the first, keeping the exact register.

## Delivery

One [end-to-end slice](slice01-harmonic-connection/slice-plan.md) supplies `HarmonicConnection`, checked musical routes, common-tone and fixed-index transport, inspectable traces, destination comparisons, documented errors, tests, an executable example and README usage. Exercise all 600 undirected edges both ways above every one of Arc03’s eight selected states per chord. Signed octave carry belongs to the source rank and must reverse at the destination rank. Keep fixed-index playback conditional on an explicit policy. Include intermediate bounds and four laps as register checks.

Use the existing `BaseSpace` graph and `VoicingSpace`, the staged provider’s finite transport and DM-08. Keep general graph and lift machinery in discrete-maths. A fresh mt-only client must reproduce the journey through the previous arcs using the unpacked library. Check both compilers and legacy clients. Cover MT11-07–09 and support MT11-14–16. Leave return groups, tree frames, route search, CLI changes and the final *Borrowed Step* score to their respective decisions or later arcs.

## Authority

Duncan authorised Autonomous Mode through local Arc04 closure. The coordinating chat owns arc planning, first assignment, integration, Git and canonical records. CDC GPT-6.1 Sol High plans and independently verifies the slice. CC GPT-6 Luna High implements in an isolated export. A fresh GPT-6.1 Sol High reviewer checks the assembled arc and reconciles child records. Use collaboration-framework, rust-guidelines and the Rust-only instructions in both worktrees. Return scope, dependency, musical-contract or release decisions and five unsuccessful iterations to Duncan.

GitHub planning verified at `70b4c86302935448503e28f9f9945a3675ab2f73`. Local `uat/discrete-maths-0.2.0` starts at `d5015f2db839213179fa506d898fb026d529c8d8` against the [staged provider](../artifacts/uat-0.2.0/pair.md) at `7d2507691a6cfa6af33d0adceab5d98521df3576`. No further push, published release, project-wide acceptance or Arc05.

## Version History

- **1.0 · 28 December 2026** — Open the checked route and comparison increment after Arc03.
- **1.1 · 28 December 2026** — [Close locally](closing-report.md) after independent package review. Preserve the [six-step proof](artifacts/six-steps.md) and [study](artifacts/README.md).
