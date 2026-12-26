# Four returns, five landmarks

Play the original *Four Returns* in the discrete-maths planning tree, artifacts/four-returns/Four-returns.mid. Listen to the four voices separately. Each base step moves just one instrument by a semitone. After twelve such changes, the original set has returned. The instruments are playing its next inversion.

| Arrival | MIDI in voice order | Ordered pitch classes | Symbol |
|---|---|---|---|
| 0 s | 48 55 62 69 | 0 7 2 9 | C⟨5⟩ |
| 8 s | 50 57 67 72 | 2 9 7 0 | C⟨5⟩/D |
| 16 s | 55 60 69 74 | 7 0 9 2 | C⟨5⟩/G |
| 24 s | 57 62 72 79 | 9 2 0 7 | C⟨5⟩/A |
| 32 s | 60 67 74 81 | 0 7 2 9 | C⟨5⟩ |

All five positions have the same unordered pitch-class set. Only the last arrival repeats the opening spacing up to a uniform octave. The melody carried by each instrument depends on the intermediate walk. A single successor operation predicts an arrival in this particular score, without recovering the intervening phrase.

## The register boundary

Shift the opening up four octaves to [96, 103, 110, 117]. The three successor moves needed for the other inversions finish at [105, 110, 120, 127]. That is a complete, valid cycle of four voicings. Taking one more step would put the top voice at 129. The public cycle must succeed. A separate fourth request must report that precise error.

The paired Project02 Arc05 slice retains geometry.rs, the signed and musical checks, the comparison with the original transcript and the score verification commands. The [implementation record](implementation.md) documents proposed completion before independent review. Final evidence is in the [slice report](../closing-report.md).
