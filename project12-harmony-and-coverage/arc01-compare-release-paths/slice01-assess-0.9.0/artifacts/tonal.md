# Can a Tonal user do the same work in mt-rs?

[Function inventory](tonal-functions.md) · [Module and Rust source map](coverage.md) · [Rust client](probe/examples/tonal.rs) · [Output](tonal-observations.txt) · [Foundations](../../../../project13-foundations-of-music-theory/project-plan.md)

**31 December 2026 · No.** A musician can build all seven seventh chords of D Dorian in mt-rs 0.9.0. Yet the moment they write the first one as `Dm7`, the common parser gives a D major triad. When they supply its four notes, our detector gets D minor seventh but misses the alternative F6/D. Treat building, reading, recognising and explaining a chord as four separate promises.

## What we measured

The primary reference is [tonal 6.20.2 on npm](https://www.npmjs.com/package/tonal/v/6.20.2), against the [locked registry consumer](evidence.md). I inspected Tonal’s published examples, generated signatures, source and tests and ran the Rust side with default features. These are author checks. No JavaScript or Elixir was executed.

- **287 signatures, 284 distinct qualified function names**, including 13 marked deprecated. Three Voicing names each have two signatures. The [inventory](tonal-functions.md) assigns every indexed name once to 85 review rows. The [Rust checker](check-tonal.rs) verified the names and deprecation flags in both published and repository indexes.
- Of the 76 rows outside the deprecated group, **31 have a gap**, 34 have partial support, three have an observed discrepancy, five have a successful example and three need a design review. These are task groups of unequal size. Two groups can use the same example. The totals describe the review workload. They cannot support a percentage of equivalent behaviour.
- **Catalogue coverage is an independent question.** At the [repository pin](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/tonal/package.json), I counted 110 entries in [SCALES](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/scale-type/data.ts) excluding the separate family list, and 115 in [CHORDS](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/chord-type/data.ts), counting each outer entry once. Compare each recipe, accepted name, alias, spelling and recognition result. Our 14 Mode variants and 35 distinct realised C-root recipes in the [earlier test](evidence.md) measure different things. Dividing these totals would be misleading.
- **A documented name is a starting point.** [Tonal’s generator](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/scripts/llms-api.mjs) skips two internal helpers, collapses Core and omits deprecated namespaces. Track legacy VoicingDictionary.lookup and its dictionaries under H16. Tonal, PcSet, ChordDictionary and ScaleDictionary forward to indexed families. Return fields, constants, aliases, rejected inputs, options, overloads and actual user effort require their own checks. The [umbrella exports](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/tonal/index.ts) include Array, missed in the earlier README overview. Chord.detect covers the standalone detector’s main task.
- [Ryan Messner’s Elixir Harmony](https://github.com/rpmessner/harmony#comparison-to-tonaljs) explicitly credits Tonal. Its progression transposition example is a useful second client story. Keep C–Am–F–G intact as chords when moving to D–Bm–G–A. Neither the port nor this comparison establishes full compatibility.

## Concrete comparisons

Read each row against the [captured Rust results](tonal-observations.txt). The Tonal column uses the published API examples or the linked source test. Tones are compared in order where relevant. A typed Rust result can express the same musical information as text.

| Case | Reference behaviour | mt-rs 0.9.0 | Disposition |
|---|---|---|---|
| N08 · C4 and C | Note.midi returns 60 for C4 and no value without an octave. | parse_midi_pitch returns 60 and InvalidPitch, respectively. | Same musical answer. Keep the distinction between missing register and invalid syntax visible. |
| N09 · MIDI 61 | Note.fromMidi chooses D♭4 and fromMidiSharps chooses C♯4. | midi_name gives C♯4. | A real default difference. Check whether a flat result is directly available to a caller. |
| N21 · B–F and C♭–F | [Inversion tests](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/interval/test.ts#L75-L79) exchange 5d and 4A. | Both invert to 5d. | The second case passes and the first loses its spelling. |
| S06, S11 · D Dorian | Mode.seventhChords and Scale.chords give Dm7, Em7, Fmaj7, G7, Am7, Bø7, Cmaj7. | diatonic_sevenths gives all seven with the expected tones. | Construction agrees for this mode. Symbol output is separate. |
| S15 · C and G major | Key.pivotChords returns C, Em, G and Am with both degrees. An option requests seventh chords. | pivot_chords agrees on all four pairs of triad labels. [Triad search only](https://github.com/music-comp/mt-rs/blob/f52038140b11a9008de622356bb6ddf3116bdc36/crates/mt/src/harmony/pivot.rs). | Useful overlap and a concrete extension. |
| H01 · Dm7, G7, Cmaj7 | Chord.get reads quality and extensions. | Chord::from_regex gives D–F♯–A, G–B–D, C–E–G. D minor seventh works in words. Even C nonsense succeeds. | Preserve established inputs and provide whole-symbol validation. |
| H02 · D–F–A–C | [Tonal’s example](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/README.md#example) gives Dm7 and F6/D. | Chord::identify gives only the first. | Compare all candidates and bass before ranking. A missing alternative matters even when the first result agrees. |
| H09 · held F over G7 | Chord.tritoneSubstitute proposes D♭7. Chord.degreeOf can distinguish the two roles of F. | The two chords can be built explicitly. No comparable general substitution query was found. | Preserve F as the seventh and then the third. A role-preserving rewrite is a different exercise. |
| T04, T10 · first bar | Time.fromBarBeat and Chart.chordAt locate G7 on beat 3 of the opening 4/4 bar in the [example](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/README.md#example). | No general score-time or played-chart query found. | Foundations can establish the position. Chart form remains open. |

See the [cross-language survey](libraries.md#one-chord-two-keys) for a comparison that changes when the reference understands figured inversions.

## Beyond the main package

These independent packages are outside the 284. The three experimental modules and the two integrations need separate scope decisions. Names below refer to the pinned source.

| Reference | What to compare | Where it stands |
|---|---|---|
| [events](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/events/index.ts) | Find sounding notes at a boundary, slice, merge ties, unroll, apply sustain and group by chord. | Limited dyad spans exist. F07 can supply part identity and simple timing. General chart and pedal operations remain open. |
| [beat-map](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/beat-map/index.ts) | Map score time to seconds and back, quantise and apply groove. | Missing general workflow. Keep playback timing separate from exact score position. |
| [@tonaljs/harmony 0.1.2](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/harmony/README.md) | Match incomplete voicings with bass evidence, spell notes in context and jointly infer chord and key spans. | Distinct from the Elixir port. Compare A, B and F on the same notes before and after removing the bass. Our labelled chords and OTH melody search answer different questions. |
| [ireal](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/integrations/ireal/index.ts) and [midi-file](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/integrations/midi-file/index.ts) | Read playlists and charts, round-trip notes, pedals, timing and key metadata. | Example MIDI writers exist. Both general adapters remain open. |

## How to keep score

1. At arc intake select the relevant IDs from the [inventory](tonal-functions.md), including those routed to more than one project. Split a row wherever the outcomes differ. Keep a dated result in the owning slice with the ID, function, options, input, expected answer and reference, public Rust call, features, actual result and revision. Preserve this baseline.
2. Compare a positive case, a boundary or invalid case and a variation that would expose a plausible wrong answer. Check spelling, register, timing units, ordering, multiplicity, bass, alternatives and failure behaviour where applicable. Accept an idiomatic public composition when the client supplies no missing theory, algorithm or hidden policy. Record extra work separately.
3. Report each tested contract as equivalent, partial, divergent, missing or unverified. Record intentional differences and deferrals with reasons. Keep them visible in the full comparison. Verify the catalogue independently of the named functions and rerun the [end-to-end phrase](coverage.md) as stages become available.
4. At release compare the previous and candidate results on the same reference first. Pin a new upstream separately and list added, removed and changed contracts. Give gaps without a commissioned owner an explicit disposition. A full parity claim requires all in-scope contracts and catalogue cases to pass on the published consumer, with exclusions stated. A project can finish with honest gaps.

The [mathematics rule](../../../../project13-foundations-of-music-theory/mathematics.md) applies throughout. General algorithms, including rhythm statistics, scoring, optimisation and test oracles, belong in discrete-maths first. A private helper in a comparison client would conceal the precise gap we are measuring.

## Replay

From this directory, with a fresh temporary directory and Cargo’s cache populated, use these individual commands. The archive is read as data. Check the extracted index SHA-256 against `0f7e4d6b039f66a048f9416a7e55b7f1f95baa66049e28ea4d407127fc3e4ce9`.

```text
curl -L -fsS https://registry.npmjs.org/tonal/-/tonal-6.20.2.tgz -o /tmp/tonal-6.20.2.tgz
tar -xOf /tmp/tonal-6.20.2.tgz package/llms-api.txt > /tmp/tonal-6.20.2.txt
shasum -a 256 /tmp/tonal-6.20.2.txt
rustc --edition 2021 -D warnings check-tonal.rs -o /tmp/check-tonal
/tmp/check-tonal /tmp/tonal-6.20.2.txt
cargo run --offline --locked --quiet --manifest-path probe/Cargo.toml --example tonal | diff -u tonal-observations.txt -
```

The [repository index](https://github.com/tonaljs/tonal/blob/44d07cf99bea9c1e6ac651ce990cd4e8f76e2731/packages/tonal/llms-api.txt) has SHA-256 `52817a291ddff39d85bc6f71066f6e5b6339bd531549fc94682c3737387eba22`. The published and repository signatures agree. Their text differs on slash-bass handling in two Progression conversions and on probability thresholds in RhythmPattern.random and probability. Keep those cases version-specific until behaviour is independently checked.
