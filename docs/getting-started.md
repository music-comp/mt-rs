# Why does the seventh harmonic of A2 sound flat against G5?

Play A2, then G5. The seventh partial of that A falls close to the G
on an equal-tempered piano. How close? Measure the difference in cents,
where 100 cents make one equal-tempered semitone. You need Rust 1.91
or newer and Git.

## Create an application

```sh
cargo new harmonic-study
cd harmonic-study
```

Replace the contents of `Cargo.toml` with the following. The application
uses the pinned development revision and the provider revision used by the
release branch. The patch belongs in the application’s root manifest. Remove
it after the provider is published and the dependency graph is updated.

```toml
[package]
name = "harmonic-study"
version = "0.1.0"
edition = "2021"

[dependencies]
music-comp-mt = { git = "https://github.com/music-comp/mt-rs.git", rev = "0ff677bd97f293fceab41462f23958ca4fe652f2" }

[patch.crates-io]
music-comp-discrete-maths = { git = "https://github.com/music-comp/discrete-maths.git", rev = "39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b" }
```

## Read the seventh partial

Replace `src/main.rs` with this program.

```rust
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = HarmonicOptions {
        max_partial: 7,
        ..HarmonicOptions::default()
    };
    let analysis = HarmonicAnalysis::from_note("A2", options)?;
    let seventh = &analysis.series[6];
    println!("Partial {}: {} Hz", seventh.partial, seventh.frequency_hz);
    println!(
        "Ratio {}/{}",
        seventh.reduced_ratio.numerator, seventh.reduced_ratio.denominator
    );
    println!(
        "{}{} {:+.2} cents",
        seventh.note.name, seventh.note.octave, seventh.deviation_cents
    );
    Ok(())
}
```

```sh
cargo run
```

The program prints

```text
Partial 7: 770 Hz
Ratio 7/4
G5 -31.17 cents
```

With A4 at 440 Hz, A2 is 110 Hz. Partial 7 sounds at 7 × 110 = 770 Hz.
To place that interval within one octave of A2, halve the frequency
twice. The ratio to the fundamental goes from 7/1 to 7/2 to 7/4.
The original partial is still 770 Hz. The nearest
12-tone equal-tempered note is G5, about 784 Hz. The negative cents value
means the physical partial is about 31 cents below that G5.

The series starts at partial 1, while Rust indexing starts at zero.
Using `series[7]` would select partial 8, and would fail if only seven
partials were requested.

## Predict and check

Change `analysis.series[6]` to `analysis.series[2]` and rename `seventh`
to `partial` throughout the program. Predict whether the third partial lies
above or below its nearest equal-tempered note. Run `cargo run` again.
The result is 330 Hz, ratio 3/2 and E4 at +1.96 cents. The pure fifth lies
slightly above the equal-tempered fifth.

For more tuning comparisons, run the [pure fifths study](../crates/mt/examples/pure_fifths.rs)
or explore the [runnable studies](examples.md).
