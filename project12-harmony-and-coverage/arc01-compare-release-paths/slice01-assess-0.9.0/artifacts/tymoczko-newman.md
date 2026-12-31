# When does a new note mean a new chord?

[Project12](../../../project-plan.md) · [Functional analysis](functional.md) · [Key evidence](modulation.md) · [Rust observations, section B](observations.txt)

Dmitri Tymoczko and Mark Newman, *Computational music analysis from first principles*, [Duncan’s 20-page PDF](</Users/oubiwann/Dropbox/Apps/Papers/Music Theory/[2024] Tymoczko - Computational music analysis from first principles.pdf>) · [arXiv:2407.21130v1](https://arxiv.org/abs/2407.21130v1), 30 July 2024. Page numbers refer to this version.

## One sonority, two readings

Try F–A–C–D with F in the bass. In a jazz chart, F6 and Dm7/F specify the same four pitch classes and bass. One reading makes D the added sixth, the other makes it the root. A confident transcription of the notes leaves the analytical question open. The authors discuss this ambiguity in §VI, p. 15. Figure 1C, p. 1 raises a related question about an absent root.

I tested the following inputs with the [published 0.9.0 consumer](probe/src/main.rs). The first supplied pitch is the bass for identification. These are our own ordered inputs, independent of the paper’s score examples.

| Input | Chord::from_string | Chord::identify | Question left open |
|---|---|---|---|
| F A C D | No ordered match | Dm7/F alone | Should F6 also be offered? |
| D F A C | Dm7 | Dm7 | Same pitch classes, new bass. What changed in the phrase? |
| B D F | B diminished triad | B diminished triad | Is there evidence for a rootless G7? |
| G B D F | G7 | G7 | G is now observed. Does the chord act as a dominant here? |

These results follow the [current recognition tables](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/chord/mod.rs#L198). There is no general sixth-chord recipe, and the detector tries roots from the input. An absent G must remain an inference. A diminished triad is a legitimate exact observation. Adding sixths to the dictionary would address the first row while leaving the question of harmonic context open.

## What the authors actually infer

1. **Score to observations.** In §II, pp. 2–4, a note or rest onset in any part starts a new step. The initial statistical model treats steps without duration or metrical weighting. A sustained note can still be present across successive steps.
2. **Notes to chords, then chords to keys.** The authors fit two hidden Markov models in sequence. They choose three chord types and two key types, each with twelve possible pitch-class anchors. Transitions depend on types and relative anchor motion. The model learns distributions. One chord category combines diminished and dominant sonorities. Its anchor need not be the conventional root. The second model receives the first model’s decoded chord sequences. There is no joint search over every possible chord and key path in this procedure.
3. **Fitting versus decoding.** Baum–Welch estimates parameters, with 50 random starts per stage to reduce sensitivity to local optima. Viterbi selects a path given fitted parameters. The [mt-rs harmoniser](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/harmonize/viterbi.rs#L5) already searches layers of OTH voicings by movement cost. That is useful algorithmic experience. It supplies neither learned probabilities nor an analyser for scored parts.
4. **Return to the score.** In §IV, especially Fig. 8 on p. 10, multiple observation steps can share one chord span. Voice identity helps distinguish the bass part from the lowest pitch during a crossing. Notes persisting through the span help interpret additions and suspensions. Method 3, pp. 11–12, compares alternative analyses of short events using contrapuntal rules and frequencies of adjacent chord pairs. The later translation stages introduce explicit stylistic assumptions.

## What the percentages measure

The authors fitted models to the same 371 Riemenschneider Bach chorales used for comparison with human analysis. These are reported within-corpus agreements, with different questions and denominators. They supply no direct performance estimate for unseen jazz charts or for mt-rs.

| Comparison | Reported agreement | Scope |
|---|---:|---|
| Chord categories, §III p. 7 | 87.9% | Human labels reduced to the three broad categories |
| Keys, §§III–IV pp. 7, 10 | 84.3% → 85.6% | Initial comparison allows up to two steps of boundary disagreement. The later treatment suppresses brief intervening keys. |
| Detailed symbols, §IV pp. 9–11 | 79% → about 87% → 90% | Methods 1–3, conditional on agreement about the key. Includes bass and seventh information. |

The 90% figure cannot stand for end-to-end accuracy. In particular, the two-step tolerance is in observation steps, which may have unequal musical durations. A rapid ornamental figure can contain several steps in one beat.

## What this changes for mt-rs

**Preserve the observed parts and the proposed harmonic spans separately.** The first release candidate can accept supplied harmonic boundaries. An inference tool could later propose several boundaries over the same events. This keeps three decisions independent.

- **Recognition.** Report exact sonorities and mark inferred omissions, roots and nonharmonic notes. Preserve the composer’s supplied symbol alongside alternatives.
- **Local analysis.** Retain both a proposed key and its supporting region. The discussion of chorale 88 in §III distinguishes the first evidence of a new key from its confirmation. [Agustín-Aquino and Mazzola](modulation.md) ask which inventories fit the notes. A sequence model asks which succession of centres best explains them. Neither determines by itself whether a brief excursion is a tonicisation.
- **Reharmonisation.** For [the held F](jazz.md), allow a harmony change without a melody attack. Conversely, a moving melody need not force another harmony. Compare the edits under explicit constraints, keeping any learned style preference separate from feasibility.

**Proposed small test.** Hold F3, A3 and C4 under C5–D5–C5. Compare a single F-major span with D as an upper neighbour against a separate middle sonority admitting F6 or Dm7/F. Change only the duration and accent of D. The pitches sounding at the middle step stay the same. A duration-blind step model sees the same sequence. A metrical policy may rank the alternatives differently and should say why. This is an original test proposal, separate from the four executed recognition cases.

**Evaluation if commissioned.** Separate exact pitch recovery, root and bass readings, span boundaries, key changes, and detailed labels both overall and conditional on the key. Split by work before fitting, retain human disagreements, and compare a deterministic baseline with any learned model. No training, corpus import or reproduction of the paper’s percentages was undertaken here.
