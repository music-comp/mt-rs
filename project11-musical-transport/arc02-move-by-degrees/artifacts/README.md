# The Fifth That Stayed

[Four-track MIDI](The-Fifth-That-Stayed.mid) · [Score in MIDI keys](notes.txt) · [Arc02](../arc-plan.md)

Sixteen bars in 4/4 at 80 bpm. Cello, viola, harp and celesta at concert pitch. The stereo preview has three seconds of decay after the last bar. Try the two middle phrases first, once listening downwards and once listening upwards.

| Time | Bars | What to follow |
|---|---|---|
| 0:00 | 1–4 | C3 G3 D4 A4. Answer a semitone higher, return, then answer one degree higher in C D G A. The semitone keeps all three fifths. The degree step changes the spacing. |
| 0:12 | 5–8 | The strings hold C3 G3 for four bars. Harp and celesta alternate D4 A4 with E4 B4. The second sonority brings back the two dyads of Duncan’s sextet. |
| 0:24 | 9–10 | The upper voices sustain G4 C5, a fourth. Listen for E3 B3 falling to D3 A3 beneath them. The answering gesture has moved into the strings. |
| 0:30 | 11–13 | Follow the bass G3 A3 C4. The degree step in bar 10 has grown into four. In bar 13 every player is exactly one octave above the opening. |
| 0:39 | 14–16 | The borrowed sonority arrives high, then drops a whole octave. The strings keep C3 G3 for the last two bars. D4 A4 returns above them. |

## Why the gesture changes hands

The [client](listen.rs) finds the same D–A connector as [Arc01](../../arc01-hear-a-symmetry/artifacts/README.md). Its first pure parent gives C⟨5⟩. The two source dyads themselves give a different four-note collection. Match the degrees of those collections with both origins on C3.

| Degree | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| Pure parent | C | D | G | A |
| Borrowed dyads | C | E | G | B |
| Change in semitones | 0 | +2 | 0 | +2 |

The opening voices occupy degrees 0, 2, 5 and 7. The first two are even and stay fixed in this alignment. The last two are odd and rise a tone. Advance everyone one degree and parity flips. Now the upper pair stays fixed and the lower pair moves. Bars 9–10 make the crossing in reverse. The same rule gives two complementary orchestrations.

That pattern depends on these collections and origins. Raising the target origin from C3 to C4 adds twelve semitones to every destination. Bar 14 reaches precisely the same high voicing whether the players first walk up four source degrees or start at the opening and lift only the target origin.

## Replay

Make a Rust 2024 binary client with [listen.rs](listen.rs) as `src/main.rs` and [all-alignments.rs](all-alignments.rs) as `src/bin/all-alignments.rs`. Put it alongside `workspace` under the [UAT parent](../../artifacts/uat-0.2.0/pair.md) so Cargo finds the staged maths override. Use this dependency, substituting the extracted `music-comp-mt-0.8.0` directory to reproduce package review.

```toml
[dependencies]
music-comp-mt = { path = "../workspace/crates/mt" }
```

Use [render.rs](render.rs) as `src/main.rs` and [audio.rs](audio.rs) as `src/audio.rs` in a second Rust 2024 crate. Its only dependency is below.

```toml
[dependencies]
midly = { version = "=0.5.3", default-features = false, features = ["std", "strict"] }
```

From the parent with client and renderer named `listen` and `render`, run the following with cached dependencies. Copy [check-audio.rs](check-audio.rs) alongside the two directories.

```console
cargo run --offline --manifest-path listen/Cargo.toml --bin listen -- score.bin
cargo run --offline --release --manifest-path listen/Cargo.toml --bin all-alignments
cargo run --offline --release --manifest-path render/Cargo.toml -- score.bin study.mid study.wav
rustc --edition 2024 -O check-audio.rs
./check-audio study.wav score.bin
```

The client writes 64 bytes in bar and player order. The renderer supplies rhythm, ties, dynamics and timbre. It reads the MIDI back and checks all four sounding keys at tick 1550 of every bar. The additive stereo preview uses the same events. The [PCM check](audio.txt) compares fundamental energy with the neighbouring semitones in one window per bar. It also checks stereo separation, duration, signal levels and the final decay. This is a signal check. The question of which notes sound suspended is for the listener.
