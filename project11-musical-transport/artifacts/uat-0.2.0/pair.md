# Local 0.2.0 candidate and first mt-rs UAT pass

28 December 2026 · Combined package check on aarch64-apple-darwin. Local preparation only. No registry operations, tag, push or update to main.

## Exact inputs

| Role | Local branch | Commit | Tree |
|---|---|---|---|
| discrete-maths | `release/0.2.x` | `7d2507691a6cfa6af33d0adceab5d98521df3576` | `3672b6170f17bfc718697ec7142c0e0a8a2d97ee` |
| mt-rs | `uat/discrete-maths-0.2.0` | `f514fb37fee8a8c6b5cd570698ea48548b69eb98` | `7bdc4580ac88d29decdf0d97c5012e1aed5eb59b` |

The provider merges `7b48ba9` into `5b3152b` at `9bfe772`. The three conflicts concerned module exports, README and CI. Both sets of modules and examples survive. CI retains the Four Returns run, both branch selectors and all 21 integration targets in release mode. The ratio and logarithmic implementations and the three acoustics tests match the reviewed feature branch byte for byte. The preparation commit sets 0.2.0, introduces the combined documentation and addresses DM-10.

The UAT branch starts at the accepted harmonics commit `6f99e5e`. Its dependency requirement is 0.2.0 and its lockfile selects one staged package. A dedicated parent directory contains the stable archive, a clean extraction, `.cargo/config.toml` and the `workspace` worktree. No local paths enter shipped manifests. The mt-rs versions remain 0.8.0 during UAT. These are development builds.

## Archive SHA-256

| Crate | Stable 1.101.0 | Minimum 1.91.0 |
|---|---|---|
| music-comp-discrete-maths 0.2.0 | `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd` | `f678e3ea372ff318ec1531b95b8e9328fe98b13a9796f582e3aae2c31a94186b` |
| music-comp-mt 0.8.0 | `439244d9f465f642d02cb69c267ea397f894fbf37d214fbe6cce855c3f656847` | `1291289292c39f974e5675d8a2ae151812e7906c89edad4cb2a6ece3aa0adbfa` |
| music-comp-mt-cli 0.8.0 | `db4ebec4a8436309e7512dd15ad575056af451964753df4a661e28d601f5de8f` | `e4efa59690f9395faf864054088c1ad3c2974d5dc619ba35dcb15b1f4414776e` |

The extracted trees matched across compilers for all three packages (52, 184 and 12 files). The provider passed `cargo package --locked`. The existing consumer rehearsal packages without automatic registry verification, then extracts both archives, checks source and manifest provenance and installs the extracted CLI against the extracted library. Both compiler runs used the **same stable maths extraction**. Source and installation metadata each showed one provider at the expected path. The installed graph also selected the extracted mt-rs library.

## Results per compiler

- Provider format, Clippy and docs with warnings denied, 153 tests including rustdoc per debug and release profile, 33 external README examples and a separate README Clippy run passed. All five Project05 MIDI comparisons passed.
- Using a disposable copy of the Project05 suite, change the expected commit and package directory to this candidate in the suite and arc drivers. Import `music_comp_discrete_maths::logarithmic` in the D3 boundary client in place of the former sibling module. Also run Project04 Arc03 `artifacts/d-probe.rs` as an external binary. Both profiles passed 11,630 integer reduction witnesses, 4,520 equal-grid and 4,191 explicit-grid queries, and the two periodic coordinate contracts.
- mt-rs passed 1,156 all-feature workspace tests per debug and release profile. Library-only feature runs passed 1,053 without defaults, 1,059 with MIDI, 1,076 with serde and 1,082 with both. Workspace formatting, Clippy including feature combinations, and warning-denied docs passed.
- Replayed the Project04 Arc01 Rust package runner in consumer mode, followed by Project10 Arc03 `m-run.rs` and `examples.rs`. The public comparison checked 736 independent rows. Both packaged examples, JSON, Markdown, table output and 128 MIDI round trips passed. The historical independent JSON checker reports unused `next_up` and `next_down` helpers. Neither warning originates in a shipped crate.
- The external harmonic dyad study in mt-rs planning at `project11-musical-transport/artifacts/uat-0.2.0/harmonic-dyads.rs` passed debug, release and warning-denied Clippy on both compilers.

## Remaining decisions

This begins consumer UAT. Project11’s six musical increments remain planned. Keep the accepted Project10 checkpoint separate from this later integration. If UAT identifies a provider issue, preserve the failing case, correct the provider on the release line, repackage at a new pin and repeat consumer checks. Record a replacement digest for every new candidate.

After full mt-rs adoption and Duncan’s release decision, verify hosted CI for the selected commits, publish discrete-maths first and verify its registry checksum. Re-resolve mt-rs in a clean checkout outside the override, confirm one registry source, repeat tests and installation checks, then prepare the next mt-rs library and CLI in that order. No hosted CI result for this local pair is implied.
