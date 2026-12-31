# How much harmony identifies a key?

[Functional harmony](functional.md) · [Jazz routes](mcclimon.md) · [Rust calculation](probe/src/modulation.rs) · [Output G](observations.txt)

Octavio A. Agustín-Aquino and Guerino Mazzola, [*Modulation in Tetradic Harmony and its Role in Jazz*](https://arxiv.org/abs/1809.04755v1) (2018). [Duncan’s eight-page PDF](</Users/oubiwann/Dropbox/Apps/Papers/Music Theory/[2018] Agustín-Aquino - Modulation in Tetradic Harmony and its Role in Jazz.pdf>), especially §§2–3 and §§5–6. The tetrads in this model are tertian seventh chords.

## The useful distinction

Ask which major-key chord inventories could contain all the chords observed. Under the paper’s assumptions there are only twelve candidate keys. Dm7 belongs to more than one inventory. G7 belongs to just one as a diatonic seventh chord. It therefore identifies C major in that restricted comparison. With applied dominants allowed, G7 might instead be V7/V in F. Under a blues reading it could sit on the tonic in G. Distinguishing an inventory from hearing an arrival is essential.

**Independent calculation using the shipped palettes.** Generate the seven degrees of each major key, separately for triads and tetrads. Compare unordered pitch-class sets. Visit all 127 nonempty degree masks for each key, skipping supersets of known unique witnesses. Retain the inclusion-minimal collections found in only one inventory. Degree numbers here index the scale. They do not encode chord quality.

| Palette | Minimal identifying collections in every transposition |
|---|---|
| Triads | {II, III}, {II, V}, {III, IV}, {IV, V}, {VII} |
| Sevenths | {I, II}, {I, IV}, {II, III}, {III, IV}, {V}, {VII} |

These reproduce the five and six collections on pp. 3 and 5. The triadic ii–V pair is minimal. Its seventh-chord counterpart has redundant evidence for this purpose because V7 suffices. The order, preparation and melody still matter to a listener. Also, every pair of distinct diatonic seventh chords in C shares at least one pitch class (21 of 21, as in §6). A binary common-tone edge cannot rank the routes.

## Two meanings of pivot

The current [pivot_chords](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/harmony/pivot.rs) returns triads shared by two palettes. In Definition 3.2, a pivot belongs to the target and fits inside the target’s intersection with a symmetry-invariant set. It need not be a chord in the source. Simply adding sevenths to the existing query would solve a different problem.

Take target C and a source a tritone away. Under T₆ the target dominant G7 and the source dominant D♭7 form an orbit. Their union is {1,2,5,7,8,11}. Intersect it with C major and obtain {2,5,7,11}, the target G7. Of 24 T/I maps only the identity fixes this intersection as a set. This reproduces the T₆, V7 case of Table 1. McClimon’s two edges can describe a substitute *within* C. This calculation compares two *different* collections. Neither observation alone proves modulation.

**Transcription cautions.** Example 1.1 on p. 2 omits the IV triad from its displayed enumeration. The formula generates seven. On p. 5 Algorithm 1 iterates over h but the printed update applies g. For the case above I used the full two-element orbit, including the identity, consistent with invariance and the table. Literal repetition of g alone would give only D♭7 from G7. The table as a whole and the topological conclusions have not been independently verified.

**Potential increment.** Let a caller choose major-key palettes and triads or sevenths, then return candidate centres, eliminating evidence and minimal witnesses. Keep that output distinct from a contextual key estimate, a phrase cadence and a formal modulation calculation. An altered or foreign chord can leave no exact match. Show why, then let the caller opt into broader assumptions.
