# Verifying the comparison API

[The coordinator client](m-proof.rs) tests all 128 MIDI numbers as registered names and note inputs, accidental carries in both directions, malformed and extremely high or low input, and a complete 65,536-row analysis at A4 = 415 with conventional MIDI enabled. [The reference calculations](fixtures.rs) distinguish A2 = 103.75 from A3 = 207.5 at that reference and give the equal-tempered witnesses used in the command tests.

Use the [Arc01 runner instructions](../../../arc01-frequency-series/slice01-frequency-series/artifacts/README.md) with the current slice’s consumer pin, the stable D2 archive and this slice’s probe. Use fresh target directories for each run and set `RUSTUP_TOOLCHAIN` to `stable` or `1.91.0`. To reproduce Sol’s independent checks, pass [m-probe.rs](m-probe.rs) in place of the coordinator client and compile [the additional driver](m-extra.rs). It builds clients with individual feature sets, including [the schema check](m-json.rs) when serde is enabled. Supply absolute paths.

```text
rustc --edition 2021 m-extra.rs -o BUILD/m-extra
BUILD/m-extra MT_OUT THIS_ARTIFACTS_DIRECTORY BASELINE_MT_OUT/installed/bin/mt
rustc --edition 2021 fixtures.rs -o BUILD/fixtures
BUILD/fixtures
```

Use the recorded pre-feature 0.8.0 binary for the baseline. The typed comparison client computes its own independent reference using direct powers and logarithms on ordinary values. For JSON round trips, read the emitted numeric token precisely. Deserializing to an intermediate JSON value can introduce a last-bit rounding difference.
