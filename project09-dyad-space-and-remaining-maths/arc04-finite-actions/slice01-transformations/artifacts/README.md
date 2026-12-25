# Two missing thirds

[Eight bars for six winds](two-thirds.mid) · C⟨5⟩ and its open dual A⟨4⟩ · 60 bpm, 3/4

Listen for a single new wind player at the start of each second bar. Leave that player sounding while the harmony thins to three voices. In the second half the instruments trade lines and the entrance order reverses.

| Bars | What sounds | What moves |
|---|---|---|
| 1–2 | C3 G3 D4 A4, then E4 joins | The four entrances are half a beat apart. The clarinet holds E. |
| 3–4 | C3 G3 E4 → C3 A3 E4 | A horn rises G–A while C and E stay put. C major goes to A minor. |
| 5–6 | A4 D4 G3 C3, then F3 joins | The bassoon takes the other missing third. |
| 7–8 | A4 D4 F3 → A4 C4 F3 | A horn falls D–C while A and F stay put. D minor goes to F major. |

The four original notes contain no complete major or minor triad. Try adding one pitch class and count *every* such triad inside the five-note pool. C♯ and A♭ supply none. E♭, F♯, B♭ and B each supply one. E and F are the only two additions supplying a pair. In both cases the relative operation R exchanges the triads. Other chord qualities and multiple added pitches would be different questions.

Why those two answers belong together is audible in the score. In concert MIDI numbers the second half takes each note x to 117 − x. Modulo twelve that is I₉. It exchanges C and A, G and D, and E and F. The original pitch-class set stays fixed, while the stack reverses. Applying R and then reflecting the resulting triad gives the same pair of endpoints here as reflecting first and then applying R. This is an arrangement choice. The underlying OTH stack remains the premise of the study.

Two bassoons, two horns and two clarinets play at concert pitch. The file has six instrument tracks and a tempo track. The paired discrete-maths Project02 Slice01 artifacts contain actions.rs and mirror.py. The Rust client enumerates all eight additions and checks both changes against transform_chain. The writer compares the sounding notes in all eight bars against that client, decodes every MIDI event and checks durations, pitches, instrument assignments and end times. The two-beat release tail belongs to the audio preview only.
