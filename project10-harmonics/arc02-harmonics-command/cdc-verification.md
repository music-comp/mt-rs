# Arc02 consumer composition gate

Reviewer: OpenAI GPT-6.1 Sol High (`pair02`), fresh paired composition reviewer, independent of slice implementation and acceptance. All new probes, clients, logs and reports were written only under `/private/tmp/overtones.8hLLskFt/gate`. No canonical source/planning edits or external actions.

**A1–A4 pass for the local D2/M2 pair. No unresolved composition finding remains.**

Consumer pin `04e9fb758e9647a7d16e7024752ee60ddb503359`, tree `4638ae44a7f1f9c7077733bee95d4a70a31bb1f1`, parent `9176363efe190706fe92d929b71e88d0e6ab1f07`, clean at kickoff. The library and CLI remain version 0.8.0. Provider `a9aa43126ba695fe7c2289e331c64f2a5840ec24`, tree `f706cf7a7ba8cec8add260b3ec794960b10f74a1`. Both compiler runs use only the fresh reviewer's stable provider extraction `gate/d-stable-final/dist/music-comp-discrete-maths-0.1.0`, archive SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`.

| Row | Verdict | Attributed evidence |
|---|---|---|
| A1 · Musical capability | Pass | Fresh packaged typed clients on both compilers check public records against a bounded independent numerical search: named and raw Hz, A2/A3 at 415 Hz, raw-frequency invariance, ordered partials, signed octave, selected Hz and residual, automatic/forced/disabled MIDI, 128 MIDI-name round trips, typed input failures and the exact 65,536 endpoint. M1 physical series remains unchanged. Fresh full-JSON clients independently check every field against the plan, including ASCII/Unicode accidental spellings and octave crossings. |
| A2 · Renderers | Pass | Each compiler's installed binary agrees exactly with its unpacked public library's complete serialized result for 197 selected named/raw cases, with all schema keys checked and independent frequency/cents/ratio/name expectations. Table and Markdown cells, headers, column inclusion, precision, signs, unsigned displayed zero and unavailable em dash are checked against that verified result. Includes A2/C2 partials 11/13, raw 256, 415/432/440 reference policy, signed registers, all 128 MIDI values, six MIDI boundary neighbours, full 65,536-row JSON with contiguous indices and direct Hz, 16 malformed invocations, defaults, and a real closed pipe. Sol's separately accepted Slice02 verifies the exact A2 spacing snapshot, real nonbroken write/flush failures and real WouldBlock process failures for all formats. |
| A3 · Resolution | Pass | Independent audit of both source and installed metadata finds exactly one provider at the same stable D2 extraction. Installed resolution also selects the respective unpacked 0.8.0 library. VCS commits/subpaths, README and all 174 library plus 6 CLI source/test/example files match the source pin. No scratch path appears in normalized shipped manifests. All unpacked files are byte-identical across compilers (31 provider, 180 library, 12 CLI), despite different archive hashes. Canonical lockfiles remain outside the disposable patch/lockfile process. Both external README clients pass. Sol owns and reports the separate development-recipe replay. |
| A4 · Continuity | Pass | Fresh stable 1.101.0 and explicit 1.91.0 package replays each pass fmt, warning-denied Clippy/rustdoc, debug/release all-feature workspace tests, library feature unit subsets, packaging, extraction, install, README doctests and the public typed oracle: 2,667 test executions per compiler, excluding custom probes. Nine fresh installed-command cases preserve accepted Arc01 status/stdout/stderr, allowing only the new harmonics help entry and resulting Clap column widening. Sol separately reports 5,303 full-feature executions per compiler, ten released-command comparisons, guide replay, real WouldBlock all-format processes and 96.83% workspace line coverage. Those coordinator-owned checks are reconciled evidence, not reruns claimed by pair02. D3/M3 and project acceptance remain open. |

The full JSON checker uses verifier-only serde_json `float_roundtrip`, so exact library/CLI comparisons do not introduce a parser-rounding difference. Ordinary independent expectations use at most `1e-12` relative Hz and `1e-8` cents absolute; discrete fields and full library/CLI JSON values compare exactly. The selected cases comprise fourteen spelling/register cases; forty-eight reference/raw cases; one one-row A2 case; 128 MIDI cases; and six MIDI-boundary neighbours, plus separate default and maximum-row invocations. Each selected case checks the complete public model and actual JSON, then both rendered formats. The maximum-row test validates all physical rows without repeating the bounded comparison search 65,536 times.

## Pins and archive evidence

| Compiler | Library SHA-256 | CLI SHA-256 |
|---|---|---|
| Stable 1.101.0 | `3be6d089274089c4322f7f7f7659fc26af4b431fd3973c2b0d3859c94f6421ba` | `8d8e07feb244cf4eead2cc6fecbcc70bdf6f8e4d81d0b604e6ed377284bd7238` |
| Rust 1.91.0 | `31e5e840874c1eb959289e657bd413f2b6c860e2d0283366b72d5248997aa80d` | `82e3e0d108f5271e9376ffead6f1d5475997b6a0cfb65817238e3c3d7d286500` |

Reconciled accepted planning cutoffs: provider slice `0def8c2fd6c5e7b66e82490648c1f277f4b41701`; consumer library `4e4ff2ac2c3185c0d9c058d7a37f46d634fd4815`; consumer CLI `927c97f639035b2751876934751aa7be9681d58d`. The final CLI cutoff and both consumer child ledgers were read after completion; S1–S5 are done in both children. No post-pin source correction was necessary.

## Reproduction

Exact main replay commands:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/gate/m-stable consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/gate/d-stable-final/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/gate/m-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/gate/m-msrv consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/gate/d-stable-final/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/gate/m-probe.rs
```

Both `m-stable.log` and `m-msrv.log` end `OK consumer 04e9fb758e9647a7d16e7024752ee60ddb503359` and assert effective Cargo/rustc versions. Both full-JSON runs use this portable Rust driver after the corresponding replay (set the same compiler environment as above):

```text
rustc --edition=2024 m-run.rs -o m-run
m-run REPLAY_ROOT m-check.rs d-oracle.rs UNPACKED_STABLE_D2
```

`m-check.rs` is the archived name of `m-check/src/main.rs`. The driver takes arbitrary input paths, assembles a standalone client with the oracle inline, uses the respective replay's unpacked library and fixed D2 path, and runs its installed binary. Executed roots were `gate/m-stable` and `gate/m-msrv`. Logs `m-stable-json.log` and `m-msrv-json.log` end `pair02 installed CLI and public model composition check complete`.

`legacy-cli.rs` accepts explicit baseline and candidate binary paths. The already accepted Arc01 binary was copied into `gate/arc01/bin/mt` from the retained Arc01 gate, whose staged CLI VCS metadata identifies `e4bae9d9682772cbe9a1b92d96c12d298082ca54`. The baseline executable was executed freshly but was not rebuilt here. Logs `m-stable-legacy-final.log` and `m-msrv-legacy-final.log` contain nine parity results each: version, help, C-major scale, C chord, OTH identify from names/MIDI/dyads, export, and JSON geodesic distribution. An initial harness comparison used a renamed baseline and byte-exact help spacing; it was corrected to retain argv name `mt` and allow Clap's wider command columns. No product discrepancy resulted.

`audit.rs` runs in the generated JSON client's `src/bin/audit.rs` with the gate root as argument; `audit.log` records metadata, VCS, shipped source/test/example and complete cross-compiler directory checks, archive hashes and replay test counts. Packaging uses disposable patches/lockfiles and `--allow-dirty --no-verify` for the consumer, followed by actual extracted builds/clients/install. Offline cache was reused. This demonstrates local staged composition, not registry availability, hosted CI or publication. The harmonic checkpoint and final project acceptance are deferred to D3/M3 as planned.
