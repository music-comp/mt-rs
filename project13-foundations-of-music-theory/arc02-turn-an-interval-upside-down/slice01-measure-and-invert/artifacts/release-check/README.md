# Compatibility of interval operations

The [Rust client](src/main.rs) supplies the same inputs to the extracted candidate and the 0.9.0 registry crate. It compares the full debug representations of intervals, returned notes and errors, and compares the compound predicate directly. It does no interval arithmetic.

- Check each byte-valued semitone count with `from_semitone`. Also place it into a raw major-second value, intentionally inconsistent for most counts, and compare `simple`, `invert` and `is_compound`.
- Check pitch-only `between` for all ordered pairs formed by the seven letters and every `i8` alteration. This includes heavily altered spellings for which naming fails.
- Repeat every byte-valued move in both directions from each letter with natural, single, double and extreme alterations at octaves 0, 1, 4, 254 and 255. Compare octave errors as well as successful notes.

The pre-change run used the local `release/0.10.x` source at `a1f49957`. All three checks agreed with 0.9.0. Agreement only establishes compatibility for those observations. The new written operations need independent musical expectations, especially at the tritone.

To reproduce against a candidate, run `cargo package --offline --locked -p music-comp-mt` from the repository root. From this directory run `cargo run --offline --locked` and `cargo run --offline --locked --all-features`. The relative path in the manifest assumes the usual planning checkout under `.worktrees/planning`.
