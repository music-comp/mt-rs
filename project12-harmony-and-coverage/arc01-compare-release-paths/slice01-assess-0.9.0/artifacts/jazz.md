# Jazz reharmonisation · Keep the line, change the route

[Project12](../../../project-plan.md) · [Observations](evidence.md) · [Functional comparison](functional.md)

**Finding.** The most useful first tool would keep a melody and an original progression visible, offer a local replacement, and explain which notes, roles and motions changed. Generating a harmony for an unaccompanied line and editing changes that already exist need different inputs.

## A playable comparison

Use two bars of 4/4. Change chords on beats 1 and 3 of bar one. Hold F4 through the change, then play E4 for bar two. Play the rows below as four parts, bass first. These original voicings realise two of the [four routes in McClimon’s model](mcclimon.md).

| Event | Bass | Lower inner | Upper inner | Melody |
|---|---|---|---|---|
| Dm7 | D3 | A3 | C4 | F4 |
| G7, original | G2 | G3 | B3 | F4 |
| D♭7, alternative | D♭3 | A♭3 | C♭4 | F4 |
| Cmaj7 | C3 | G3 | B3 | E4 |

Play either middle row. G7 has root doubled and omits D. D♭7 includes all four pitch classes. C♭4 sounds like B3 in twelve-tone equal temperament. The sounding upper pair on the middle chord stays fixed, while third and seventh exchange roles. F resolves down to E. B remains as the tonic chord’s major seventh, a useful contrast with insisting that every leading tone rise. Written melody, analytical spelling and sounding pitch need separate fields.

The bass moves −7 then +5 semitones in the original, −1 then −1 in the alternative. Fixed-part totals across both changes are 16 and 6 semitones respectively (bass 12/2, lower inner 2/2, upper inner 1/1, melody 1/1). These totals describe these registers and doublings only. Changing G2 to G3 would also require revoicing the inner G3 to keep strict voice order. Small movement alone cannot decide which version to play.

**Counterexample.** Hold D4 instead, adjusting inner voices below it. It is G7’s fifth but sounds a semitone above the D♭ root class, a possible ♭9 (spelled E𝄫 as a chord degree). A chord-tone-only policy should decline that edit. A colour policy could retain the written D, explain the enharmonic tension, and offer an explicit altered candidate. An accompanist with a fixed G bass cannot simply substitute the whole D♭7 row. Also try removing a chord entirely while carrying the melody across the old boundary.

## Reading Berkman against the API

David Berkman, *The Jazz Harmony Book* (Sher Music, 2013, ISBN 1-883217-79-2). [Local copy](</Users/oubiwann/Dropbox/Apps/General Books/Music/[2013] Berkman - Jazz Harmony Book.pdf>). Printed page plus nine gives the one-based PDF page for the passages below. Contents and selected passages inspected, including the diagram on print p. 68. No transcription of the book, recordings or listening assessment.

| Printed pages and topic | What we have | What an arranger still needs |
|---|---|---|
| 1–17, basic harmonisation and diatonic alternatives | Tertian palettes, common tones and scale containment | Phrase anchors, structural and passing melody notes, duration, harmonic rhythm and substitution by role |
| 18–39, local dominants, related ii and turnarounds | Fifth-based relation and ordinary sevenths | Target type and resolution, inserting two events into one span, minor iiø–V, phrase position. On p. 18 Berkman explicitly includes F♯7 aiming at Bø7 in C. Record the target tetrad and the style assumption. |
| 40–66, passing harmony and modal interchange | Diminished recipes, parallel modes, pivots and P/R/L | Distinguish a passing diminished event from a common-tone one. Explain borrowed iv in C via its A♭. A shared chord between keys is a different question. |
| 67–83, tritone substitutions, especially pp. 68–69 | G7 and D♭7 construct correctly using explicit kinds. Pitch comparison finds shared sounds. | Name the substituted dominant, spell the exchanged roles, retain melody and target, compare alternatives including a related ii. A tritone of root distance alone is insufficient. |
| 84–106, minor and diminished approaches | Minor scales, diminished and half-diminished sevenths | Minor-key palettes, raised leading tones and alternative functions of symmetric collections |
| 107–120, versions and structure, especially pp. 107–110 | Ordered observations in the dyad subsystem | Preserve source version, protected arrivals and edits. A rigidly voiced ensemble and an improviser can need different clash policies. |
| 121–165, other organising principles, especially pp. 128–129 | [OTH jazz names](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/oth/jazz.rs), quartal stacks, transpositions and [registered movement](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/scale/registered.rs) | Upper structure over independent bass, pedals, planing, bass-led harmonisation and choice of quality over one root. OTH is one particular family. Avoid treating every stack of fourths as a formal OTH chord. |
| 166–181, subtraction, unusual tensions and incomplete sonorities | Exact chord recipes, OTH four-tone suffixes and dyad readings | Edit spans, specify essential and omitted degrees, allow style-sensitive dissonance and preserve uncertainty when a root is absent. A shell can support several readings. |

**Present boundary.** [Jazz rendering](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/oth/jazz.rs) deliberately projects pitch content and bass. Its output cannot recover spacing or generation order. [Chord parsing](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/mod.rs#L350) can lose even the content when re-reading that output. [Melody search](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/harmonize/mod.rs#L161) takes a configurable top offset (default −12), family selection and result count. It lacks an input chart, editable spans and rules for evaluating a sustained melody against multiple harmonies. A minimal jazz tool could take explicit ordered slots and held notes before general metre support.

## Resources worth adding

| Reference | What it adds to this project |
|---|---|
| Randy Felts, [Reharmonization Techniques](https://www.halleonard.com/product/50449496/reharmonization-techniques) | Closest practical companion. Displacement and approach chords help test edits to timing as well as chord identity. |
| Joe Mulholland and Tom Hojnacki, [The Berklee Book of Jazz Harmony](https://www.halleonard.com/product/113755/the-berklee-book-of-jazz-harmony) | Systematic vocabulary for chord types, tensions and their use. Both book recommendations are based on publisher descriptions. |
| Michael McClimon, [Transformations in Tonal Jazz](https://www.mtosmt.org/issues/mto.17.23.1/mto.17.23.1.mcclimon.php) | Formal relationships among ii–V–I progressions. Model the whole unit and compare substitutions that reach a common destination. |
| Sean R. Smither, [Guide-Tone Space](https://mtosmt.org/issues/mto.19.25.2/mto.19.25.2.smither.html) | A complementary model of the thirds and sevenths. Especially relevant to our dyads. Keep function-bearing roles even when pitch classes coincide. |
| Kaliakatsos-Papakostas et al., [HMM cross-harmonisation](https://www.mdpi.com/2076-3417/13/3/1338) | An algorithmic comparison for constrained endpoints, melody compatibility and Viterbi search using another tune’s harmonic context. More input and evaluation work than a transparent local edit. |
| [Jazz Harmony Treebank](https://github.com/DCMLab/JazzHarmonyTreebank) | Hierarchical analyses for testing structural readings where annotated. Cannot score whether a new voicing fits a given melody. |
| Tonal [Chord](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/chord/README.md) and [Voicing](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/voicing/README.md) | Concrete interfaces for substitution kinds, tensions, containing chords and voicing choices. Add traceable reasons, protected spans and before/after comparisons. |

For this release discussion I would read McClimon and Smither together. One accounts for the route to the destination, the other for the striking degree of continuity along the way.
