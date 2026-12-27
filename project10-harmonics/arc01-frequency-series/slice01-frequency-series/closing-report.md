# M1 · CC proposed close

## Intake and identity

Source base 99dfc2d3467dce4cdadc79dd3065912e9bc434d5, clean feature/harmonics. Read the 42d46d3 assignment, plans, ledgers, repository instructions, Rust guidelines, source exports, manifests, README, development guide and reviewed D1 module/tests.

Candidate e4bae9d9682772cbe9a1b92d96c12d298082ca54, tree 7282a0150645c1eb927b762a6f20f2cbc398eb33. Clean feature/harmonics. Only the five assigned files changed. Canonical manifest and lockfile remain unchanged.

D1 a5914c38efcb53fa9af9e041984ba71f25ebdd3f, tree 0a430032d400bf6f4214227913150ffb62f4e36e, version 0.1.0. Verified the supplied archive SHA-256 36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea and its VCS metadata. A fresh local clone packaged the same digest. The disposable parent Cargo configuration selects its unpacked source. The tree shows the intended single provider, and locked metadata is saved under luna-m/metadata.json.

## Proposed slice evidence

| Row | Evidence |
| --- | --- |
| S1 | Owned series defaults to 16 and retains each number, direct Hz and exact reduced fraction. Tests cover 110 Hz rows 1, 3, 7, 16, counts 1 and 3, 3/6/12 with identical fractions, 4096 independently reconstructed ratios and off-grid 0.1 Hz. |
| S2 | Validate fundamental, count and upper bound before obtaining the checked provider iterator and allocating. Test adjacent limits, u32::MAX, NaN, infinities, zero, negative, subnormal and overflow. Error text includes requested and allowed counts. |
| S3 | Production delegates to D1 multiples and NonZeroU32 octave reduction. No local multiplication or ratio arithmetic. The external-facing tests use independent integer reconstruction. |
| S4 | Stable 1.101.0 and Rust 1.91.0 each passed all four harmonics feature combinations, release harmonics, fmt, workspace all-target/all-feature Clippy with warnings denied, and workspace docs with warnings denied. Full prior API and CLI regression and packaged-client checks remain for independent review. |
| S5 | Runnable rustdoc and README example added. The development guide gives direct Git/Cargo commands and a declarative relative-path patch in a disposable parent directory. Exercised clone, package, digest, extraction, relative patch, tree and harmonics test. The published dependency cannot supply this development API. |

## Commands and scope

Offline isolated targets under /private/tmp/acoustic.QN7DPH7s/luna-m. Each toolchain ran cargo fmt --all -- --check, cargo clippy --locked --workspace --all-targets --all-features -- -D warnings, cargo test --locked -p music-comp-mt --test harmonics with no defaults, midi, serde and all features, cargo test --locked --release -p music-comp-mt --test harmonics, and RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features. All passed. git diff --check passed. Cargo tree and locked metadata used the disposable override and lockfile.

The first draft of the development recipe used shell variable orchestration. CDC identified the Rust-only instruction concern. It was replaced before commit with direct standard-tool commands and declarative TOML, including explicit branch selection. The relative path configuration was tested successfully.

## Bubble-up

Request independent review of this source pin, package and README replay, full workspace and CLI regression, and the paired distribution boundary. No CLI, tuning, serialization, release, remote or planning changes were made. No M2 work started. S1–S5 are proposed for review and remain subject to independent acceptance.

## Coordinator decision · 27 December 2026

S1–S5 accepted on `e4bae9d` after [independent verification](cdc-verification.md). See the [review retrospective](cdc-retrospective.md), [Rust clients and reproduction guide](artifacts/README.md) and [actual 110 Hz output](artifacts/series-110.txt). The library retains the fundamental as partial 1, physical frequencies as direct f64 products and octave ratios as exact pairs. The upper bound of 65,536 limits storage to approximately two MiB of rows. It is a policy of this owned result. The lazy provider keeps its full positive u32 range.

The independent recipe check and my direct run each selected the intended single provider and passed the harmonics integration suite. At the reviewed pair I checked five maximum-length series on each compiler, including a subnormal, with 327,680 index, fraction and product checks per run. Both builds reproduced the 16-row example. Both installed binaries returned identical stdout, stderr and status to the release baselines on eight commands, including `mt oth identify --dyads E B C G` and geodesic distribution in JSON.

My stable coverage check used cargo-llvm-cov 0.9.4 in scratch. Fresh runs passed the unchanged 90% workspace gate at 96.83% on the original and candidate revisions. The acoustics module covered 54 of 56 measured lines. The older installed 0.6.21 tool undercounted instrumented code on this compiler. See the arc retrospective for the comparison.

The documentation correction during implementation removed shell automation from the recipe. I also made the archive of review programs its own Cargo workspace after a trial build picked up the enclosing mt-rs manifest. Its locked offline build now succeeds inside planning. No change to the enclosing repository configuration was needed. Project-level acceptance awaits the complete series of increments.
