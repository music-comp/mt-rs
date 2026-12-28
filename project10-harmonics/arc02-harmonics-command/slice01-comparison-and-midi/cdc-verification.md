# M2 library independent CDC verification

Reviewer: OpenAI GPT-6.1 Sol High (`sol02`). Slice01 accepted locally for the CLI handoff. No implementation correction was required. This does not close Slice02, the paired Arc02 composition review or either project.

Consumer `9176363efe190706fe92d929b71e88d0e6ab1f07`, tree `625d6240cf68913c80ea2fd12100cc0e49646877`, parent `bac52872b37f3b979823e1c5de3a61592412b0d3`. Both replay runs required a clean source and independently cloned this pin. The five changed files are the acoustics comparison module/export, shared note utilities, harmonic comparison tests and narrowly replaced OTH MIDI labeling. No manifest, canonical lockfile, version or remote changes.

Both compiler runs used **one shared provider extraction**, `/private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0`. Its VCS metadata identifies `a9aa43126ba695fe7c2289e331c64f2a5840ec24`; selected archive SHA-256 is `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`. Replay Cargo trees and locked metadata verified that path in both staged workspaces and installed packages. Disposable lockfiles alone were updated for the unpublished provider.

| Row | Verdict | Independent evidence |
|---|---|---|
| S1 | Accepted | Public `m-probe.rs` checks 128 registered round trips and named analyses, ASCII/Unicode spellings, B#3/Cb4 octave crossings, signed/out-of-MIDI octaves, malformed/extreme input and 10,000 accidentals without panic. At A4=415, A2=103.75 and A3=207.5 exactly; raw 110/256/256.25 values remain exact inputs. |
| S2 | Accepted | Independent ordinary 12-EDO frequency/cents formulas verify all 16 A2/C2 partials, including A2 3/7 and C2 11/13, raw 256 near C4 and alternate tuning. Unchanged public M1 series confirms ordered physical rows and exact ratios. Frequency tolerance 1e-12 relative; cents 1e-8 absolute. |
| S3 | Accepted | Every MIDI degree has the expected literal sharp name, parse coordinate, named projection and a +25-cent off-grid witness. Range tests include -1/128 and i32 extremes, plus physical frequencies 0.49/0.51 degrees on either side of the MIDI endpoints, proving rounding precedes range filtering. Forced 415 Hz gives MIDI 68, G♯4, -1.270624748447 cents while selected-tuning residual is zero. Shared OTH labels match actual baseline executables byte for byte, including C-1 at MIDI zero. |
| S4 | Accepted | `m-json.rs` independently asserts the complete exact v1 A2 sample, raw fundamental omissions, disabled MIDI key omission, enabled unavailable MIDI null, Unicode names, signed octaves, distinct alternate-tuning residuals and emitted float precision. Default/explicit settings agree. Invalid Hz/reference/count/overflow return errors; the full 65,536-row bound is retained without truncation. |
| S5 | Accepted | Clean package replay on stable 1.101.0 and explicit 1.91.0 passed formatting, warning-denied Clippy/docs, all-feature debug/release workspace suites, package extraction/install, public oracle and all 28 README doctests. Four fresh package clients per compiler assert exact resolved library features: none, midi, serde and both. All typed clients pass; serde-only and both also pass independent JSON serialization checks. Six installed baseline comparisons per compiler match stdout, stderr and success status. |

The reviewed source delegates values, nearest selection and residuals to D2; it contains no duplicated logarithmic calculation. Public result records remain independent of D2 types. Written octave syntax retains the existing signed i16 limit. Numerical grid limits propagate as typed errors with no partial result. The coordinator owns the extra complete feature suite matrix at the final composed pin.

## Replay and helper build notes

`m-probe.rs`, `m-json.rs` and the parameterized standard-library-only `m-extra.rs` are preserved beside this report. Stable used cargo/rustc 1.101.0; MSRV used cargo/rustc 1.91.0. Exact main invocations, both exiting 0 with `OK consumer 9176363efe190706fe92d929b71e88d0e6ab1f07`:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/m-stable consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/sol/m-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/m-msrv consumer /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics /private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0 /private/tmp/overtones.8hLLskFt/sol/m-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable rustc --edition 2021 /private/tmp/overtones.8hLLskFt/sol/m-extra.rs -o /private/tmp/overtones.8hLLskFt/sol/m-extra
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/sol/m-extra /private/tmp/overtones.8hLLskFt/sol/m-stable /private/tmp/overtones.8hLLskFt/sol /private/tmp/acoustic.QN7DPH7s/m0pkg3/installed/bin/mt
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/sol/m-extra /private/tmp/overtones.8hLLskFt/sol/m-msrv /private/tmp/overtones.8hLLskFt/sol /private/tmp/acoustic.QN7DPH7s/m0-floor/installed/bin/mt
```

Both supplementary runs exited 0 with `Independent M2 supplementary clients passed`. The helper takes `REPLAY_ROOT PROBE_DIRECTORY [BASELINE_BINARY]`, creates fresh clients under the replay root, and inherits that root's reviewed provider patch. JSON clients add serde_json only as a verifier dependency. Baseline fixtures: version, help, named OTH identify, MIDI identify `50,57,67,72`, MIDI identify `0,4,7,11`, and `oth name C<5>/G`.

Archive SHA-256 identities:

| Compiler | Library | CLI |
|---|---|---|
| Stable | `fc7d4203ced8ab250570f46d56563c5f62efd6935207cac386f39b0b2b5ad5a2` | `1d7b1277d0d13469f2f9ece1d4624d4177419983777da238739df65f8caeecfd` |
| 1.91.0 | `701f65f087969de90e42241cf1e4c7571c7e47f638e6741b56188cb591b01c45` | `bcf4499b1941d39edb0b82310e90c18e17d11ef79a527cb5084752e4543d29ac` |

Source, extracted clients, installed binaries and metadata remain under `sol/m-stable` and `sol/m-msrv`. Only reviewer scratch was changed by Sol.
