# Replaying the musical comparisons

Use the [Arc01 package replay](../../../arc01-frequency-series/slice01-frequency-series/artifacts/README.md) with the source pins in the [slice report](../closing-report.md) and the stable D3 archive. Supply the [coordinator probe](m-proof.rs) or the [independent client](m-probe.rs) as the final consumer argument. Check Cargo’s resolved provider and lockfile in each disposable output. Run with an isolated Cargo home and explicitly select each Rust toolchain.

The coordinator oracle ranks neighbouring levels over a bounded register for six distinct fundamentals, verifies the source Partial is unchanged, compares an explicit table to the existing equal-tempered path and checks the fifths independently. For the installed CLI and five feature combinations use the [existing Rust witnesses](../../../arc02-harmonics-command/slice02-harmonics-command/artifacts/README.md). Regenerate the development guide’s examples from the extracted library under the temporary override. Do this on a fresh copy to keep the archive’s extracted files available for comparison.

## The four pitches

Start at C3 with A4 = 440. The actual frequencies of partials 1, 3, 9 and 27 are multiples of the same fundamental. Lower those four sounds by 0, 1, 2 and 3 octaves respectively. Each successive frequency is now exactly 3/2 of its predecessor in the mathematical model.

| Partial | Octaves down | Ratio to C3 | Pitch | Offset from 12-EDO |
|---|---|---|---|---|
| 1 | 0 | 1/1 | C3 | 0 cents |
| 3 | 1 | 3/2 | G3 | +1.955 cents |
| 9 | 2 | 9/4 | D4 | +3.910 cents |
| 27 | 3 | 27/8 | A4 | +5.865 cents |

The last A is about 441.493141 Hz. Its single-octave ratio 27/16 would give A3. Both notes have the same cents offset. Only the registered ratio puts A above D in the rising stack. A conventional MIDI note number alone would identify the key and discard the accumulated tuning difference.

Compare the [independent calculation](fifths-oracle.txt) with the [packaged stack](pure_fifths.txt) and [unequal grid](periodic_harmonics.txt). Reproduce the first with the standalone [Rust witness](fifths-oracle.rs).

```text
rustc --edition 2021 fifths-oracle.rs -o BUILD/fifths-oracle
BUILD/fifths-oracle
```

## Slice review

Use fresh paths with each compiler. `D3_DIR` is the unpacked stable provider, `M3_OUT` an output from the package runner, `M2_OUT` the accepted Arc02 output and `MT_CHECKOUT` the pinned source. The [feature and examples driver](m-extra.rs) creates a new copy for building examples. Pass `examples-only` as an optional third argument to isolate the two packaged examples, as in Sol’s run. The [CLI check](cli-parity.rs) compares the previous and current commands, including status and both streams. The [archive check](package-audit.rs) takes a committed checkout, one unpacked crate, its source prefix and its other compiler build.

```text
rustc --edition 2021 m-extra.rs -o BUILD/m-extra
BUILD/m-extra M3_OUT D3_DIR
rustc --edition 2021 cli-parity.rs -o BUILD/cli-parity
BUILD/cli-parity M2_OUT/installed/bin/mt M3_OUT/installed/bin/mt
rustc --edition 2021 package-audit.rs -o BUILD/package-audit
BUILD/package-audit MT_CHECKOUT STABLE_OUT/dist/music-comp-mt-0.8.0 crates/mt FLOOR_OUT/dist/music-comp-mt-0.8.0
BUILD/package-audit MT_CHECKOUT STABLE_OUT/dist/music-comp-mt-cli-0.8.0 crates/mt-cli FLOOR_OUT/dist/music-comp-mt-cli-0.8.0
```

To exercise both formatted error variants and their causes, copy [error-context.rs](error-context.rs) into `M3_OUT/client/src/bin/` after the normal replay. Run `cargo run --locked --offline --bin error-context` from that client. The 16-partial test uses a very short period to exceed the index range after several valid rows. It verifies a typed error and preservation of the input. This external check is separate from the workspace coverage measurement.

To count test executions in the package and feature logs, compile [log-summary.rs](log-summary.rs) with `rustc --edition 2021` and supply one or more complete log paths. The count sums successful native suite summaries. A test executed under two configurations contributes twice.
