# Two ways to tune E–B

[First local UAT run](pair.md) · [External Rust study](harmonic-dyads.rs) · [Project11](../../project-plan.md)

Take C3 as the fundamental. Octave-reduce partials 1 and 3 for C–G and 9 and 27 for D–A. Now choose the last fifth in two ways.

| Partials | E relative to C | B relative to C |
|---|---|---|
| 5 and 15 | 5/4 | 15/8 |
| 81 and 243 | 81/64 | 243/128 |

Both are pure fifths. Continuing the chain of fifths raises **both** pitches by 81/80, about 21.506 cents. The two pairs still map to E–B on a 12-EDO grid. The difference is audible in principle even though the pitch-class reading is unchanged.

The client calculates the ratios from `HarmonicSeries`, projects them through `EqualDivision` and finds D–A among the seven common neighbours of C–G and E–B in `DyadSpace`. Combining successive pairs gives C G D A and D A E B. The T/I action on this orbit has exactly two transporters between those sets. T₂ gives D A E B in order. I₁₁ gives B E A D. The last result concerns projected pitch classes. Neither map specifies acoustic tuning.

## Reproduction

Use the candidate pair in [the receipt](pair.md) and the UAT setup in `docs/discrete-maths-development.md` on the consumer branch. In a separate external Cargo project copy `harmonic-dyads.rs` to `src/main.rs`. Point the library path at the extracted consumer package and the patch at the same extracted provider used by the workspace.

```toml
[package]
name = "harmonic-dyads"
version = "0.0.0"
edition = "2024"

[dependencies]
music-comp-mt = { path = "/path/to/music-comp-mt-0.8.0", features = ["midi", "serde"] }
music-comp-discrete-maths = "0.2.0"

[patch.crates-io]
music-comp-discrete-maths = { path = "/path/to/music-comp-discrete-maths-0.2.0" }
```

Run `cargo generate-lockfile --offline` with cached dependencies. Confirm a single provider using `cargo tree --locked -i music-comp-discrete-maths`. Run `cargo run --locked`, `cargo run --release --locked` and `cargo clippy --locked -- -D warnings`. This study uses both public packages directly as a consumer-side check. The Project11 musical API and independent acceptance remain ahead.
