# CLI Slice02 independent CDC verification

Reviewer: OpenAI GPT-6.1 Sol High (`sol02`). Slice02 accepted locally for the reviewed source/package scope. Both clean replays and both independently compiled installed-command clients exited 0. No unresolved source finding or post-pin correction remains. Coordinator-owned coverage, full legacy/features, development-recipe evidence and fresh pair composition remain separate arc gates.

Source `04e9fb758e9647a7d16e7024752ee60ddb503359`, tree `4638ae44a7f1f9c7077733bee95d4a70a31bb1f1`, parent `9176363efe190706fe92d929b71e88d0e6ab1f07`. The runner checked clean status and cloned this exact pin. Independently verified `git diff --exit-code 9176363 04e9fb7 -- crates/mt Cargo.lock`: the accepted library and canonical lockfile are unchanged. Eight changed files are within the CLI assignment; main.rs changes only add the required output-failure test.

Both runs selected the same D2 extraction `/private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0`, provider `a9aa43126ba695fe7c2289e331c64f2a5840ec24`, archive SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`. Cargo trees and locked metadata confirmed one provider at that exact path for the staged workspace and installed packages. Only disposable lockfiles were refreshed.

| Row | Verdict | Independent evidence |
|---|---|---|
| S1 | Accepted | Real installed help and all flags/defaults, exact note/Hz exclusivity, explicit-default and with-MIDI equivalence, signed registered spelling, 30 invalid invocations, overflow, empty failure stdout and useful stderr. The 65,536-row request succeeds with exactly 65,537 text lines and the expected last row; no truncation. |
| S2 | Accepted | Twelve actual JSON invocations equal the complete public library result exactly, using a verifier-only correctly rounded JSON parser. Cases include A2 one/seven rows, C2 thirteen rows, 415 Hz forced MIDI and its separate residual, raw/off-grid frequencies, precise float tokens, accidental crossings and negative octaves. Object, null and omitted MIDI match the accepted v1 schema. Successful stdout is one JSON document and stderr is empty. |
| S3 | Accepted | Exact binding A2 three-row text snapshot; independent C2 cells through partial 13, including Unicode F♯/G♯, both signs and decimal precision; real Markdown pipe tables with matching cells. Disabled MIDI removes the column; unavailable MIDI displays an em dash; forced alternate-reference MIDI is a registered name only. Both formats normalize ±0.004 cents to unsigned zero and display ±0.006 as signed 0.01. |
| S4 | Accepted within review scope | Real installed output failures for table, Markdown and JSON return status 1 with an output diagnostic, using full nonblocking UnixStream writers and retained unread peers. A real closed pipe exits successfully and quietly. Replayed main tests exercise actual harmonics text through nonbroken failing writes and flushes. Full debug/release workspace regressions, including existing CLI cases, pass; the broader installed legacy matrix belongs to the coordinator. |
| S5 | Accepted package scope | Stable 1.101.0 and explicit 1.91.0 passed formatting, warning-denied Clippy/docs, all-feature debug/release workspace suites, library feature unit subsets, packaging/extraction/install, all 28 README doctests and the unchanged public musical oracle. Reviewed the exact D2 feature-only pin, explicit CLI midi+serde selection, provider branch/detached-pin recipe, runnable command and retained release distinction. Coordinator owns final coverage and independent recipe/feature composition. |

Pre-pin corrections were reconciled before the candidate: table spacing was brought into the exact A2 contract; draft raw-256 and negative-padding expected values were corrected; JSON parity fixtures avoided a default-parser rounding assumption. The coordinator showed that read-only stdout/EBADF can be masked; that invalid witness was replaced with a real WouldBlock process test. No application behavior was changed to accommodate the invalid witness. The library model is invoked once; JSON serializes it directly, and the renderer performs no pitch mathematics or MIDI selection.

## Reproduction and portable helper build

Preserved sources: `c-probe.rs` takes an explicit installed binary path and uses standard Unix I/O for stream witnesses; `c-extra.rs` takes `REPLAY_ROOT C_PROBE_RS`, creates a fresh external client and runs it against that root's installed command. Its only extra dependency is verifier-side serde_json with float_roundtrip. The compiled probe uses the current packaged mt library and the root's fixed provider patch.

Both exact main commands exited 0 with `OK consumer 04e9fb758e9647a7d16e7024752ee60ddb503359`:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/c-stable consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/sol/m-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/c-msrv consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/sol/m-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable rustc --edition 2021 /private/tmp/overtones.8hLLskFt/sol/c-extra.rs -o /private/tmp/overtones.8hLLskFt/sol/c-extra
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/sol/c-extra /private/tmp/overtones.8hLLskFt/sol/c-stable /private/tmp/overtones.8hLLskFt/sol/c-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/sol/c-extra /private/tmp/overtones.8hLLskFt/sol/c-msrv /private/tmp/overtones.8hLLskFt/sol/c-probe.rs
```

Both supplementary runs exited 0 with `Independent installed harmonics CLI oracle passed` and `Independent CLI supplementary verifier passed`. Effective tools were cargo/rustc 1.101.0 for stable and cargo/rustc 1.91.0 for MSRV, with offline Cargo and separate target roots. Installed binaries, extracted packages, clients and metadata remain under `sol/c-stable` and `sol/c-msrv`.

| Compiler | Library archive SHA-256 | CLI archive SHA-256 |
|---|---|---|
| Stable | `3be6d089274089c4322f7f7f7659fc26af4b431fd3973c2b0d3859c94f6421ba` | `8d8e07feb244cf4eead2cc6fecbcc70bdf6f8e4d81d0b604e6ed377284bd7238` |
| 1.91.0 | `31e5e840874c1eb959289e657bd413f2b6c860e2d0283366b72d5248997aa80d` | `82e3e0d108f5271e9376ffead6f1d5475997b6a0cfb65817238e3c3d7d286500` |

No canonical edits, remote actions or work beyond Arc02 were performed by Sol. Arc-scale retrospective advice is preserved in `c-retrospective.md`.
