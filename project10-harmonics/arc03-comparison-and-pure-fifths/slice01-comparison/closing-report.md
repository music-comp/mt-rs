# M3 · Provisional CC evidence

Baseline bded0bbda95b27162ca2d06fe3d0413211e85c54. Candidate m.patch.
Only the isolated clone was modified. The disposable lockfile and parent Cargo
override are excluded from the patch. The feature-only pin selects D3
7b48ba9fde71018741b0deab995296160a6f10f1, tree
b3ac1cdd15d6807ac83e3f13660fab5f6977fa82, stable archive SHA-256
d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff.

| Row | Proposed result | Evidence |
|---|---|---|
| S1 | proposed pass | PeriodicTuning owns validated grid and labels; PeriodicRow retains the complete physical Partial. Equal spacing compared with M2 over 64 ordered partials, including exact ratios and deviations. |
| S2 | proposed pass | periodic_harmonics integration test covers invalid grid and label count, signed seams 76 → 75 and 180 → 200, singleton and exact ties. PeriodicError preserves the provider error. |
| S3 | proposed pass | pure_fifths example obtains C3 through the registered library path, takes physical partials 1, 3, 9, 27 and independently divides by powers of two. Output C3 G3 D4 A4, final 441.493141 Hz and +5.865003 cents. Test independently checks 3/2 steps and cumulative cents. 27/16 is A3, 27/8 is A4. |
| S4 | proposed pass for source tests | Full workspace tests retained M2 CLI and JSON behavior. Installed-package parity remains for independent review. |
| S5 | proposed pending independent acceptance | Both stable 1.101.0 and 1.91.0 passed fmt, locked workspace all-target/all-feature Clippy with warnings denied, warning-denied docs, locked all-feature workspace debug/release tests, both examples and focused no-default/midi/serde/midi+serde tests. Cargo tree shows one provider at the reviewed extracted path. Stable final example lint and fmt passed. Independent packaged examples, installed CLI, coverage and archive identity remain for coordinator and Sol. |

Commands used cargo fmt --all -- --check, cargo clippy --locked --workspace
--all-targets --all-features -- -D warnings, RUSTDOCFLAGS='-D warnings'
cargo doc --locked --workspace --all-features --no-deps, cargo test --locked
--workspace --all-features in debug and release, cargo run --locked -p
music-comp-mt --example periodic_harmonics and --example pure_fifths.
MSRV log is luna-m/msrv-checks.log. Stable checks passed with exit 0.
Only the workspace's disposable lock was refreshed using the parent patch.

The original documentation draft contained a broken relative release-guide
link. It was removed before handoff. The example now explicitly distinguishes
A3 from the rising A4 and prints a signed zero shift correctly. No CLI,
schema, dependency or release version was changed. Label count is checked
after grid validation. Numerical comparisons retain the provider's f64 limits.

## Coordinator decision · 28 December 2026

All five rows accepted on `6f99e5e01ee041ab087848878579f2e09ae17cd0`, tree `db471c38cff9c280f919f2366dcbd54899899601`, parent `bded0bbda95b27162ca2d06fe3d0413211e85c54`. [Independent reproduction](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Evidence and replay](artifacts/README.md)

I accept S1–S5 after the independent review. On stable 1.101.0 and Rust 1.91.0 the package runner passed 2,676 test executions across 35 suites per compiler, followed by 5,323 across 60 suites in each five-configuration matrix. Counts include repeated tests under different profiles and features. All ten established command checks matched the released binary. The installed command passed the [Arc02 checks](../../arc02-harmonics-command/slice02-harmonics-command/artifacts/README.md) on 12,288 rows per compiler. Sol separately compared 49 complete process results to M2 on each compiler.

My external client checked 24,576 irregular rows and 4,096 explicit equal comparisons per compiler, then verified the rising fifths. The two unpacked-example runs produced the same bytes as the fresh development-guide rehearsal, which selected one D3 and changed only its disposable lockfile. The [standalone calculation](artifacts/fifths-oracle.txt) preserves higher precision. Both builds checked the two error displays, nested sources and propagation of a failure partway through a series. These external checks are separate from the 96.71% workspace line coverage (90% gate), with 75.51% in the new wrapper.

The selected D3 archive is `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff`. Cargo metadata matched the intended extraction for both workspace and installation on both toolchains. Package inspection matched 179 tracked library inputs and seven CLI inputs against source. All 184 and 12 files in the respective extracted archives matched across compilers. No release or registry change was made. The independent arc review follows.
