# Two Hands of Nine

[Listen or import the MIDI](Two-Hands-of-Nine.mid) · [Pitch decisions](notes.txt) · [Arc01](../arc-plan.md)

A study for cello, viola, clarinet and harp in 6/8. Four separate tracks, concert pitch, 18 bars in 38.88 seconds. Listen first for which instrument has the bottom note. The cello and harp keep trading it.

## The score

Among seven connectors, C♯–G♯, D–A and E♭–B♭ each have two pure parents somewhere in the graph. Ask a narrower question. Which connector completes **both** of the fifths you just heard into pure stacks? Only D–A does, yielding C–G–D–A and D–A–E–B. The [client](listen.rs) checks both counts.

| Bars | Time | Listen for |
|---|---|---|
| 1–2 | 0:00 | C–G and E–B overlap. The middle voices answer alone with D–A. That fifth completes a pure stack with either opening dyad. |
| 3–4 | 0:04.32 | Cello and viola enter in succession, followed by clarinet and harp. In the answer, the cello gets A4 and the harp gets C3. The four sounding keys stay put. |
| 5–6 | 0:08.64 | Cello enters with clarinet, then viola with harp. Each pair now spans a ninth in the question. |
| 7–10 | 0:12.96 | The outside players lead, then the inside players. The widest gap opens first. Repeat the exchange at the crest. |
| 11–14 | 0:21.60 | Retrace the pairings to the two original fifths. |
| 15–18 | 0:30.24 | D–A–E–B. Reverse the parts. Now apply I₉ to the original D stack. Let C–G–D–A return very quietly. |

## The turn in bar 17

For the opening stack, `9 − x` modulo twelve takes C to A, G to D, D to G and A to C. Reversing the four parts produces the same sequence. The reversal is one of four permutations that preserve **all three** partitions into pairs. Within those partitions the players can still exchange material.

On D–A–E–B, the same reversal gives **B–E–A–D**. Keeping the mirror fixed gives **G–C–F–B♭**. To have the mirror reverse this second stack as well, move its index from 9 to 1, since 9 + 2 × 2 ≡ 1 modulo 12. Try that substitution in bar 17. Which return makes the last bar feel more inevitable?

The pitch-class calculation leaves register open. For the first exchange the quartet reuses the very same four keys. For bar 17 it plays a rising quartal stack from G3. These are arranging decisions. The two additional pairings change attack order and ensemble grouping. Only the first partition represents the formal OTH split.

## Reproduction

Use two disposable Rust 2024 binary crates below the [UAT parent](../../artifacts/uat-0.2.0/pair.md), alongside `workspace`. Cargo discovers the staged maths override from that directory. Substitute the extracted mt library for the source path to reproduce the package check. Use [listen.rs](listen.rs) as the first crate’s `src/main.rs` with this single dependency.

```toml
[dependencies]
music-comp-mt = { path = "../workspace/crates/mt" }
```

Use [render.rs](render.rs) as the second crate’s `src/main.rs` with this dependency.

```toml
[dependencies]
midly = { version = "=0.5.3", default-features = false, features = ["std", "strict"] }
```

Run the commands from the UAT parent with the two crates named `listen` and `render`. The offline run requires cached dependencies.

```console
cargo run --offline --manifest-path listen/Cargo.toml -- score.bin
cargo run --offline --manifest-path render/Cargo.toml -- score.bin Two-Hands-of-Nine.mid
```

The first client selects the unique connector whose two actual completions are pure. It checks the complete stabiliser and the two maps between the pure sets, then writes three four-note rows, three pairings and three coda rows as 36 bytes. The second client writes a type-1 MIDI file and parses it back, checking the sustained keys across the exchanges and coda. Compare the result with the saved [MIDI](Two-Hands-of-Nine.mid) and the first client’s stdout with [notes.txt](notes.txt).
