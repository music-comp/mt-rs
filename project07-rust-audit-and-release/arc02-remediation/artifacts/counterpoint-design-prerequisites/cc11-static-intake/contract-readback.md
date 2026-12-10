# Slice 11 static contract readback

This is my readback of the adopted but unissued assignment in `/tmp/mt-rs-slice11-root-adopted`. It is a preparation record only. The packet is a historical accepted06 baseline, and Root still must promote accepted15/07/08/09/10, actual current source, lock, callers, README and custody before formal issue.

## Capability boundary

For equal-length slices of symbolic `Note`, the future checker returns `Ok(CounterpointResult)` with an honest, deterministic report for exactly five predicates. Unequal lengths return one named error. `valid` means the report contains no violations of these five checks; it does not certify all first-species style rules. Empty inputs have an empty valid report. Every nonempty input, including a singleton, receives both opening and closing checks.

1. Interior vertical intervals are classified from their full written spelling and signed sound span. Preserve both `(D,C)` coordinates; match compound interval quality before reducing to the private UnisonOctave or Fifth family. Writtenly altered or reversed-sound lookalikes do not become consonances through pitch-class equivalence. Perfect fourths are not generally accepted. Use the shared `Note::absolute_semitones()` sound coordinate; do not introduce a second sound formula, MIDI range limit, modulo-only classifier, or absolute-value shortcut.
2. Opening and closing require exact written perfect unison, fifth or octave, with voice role considered at the opening. These endpoint families are deliberately narrower than interior consonance. Apply both checks to a singleton.
3. A parallel-perfect finding requires both voices to move nonzero in the same direction and the consecutive vertical intervals to have the same private perfect family. Octave displacement within a family is included; oblique, stationary, contrary/antiparallel, different-family and direct imperfect-to-perfect motion are excluded. The existing `parallel_perfect` identifier is preserved. This names this bounded detector without implying a complete definition of every music-theory use of “parallel.”
4. Crossing uses actual signed sound. Establish the first strict side and retain it; unisons/touches do not select or reset a side. Report each later strict opposite-side position. Crossing is independent of the other predicates.
5. Reports keep chronological/category order: at each beat, dissonance before crossing; then opening; then closing; then chronological parallel findings. Do not globally sort, deduplicate, or suppress independent findings.

The known error has only `LengthMismatch { cantus_firmus: usize, counterpoint: usize }`, is public and `#[non_exhaustive]`, and follows the prescribed standard error traits. Its exact Display form is `counterpoint length mismatch: cantus firmus has {cantus_firmus} notes, counterpoint has {counterpoint}` with no terminal punctuation. It has no source and no serde protocol. Reports remain the existing public, editable, passive serde DTOs; only checker-produced reports promise the `valid` invariant. Do not make report construction private or validate deliberately inconsistent external wire data.

## Scope and proof boundaries

The future implementation is limited to the existing counterpoint owner, its current integration test, and narrow README counterpoint teaching/example. Existing root/module test wiring is sufficient and protected. Preserve all eleven integration intents and the original final-fifth notes as a closing-only negative; preserve the accepted core sound regression. No inferred source signatures, new public style framework, unrelated product path, or new oracle behavior follows from this readback.

The assignment’s literal controls reject min-length truncation, PC-only or independent modulo quality, `abs(C)`, P4 acceptance, endpoint checking by broad interior family, singleton omissions, zero/contrary false parallels, displaced same-family false negatives, and crossing algorithms that choose the side at an initial unison, reset after touching/crossing, or obscure independent report order. Exact serde wire and error trait/display/composition checks, both feature profiles, every current README Rust-class fence, and all native gates remain future proof obligations.

Some whole-report anchors I checked against the design are: middle-frame E4 gives `[]`; Fb4, F4 and E+12@4 each give `[(1,dissonance)]`; E-8@4 gives `[(1,dissonance),(1,voice_crossing)]`; the clean five-beat line and its complete voice swap each give `[]`; the retained old final-fifth notes give `[(3,closing)]`; a singleton upper P5 gets both `[(0,closing)]` while singleton lower P5 gets `[(0,opening),(0,closing)]`; displaced successive fifths still report `parallel_perfect`; stationary, oblique, contrary, direct-imperfect and altered-perfect controls do not create a parallel finding. Fixed-side touch/crossing fixtures preserve every report in position order, and the category-order fixture puts beat-2 dissonance before beat-2 crossing, then closing, then the earlier-position parallel category. The wide clean public frame stays empty. These are required future candidate expectations, not observed Rust output.

## Independently transcribed integer inputs

I used natural-note offsets C=0, D=2, E=4, F=5, G=7, A=9, B=11 and scientific sound `12*(octave+1)+offset+accidental`. These are independent input arithmetic only, not Rust behavior or an acceptance result. The two coordinates are the full directed written staff distance `D` and signed sound distance `C`:

| Cantus | Counterpoint | `(D,C)` | Design family |
| --- | --- | ---: | --- |
| C4 | E4 | (2, 4) | Third |
| C4 | Fb4 | (3, 4) | Dissonant |
| C4 | F4 | (3, 5) | Dissonant |
| C4 | E5 | (9, 16) | Third |
| C4 | E+12@4 | (2, 16) | Dissonant |
| C4 | E-8@4 | (2, -4) | Dissonant |
| C4 | G5 | (11, 19) | Fifth |
| C4 | C6 | (14, 24) | UnisonOctave |
| C0 | E255 | (1787, 3064) | Third |
| B#3 | C4 | (1, 0) | Dissonant |
| B3 | Cb4 | (1, 0) | Dissonant |

All eleven rows are checked in both input orders by the adopted literal assignment. The required positive spans are `(7,12)`, `(5,9)`, `(5,8)`, `(5,9)`, `(7,12)`. The separate maximum C0/C22 private sound span is `(154,264)`; it is not a dyad table row. The acoustic equality controls are Cb4/B3=59, B#3/C4=60, and B#4/C5=72. These numbers independently confirm input transcription only; no production candidate was read or executed.
