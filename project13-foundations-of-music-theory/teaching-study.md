# The note that stayed

[Project13](project-plan.md) · [Opening lesson](arc01-one-key-two-names/arc-plan.md) · [Source of the two voicings](../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/jazz.md)

A proposed study for the computational music theory textbook. The note names are enough to begin. The reader can play the study on a keyboard, follow it on paper or run the eventual Rust example. No chord-symbol parser is required.

## The first page

Find middle C. Play the key immediately to its left, then play F above middle C. Keep the F down. Read the lower note as B3. Now read it as C♭4. Which finger did you move?

Before looking at the numbers, write down two predictions. Will the written octave change? Will the MIDI number change?

| Written pair | Sound coordinates | Upward written interval | Move the lower note up one octave |
|---|---|---|---|
| B3–F4 | 59, 65 | Diminished fifth | F4–B4, augmented fourth |
| C♭4–F4 | 59, 65 | Augmented fourth | F4–C♭5, diminished fifth |

The octave label follows the written letter. For the first interval count B, C, D, E, F. For the second count C, D, E, F. The six semitones are the same. The letters explain why the interval names differ.

**Try another pair.** You have B♯3 and C4. Predict their written octaves and their sounds. Both give 60. Now keep C4 and replace B♯3 with B♯2. The spelling still names the same pitch class, but B♯2 sounds at 48. Ask what information was lost if all the program kept was the pitch class.

Arc01 owns the reading and comparison. [Arc02’s lesson](arc02-turn-an-interval-upside-down/slice01-measure-and-invert/artifacts/lesson.txt) checks both written inversions. The 0.9.0 chromatic shortcut gives a diminished fifth for both. The new `invert_written` exchanges the two spellings.

## The recurring score

Two bars in 4/4. Each row gives the sounding parts from low to high. Play the opening, choose **one** middle row, then play the arrival. Sustain the top F4 for the whole first bar. Give the other three parts a fresh attack at each row, even when the same key is repeated.

| Start | Bass | Inner 1 | Inner 2 | Top |
|---|---|---|---|---|
| Bar 1, beat 1 | D3 | A3 | C4 | F4 |
| Bar 1, beat 3 · first route | G2 | G3 | B3 | F4 held |
| Bar 1, beat 3 · second route | D♭3 | A♭3 | C♭4 | F4 held |
| Bar 2, beat 1 | C3 | G3 | B3 | E4 |

Hold the arrival to the end of bar two. Only the middle bass and first inner part sound different between the routes. The second inner part changes its written name. Keep the part labels through every operation. At the first middle event there are four voices and three distinct pitch classes. At the second there are four of each.

## A question for each return

| Arc | Ask before running the example | Evidence the reader should see |
|---|---|---|
| 01 | Which lower note changed octave on paper? | B3 and C♭4 preserve their names and share a sounding coordinate. |
| 02 | Can the same keys make two written intervals? | The first table, with both inversion results derived from written pitches. |
| 03 | What changes when the entire phrase rises a minor third? | Compare the expected parts below. A three-semitone shift alone does not specify letters. |
| 04 | How far does the top line travel in the supplied scale? | In C Ionian, F4 descends one degree to E4. Compare a semitone below C4 with a degree below C4 in C Dorian, B3 versus B♭3. |
| 05 | Does a new signature erase an accidental? | In E♭ major the held note becomes A♭4. The second route retains its chromatic spelling relative to the new key. |
| 06 | Does a change on beat 3 require another melody attack? | A whole note and two tied half notes have the same sounding span here. Two untied halves have an extra attack. |
| 07 | How many attacks occur at the middle event? | Three while the F is held, four if it is rearticulated. Both versions have the same sounding pitches at that point. |
| 08 | Can another player reconstruct each route from the printed parts? | Recover every spelling, part, onset, duration and tie. Compare the original after reversing the written transposition. |

**Answer key for the upward minor third.** These are deliberately spelled, hand-written targets. A♭ in the top part lasts until G4. In the second middle row, E𝄫4 and D4 sound alike. Simplifying the double flat erases the distinction the first page taught.

| Event | Bass | Inner 1 | Inner 2 | Top |
|---|---|---|---|---|
| Opening | F3 | C4 | E♭4 | A♭4 |
| First middle | B♭2 | B♭3 | D4 | A♭4 held |
| Second middle | F♭3 | C♭4 | E𝄫4 | A♭4 held |
| Arrival | E♭3 | B♭3 | D4 | G4 |

**Typing the score.** Keep E𝄫4 in the printed part. For the same written double flat in Rust, enter `Ebb4` or `E♭♭4`. Both give sound 62. The single glyph `𝄫` is rejected by the registered-note parser in 0.9.0 and the [Arc01 comparison](arc01-one-key-two-names/slice01-read-and-compare/artifacts/release-check/README.md). Check this distinction again before teaching transposition in Arc03.

## How the material becomes a textbook

For each lesson preserve the prerequisite, the musical question, one prediction, a runnable public Rust example, expected musical output, an explanation, a variation with an answer, and one case where information is lost. Let readers inspect note names and hear or play the result before introducing the general mathematical idea. Link to the corresponding discrete-maths treatment for the derivation and algorithm.

Use one home per lesson. Planning holds the teaching design and provenance. Runnable programs belong in the crate. The example index gives commands and feature requirements. Rustdoc specifies semantics. The introductory guide already teaches [A2’s seventh partial](https://github.com/music-comp/mt-rs/blob/0b50f66674f48339b1c13230216ac80bb2d8be00/docs/getting-started.md). Leave that lesson intact. A future chapter should reference the tested programs and their versioned outputs. No book format, renderer or publication destination is assumed.

In the subsequent chord and jazz projects reveal the symbols Dm7–G7–Cmaj7 and Dm7–D♭7–Cmaj7. The held F has changed harmonic role. The student already knows how to account for every note before being asked to explain the substitution.
