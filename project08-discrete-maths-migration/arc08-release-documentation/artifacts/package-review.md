# Package and reader review · 29 December 2026

Reviewed `3003eda0bf17c265c0f58c0d94f10fe72e0a7a2f`, tree `3c768b5c860f726c097676e9db09cd224057bf7d`. Both manifests still say 0.8.0. These previews cannot be published as 0.8.0.

The [original run](https://github.com/music-comp/mt-rs/actions/runs/52577230236) at `0ff677bd` passed all five non-Mac jobs. GitHub reported that no hosted Mac runner acquired the job within 15 minutes. Both local architectures passed all six suites. Duncan authorised a Linux-only workflow. We cancelled the queued retry and pushed just that workflow adjustment. The [replacement](https://github.com/music-comp/mt-rs/actions/runs/52580432118) passed 4/4 at `f9e22c9f` including coverage, lint, docs and tests on stable and 1.91.0. The documentation revisions remain local.

## Package checks

Run the [Project04 replay](https://github.com/music-comp/discrete-maths/blob/planning/project04-acoustics/arc04-exact-interval-arithmetic/artifacts/replay.md) in consumer mode without the optional probe against the extracted stable 0.2.0 package from discrete-maths `28aeffd`. Both toolchains on Apple Silicon passed Cargo formatting, warning-denied Clippy and rustdoc, all-feature debug and release suites, library units without defaults and with MIDI and serde separately, metadata checks, archive extraction, installed CLI and external README doctests. The local consumer package step used `--allow-dirty --no-verify` with temporary dependency resolution in a detached clone. The runner then checked actual archive contents and installed the CLI with path overrides to both extracted libraries. Each resolution selected one maths provider. Neither the shipped lock nor manifests gained a path or Git override.

| Rust | Library archive SHA-256 | CLI archive SHA-256 |
|---|---|---|
| 1.91.0 | `874016506dca6a487e24c88c14c5340c74e7d0e3ad9571128ec2eeb4fcdf3af1` | `d30c26c00534dcc52cb4c73d12f61d7bff3a1217d466448499f24d1f6c09f51d` |
| 1.95.0 | `3e851bb09a96cc6e53d70d6110fd99667e61c2c5532311510e01dbc9bff92748` | `c6db982b407fa0dda1ff6a968c4a53f53c94515171da5ae33b58030b9986671b` |

Extracted files matched across compilers. Both packages contained the same README. Both installed binaries returned C Ionian through the upper C, A2 partial 7 at 770 Hz and −31.17 cents from G5, and C⟨5⟩/D for D3 A3 G4 C5. The field manual's 110 Hz comparison at A4 = 415 Hz placed 330 Hz above F4 by 3.23 cents and above MIDI E4 by 1.96 cents.

## Literal programs

Use [reader.rs](reader.rs) with absolute inputs, cached dependencies and an output path that does not exist. Repeat with RUSTUP_TOOLCHAIN selecting each compiler. DM_PACKAGE and MT_PACKAGE are extracted libraries. MT_SOURCE is the matching checkout containing the guides linked from both packages.

```sh
rustc --edition 2024 reader.rs -o reader
./reader OUTPUT DM_PACKAGE MT_SOURCE MT_PACKAGE
```

Each compiler executed all 34 Rust fences in the two READMEs, two getting-started guides and two advanced studies as independent main programs with warnings denied. The mt-rs client used default features. It reproduced the printed seventh partial and the third partial at 330 Hz, 3/2, E4 +1.96 cents. Two earlier examples passed rustdoc but relied on its automatic wrapping. The literal check now covers explicit entry points for both.

Repeat the public link checks after pushing. After discrete-maths publication, remove the temporary overrides and repeat the registry and package checks on the release versions before publication.
