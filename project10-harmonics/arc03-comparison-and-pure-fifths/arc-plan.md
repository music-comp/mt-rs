# Arc03 · Comparison and pure fifths

[Project](../project-plan.md) · [Composition ledger](ledger.md)

Compare the same physical harmonics through caller-labelled periodic grids and standard equal temperament. Make the pure fifth stack reproducible from a packaged Rust example. Keep MIDI, the 12-EDO CLI and JSON v1 stable. No extra named temperaments or new CLI surface.

[Slice01](slice01-comparison/slice-plan.md) is the single end-to-end implementation increment for MA01–12, DA07–09. Start from the pushed M2 source after D3 slice acceptance. Use only that reviewed D3 archive. Close on fresh staged composition before D3 records the checkpoint. MA13 and project acceptance remain outside this arc.

## Ownership and boundary

Duncan authorised the two complete Arc03s in OpenAI Codex Autonomous Mode. The coordinating chat owns both arc plans, the first handoff, canonical records, commits and cross-repository acceptance. GPT-6.1 Sol High (sol03) directs the slices and independently verifies GPT-6 Luna High (luna03) implementation. A separate fresh GPT-6.1 Sol High composition reviewer reproduces the joint capability and assesses the checkpoint. No model substitutions. Apply the collaboration framework, Rust guidelines and repo instructions. All custom code, probes and helpers are Rust. Use numbered prompts for corrections and pause for material scope changes or exhausted correction budgets.

Use the existing feature worktrees, with separate planning records only in Project04 and Project10. Project03 and Project05 remain separate on the 0.2.x line. No change to release branches, versions, published dependencies or shared user configuration. Local commits only after the Arc02 pushes. Project04 stays open. This run stops at the D3 checkpoint, before Project10 acceptance.

## Baseline and verification

GitHub received the previous planning branches at `3e88179` and `ee53c50`. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52345737703) passed at `a9aa431`. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52349391252) at `bded0bb` follows a Windows-only unused-import correction and a feature-only macOS runner switch. All non-Mac jobs passed. Both Apple Silicon and x86-64 passed all five local suites on that exact commit. Duncan authorised the same capacity exception while hosted checks continue. Record their outcome at close.

Run the retained Arc01 Rust package replays on 1.91.0 and stable 1.101.0 using an isolated Cargo home. Check locked tests in both profiles, examples, warning-denied Clippy and documentation, README consumers and external package clients. Use one verified stable D3 extraction for both consumer builds and audit the resolved Cargo graph, source/tree identities, archive hashes and installation. Run five library feature combinations, CLI regression checks and stable coverage at the 90% mt-rs gate. Use exact discrete assertions, relative tolerance 1e−12 on ordinary positive frequencies and absolute 1e−8 cents for unrounded residuals. Treat the packaged provider and observed command as the joint subject of review.

## Version History

- 28 December 2026 · Open Arc03. Hold the implementation handoff for the reviewed D3 pin.
- 28 December 2026 · [Accepted the slice](slice01-comparison/closing-report.md) at `6f99e5e` after independent reproduction.
- 28 December 2026 · [Close locally](closing-report.md) after independent paired verification.
