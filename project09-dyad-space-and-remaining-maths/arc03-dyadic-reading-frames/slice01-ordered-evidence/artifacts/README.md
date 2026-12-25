# How long can a harmony take to come into existence?

[Take A](take-a.mid) · [Take B](take-b.mid) · [Implementation record](implementation.md) · [Slice close](../closing-report.md)

Listen once to each take before reading further. Which earlier gesture does the last dyad seem to answer? More than one answer is possible. Try reversing the order on a second listen.

## The score

Each bar lasts three seconds. Sound the two concert pitches together for two beats, then leave a beat of silence. Three duos share the six attacks. Use a bass clarinet for the low clarinet part where needed. The MIDI recordings use the same general clarinet programme for both players.

| Bar | Attack | Pitches | A | B |
|---|---:|---|---|---|
| 1 | 0 s | C3 G3 | Bassoons | Clarinets |
| 2 | 3 s | G3 D4 | Clarinets | Clarinets |
| 3 | 6 s | A3 E4 | Horns | Horns |
| 4 | 9 s | E3 B3 | Clarinets | Bassoons |
| 5 | 12 s | B3 F♯4 | Horns | Horns |
| 6 | 15 s | D3 A3 | Bassoons | Bassoons |

The last attack can finish C⟨5⟩ with bar 1 and D⟨5⟩ with bar 4. In the latter reading, the last notes played supply the first two positions of the generating stack. The bassoons link the ending to bar 1 in A and bar 4 in B. B also groups bars 1 and 2 by timbre. The horns connect bars 3 and 5 in both takes.

## Every pair of events

| Reading | Bars |
|---|---|
| Pure fifth stack | 1–6, 2–3, 3–5, 4–6 |
| Altered | 1–3, 1–5, 2–4, 5–6 |
| One pitch class in common | 1–2, 2–6, 3–4, 3–6, 4–5 |
| Disjoint without a formal pairing | 1–4, 2–5 |

Only bars 2–3 yield a pure stack at consecutive attacks. In this ordering, each of the four pure readings uses at least one event of another pure reading. No note of one attack overlaps the next in the score. These are potential groupings across time. Timbre, the phrasing and the way a listener hears the ending are separate from the mathematical test.

The paired discrete-maths Project02 Arc03 slice preserves the replay, public Rust exercise, comparison to the original concert-pitch score and MIDI reader. The study follows the source exercise in project02-remaining-maths/artifacts/how-long.md. The sextet landmarks form a different data set. In particular, G–D is played at bar 2 here. Its reconstruction from the stack in the landmark analysis provides no proof of a separate G–D attack there.
