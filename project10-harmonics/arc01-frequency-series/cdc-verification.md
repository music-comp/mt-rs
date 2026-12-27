# M1 Arc01 independent composition verification

Author: Sol, fresh pair reviewer `sol_pair_gate`, OpenAI GPT-6.1 Sol High. Date: 27 December 2026. Implementer: Luna, OpenAI GPT-6 Luna High. This reviewer authored no production changes, changed no canonical planning records and performed no external actions.

**Verdict: PASS for A1–A4; no outstanding findings.** The exact D1 → M1 pair supports local close of consumer Arc01. The coordinating CDC owns canonical acceptance. Project10 stays open and M2 has no assignment from this review.

## Exact inputs and slice reconciliation

| Component | Base | Reviewed commit | Tree |
| --- | --- | --- | --- |
| D1, music-comp-discrete-maths 0.1.0 | `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` | `a5914c38efcb53fa9af9e041984ba71f25ebdd3f` | `0a430032d400bf6f4214227913150ffb62f4e36e` |
| M1, music-comp-mt / music-comp-mt-cli 0.8.0 | `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` | `e4bae9d9682772cbe9a1b92d96c12d298082ca54` | `7282a0150645c1eb927b762a6f20f2cbc398eb33` |

Read both arc plans/ledgers, both Rust-only repository instructions, and the M1 assignment confirmed at planning `42d46d3`. Reconciled every provider slice row and its independent verification at `66cb18b482a2804a9a6554550fc754ad47921112`, and every consumer slice row and its independent verification at `cddbc5fa65548b25d8760da961bf1b2c98cb9f41`. Both S1–S5 sets are closed at those exact cutoffs. Reviewed all five M1 changed paths and the complete five-path D1 diff, then compared the coordinator's closing drafts against personally reproduced evidence.

M1 changes the acoustics module, its public export, integration tests, README and isolated development guide. It preserves existing manifests, versions, features, canonical lockfile, CLI, tuning and note behavior. Both feature source worktrees remained clean after this review.

## A1–A4 disposition

| Row | Verdict | Independently established evidence |
| --- | --- | --- |
| A1 · Child scope | PASS | Closed S1–S5 reconcile with the exact source and API. `HarmonicSeries` owns immutable rows, borrows its partial slice, defaults to 16 and checks the documented 65,536-row policy before collection. Both arithmetic operations delegate directly to D1. The positive-index invariant justifies the internal NonZero conversion. The five-file scope introduces no CLI, MIDI policy, serialization or tuning change. |
| A2 · Series composition | PASS | The independent packaged Rust client validates every ordered partial for several fundamentals and counts through 65,536, using direct floating products and separately derived integer fractions. It verifies 110 Hz partials 1/3/7/16, inclusive terminal rows, off-grid and subnormal Hz, retained registers at 3/6/12, default behavior, distinct typed errors and documented validation precedence. The same public calls pass with no optional features, midi, serde and both, under debug and release on each compiler. |
| A3 · Dependency integrity | PASS | Both fresh consumer runs select the same stable D1 archive/extraction with the exact digest below. Structured Cargo metadata confirms one provider at that path for the source workspace and installed staged CLI; staged installation also selects the unpacked mt-rs library. Packaged VCS identities, source/README/test comparisons and byte-identical unpacked compiler outputs agree with the pair. A fresh execution of the documented relative-parent patch recipe reproduces the exact provider digest and resolved metadata, then passes harmonics tests. |
| A4 · Continuity | PASS | Both actual compilers pass complete debug/release workspaces, warning-denied lint/docs, rustdoc and README clients, isolated public feature clients and staged installation. Eight installed CLI cases match an identified pre-feature staged binary byte-for-byte. The exact diffs pass whitespace checks. Local staging, remaining standing project obligations and the stop before M2 remain explicit. |

## Fresh execution matrix

| Check | Stable | MSRV |
| --- | --- | --- |
| Asserted rustc / Cargo | 1.101.0 / 1.101.0 | 1.91.0 / 1.91.0 |
| fmt, locked all-target/all-feature workspace Clippy with denied warnings, warning-denied docs | pass | pass |
| Complete debug and release workspace | 1,078 tests + 59 doctests per profile | 1,078 tests + 59 doctests per profile |
| Existing library unit tests without defaults / midi / serde | 109 / 114 / 112 | 109 / 114 / 112 |
| Staged library/CLI archives, CLI installation and `--help` | pass | pass |
| External packaged README examples | 28 | 28 |
| Independent packaged series probe | pass | pass |
| Isolated public clients with features [], [midi], [serde], [midi,serde], debug and release | all eight pass | all eight pass |
| Prior installed CLI status, stdout and stderr | eight exact matches | eight exact matches |

Every listed process exited zero. These are fresh runs under `/private/tmp/acoustic.QN7DPH7s/gate`, not a restatement of slice reviewer results. The main replays explicitly selected their toolchains and asserted effective versions, retaining the earlier correction that RUSTUP_HOME alone does not select the MSRV compiler.

The retained [public probe](artifacts/m-probe.rs) imports only the consumer API. It computes expected fractions independently, preserves direct Hz bit patterns and checks invalid finite/nonfinite frequencies, signed zero, invalid counts, adjacent resource limits, largest valid finite products and overflow. It compares the four error variants and their fields and checks invalid-frequency/count/overflow precedence. Production source confirms all failures precede row construction.

The retained [feature client driver](artifacts/feature-clients.rs) builds fresh package clients whose dependency uses `default-features=false` plus exactly the requested feature list. Each client runs the retained series probe in debug and release. This prevents CLI feature unification from hiding an unsupported raw library configuration. The full all-feature workspace and the separate existing-library unit suites provide the additional regression coverage stated above; this table does not claim the entire integration suite was independently repeated under every feature subset.

Eight real command comparisons covered help, C-major scale, C chord, OTH identify from registered names, identify from MIDI, dyad identify, OTH export and JSON geodesic distribution. The baseline source pin was confirmed as `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`; its already staged binary was executed afresh for comparison. The baseline binary was not rebuilt by this fresh reviewer.

The documentation recipe was executed with Rust orchestration and the documented direct Git/Cargo/archive tools and relative `.cargo/config.toml`. It rebuilt the exact stable D1 archive, verified VCS metadata, selected one unpacked provider by parsed package metadata and passed all four harmonics integration tests. No tracked or personal configuration was changed.

## Package identity and boundary

| Archive | Stable SHA-256 | 1.91.0 SHA-256 |
| --- | --- | --- |
| music-comp-discrete-maths-0.1.0.crate | `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea` | `9be042ed07201f1a3a2ae152c818df8ce6e713059fd8fe687793db51fe211e47` |
| music-comp-mt-0.8.0.crate | `3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975` | `14b27a5b97741745213ca4f37903fed4192ebbeb3e08bb5666ad41967e342782` |
| music-comp-mt-cli-0.8.0.crate | `8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd` | `39f87b4016d5ec7e318ed2cdc93bd34ede2f6964730d557aeb2c730aef5ba46f` |

Both consumer compiler runs used `/private/tmp/acoustic.QN7DPH7s/gate/d-stable/dist/music-comp-discrete-maths-0.1.0`, extracted from the recorded stable archive. They did not substitute the separately packaged MSRV provider. All three packages have byte-identical unpacked directories across compilers despite distinct compressed archive digests. Packaged source and README match the pins; every packaged library test byte also matches. All VCS records name the reviewed commits and expected package subpaths.

Consumer packaging uses disposable lockfiles and scoped overrides with `--allow-dirty --no-verify`, then compiles and exercises the actual unpacked packages through external clients and the installed command. The existing offline cache was reused. This proves local staged composition, not newly isolated Cargo-home checkpoint resolution, registry availability, hosted CI or release readiness. The current published dependency at the same version lacks the new operations. Coverage measurements and separate integration-watch work belong to coordinator evidence; this reviewer did not rerun them.

MA01 and the numerical portion of MA08 have direct local evidence. Feature/package compatibility supplies evidence for the applicable parts of MA11–12. The full project/checkpoint criteria remain open, and Project04 also remains open. Note input, temperament, cents, MIDI projection, CLI/renderers and later provider increments receive no acceptance or execution authority from this Arc01 review.

## Retained artifacts and temporary evidence

Durable fresh composition artifacts are [artifacts/m-probe.rs](artifacts/m-probe.rs) and [artifacts/feature-clients.rs](artifacts/feature-clients.rs); the sibling provider arc retains `artifacts/d-probe.rs`.

Use the [slice replay guide](slice01-frequency-series/artifacts/README.md) with the composition probe as its final consumer argument. The executed form was `/private/tmp/acoustic.QN7DPH7s/verified OUT consumer SOURCE STABLE_D1 PROBE`, using fresh output directories and explicit stable or 1.91.0 selection. The feature driver takes absolute paths to OUT, the unpacked consumer library, the same stable D1 extraction and the retained probe, in that order. It creates fresh `features-*` clients inside OUT and runs each profile.

Temporary raw logs are `m-{stable,msrv}.log`, `m-{stable,msrv}-features.log`, `m-{stable,msrv}-cli.log` and `doc-recipe.log` under `/private/tmp/acoustic.QN7DPH7s/gate`; the provider logs are in the same temporary directory. The CLI comparison and documentation replay helpers and their build manifests are temporary evidence, not extra canonical deliverables. No unresolved finding remains to carry into a corrective iteration.
