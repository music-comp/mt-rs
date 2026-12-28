# Six Each Way

[Four-part MIDI](Six-Each-Way.mid) · [Concert pitches](notes.txt) · [Why six?](six-steps.md) · [Arc04](../arc-plan.md)

A sixteen-bar answer to *Call This Zero* for bassoon, viola, clarinet and flute. The harmonic itinerary comes from Duncan McGreggor and Sofie’s [*Four Returns*](https://github.com/music-comp/discrete-maths/tree/7d2507691a6cfa6af33d0adceab5d98521df3576/examples/four_returns). The new setting puts its two outward journeys side by side, then plays the comparison itself. The source score remains intact.

Listen first for the clarinet. In the first phrase it climbs from D4 through E♭4 and E4 to F4. In the answering phrase it settles on C4. Its last leap brings back the F.

| Time | Bars | Cue |
|---|---|---|
| 0:00 | 1–6 | The bassoon begins on C3. The flute starts the ascent. A quiet repeated note answers each moving player. |
| 0:18 | 7–8 | First arrival, C3 A♭3 F4 B4. The quartet rolls the chord back down from the flute and takes a breath. |
| 0:24 | 9–14 | Start again on C3 G3 D4 A4, this time entering from the top. The clarinet’s D4 falls a semitone. Follow the descent into the bassoon. |
| 0:42 | 15 | Second arrival, B2 F3 C4 A♭4. All four pitch classes are back, with a new bass. |
| 0:45 | 16 | One attack together. From the bass up, the players rise by 1, 3, 5 and 3 semitones. That restores the exact bar 7 voicing. |

The last attack changes all four parts in place over the same pitch-class set. Count it separately from the twelve common-tone edges. The study stops there, leaving the three-phrase *Borrowed Step* for the later project score.

## Replay

Use [Arc02’s Rust client and renderer setup](../../arc02-move-by-degrees/artifacts/README.md#replay) with the [Arc04 package](replay.md). Place [listen.rs](listen.rs) at `listen/src/main.rs` and [render.rs](render.rs) plus [audio.rs](audio.rs) at `render/src/main.rs` and `render/src/audio.rs`. Reuse [check-audio.rs](../../arc02-move-by-degrees/artifacts/check-audio.rs). The MIDI and synthesis code builds on Arc03 with new phrasing, part writing and instrumental balance.

```console
cargo run --offline --release --manifest-path listen/Cargo.toml --bin listen -- score.bin
cargo run --offline --release --manifest-path render/Cargo.toml -- score.bin study.mid study.wav
rustc --edition 2024 -O check-audio.rs
./check-audio study.wav score.bin
```

The score client uses the actual Arc01 dyad connector and inversion, Arc02 registered scalar steps, Arc03 states and Arc04 common-tone transport. The renderer reads the MIDI back, checks all 64 sounding pitches and counts 62 attacks. The [PCM check](audio.txt) inspects the stereo preview, including energy at each written pitch relative to neighbouring semitones. The first balance test showed the bassoon’s second partial competing with the clarinet’s D♭4 in bar 12. Reducing that partial and rebalancing the pair passed the unchanged check. This is a synthesis check, with no claim about perceived harmonic function.

To repeat the independent boundary count, copy [seam.rs](seam.rs) to the client’s `src/bin/seam.rs` and use `cargo run --offline --release --manifest-path listen/Cargo.toml --bin seam`.
