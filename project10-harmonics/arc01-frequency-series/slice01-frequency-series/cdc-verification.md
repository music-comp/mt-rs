# M1 independent CDC verification

Author: Sol, assigned independent CDC, OpenAI GPT-6.1 Sol High. Date: 27 December 2026. Implementer: Luna, OpenAI GPT-6 Luna High. This reviewer made no production or canonical planning edits.

**Verdict: PASS; no outstanding blocking findings.** Recommend local acceptance of S1–S5 and submission of this exact pair to the fresh composition reviewer. No M2, project closure, release or publication is implied.

## Exact pair and scope

- Consumer base: `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`.
- Consumer pin: `e4bae9d9682772cbe9a1b92d96c12d298082ca54`; tree `7282a0150645c1eb927b762a6f20f2cbc398eb33`.
- Provider pin: `a5914c38efcb53fa9af9e041984ba71f25ebdd3f`; tree `0a430032d400bf6f4214227913150ffb62f4e36e`; version 0.1.0.
- Selected provider archive SHA-256: `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea`.
- Actual provider directory in both compiler runs: `/private/tmp/acoustic.QN7DPH7s/d1-stable/dist/music-comp-discrete-maths-0.1.0`.
- Contract: approved planning `42d46d3`, Project10 M1, MA01 / numeric MA08 / relevant MA11–12, Arc01 and slice S1–S5; D1 slice accepted at planning `66cb18b`.

Verified the chosen provider digest, VCS metadata and equality with the independently reviewed D1 files. Read every final changed file: acoustics model, harmonics tests, export, README and development guide. The five-file patch preserves manifests, features, canonical lockfile, CLI source, prior APIs and release branches. The source worktree remained clean.

Production delegates both arithmetic operations to D1. Input validation precedes allocation; the documented 65,536-row bound is a resource policy. The internal NonZero conversion is justified by the reviewed provider's positive-index invariant. Errors expose consumer types only. Partial numbering and actual Hz preserve register independently of the reduced ratio.

## Executed evidence

All five independent processes exited zero: `m-stable.log`, `m-msrv.log`, `m-stable-extra.log`, `m-msrv-extra.log`, and `m-recipe.log` in the temporary verification directory. The probes and Rust orchestration are `m-probe.rs`, `m-extra.rs` and `m-recipe.rs`; their [standalone build and lockfile](artifacts/README.md) are retained.

Both main runs used `/private/tmp/acoustic.QN7DPH7s/verified OUT consumer SOURCE PROVIDER m-probe.rs`, with OUT=`/private/tmp/acoustic.QN7DPH7s/sol/m-stable` or `m-msrv`, SOURCE the `feature-harmonics` worktree, and PROVIDER the selected directory above. Stable used `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable`; MSRV used `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0`. Effective versions were asserted, preserving the D1 toolchain-selector correction.

| Check | Stable | MSRV |
| --- | --- | --- |
| Effective rustc / Cargo | 1.101.0 / 1.101.0 | 1.91.0 / 1.91.0 |
| fmt, locked workspace/all-target/all-feature Clippy, warning-denied docs | pass | pass |
| Complete debug and release workspace | 1,078 tests + 59 doctests per profile | 1,078 tests + 59 doctests per profile |
| Existing library tests, no defaults / midi / serde | 109 / 114 / 112 passed | 109 / 114 / 112 passed |
| Staged library/CLI archives, installation, README client | pass; 28 README doctests | pass; 28 README doctests |
| Isolated packaged clients, actual features [], [midi], [serde], [midi,serde] | all pass, debug and release | all pass, debug and release |
| Dedicated harmonics integration target under all four feature sets | 4 tests each | 4 tests each |

Parsed Cargo metadata for source, installed CLI and each isolated feature client. Each resolves one provider at the selected unpacked path; isolated clients also resolve the unpacked library and exactly the requested active features. This avoids CLI feature unification masking a library defect. The runner and additional comparisons verified packaged source, tests and README bytes. Both archives' VCS records name the consumer pin.

## Slice disposition

| Row | Independent evidence |
| --- | --- |
| S1 | Each oracle execution verifies 209,189 ordered rows, direct-product Hz bit patterns and exact integer ratio witnesses. Covers default 16, explicit 1/3/16, 110 Hz rows 1/3/7/16, off-grid fundamentals, all indices through 4096, maximum count and distinct rows 3/6/12 sharing 3/2. |
| S2 | Invalid finite/nonfinite frequencies, signed zero, zero/excessive/u32::MAX counts, adjacent resource limits, subnormals, maximum finite Hz and product overflow. Four error categories and documented precedence checked. Source confirms failure before row construction. |
| S3 | Both provider operations are called directly; no local floating product, GCD or ratio calculation in production. Archive digest and exact resolved paths verified. Expected values use independent arithmetic in the client. |
| S4 | Full workspace regressions plus four isolated feature clients on both compilers. Installed --version, --help, OTH identify by registered names and MIDI, and OTH name outputs match the pre-feature staged binary byte-for-byte, including stderr. Baseline package VCS pin is `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. |
| S5 | External README/rustdoc clients and staged installation passed. Fresh documented recipe replay rebuilt the exact selected D1 digest, used the documented relative Cargo configuration, parsed its single-provider metadata and passed harmonics tests. No machine-specific tracked override or lockfile change. |

One pre-pin documentation finding was resolved: shell orchestration conflicted with Rust-only automation. The final recipe uses direct standard tools and declarative TOML, with explicit branch selection. Its executable replay used Rust orchestration in reviewer scratch. `git diff --check` passed. No open source findings remain.

## Staged archive digests and limits

| Archive | Stable SHA-256 | 1.91.0 SHA-256 |
| --- | --- | --- |
| music-comp-mt-0.8.0.crate | `3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975` | `14b27a5b97741745213ca4f37903fed4192ebbeb3e08bb5666ad41967e342782` |
| music-comp-mt-cli-0.8.0.crate | `8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd` | `39f87b4016d5ec7e318ed2cdc93bd34ede2f6964730d557aeb2c730aef5ba46f` |

Unpacked consumer directories are byte-identical across compilers; archive bytes remain separately identified. Packaging deliberately used disposable lockfiles and scoped overrides for an unpublished dependency. Existing offline cache was reused. These are local staged results, not registry resolution or hosted CI evidence. Coverage is the coordinator's separate gate, not a claim of this review. Fresh pair composition and the later project/checkpoint obligations remain outside this slice verdict.
