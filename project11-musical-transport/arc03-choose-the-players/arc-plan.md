---
arc: arc03-choose-the-players
version: '1.1'
status: closed
---

# Arc03 · Choose the players

28 December 2026 · [Project](../project-plan.md) · [Ledger](ledger.md)

## Musical question

Begin with the C3 G3 D4 A4 that Arc01 found and the D3 A3 G4 C5 that Arc02 played. Which voicing is each, and what changes if we call the second one zero? A musician should be able to change the reference and recover the exact notes. Distinguish relabelling the starting point, moving all players an octave and moving only one.

## Delivery

One [slice](slice01-voicing-space/slice-plan.md) supplies a public `oth::VoicingSpace`, tests, rustdoc, a README client and a shipped example. The 228 legal pitch sets have two selected families each. Use the existing quintal root and its quartal dual. Preserve the distinction from choosing a quartal root independently. Retain native quartal predecessor numbering and expose conversion into common successor coordinates. Project to the chord and to the chord with a family. Check every possible relative move within a family. Only common whole-octave displacement is factored out. Keep exact register recoverable and reject incompatible inputs with typed failures.

Reuse Arc02, the existing catalogue and constructors, and the staged provider’s geometry, projections, section and torsor machinery. No copied catalogue, adjacency or arithmetic engine. Preserve the boundary between a finite state and a sounding chord. Exercise a genuine composition of Arc01, Arc02 and Arc03 against extracted packages. MT11-06 is the primary criterion, supported by MT11-14–16. No connections, route search, CLI grammar or release changes.

## Authority

Duncan authorised Autonomous Mode through local Arc03 closure. The coordinating chat owns arc planning, first handoff, canonical changes, integration and commits. OpenAI Codex GPT-6.1 Sol High as CDC plans and reviews the slice. GPT-6 Luna High as CC implements in a disposable export. A fresh GPT-6.1 Sol High reviewer verifies assembled packages and reconciles the child evidence. Bring findings back through both roles. Follow collaboration-framework, rust-guidelines and both AGENTS files. Use Rust for every program, probe and script. Escalate scope, contract, dependency and release changes or five unsuccessful iterations to Duncan.

GitHub mt-rs planning was verified at `59349a82982b47dabb83fe6200dcb5263fa00830` before kickoff. The local branch `uat/discrete-maths-0.2.0` starts at `f97ecc4ea15c2dd42a04fb4216e6299572131034`. Use the [same staged provider](../artifacts/uat-0.2.0/pair.md) at `7d2507691a6cfa6af33d0adceab5d98521df3576`. Keep subsequent work local. No Arc04, publication or project-wide acceptance.

## Version History

- **1.0 · 28 December 2026** — Open the voicing-space increment after Arc02.
- **1.1 · 28 December 2026** — [Close locally](closing-report.md) after independent package review. Preserve the [dyad proof](artifacts/two-dyads.md) and [quartet study](artifacts/README.md).
