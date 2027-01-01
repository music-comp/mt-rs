# Walk through a harmonic space

Build a C Ionian seventh-chord space, move from Dm7 to Fmaj7 to Am7 and
back to Fmaj7, then hold. The walk records catalogue indices and keeps the
original chords and relation available for inspection.

## Run the study

Use Rust 1.91 or newer. From a checkout containing this feature, run

```sh
cargo run --locked -p music-comp-mt --example harmonic_walk
```

The start is index 1 (D), with choices 3 and 6. The moves reach F, A and F.
The hold adds a second visit to index 3. The indices are `[1, 3, 5, 3, 3]`
and the last step has equal endpoints. The program also prints the steps
and `OneClassApart`, the rule used to connect the chords.

## Build a caller

Create a fresh Cargo project with `cargo new my-walk` and change into it.
In `Cargo.toml`, add the following dependency, replacing the path with the
absolute path to your checkout's `crates/mt` directory. This uses the local
candidate until the feature is released.

```toml
[dependencies]
music-comp-mt = { path = "/path/to/mt-rs/crates/mt" }
```

Replace `src/main.rs` with

```rust
use music_comp_mt::{
    harmony::{CommonPracticeSpace, DiatonicRelation, HarmonicWalk},
    scale::Mode,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = CommonPracticeSpace::sevenths(
        "C".parse()?, Mode::Ionian, DiatonicRelation::OneClassApart,
    )?;
    let mut walk = HarmonicWalk::new(space, 1)?;
    assert!(walk.choices().contains(&3));
    for destination in [3, 5, 3] {
        walk.advance_to(destination)?;
        println!("{}: {}", walk.current_index(), walk.current().root);
    }
    assert!(walk.hold().is_hold());
    assert_eq!(walk.indices(), [1, 3, 5, 3, 3]);
    assert_eq!(walk.steps().len(), 4);
    assert_eq!(walk.space().relation(), DiatonicRelation::OneClassApart);
    Ok(())
}
```

Run `cargo run`. It prints `3: F`, `5: A` and `3: F` on separate
lines. The original chord is borrowed through `current()`. Use `space()`
to inspect the original degree catalogue and its relation. Choices are
ascending zero-based indices. Equal musical content at different indices
still identifies distinct catalogue occurrences.

`advance_to` rejects an out-of-range index with `InvalidIndex` and a
non-neighbour, including the current index, with `NotAdjacent`. Either
error leaves the walk unchanged. Call `hold()` to record a repeated visit
without using a graph edge. A walk retains its complete finite history.

Predict what happens if you replace the first destination with 1. Try it
and inspect the returned error and unchanged indices. Then restore the
destination and compare the explicit hold with the rejected self-move.
