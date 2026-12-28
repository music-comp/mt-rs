---
arc: arc02-move-by-degrees
version: '1.1'
status: closed
---

# Arc02 · Move by degrees

28 December 2026 · [Project](../project-plan.md) · [Ledger](ledger.md)

## Musical question

Ask four players on C3 G3 D4 A4 to move up one. A semitone gives C♯3 G♯3 D♯4 A♯4. A degree of the supplied C D G A collection gives D3 A3 G4 C5. Four degrees give the opening an octave higher. Keep the players in their own slots, including when their lines cross in the input. Let an explicitly chosen origin tell us what “the same degree” means in another collection.

## Delivery

One [slice](slice01-registered-motion/slice-plan.md) delivers a registered musical surface, checked moves, a shipped Rust example and README use. MT11-04 and MT11-05 are the primary contracts. Reuse the provider’s periodic collection operations for generic calculations. mt-rs supplies pitch-class validation, the octave and register convention, bounds, voice order, first failure and the bridge to existing musical values. Preserve existing calls and errors. Keep endpoint queries distinct from checking each played stop. A sequence which leaves the range and returns can have a playable net endpoint.

The slice independently compares with repeated adjacent motion. Fresh arc review repeats the musical journey through the actual extracted packages. Include signed extremes, unequal collections, incorrect anchors, one member, symmetric and irregular scales, inverse and composition, plus an octave change of target origin. Check legacy inversion calls and the integrated harmonics baseline. Keep provider validation and the established dual-compiler package checks. No voicing space, harmonic connection, CLI grammar or release work.

## Authority

Duncan authorised Autonomous Mode from planning through local Arc02 closure. The coordinating chat owns the arc, initial handoff, contracts, integration, Git and final acceptance. OpenAI Codex GPT-6.1 Sol High is CDC for slice planning, review and retrospectives. GPT-6 Luna High is CC on a disposable export. A fresh GPT-6.1 Sol High reviewer checks the assembled packages. Findings travel both ways. Escalate material scope, design, dependency or release changes to Duncan and stop after five unsuccessful iterations. Use collaboration-framework, rust-guidelines and both worktrees’ Rust-only instructions.

GitHub planning was verified at `6145feee4ab273f5e2bf2f78e82f31ddc312c6ec` before opening. Start from `a0a13716a61a310be2a3034e6c497c905abc8948` on `uat/discrete-maths-0.2.0` with the [staged 0.2.0 archive](../artifacts/uat-0.2.0/pair.md) at `7d2507691a6cfa6af33d0adceab5d98521df3576`. No subsequent push, publication or Arc03. All project criteria stay open pending project review.

## Version History

- **1.0 · 28 December 2026** — Open registered chromatic, scalar and aligned motion after Arc01.
- **1.1 · 28 December 2026** — [Close locally](closing-report.md) after independent package review. Retain the [alignment study](artifacts/README.md).
