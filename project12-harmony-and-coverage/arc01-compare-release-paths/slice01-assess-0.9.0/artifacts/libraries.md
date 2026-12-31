# Which open-source libraries cover the most music theory?

[Project12](../../../project-plan.md) · [Tonal benchmark](tonal.md) · [Functional harmony](functional.md) · [Foundations study](../../../../project13-foundations-of-music-theory/teaching-study.md)

**31 December 2026 · Recommendation.** Use **music21** as the broadest single reference for the computational music theory textbook and **Tonal** as the reference for what an application developer can do from a few symbols. For corpus questions, add **humdrumR**. For composing and transforming phrases, add **Musicpy**. The four ask different things of the same example.

## What counts as breadth?

I looked for reusable libraries in which a musician can move between written pitches, harmonic relationships, parts in time and a score or collection of scores. I also checked for analytical depth outside elementary tonality. The tests below ask what survives a change of representation. They make a better comparison than counting classes or stars.

| Question | Strong references to inspect | What would convince us in mt-rs? |
|---|---|---|
| Can I distinguish spelling, sound and tuning? | music_notes, music21, Tonal | Invert B–F and C♭–F, transpose both, then remove spelling by projecting to MIDI. Keep tuning explicit. |
| Can I write the harmony and get it back? | Tonal, humdrumR, music21 | Read Dm7/F and C6/9, distinguish two uses of a slash and recover alternatives from notes with doubling. |
| Can I explain its function? | music21, HarmTrace, humdrumR | Preserve the inversion and change the supplied key in the [worked case](#one-chord-two-keys). Compare an isolated reading with a phrase. |
| Can I change the chord under a fixed line? | Tonal, Mingus, Musicpy | Generate G7 and D♭7 alternatives, retain F4, name its changed role and show a failed edit. A proposed substitute alone answers only part of this question. |
| Can I follow real voices? | music21, Partitura, Music Suite | Keep a tied note distinct from a reattack. Mark a voice assignment as inferred whenever part identity was absent. |
| Can I work with form, time and evidence? | Tonal, humdrumR, Partitura, maialib | Locate a held note on a repeated bar, distinguish score time from performed time and trace a derived harmony to its source. |
| Can I step outside common-practice tonality? | music21, EDO.js, maialib | Compare a set class, an ordered row and a registered voicing. Change the division of the octave or the spectrum and state which conclusions survive. |

These are proposed comparative exercises. Listing a reference indicates relevant capabilities, without implying that it passes the entire exercise. The survey covers public documentation, package records and selected source. Only mt-rs was executed. Versions are reference points inspected, not promises that every online example shipped in that version. Licence labels below describe the cited code. Check separate corpus, model, example and documentation terms before reuse.

## Leading general libraries

| Reference and evidence | Why it belongs | Boundary that matters to us |
|---|---|---|
| **music21** · Python · [10.5.3, BSD-3-Clause](https://pypi.org/project/music21/10.5.3/) | Its [module reference](https://music21.org/music21docs/moduleReference/) connects score streams, MusicXML and MIDI, meter, harmony, key analysis, figured bass, neo-Riemannian transformations and corpora. [Set classes](https://music21.org/music21docs/moduleReference/moduleChord.html), [serial transformations](https://music21.org/music21docs/moduleReference/moduleSerial.html) and [Scala tunings](https://music21.org/music21docs/moduleReference/moduleScale.html) extend the same environment. | Broadest combined evidence. A vertical slice, a named chord and a functional interpretation remain distinct. Check the corpus terms separately. |
| **Tonal** · JavaScript/TypeScript · [6.20.2](https://www.npmjs.com/package/tonal/v/6.20.2) · [MIT library](https://github.com/tonaljs/tonal#license) | Direct symbol input, chord and scale dictionaries, substitutions, voicing paths, patterns, exact time and chart form. We have a reproducible [284-name inventory](tonal-functions.md). | A chart is useful without a full score. Keep its separate experimental inference, event and beat-map packages outside the umbrella count. |
| **humdrumR** · R · [0.7.1.1, GPL-3](https://github.com/Computational-Cognitive-Musicology-Lab/humdrumR/blob/main/DESCRIPTION) | The [reference](https://humdrumr.ccml.gtcmt.gatech.edu/reference/index.html) puts pitch and interval encodings, sonorities, Roman numerals, pop/jazz symbols, figured bass, rhythm, metric position, lyrics and information measures in one corpus workflow. | Especially valuable for comparing several representations of the same event. Converting an existing analysis differs from inferring one from unlabelled notes. |
| **Musicpy** · Python · [7.16](https://pypi.org/project/musicpy/7.16/) · [LGPL-2.1](https://github.com/Rainbow-Dreamer/musicpy) | A [composition language](https://musicpy.readthedocs.io/en/latest/) with melodic and rhythmic material, transformations, instruments and MIDI, plus [tonality and modulation analysis](https://musicpy.readthedocs.io/en/latest/The%20algorithm%20to%20analyze%20tonality%20and%20modulations%20in%20a%20piece%20of%20music/). | The author labels [progression and function analysis](https://musicpy.readthedocs.io/en/latest/The%20algorithm%20to%20analyze%20the%20chord%20progressions%20of%20a%20piece%20of%20music/) experimental. Inspect the decisions and failure cases. |
| **Mingus** · Python · [0.6.1](https://pypi.org/project/mingus/0.6.1/) · [GPL-3.0](https://github.com/bspaans/python-mingus) | Its [progression tutorial](https://bspaans.github.io/python-mingus/doc/wiki/tutorialProgressions.html) demonstrates converting a progression both ways and suggesting replacements at a chosen position. | A compact teaching comparison for the jazz project. The tutorial is for 0.5.1. Confirm behaviour before adopting examples. |

## One chord, two keys

Use F♯4–A4–C5–D5. The D is the root, and F♯ is the bass. In G major that is a first-inversion dominant seventh. In C major the same chord can point towards G. The [music21 10.5.3 source example](https://github.com/cuthbertLab/music21/blob/v10.5.3/music21/roman.py#L972-L994) returns **V65** in G and **V65/V** in C with secondary dominants preferred. Its [eligibility check](https://github.com/cuthbertLab/music21/blob/v10.5.3/music21/roman.py#L1228-L1239) distinguishes a dominant seventh from a major seventh. Its [own caution](https://github.com/cuthbertLab/music21/blob/v10.5.3/music21/roman.py#L1022-L1046) shows why a preference alone cannot determine function.

I ran the [0.9.0 Rust client](probe/examples/applied.rs) with the same pitch spellings in bass-first order. Chord::identify takes pitches, so this tests inversion without asserting register preservation. The following labels come from roman_numeral and secondary_dominant respectively.

| Input | Identified | G major | C major |
|---|---|---|---|
| D F♯ A C | D7 root position | V7, none | II7, V7/V |
| F♯ A C D | D7 first inversion | V7, none | II7, V7/V |
| F♯ A C♯ D | Dmaj7 first inversion | V7, none | II7, V7/V |

The detector retains both distinctions. The analysis labels lose both. A root-degree label alone may intentionally ignore inversion. The more serious issue is that changing C to C♯ leaves the same dominant-seventh claim. The [0.9.0 rule](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/analysis/secondary.rs) checks quality and root relation, with the number driving the suffix. Separate the observed tones, inversion, candidate target and contextual evidence. A style can then decide which readings are eligible.

This is where the second yardstick changes the work. [Tonal’s progression conversion](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/progression/README.md#L74-L78) documents an empty result for V65 in that direction. It would miss this requirement on its own. For a textbook variation, first change the key without moving a note. Then restore the key and change only C to C♯. Finally supply the following chord and ask which conclusions really gained support.

Replay from this directory with the [locked dependencies](probe/Cargo.lock) cached. [Captured output](applied-observations.txt) records observations, including the problematic ones.

```text
cargo run --offline --quiet --locked --manifest-path probe/Cargo.toml --example applied | diff -u applied-observations.txt -
```

## Where specialists set a higher bar

| Library | Specific reason to compare it |
|---|---|
| [music_notes](https://pub.dev/packages/music_notes/versions/0.28.0) · Dart · BSD-3-Clause | A close fit to Foundations. Distinct written and sounding objects, directed intervals, inversion, enharmonic comparisons, degrees and tuning references. Its [examples](https://github.com/albertms10/music_notes) make a good API readability test. Tuning work is ongoing. |
| [Partitura](https://github.com/CPJKU/partitura) · Python · Apache-2.0 | [Score and performance alignment](https://github.com/CPJKU/partitura/blob/main/docs/source/introduction.rst) plus [spelling, voice separation, key and tonal tension estimation](https://partitura.readthedocs.io/en/v1.0.0/usage.html). The usage guide is older than the [1.9.1 package](https://pypi.org/project/partitura/1.9.1/). |
| [maialib](https://github.com/nyckmaia/maialib) · C++ with Python interface · GPL-3.0 | [MusicXML, vertical chords, melodic patterns, rhythm and spectral dissonance](https://pypi.org/project/maialib/1.10.3/). Ask how spacing and timbre affect a judgement when chord symbol and pitch-class set stay fixed. |
| [HarmTrace](https://github.com/haas/harmtrace) · Haskell · GPL-3.0 | A research system for deriving a hierarchical reading from a sequence of chord labels. Compare its tree with independent Roman labels. No claim of current buildability. |
| [Music Suite](https://github.com/music-suite/music-suite#module-hierarchy) · Haskell | Separate time, pitch, dynamics and parts. Inspect how transformations compose. Repository lists BSD-3-Clause alongside another licence entry. Check the selected component before any reuse. |
| [EDO.js](https://github.com/MichaelSel/edoJS) · JavaScript · AGPL-3.0 | [Set theory across equal divisions of the octave](https://joss.theoj.org/papers/10.21105/joss.03784). Test which structures assume twelve. Arbitrary equal divisions do not exhaust tuning systems. |
| [Kord](https://github.com/twitchax/kord) · Rust · MIT and [music-theory](https://github.com/codybloemhard/music-theory) · Rust · GPL-3.0-or-later | Compare [Kord’s symbol-to-scale entry point](https://docs.rs/kord/latest/klib/) and ranked chord guesses with generated searches for compatible scales, chords and subchords. Useful same-language checks on caller effort. |
| [MusicTheory.jl](https://github.com/JuliaMusic/MusicTheory.jl) · Julia · MIT and [DryWetMIDI](https://github.com/melanchall/drywetmidi) · C# · MIT | Compare a scale as an iterator with a [theory layer inside a MIDI library](https://melanchall.github.io/drywetmidi/articles/music-theory/Overview.html). Can the same line be used without first reducing its spelling to MIDI? |
| [humlib](https://github.com/craigsapp/humlib) · C++ · BSD-2-Clause and [Abjad](https://github.com/Abjad/abjad) · Python · GPL-3.0 | Compare Humdrum score access and LilyPond construction when testing the path between a textbook example and notation. Keep import and engraving separate from harmonic inference. |

The sample favours Western symbolic music because of the current projects. For a check on that assumption see [compIAM](https://github.com/MTG/compIAM) and its work on Carnatic and Hindustani music, including pitch extraction and tabla transcription. An audio analysis toolkit asks different questions. A future comparison for those traditions would need repertoire-specific tasks and expert review. No universal ranking is claimed.

## Consequences for the programme

Keep the [agreed order](../../../decisions.md#a-teaching-sequence). For Foundations, pair Tonal’s practical questions with [music21’s teaching sequence](https://music21.org/music21docs/usersGuide/) and the Dart spelling examples. For chords and function, replay the two-key case and include [voice-leading tests](https://music21.org/music21docs/moduleReference/moduleVoiceLeading.html) when parts become fixed. For jazz distinguish substitution generation from preserving a line. For transformations and key evidence, separate exact structure from estimates. Keep mt-rs work on OTH, dyad lineage, harmonic series and transport visible alongside this external comparison.

This is a proposal for evidence, without adding implementation scope. Only Tonal has a full named-function inventory here. New comparisons should pin the relevant release and add discriminating cases to the owning slice. All general mathematics stays in [discrete-maths](../../../../project13-foundations-of-music-theory/mathematics.md), including code used to check a reference.
