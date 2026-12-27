# Arc01 · The sounding series

[Project10](../project-plan.md) · [Composition ledger](ledger.md)

Given 110 Hz, return a series with 16 terms by default. The first is the fundamental, the seventh is 770 Hz with reduced ratio 7/4, and the last is 1760 Hz with reduced ratio 1/1. No temperament, rounding, name or MIDI mapping is needed for that answer.

## Delivery and dependencies

[Slice01](slice01-frequency-series/slice-plan.md) supplies a checked public API in `crates/mt/src/acoustics/` with tests, rustdoc, README and reproducible local candidate instructions. This first increment exercises MA01 and the numeric portions of MA08, MA11 and MA12. The MIDI and serde features must be optional. The existing CLI must keep working. Defer new CLI commands, temperament, note projection and MIDI policy to M2.

Await independent review of D1, then record the exact pin, package version and digest in the slice assignment before implementation. Use the unpacked provider with a command-scoped Cargo patch in a disposable workspace. Compare the resolved metadata and direct dependency tree to the recorded path. The current crate version is also on crates.io, so an unpatched resolution would select different code. No replacement of the registry package in a user’s configuration, package manifest or committed lockfile.

## Evidence

Check the public musical results in a fresh client of the staged package and test the consumer workspace against the reviewed provider. Independently verify precise values from the definition, the inclusive upper bound, exact fractional data and error paths. Run README, compiler, feature, prior CLI and package regressions. Close on the same pair as D1. Carry findings and the pin into the next approved increment. Project acceptance stays pending.

## Paired preflight and authority

Duncan selected OpenAI Codex Autonomous Mode with this coordinating chat planning and reviewing at programme level, GPT-6.1 Sol High as CDC and independent reviewer, and GPT-6 Luna High as CC. The immediate scope is the first paired increment. No later arc is assumed. Source worktree bases and the final endpoint are pending Duncan’s selection. Hold implementation assignments until the pin and boundary are recorded. No release or default branch edits, pushes beyond the initial two planning commits, publication, tags or version changes.

Planning starts at `2ce1dca` in discrete-maths and `9108dac` in mt-rs, verified on GitHub. Both plans stay in their own worktrees. Project03’s parallel Arc06 plan at `local/project03-arc06` explicitly keeps `release/0.2.x` and isolates its planning changes. Keep this work inside the two designated project directories and dedicated source branches. Leave unrelated files and indexes untouched.

## Baseline rehearsal

The coordinator rebuilt `music-comp-discrete-maths` 0.1.0 from `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` with Rust 1.91.0 and stable 1.101.0. Each archive matched the checksum `762e4a6f2c096801f7adcdbe8508bfa872feeaabb2b248114611572724817986` recorded in the mt-rs lockfile. The original mt-rs 0.8.0 workspace at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` passed 1,131 tests on stable. Both rehearsals passed debug and release suites, feature checks, staged binary installation, help and packaged README tests using that unpacked provider.

Two verification corrections mattered. Count resolved packages in Cargo metadata separately from dependency declarations. Put the provider patch in a disposable parent directory’s Cargo configuration so Clippy sees the same dependency as Cargo. Only scratch lockfiles change. The Rust replay and notes live in the provider plan at `project04-acoustics/arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/`. These results predate the feature and cannot close any delivery row.

Sol’s read-only design review at those planning pins confirmed the D1 and M1 split. Require validated reduced inputs before any third-party rational constructor, exact comparisons, checked products after cancellation, and a terminal-safe index at u32::MAX. Check 3/4 = (3/2) × 2⁻¹ and 10 = (10/9) × 3² independently. The eager musical limit is separate from the provider’s lazy index range.

## Version History

- 1.0 · 27 December 2026 · Open the raw Hz capability, with implementation gated on D1.
