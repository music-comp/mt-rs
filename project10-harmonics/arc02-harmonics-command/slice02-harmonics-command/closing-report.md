# M2 command implementation proposal

Commit `04e9fb758e9647a7d16e7024752ee60ddb503359`, tree `4638ae44a7f1f9c7077733bee95d4a70a31bb1f1`, parent `9176363efe190706fe92d929b71e88d0e6ab1f07`. Clean local candidate. D2 provider `a9aa431`, stable archive SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`.

## Proposed dispositions

The coordinator aligned the two renderer labels with the slice ledger at intake.

- S1 · Command accepts one registered note or raw Hz and delegates validation and comparison to the library. Clap validates format and temperament. Tests cover spellings, alternate reference, malformed arguments and numeric limits.
- S2 · JSON serializes the semantic result directly. The full A2 one-row schema, alternate-reference MIDI residual, absent and null MIDI, raw input and library parity are covered.
- S3 · Table and Markdown render the same ordered result. Full C2 through 16 and A2 through 3 snapshots pass, including sharp glyphs and signed cents. Rounded zero has no sign. MIDI is omitted when disabled and shown as an em dash when unavailable.
- S4 · The upper bound of 65,536 rows succeeds. Zero and 65,537 fail without output. Injected write and flush failures retain nonbroken I/O errors. A closed pipe exits quietly. Independent probes also checked real nonblocking output failures in all formats. Existing OTH, scale, chord and graph behavior remains covered by the workspace suites.
- S5 · Both explicit compilers passed fmt, warning-denied Clippy and docs, workspace all-feature debug/release suites and default CLI tests. The documented feature-branch clone, detached D2 pin, package digest, isolated patch, metadata/tree and runnable A2 command were rehearsed successfully. Feature CI pin selects D2 for a later provider-first push. Independent clean package replay and acceptance remain with sol02.

## Commands

Using offline Cargo with explicit stable and 1.91.0 toolchains and a disposable parent Cargo patch:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps`
- `cargo test --locked --workspace --all-features` with and without `--release`
- `cargo test --locked -p music-comp-mt-cli --no-default-features`
- `cargo tree -i music-comp-discrete-maths` and `cargo metadata --locked --format-version 1`
- `git diff --check` and staged diff check

## Limits and open items

Only 12-EDO is named. MIDI projections use the conventional 440 Hz reference. The CLI selects existing MIDI and serde library features. No canonical lockfile or path override was changed. No remote, planning, release or M3 actions were taken. Rust's stdout may suppress EBADF, so the unit tests inject nonbroken failures and the independent verifier exercises a saturated nonblocking socket.

## Local decision · 28 December 2026

S1–S5 accepted at `04e9fb7` following [independent review](cdc-verification.md). See [retrospective](cdc-retrospective.md). The coordinator independently reproduced both package replays on the same stable D2, 2,667 executions in 33 suites per compiler. The [installed checks and output samples](artifacts/README.md) cover 12,288 independently calculated JSON rows per compiler, three MIDI states, text forms and real write failures. Identical CLI samples came from the two installed commands. Ten older commands matched the released baseline byte for byte. The fresh clone recipe reproduced the selected archive, one provider in the dependency graph, four comparison tests and the A2 output. Stable workspace line coverage was 96.83% against the 90% threshold. Full library tests ran with default, no-default, MIDI-only, serde-only and both features on each compiler, giving another 5,303 executions per compiler. The earlier hosted workflow covers the pushed baseline. The new feature-only configuration needs the future provider revision available on GitHub before consumer CI. Fresh paired composition remains the arc-level gate.
