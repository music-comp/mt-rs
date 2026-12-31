# Evidence and replay · 31 December 2026

[Project](../../../project-plan.md) · [Consumer](probe/src/main.rs) · [Locked dependencies](probe/Cargo.lock) · [Captured output](observations.txt)

## Baseline and method

The local crates.io package `music-comp-mt 0.9.0` records [f5203814](https://github.com/music-comp/mt-rs/tree/f52038140b11a9008de622356bb6ddf3116bdc36) in its VCS metadata, matching tag `0.9.0`. A recursive comparison of its src with the checkout found no differences. The checkout at `0b50f666` differs from the tag only in two OTH guide files. The standalone consumer resolves the registry package, default features and discrete-maths 0.2.0. The CLI was checked separately on the checkout. Rust and Cargo 1.95.0. Author checks only.

From this directory with Cargo’s cache populated, run the following commands. On a fresh machine omit `--offline` for the first build. A clean diff reproduces the observations. A run of the program alone does not assert every printed value.

```text
cargo run --offline --quiet --locked --manifest-path probe/Cargo.toml | diff -u observations.txt -
cargo fmt --manifest-path probe/Cargo.toml --check
cargo clippy --offline --locked --manifest-path probe/Cargo.toml -- -D warnings
```

From the source checkout, `cargo test --offline --locked -p music-comp-mt --tests --quiet` passed across 17 test binaries. This is the default-feature library test selection. Additional public behaviour can remain surprising even with a green suite.

Use `cargo run --locked --offline --quiet -p music-comp-mt-cli -- chord Dm7`. Repeat with the other arguments in the table. Recorded pitches in display order from the [CLI parser](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt-cli/src/cli.rs#L291) follow.

| Arguments after chord | Output |
|---|---|
| Dm7 | D F♯ A |
| D minor seventh | D F A C |
| G7 | G B D |
| D7sus4/C | D F♯ A |

## Reading the results

**A · High risk for chart import.** [Prefix parser](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/mod.rs#L350), [quality](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/quality.rs), [number](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/number.rs) and [existing tests](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/tests/chord/test_regex.rs). The defaults are documented. Compact `Dm7` loses its minor third and seventh, `G7` its seventh, `Csus2` begins with the accidental alias Cs, and a nonmember bass in `C/D` disappears. Even [OTH’s jazz output](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/oth/jazz.rs) for C⟨5⟩ loses bass and content through this route. Do not use success as evidence that a chart was understood. Add a strict whole-input entry point and an explicit CLI choice. Preserve legacy behaviour and test both.

**A · Likely analytical defects.** The [two major-seventh representations](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/mod.rs#L299) of C–E–G–B give I7 or IΔ7 and different applied labels according to how the chord was built. [Roman](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/analysis/roman.rs) uses enum fields, so a suspended ninth with only C–F–G can print I9. [Secondary](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/analysis/secondary.rs) gives both Dmaj7 and D7 the same V7/V via word forms. Separate the fifth relation from functional eligibility, use actual recipe roles for analysis, and disclose unrepresented requests. Keep the existing number tokens intact for compatibility. The choice of eligible targets is [style dependent](functional.md).

**B · Ambiguous sonorities.** The final four examples test [the distinction between observation and inference](tymoczko-newman.md) raised by Tymoczko and Newman. They are separate from the recipe counts below.

**B–C · Incomplete recognition.** [Construction, ordered recognition and identification](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/mod.rs#L198) differ. The 8 qualities × 6 numbers at C yield 35 distinct ordered pitch-class vectors after collapsing aliases and fallbacks. Duplicates *within* a vector remain. Success means at least one result with the original root and identical ordered vector, irrespective of enum alias. No requirement for unique identification.

| Trial | Recovered |
|---|---|
| Ordered recipe via from_interval, C root position | 24 / 35 |
| identify, C root position | 16 / 35 |
| identify, those recipes at 12 canonical roots and every inversion | 696 / 2,040 |
| Subset with five or more tone entries | 0 / 1,296 |

These are generated cases, not an accuracy estimate for repertoire. A close-position C major triad and E–G–C work. Doubling C in C–E–G–C returns no reading. The Cm9 pattern is absent from the ordered table. C9 *is* in the table, but identification uses ascending within-octave distances from the candidate root. For C–E–G–B♭–D those are 2,4,7,10, hence steps 2,2,3,3. The compound recipe needs 4,3,3,4. Sorted distances cannot produce that sum of 14. Keep an ordered recipe for rendering, and compare a separate rooted pitch-class signature for detection, retaining the supplied bass and multiplicity. The [guide](https://github.com/music-comp/mt-rs/blob/0b50f66674f48339b1c13230216ac80bb2d8be00/docs/skills/library/guides/03-core-and-parsing.md) already cautions that coverage differs.

**D · Written interval discrepancy.** [Interval::invert](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/interval/mod.rs#L335) inverts distance and picks a canonical spelling. C–G♭ measured as a diminished fifth inverts to another diminished fifth. Reversing the spelled pitches gives an augmented fourth. C–D♯ returns a major sixth instead of a diminished seventh. C–G and C–E♭ controls agree. The chromatic complement is sound. [Written inversion](https://openmusictheory.github.io/intervals.html) requires complementary letter numbers too. Specify separate semantics and test spelling, including double inversion.

**E–G · Reference calculations.** [McClimon](mcclimon.md), [Fiore et al.](fiore.md) and [Agustín-Aquino and Mazzola](modulation.md) use small Rust calculations in this consumer. They test what can be built from the current library. Those higher-level operations are proposals. No benchmark library was executed, no third-party corpus was copied and there was no performer or listening evaluation.
