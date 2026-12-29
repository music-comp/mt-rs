# Home on D

[Four-part MIDI](Home-on-D.mid) · [Concert pitches](notes.txt) · [Why the return group has four elements](returns.md) · [Arc05](../arc-plan.md)

A sixteen-bar study for bassoon, viola, clarinet and flute at 80 beats per minute. The bassoon starts on C3. The quartet reaches its opening chord with D3 underneath it and takes a different route back to C3. The two circuits share **no intermediate chord**.

The first circuit gives the clarinet five rising semitones. It plays the first two, leaves space for the other three instruments, then takes the last three. Listen for the way the second phrase breaks up that long ascent.

| Time | Bars | Cue |
|---|---|---|
| 0:00 | 1 | The four parts enter around C3 G3 D4 A4. |
| 0:03 | 2–3 | Clarinet D4–E♭4–E4. Bassoon answers C3–D♭3–D3. |
| 0:09 | 4–7 | Flute, viola and clarinet take turns rising. A held note sometimes answers with two short attacks. |
| 0:21 | 8 | The opening pitch classes are back. Listen down to the bassoon’s D3 beneath A3 G4 C5. |
| 0:24 | 9 | The same four notes enter again, led by the flute. |
| 0:27 | 10–15 | The bassoon descends first. The clarinet answers. The bassoon, flute, clarinet and flute take the last four semitones in turn. |
| 0:45 | 16 | C3 G3 D4 A4, now in their original registers. |

The [Rust score](listen.rs) begins at the two dyads from Duncan’s sextet, identifies their D–A connector and checks the Arc01 inversion. Arc02 gives the target by a scalar successor. Arc03 supplies the selected state and Arc04 the registered trace. Arc05 checks the two closed routes against the tree, applies their permutations and plays their registered returns. The score chooses the paths by their actual chords. The printed walk indices are observations for this catalogue.

The positive and negative circuits are two different members of this tree’s fundamental walks. Their finite maps are inverses. Retracing the first circuit would give the same final four pitches and different music along the way. These paths were selected for their contrasting instrumental lines. The example leaves the original *Four Returns* score intact and the project’s *Borrowed Step* exercise for Arc06.

## Replay

Use the [Arc02 Rust client and renderer setup](../../arc02-move-by-degrees/artifacts/README.md#replay) with [the Arc05 package](replay.md). Put [listen.rs](listen.rs) in `listen/src/main.rs` and [census.rs](census.rs) in `listen/src/bin/census.rs`. In the separate renderer place [render.rs](render.rs) at `render/src/main.rs` and [audio.rs](audio.rs) at `render/src/audio.rs`. Place [check-audio.rs](check-audio.rs) in the parent directory. The MIDI writer and synthesis build on *Six Each Way*, with a new score, articulations and two-beat harmonic rhythm.

```console
cargo run --offline --release --manifest-path listen/Cargo.toml --bin listen -- score.bin
cargo run --offline --release --manifest-path listen/Cargo.toml --bin census
cargo run --offline --release --manifest-path render/Cargo.toml -- score.bin study.mid study.wav
rustc --edition 2024 -O check-audio.rs
./check-audio study.wav score.bin
```

The renderer decodes its MIDI and verifies 128 sounding pitches across 32 two-beat stops and 85 attacks. The [PCM check](audio.txt) checks stereo format, duration, peak, decay and energy at the written fundamentals relative to neighbouring semitones. The preview uses additive synthesis. Perceived resolution is a question for the listener.
