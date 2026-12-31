# Four ways to arrive on Cmaj7

[Reharmonisation](jazz.md) · [Fiore and colleagues](fiore.md) · [Rust calculation](probe/src/routes.rs) · [Output E](observations.txt)

Michael McClimon, [“Transformations in Tonal Jazz: ii–V Space”](https://www.mtosmt.org/issues/mto.17.23.1/mto.17.23.1.mcclimon.php), *Music Theory Online* 23/1 (2017). Duncan supplied [the 24-page PDF](</Users/oubiwann/Dropbox/Apps/Papers/Music Theory/[2017] McClimon - Transformations in Tonal Jazz- ii–V Space.pdf>). The paper points online for separate musical examples. For the equations use the rendered PDF, pp. 5 and 8. Text extraction misplaces subscripts and loses accidentals.

## A useful reduction

In §§1.6–1.9 represent the chord by the ordered roles (root, third, seventh) modulo 12, C = 0. Relative to the root, the other two coordinates are (3,10) for ii, (4,10) for V and (4,11) for I. This gives three families of twelve. The order expresses analytical roles. A four-note chord can retain its four distinct pitch classes in the score while the analyst works with three coordinates.

Write the triple as (r,t,s). With all arithmetic modulo 12, the two directed moves from ii to V and V to I are given by these formulas in §§1.8 and 2.4.

- **TF** maps (r,t,s) to (r+5,s−1,t). The third stays to become a seventh. The seventh drops a semitone to become a third.
- **TFₜ** maps (r,t,s) to (r−1,s+5,t+6). It equals TF followed by T₆ on all three coordinates. The new root is a semitone lower. The tritone describes the relationship between alternative destinations.

| Starting ii | First move | V | Second move | Destination |
|---|---|---|---|---|
| Dm7 | TF | G7 | TF | Cmaj7 |
| Dm7 | TFₜ | D♭7 | TFₜ | Cmaj7 |
| A♭m7 | TFₜ | G7 | TF | Cmaj7 |
| A♭m7 | TF | D♭7 | TFₜ | Cmaj7 |

**Derived check.** TF commutes with T₆ and two applications of T₆ cancel. Replacing *both* edges by TFₜ preserves the arrival. Replacing *one* edge shifts it by a tritone unless we also move the starting ii. This explains the four routes in Berkman’s p. 68 diagram. A one-chord edit changes two relationships. A program that checks only the incoming move can land in the wrong key.

The Rust calculation constructed all four routes for every tonic from explicit public chord recipes. All 48 passed both edge checks. In C the two middle triples are (7,11,5) and (1,5,11). The last two coordinates swap. As an unordered [PcDyad](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/oth/dyad_space.rs#L13) they coincide. The dyad is useful for finding common sounds, while the ordered data explains the changed roles.

## Why the full harmony must survive

- F4 can stay on either dominant. It is a chord tone of Dm7 but absent from the basic A♭m7 tetrad. Over A♭m7 it would be a 13th. A chord-tone-only search keeping F therefore admits two of these four routes. The mathematical endpoint alone cannot decide melody fit.
- Dm7 and Dø7 project to the same (2,5,0). An A-natural melody distinguishes them immediately. Retain the source degrees, spelling, omissions and candidate bass. The [Fiore extension](fiore.md) also distinguishes these chords.
- The reference code takes positions 0, 1 and 3 **only** from ordinary root-position tertian seventh recipes. A different inversion, suspension, omission or sounding order invalidates that shortcut. A production operation needs explicit degree identities and an unknown result for unsupported readings.
- The reference moves concern abstract root and guide-tone relations. They impose no particular bass octave, doubling or singer assignment. [The played comparison](jazz.md) evaluates actual registered parts separately.

## Beyond the first example

§1.10 links same-root qualities by lowering the seventh, then the third. §2.6 gives a way to connect a major seventh to a minor seventh a semitone higher with common guide tones. §2.8 uses EC to turn a dominant arrival into a new ii. Compare A7 → Dm7 → G7 with a stable D minor arrival. §§3.1–3.3 add a minor-major tonic and a different final transformation. §§3.10–3.13 show why the same dominant-seventh quality can have a blues tonic role. None follows solely from the `Quality` enum.

**Proposed first contract.** Given an explicit target and a supplied phrase, return every permitted route, the two edge labels, changed degrees, and any melody or bass conflict. Retain a route rejected by a policy with the reason. Generalising to arbitrary harmonic graphs, tuning systems or automatic transcription is a later question.
