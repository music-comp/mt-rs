# What happens to P, L and R when a seventh enters?

[Project12](../../../project-plan.md) · [McClimon](mcclimon.md) · [Rust calculation](probe/src/fiore.rs) · [Output F](observations.txt)

Thomas M. Fiore, Thomas Noll, Ethan Bonnell, Hayden Pyle, Noé Rodriguez, Meredith Williams, Sonia Cannas and Moreno Andreatta, [*Transformations of Triads and Seventh Chords: Group Extensions and Duality*](https://arxiv.org/abs/2507.20811v1) (2025). [Duncan’s 52-page PDF](</Users/oubiwann/Dropbox/Apps/Papers/Music Theory/[2025] Fiore - Transformations of Triads and Seventh Chords- Group Extensions and Duality.pdf>) · [Public paper](https://arxiv.org/pdf/2507.20811). Initially read through Dropbox. After Duncan downloaded the file, checked the local v1, including the rendered formula on p. 18 and Example 3.5 on p. 21.

## The surprise in C minor

Their Figure 2, §2 and Example 3.2 specify a particular extension. C major maps to C7. C minor maps to **Aø7**, which contains C–E♭–G above A. The minor triad is written in reverse root order so that inversion acts coordinate by coordinate. In this convention, the seventh chord’s root is last for the half-diminished family.

| Family | Ordered segment | Extended segment | Musical reading |
|---|---|---|---|
| Major | (0,4,7) | (0,4,7,10) | C → C7 |
| Minor | (7,3,0) | (7,3,0,9) | Cm → Aø7 |

Append 2y−x modulo 12 to (w,x,y). In this domain, deleting the last entry recovers the original. The rule commutes with every transposition and inversion. In particular I₇ sends the entire first row to the second. A sounding bass cannot be inferred from the first coordinate of that second row.

Theorem 3.1 combines two regular actions using this compatible bijection. Here each of the two 24-element families has exactly one T/I operation carrying any specified member to any other member of its family. A switch between the families, using the extension in one direction and its inverse in the other, commutes with T/I. Together they act simply transitively on 48 tagged objects. The paper also extends the commuting dual action. Its Lewinian duality concerns group actions. The quartal and quintal perspectives in mt-rs have a different definition.

## A concrete bridge to 0.9.0

[Existing P/L/R](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/neo_riemannian/mod.rs) is defined for major and minor triads. It canonicalises root spelling and constructs a new root-position chord. [ChordAction](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/oth/chord_action.rs#L149) can apply T/I to four distinct entered pitch classes without sorting. No requirement that those four form a legal OTH stack enters that operation. The article’s ordering, family switch and transported P/L/R are missing. Rejection by the current triad API is correct.

For a seventh chord in the specified family, remove the added coordinate, operate on the decoded triad, and extend again. This gives the conjugate f ∘ P ∘ f⁻¹, and likewise for L and R. For example, C7 maps through C major, C minor, and finally Aø7 under transported P. Merely changing C7 to Cm7 would leave the chosen family. In particular, a major seventh such as Cmaj7 lies outside this two-family example. Theorem 6.1 discusses connecting multiple compatible families by a cyclic permutation. Extending the example requires a declared representation for every added family.

**What ran.** From typed chords the probe independently formed the expected dominant seventh for each major and the half-diminished seventh a minor third below each minor root. All 24 matched the formula. All 576 combinations of segment and T/I operation agreed when acting before or after extension. Each of P, L and R returned to the original triad segment on a second application, and the existing API declined all 72 seventh-chord requests. This checks the small example and the boundary of the shipped API. It does not verify the paper’s general theorems or implement a new group library.

## Consequence for the roadmap

Example 3.3 treats the omnibus progression and Example 3.5 compares jazz passages by their transformations. A future client could compare two passages across transposition, identify the common moves and play different voicings. Validate conjugated operations and inverses, unique transport within the specified action, and preservation of the original score alongside the segment.

This is a distinct follow-up candidate. McClimon forgets the fifth in order to compare functional routes. Fiore and colleagues keep it in order to transport transformations between specified chord families. The two views can both start from Dø7. The reduced McClimon triple alone cannot tell us whether Fiore’s two-family operation applies. Neither model chooses a musically preferred substitution.
