# How many ways can we get to D?

[Listening comparison](README.md#the-mirror-pair) · [Movements of the four players](choices.rs) · [Directed graph and symmetry](mirror.rs) · [Arc05 argument](../../arc05-come-home-differently/artifacts/returns.md)

Starting on C3 G3 D4 A4, ask the quartet to arrive at D3 A3 G4 C5. Keep three instruments still at each step. The bassoon and clarinet must each rise two semitones, the oboe five, the flute three. Every shortest solution takes twelve rising semitones. A downward step would add at least two moves to the total. The first lap of Duncan McGreggor and Sofie’s *Four Returns* attains that lower bound.

A player can always name the next chromatic pitch. The quartet has less freedom. Each stop must have four different pitch classes and belong to the OTH catalogue. We count ordered sequences of unit steps under the common-tone rule with the four players fixed. Rhythm, dynamics and enharmonic spelling are outside this count.

## Count it two ways

1. Keep a count at each ordered tuple. Try raising each player who is still below their target. If the new chord is legal, add the count to its tally at the next step. Every complete path has exactly the required numbers of moves. [Physical results](choices.txt)
2. Work entirely with pitch-class sets. Direct each of the 600 edges towards the chord reached by its ascending semitone. Start with weight one at C–D–G–A. At each tick add the current weights along every outgoing edge. Read the weight at the opening chord after each twelve ticks. [Graph results](mirror.txt)

Why should they agree? The starting voicing chooses a unique physical lift of every common-tone path. The [signed displacement result](../../arc05-come-home-differently/artifacts/returns.md) guarantees that returning to the opening set after 12k rising moves advances all players by k degrees. All intermediate pitches lie between their own endpoints. The bounds 0–127 remove no such paths for the four targets below.

| Steps | Bass at arrival | Shortest routes | Routes passing through the opening chord every 12 steps |
|---:|---|---:|---:|
| 12 | D3 | 30,988 | 30,988 |
| 24 | G3 | 6,414,445,872 | 960,256,144 |
| 36 | A3 | 1,303,663,202,324,896 | 29,756,417,390,272 |
| 48 | C4 | 280,523,624,524,772,987,585 | 922,091,862,089,748,736 |

The last column is 30,988 to the power k. Each return to the opening chord permits a fresh choice among the same ascending walks. Requiring four identical laps would leave only 30,988 possibilities. A composer can release the obligation to come home every twelve moves while retaining exactly the same final register.

## The mirror pair

The inversion I₉ sends pitch class x to 9 − x modulo 12. It exchanges C–G with D–A, the connector selected by the opening dyad exercise. It also reverses the direction of each chromatic edge. Reverse time as well and a rising path rises again.

To get precisely the original instruments and registers at both ends, apply this formula to each tuple **in reverse temporal order**, using sounding MIDI numbers.

```text
M(a, b, c, d) = (105 − b, 105 − a, 129 − c, 141 − d)
```

All three constants are 9 modulo 12. Each equals the sum of a target pitch and its paired opening pitch. The two lower parts exchange roles. The two upper parts each invert their own line. This map swaps the opening and ending tuples and applying it twice restores the original.

For these endpoints the first two parts stay in the intervals 48–50 and 55–57, while the oboe and flute stay in 62–67 and 69–72. M preserves each of these ranges after the exchange. The graph check verifies closure of the 228 sets under I₉ and reversal of all 600 arrows. Each reversed, transformed path therefore stays legal. A route that paired with itself would need an integral midpoint satisfying 2c = 129 and 2d = 141. Neither is possible.

That gives **15,494 pairs**. [The exhaustive check](mirror.rs) found all partners and eight pairs of halfway voicings. Exactly 2,640 shortest routes pass through C3 A♭3 F4 B4 on move six. The same number pass through D♭3 A3 E4 B♭4, its partner. The [comparison](Mirror-pair.mid) plays one of each.

The public search offers one minimum path. Its discovery order does not confer musical preference. These counts and the pairing are independent research clients for this question. They make no claim about how many alternatives a listener can distinguish.
