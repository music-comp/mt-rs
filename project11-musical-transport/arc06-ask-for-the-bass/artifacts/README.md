# The Borrowed Step

[Quartet MIDI](The-Borrowed-Step.mid) · [Timed pitches](performance.txt) · [Example output](example.txt) · [How many ways can we get to D?](paths.md) · [Arc06](../arc-plan.md)

Three phrases for bassoon, clarinet, oboe and flute, at concert pitch. Each begins with C3 G3 D4 A4. Follow the bassoon if you want to hear the destination. Follow the oboe if you want to hear how the four parts get there.

| Time | What to listen for |
|---|---|
| 0:00 | **Retrace.** One player at a time descends a semitone. By 0:05.5 the quartet is holding B2 F3 C4 A♭4. Each player undoes exactly what they played. The bassoon comes home to C3. |
| 0:13.4 | **Borrow.** The first six moves are the same. Hold the midpoint again. |
| 0:20.5 | All four players change together. Bassoon B2 → C3, clarinet F3 → A♭3, oboe C4 → F4 and flute A♭4 → B4. They are still playing the same pitch classes. Now undo the same six chord changes and listen for **D3** at 0:26.1. |
| 0:28.4 | **Go round.** The flute takes the first step up. By 0:33.9 the quartet has reached C3 A♭3 F4 B4 with no simultaneous shift. |
| 0:39.5 | The final D3 A3 G4 C5 is exactly the arrival from *Borrow*. The instruments release together at 0:41.1. |

The second phrase contains twelve base edges and one additional move **inside the fibre**. That gesture advances every player by one degree of the midpoint collection. It changes the voicing while preserving the chord. The third phrase gets the same result using twelve single-player moves. The last six steps of both phrases sound at the same pitches.

Try listening without looking at the cue times. Does the gesture feel like a suspension? Does the last chord sound more settled on one journey than on the other? The note checks leave those questions open.

## Play it

Use the local mt-rs UAT workspace and its staged provider. The [package rehearsal](replay.md) gives the exact source pair. Choose a new output path for the MIDI file.

```console
cargo run --locked --offline -p music-comp-mt --example borrowed_step -- --midi borrowed-step.mid
```

Omit `--midi borrowed-step.mid` to print the score alone. Set 76 BPM, one beat per stop, two beats on the opening, each midpoint and the arrival. The second phrase holds both sides of the borrowed step. Leave one beat of silence between phrases. There are 40 stops and 52 attacks including the three opening chords. The [decoded performance](performance.txt) uses elapsed beats beginning at zero.

This is a companion to Duncan McGreggor and Sofie’s [Four Returns](https://github.com/music-comp/discrete-maths/tree/7d2507691a6cfa6af33d0adceab5d98521df3576/examples/four_returns). The historical score continues its ascending circuit through four laps. The printed client verifies that separate reference, including the C3 D3 G3 A3 C4 basses. The new MIDI ends on the third phrase’s D3. Its phrasing, timing and dynamics are specific to this study.

## The mirror pair

[Comparison MIDI](Mirror-pair.mid) · [Parts and times](pair.txt) · [The involution and its proof](paths.md#the-mirror-pair)

This separate 29-second comparison sets the first lap of *Four Returns* to the new study’s rhythm. At **0:13.4** comes its time-reversed I₉ partner. Both phrases ascend and reach the same D3 bass. In the first, the flute moves first and the bassoon moves last. In the answer, the clarinet starts and the flute finishes.

Notice where the oboe’s three consecutive rising semitones fall in the two phrases. The descent that you might expect from reversing a rising line disappears when pitch inversion reverses its direction again.

## Reproduce the checks and previews

The [decoder](performance.rs) independently reconstructs player motion from the historical chord sets and moves all four slots to their next occupied pitch at the borrowed step. It checks both MIDI files against the expected parts, including programs, tempo, holds, attacks, releases, silences and final cutoff. It supplies the decoded events to an [additive stereo renderer](audio.rs) adapted from *Home on D*. [Audio checks](audio.txt) compare fundamental energy against neighbouring semitones at all 40 stops. The [comparison](pair.rs) has its own [26-stop signal checks](pair-audio.txt). The previews are synthesised listening aids.

Create a Rust 2024 binary crate named `performance`. Use `midly = { version = "=0.5.3", default-features = false, features = ["std", "strict"] }` as the sole dependency. Copy `performance.rs` to `src/main.rs`, `audio.rs` and `pair.rs` into `src/`, and [check-audio.rs](check-audio.rs), [choices.rs](choices.rs) and [mirror.rs](mirror.rs) into `src/bin/`. From the crate root with the archived MIDI and the staged provider’s `examples/four_returns` directory alongside it, use the following commands with dependencies cached.

```console
cargo run --offline --release --bin performance -- four_returns/walk.txt four_returns/Four-returns.mid The-Borrowed-Step.mid study.wav > performance.txt
cargo run --offline --release --bin performance -- four_returns/walk.txt four_returns/Four-returns.mid --pair mirror.mid mirror.wav > pair.txt
cargo run --offline --release --bin check-audio -- study.wav performance.txt
cargo run --offline --release --bin check-audio -- mirror.wav pair.txt
cargo run --offline --release --bin choices -- four_returns/catalogue.txt
cargo run --offline --release --bin mirror -- four_returns/catalogue.txt
```
