# Call This Zero

[Four-track MIDI](Call-This-Zero.mid) · [Score and ranks](notes.txt) · [Two dyads and the gap between them](two-dyads.md) · [Arc03](../arc-plan.md)

A study in sixteen bars for cello, English horn, clarinet and flute. Concert pitch, 4/4 at 80 bpm. The stereo preview uses additive synthesis with a three-second decay. Start by following the cello. Then listen for the two places where the name of a chord changes while all four players sustain exactly what they were playing.

| Time | Bars | What happens |
|---|---|---|
| 0:00 | 1–2 | The client derives C3 G3 D4 A4 from the sextet’s two dyads. The quartet begins there. One degree up gives D3 A3 G4 C5. |
| 0:06 | 3 | Call that second voicing zero. Nobody attacks a new note. |
| 0:09 | 4 | Three successors from the new zero reach the first voicing one octave higher. One predecessor would have returned to the original four keys. |
| 0:12 | 5–8 | The dual root A3 D4 G4 C5 descends through its native ranks 0, 1, 2, 3. The flute leads each entrance. Compare bar 8 with bar 1. The lower C–G is the same, while D4 A4 has become A3 D4. |
| 0:24 | 9–10 | Clarinet A3 rises to B♭3, then English horn G3 falls to F♯3. Cello and flute hold C3 and D4. |
| 0:30 | 11 | Call this zero. The very same C3 F♯3 B♭3 D4 is the independent quartal root and native rank 3 of the selected dual family. No new attack marks the change. |
| 0:33 | 12–14 | Three rising degree steps carry the independently selected root into the paired root B♭3 D4 F♯4 C5. |
| 0:42 | 15–16 | Cello B♭3 falls to A3. Clarinet F♯4 rises to G4. The opening collection returns in its quartal family. |

The ASCII spelling in [notes.txt](notes.txt) uses the library’s A♯ for the paired root. The listening guide uses its sounding equivalent B♭. Bars 3 and 11 illustrate a choice of reference only. MIDI markers locate those two changes without moving a player.

## Try this at a keyboard

Play C3 G3 D4 A4. Hold C3 G3 with the left hand. Let the right hand move down from D4 A4 to A3 D4. The right hand has moved a fifth into a fourth while keeping both pitch classes. In the repeating collection C D G A each upper voice went down two degrees. Try it again starting on D3 A3 G4 C5. The answer is D3 A3 C4 G4.

The [degree-pattern proof](two-dyads.md) explains why this works across the whole catalogue, including all the altered stacks.

## Replay

Follow the [previous study’s setup](../../arc02-move-by-degrees/artifacts/README.md#replay) for a Rust 2024 mt-only client named `listen` and a separate renderer with `midly` 0.5.3. Use [listen.rs](listen.rs) as the first crate’s `src/main.rs`. Copy [population.rs](population.rs) and [pairs.rs](pairs.rs) into its `src/bin` directory. Use [render.rs](render.rs) and [audio.rs](audio.rs) for the second crate’s `src/main.rs` and `src/audio.rs`. Reuse [the PCM checker](../../arc02-move-by-degrees/artifacts/check-audio.rs) from Arc02. The playback and synthesis code builds on that study with new parts, attacks, timbres and ties.

```console
cargo run --offline --manifest-path listen/Cargo.toml --bin listen -- score.bin
cargo run --offline --release --manifest-path listen/Cargo.toml --bin population
cargo run --offline --release --manifest-path listen/Cargo.toml --bin pairs
cargo run --offline --release --manifest-path render/Cargo.toml -- score.bin study.mid study.wav
rustc --edition 2024 -O check-audio.rs
./check-audio study.wav score.bin
```

The client derives the opening through the actual Arc01 connector and its inversion witness. It applies Arc02’s scale, then projects, recovers and places the voices through Arc03. The middle semitone changes are compositional choices validated against the resulting family. The study does not require the later connection API.

The MIDI read-back recovered all 64 sustained pitches at tick 1550 of their bars, with 51 attacks in total. The [audio check](audio.txt) verifies a stereo 44.1 kHz WAV, peak level, decay and the expected fundamental energy relative to adjacent semitones. It makes no claim about perceived function.
