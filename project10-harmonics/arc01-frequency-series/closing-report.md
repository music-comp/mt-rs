# Arc01 close · The sounding series

27 December 2026 · Local acceptance by the coordinator after [independent composition](cdc-verification.md). [Plan](arc-plan.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md)

## Capability and slice walk

[Slice01](slice01-frequency-series/closing-report.md) delivered M1 in full. Its [review](slice01-frequency-series/cdc-verification.md) covers S1–S5. A Rust caller can now construct an ordered `HarmonicSeries` from a fundamental in Hz and a maximum inclusive index. The default is 16 and the resource ceiling is 65,536. Each `Partial` retains its number, physical frequency and exact reduced ratio. Four typed failures distinguish an invalid fundamental, zero count, too many rows and a product outside the finite range.

## Exact pair for local review

| Input | Package | Commit | Tree |
|---|---|---|---|
| D1 · `feature/acoustics` | music-comp-discrete-maths 0.1.0 | `a5914c38efcb53fa9af9e041984ba71f25ebdd3f` | `0a430032d400bf6f4214227913150ffb62f4e36e` |
| M1 · `feature/harmonics` | music-comp-mt + music-comp-mt-cli 0.8.0 | `e4bae9d9682772cbe9a1b92d96c12d298082ca54` | `7282a0150645c1eb927b762a6f20f2cbc398eb33` |

Both consumer toolchains used the contents of the **same stable provider archive**, SHA-256 `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea`. The independent 1.91.0 build of D1 produced `9be042ed07201f1a3a2ae152c818df8ce6e713059fd8fe687793db51fe211e47`. Extracted trees matched. The packaged VCS record pins D1. The Rust runner checks resolved Cargo metadata in the consumer workspace and the staged command, including a single provider at the unpacked path. The staged command also selects the packaged mt-rs library. The dependency tree agrees.

Only the disposable environment has the override and regenerated lockfile. The runner used `cargo package --allow-dirty --no-verify` for mt-rs, compared extracted source and README bytes to the checkout, then compiled and exercised the extracted packages through external clients and an installed command. Both feature worktrees retain their original manifests, versions and lockfiles. The current registry provider lacks these APIs. This local result confers no hosted CI, publication or integration status.

The first baseline run labelled MSRV accidentally used stable. Sol identified the duplicate. Explicit 1.91.0 reruns passed on both unmodified release bases, then the runner checked both rustc and Cargo versions before each candidate run. Stable 1.101.0 and 1.91.0 each passed formatting, warning-denied Clippy and documentation, debug and release workspace tests, doctests and external README checks.

## Staged mt-rs archives

SHA-256 measured by the coordinator after building both packages from `e4bae9d9682772cbe9a1b92d96c12d298082ca54`. Each `.cargo_vcs_info.json` names the feature commit. Both commands used the stable provider pinned above.

| Cargo | music-comp-mt 0.8.0 | music-comp-mt-cli 0.8.0 |
|---|---|---|
| 1.101.0 | `3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975` | `8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd` |
| 1.91.0 | `14b27a5b97741745213ca4f37903fed4192ebbeb3e08bb5666ad41967e342782` | `39f87b4016d5ec7e318ed2cdc93bd34ede2f6964730d557aeb2c730aef5ba46f` |

## Composition walk

- **A1.** All five expected paths changed. The implementation delegates both numeric operations and adds an export, module, integration tests, README and development instructions. No CLI source, tuning, dependency or feature changes.
- **A2.** The [packaged client](artifacts/m-probe.rs) tested physical values, retained register, reduced ratios and failure boundaries. The [110 Hz output](slice01-frequency-series/artifacts/series-110.txt) demonstrates 7/4 at 770 Hz and 1/1 at 1,760 Hz. The [slice reproduction guide](slice01-frequency-series/artifacts/README.md) includes the independent integer checks.
- **A3.** See discrete-maths planning `project04-acoustics/arc01-multiples-and-ratios/closing-report.md` for this same handoff. The direct fresh-clone recipe and independent review reproduced the selected archive and passed the public harmonics suite with the temporary parent configuration.
- **A4.** Each compiler passed 1,137 workspace tests including doctests per profile and 28 external README checks. The full library suite passed under defaults, no defaults, MIDI, serde and both features. [Packaged feature checks](artifacts/feature-clients.rs) additionally exercised debug and release. Eight installed-command comparisons matched the original 0.8.0 outputs on both compilers. Stable workspace line coverage was 96.83% on both revisions.

## Project follow-through

There was one planned slice and no omitted work. The [arc history](arc-plan.md#version-history) records the isolated branch and verified provider handoff. Reuse these results for MA01 and the numerical portions of MA08, MA11 and MA12. Leave all project rows open for the full acceptance pass. The [retrospective](cdc-retrospective.md) records a compiler correction, a coverage-tool discrepancy and improvements to the local recipe.

The next increment depends on reviewed D2 comparison mathematics. It owns the note, temperament, cents, optional MIDI projection, command and renderers. Keep the physical series available independently. M2 has no active assignment. Project10 remains open.

## Retained composition clients

Use the [replay guide](slice01-frequency-series/artifacts/README.md) with [the independent probe](artifacts/m-probe.rs) in place of the slice client. The [feature driver](artifacts/feature-clients.rs) takes the resulting consumer output directory, extracted mt-rs crate, unpacked stable provider and probe source, in that order. Use absolute paths and a fresh output directory from the runner. Select the toolchain explicitly. Both profiles run with each feature choice.

```text
rustc --edition 2021 artifacts/feature-clients.rs -o BUILD/feature-clients
BUILD/feature-clients MT_OUT MT_OUT/dist/music-comp-mt-0.8.0 DM_OUT/dist/music-comp-discrete-maths-0.1.0 M_ARC/artifacts/m-probe.rs
```
