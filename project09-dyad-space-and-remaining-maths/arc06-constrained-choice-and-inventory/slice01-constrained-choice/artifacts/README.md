# When F moves

[Listen to the MIDI](When-F-moves.mid) · [Implementation record](implementation.md) · [Slice review](../cdc-verification.md)

Two solutions tie for the same melody. The only difference is **when the oboe moves from F4 to F♯4**. At 80 beats per minute each chord lasts two beats. The bassoon, clarinet and flute play identical parts in both takes. Repeated pitches are sustained.

| Listen for | Take 1, starting at 0 s | Take 2, starting at 9 s |
|---|---|---|
| Flute | A4 C5 D5 G5 A5 | A4 C5 D5 G5 A5 |
| Oboe | F4 F4 F♯4 C5 C♯5 | F4 F♯4 F♯4 C5 C♯5 |
| Clarinet | E♭4 held through all five chords | Same |
| Bassoon | A♭3 A♭3 A♭3 A3 B♭3 | Same |
| Per-step movement | 3, 3, 12, 4 | 4, 2, 12, 4 |
| Total movement | 22 | 22 |

At 1.5 seconds and 10.5 seconds, listen under the flute’s C. Does the earlier change in the oboe alter the sense of arrival on D? The motion score alone leaves that question open. The pitches above are at concert pitch. The spellings are for reading the parts.

The Rust client requests both families, zero top offset and eight solutions for MIDI [69, 72, 74, 79, 81]. It takes the first two answers in the library’s order. The first answer holds the oboe through the second chord. The second spends one semitone earlier and saves it on the next move. A result that collapsed equal scores could hide this choice.

The provider’s Project02 Arc06 Slice01 artifacts contain compare.rs, returns.rs and readback.rs. These reproduce the two solutions, independently recompute movement and parse the emitted MIDI with midly. Each take uses the same timing, programs and velocities. No listening preference is encoded in the test.
