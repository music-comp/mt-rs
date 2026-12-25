# Where the Voices Meet

[Four-part MIDI study](where-the-voices-meet.mid) · [Implementation record](implementation.md) · [Slice close](../closing-report.md)

A listening companion to the two queries. Each phrase starts with the same C3 G3 D4 A4. Let the bassoon and clarinet hold the lower pair while oboe and flute take turns moving. The MIDI uses concert pitch. At 80 bpm the six bars take 18 seconds.

| Time | Moving voices | What to listen for |
|---|---|---|
| 0 s | D–A, E♭–A, E–A | The shortest connection. The flute holds A. |
| 3 s | D–A, D–B♭, E♭–B♭, E–B♭, E–A | Same destination. Moving the flute first avoids E♭–A. |
| 9 s | D–A, E♭–A, E–A, F–A, F–B♭, F–B, F♯–B | One of eight shortest routes. At 12.75 s the collection is that of B♭⟨5⟩. Try another route and see whether the arrival feels different. |

The graph constrains the pitches. Register, instruments, timing and dynamics are choices for this demonstration. The claim of necessity for F–B♭ concerns formal paths with C–G fixed. A listener's experience of arrival is an open question.

The paired discrete-maths project02-remaining-maths/arc02-held-dyad-paths/slice01-induced-paths/artifacts directory holds the replay. Its extracted-package client verifies the routes. The MIDI writer and independent reader turn the checked path data into this file and verify its events. The audio preview is a local rendering with system sampler voices.
