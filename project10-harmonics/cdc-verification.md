# Project10 independent technical acceptance review

Reviewer: fresh assigned Sol project reviewer (`sol10`), OpenAI Codex, 28 December 2026. Independent of implementation and earlier slice/arc acceptance. This reviewer changed only scratch review files and performed no external actions. The coordinator owns canonical records and Duncan owns project acceptance.

**Technical verdict: MA01–12 pass on the final D3/M3 pair. No unresolved product finding. MA13 remains open for Duncan's explicit Project10 decision.** Project04 remains open. This verdict concerns local staged composition; it grants no integration, registry, release or publication status.

| Input | Commit | Tree |
|---|---|---|
| D3, music-comp-discrete-maths 0.1.0 | `7b48ba9fde71018741b0deab995296160a6f10f1` | `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82` |
| M3, music-comp-mt and CLI 0.8.0 | `6f99e5e01ee041ab087848878579f2e09ae17cd0` | `db471c38cff9c280f919f2366dcbd54899899601` |

Both fresh consumer compilers selected the single stable extraction at `/private/tmp/project10.23AprhBD/sol/d-stable-final/dist/music-comp-discrete-maths-0.1.0`. The separate 1.91.0 provider package is an additional compatibility check, not a substitute consumer dependency. Effective Cargo/rustc versions were asserted as 1.101.0 and 1.91.0. The isolated cached Cargo home contains no configuration; relevant scratch ancestors have no Cargo configuration. Overrides and lockfile refreshes remain in disposable trees.

| Row | Verdict | Evidence and reconciliation |
|---|---|---|
| MA01 | Pass | Native harmonics tests, external typed client and parsed installed JSON establish inclusive counts 1/3/16/default, 110 Hz through 1,760 Hz, original order and exact ratios including 1/1, 3/2, 7/4 and terminal 1/1. Physical `HarmonicSeries` remains feature-independent; constructors validate before collection. |
| MA02 | Pass | Complete public-model/installed-JSON agreement covers named and raw 110 Hz, 415/432/440 references, A2=103.75 and A3=207.5 at 415, Unicode/ASCII accidentals, B#3/Cb4 octave crossings, signed registers and notes beyond MIDI. Raw Hz is unchanged by reference selection. |
| MA03 | Pass | Independent bounded search and signed-log oracle check selected degrees, frequencies and cents at relative 1e-12 Hz and absolute 1e-8 cents. Includes A2 partials 3/7, raw 256 and displayed precision. Provider tie clients separately verify lower-frequency exact ties and immediate represented neighbours. |
| MA04 | Pass | Automatic/default, disabled alternate-reference and forced conventional MIDI all pass. At named A4=415, selected A4 has zero residual; forced MIDI is 68/G♯4/−1.2706247484469537 cents. The selected residual remains separate. |
| MA05 | Pass | All 128 shared names round-trip, including C−1/C4/A4/G9; six boundary-neighbour cases check unbounded nearest selection before range rejection. Out-of-range physical rows survive with null MIDI. Source inspection confirms identify uses the same library formatter; coordinator baseline and M2 parity checks preserve established output. |
| MA06 | Pass | Actual installed stdout is parsed with Rust serde_json float_roundtrip. The complete schema and serialized model agree exactly for 197 named/raw cases per compiler, plus default and 65,536-row cases. Every selected row's exact fractions, metadata, signed octaves, selected and MIDI residuals are independently checked; absent/null/object MIDI states pass. |
| MA07 | Pass | Table and Markdown are checked against verified JSON, including headers, column inclusion, order, spelling, precision, signed nonzero values, unsigned displayed zero and unavailable em dash. Native literal A2/C2 snapshots pass, including C2 partials 11/13 at −48.68/+40.53 cents. |
| MA08 | Pass | Native/public typed checks and installed invalid-input cases reject malformed/missing/conflicting roots, unsupported values, nonpositive/nonfinite inputs, excessive counts and overflow. No partial successful stdout is emitted. Writer/flush tests pass in both native profiles; independent installed closed-pipe checks pass. Luna additionally reran the retained saturated-socket verifier: table/md/json each exit 1 with a WouldBlock output diagnostic. |
| MA09 | Pass | Fresh packaged client independently checks 736 periodic rows, unequal/singleton/non-octave and explicit equal grids, exact ties, caller-label ownership, malformed labels/grids and physical identity on failure. It verifies 76→75 in period −1 and 180→200 in period +1. D3 separately passes 4,191 explicit-grid and 4,520 equal-grid queries per compiler. |
| MA10 | Pass | Actual packaged periodic and pure-fifths examples run in debug/release on each compiler. A separate reader checks every printed ratio, register, Hz and residual. Partials 1/3/9/27 with separate octave shifts give three 3/2 steps and final unrounded 441.4931414447601 Hz, +5.865003 cents at printed precision. 27/8 and octave-reduced 27/16 remain distinct. |
| MA11 | Pass | Fresh independent provider/consumer package replays pass fmt, all-target/all-feature warning-denied Clippy/docs, locked debug/release workspace tests, rustdoc, external README clients and installation. Counts are 211 provider and 2,676 consumer test executions per compiler, excluding custom probes. Coordinator full feature matrices, existing-command comparisons, 12,288-row installed checks and coverage are separately attributed below. |
| MA12 | Pass | Fresh audit verifies VCS pins/subpaths, original manifests, README and all 178 library plus 6 CLI source/test/example files; all 32/184/12 extracted files match across compilers. Parsed workspace/installed graphs select exactly one shared D3; installation selects the extracted library. Provider has no reverse dependency. All six current archive hashes match the Arc03 close. Coordinator historical audit freshly confirms actual D1/M1/D2/M2 hashes and dependency records. |
| MA13 | Pending Duncan | Reconciled all three consumer arc closes and independent verifications, D3 composition and Project04 DA10 at planning `cf10a51`, and the original project scope. No increment is missing. Technical composition supplies the evidence for a recommendation; Duncan's explicit acceptance remains outstanding and Project04 stays open. |

## Reconciled supporting checks

The coordinator's `/private/tmp/project10.23AprhBD/coverage.log` reports 96.71% workspace line coverage (8,505 lines, 280 missed), above the 90% gate. The periodic wrapper remains 75.51%; no per-module threshold was imposed. `earlier.log` verifies all six preserved stable archives and both historical compilers' dependency selections. `cli-{stable,msrv}.log` verifies 12,288 installed rows each; `parity-{stable,msrv}.log` verifies 49 complete M2 process outputs each. The completed `features-{stable,msrv}.log` runs separately exercise defaults, no defaults, MIDI alone, serde alone and both, with 5,323 successful test executions in 60 summaries per compiler. The coordinator additionally confirms ten exact released-0.8.0 command comparisons on each compiler and Luna's numerical client passing against both current installations. These are reconciled coordinator-run checks, not executions claimed as authored by this reviewer.

Luna's separate `../luna/composer.md` records the successful clean-clone development-guide recipe, exact D3 digest/tree, examples, 35 independent numerical rows and actual all-format output-stream failures. This corroborates the public compositional workflow without replacing the independent package runs.

Original scope remains intact: physical series; named/raw input and selected comparison; independent MIDI; JSON v1 and both human renderers; caller-labelled periodic comparison; pure-fifths demonstration. Only 12-EDO is a named CLI temperament. No synthesis, amplitudes, historical temperament import or unrelated OTH/Project03 integration was added to the promise. The documented A2 correction at 415 is 103.75 Hz; the 207.5 Hz witness belongs to A3.

## Archive identities and reproduction

| SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| discrete-maths | `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff` | `a1cc293215f3363eedc996f7e943a5ddfe74a4a2ec6f4763afa3f605c3d91a69` |
| mt | `85fc38d07798124eef1001b73510a3ddb939fadea293fbb3f22c4d173273aaa1` | `769e6806fc986535f6b2214076b3f81acb79278fddae46e2e11e0027eac7e898` |
| mt-cli | `b1bed21ad3b912058b1d105a1cd990d899b6309b987b50f1047e3f12e95ac033` | `f5cc28f42b0e898f5af4a16e577d4bb6f7c016a18a9fcf0853d887998a98fe1d` |

Follow Project10 Arc03 `artifacts/README.md` and provider Arc03 instructions with this report's scratch directory as GATE_ROOT. Used the retained Arc01 compiled Rust replay runner, D3 `d-probe.rs`, M3 `m-probe.rs`, `m-run.rs`, `m-check.rs`, `d-oracle.rs`, `examples.rs` and `audit.rs`; prior authorship is preserved. New roots/logs are `d-{stable,msrv}-final`, `m-{stable,msrv}`, `m-*-json.log`, `m-*-examples.log` and `audit.log` here. All custom executable checks are Rust. Native consumer staging uses the established disposable patch/lockfile and `--allow-dirty --no-verify`, followed by actual extracted builds, clients and CLI installation.

Hosted CI is coordinator-owned. At this review cutoff seven jobs pass and the fourth hosted Mac attempt has acquired a runner and is running; Duncan authorised the local capacity exception. `../mac-summary.log` records all ten suites passing locally across Apple Silicon/x86-64 on the exact candidate, separately from the two-compiler package gate. The coordinator must record the final hosted result without promoting a running/queued/cancelled job to a pass. Numerical review is bounded independent evidence, not a proof for every binary64 input. The separate Project03 release line is not integrated here. Registry resolution and publication require later authorised work.

## Coordinator follow-up on hosted CI

[Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52359413435) passed all six jobs. GitHub cancelled the first three Mac attempts without allocating a runner. Retrying only that job on the same commit completed both architectures on attempt four. No product or workflow change was needed. The [project report](closing-report.md) records local Mac results and the acceptance boundary.
