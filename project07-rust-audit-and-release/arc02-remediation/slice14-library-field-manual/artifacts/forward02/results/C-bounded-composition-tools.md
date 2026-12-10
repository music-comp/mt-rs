# C — Bounded composition tools

The independent program `notebook/src/bin/c.rs` uses the supplied library with no optional features. `C-output.txt` contains every returned default progression, every single-note placement under the two successful scopes, full figured-bass records and full counterpoint reports. The source algorithms were not changed.

```sh
cd /private/tmp/mt-rs-slice14-forward-02/results/notebook
RUSTUP_TOOLCHAIN=1.100.1 CARGO_TARGET_DIR=/private/tmp/mt-rs-slice14-forward-02-target cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/results/notebook/Cargo.toml --bin c
```

## Harmonize C–E–G with defaults

The request is `MelodyInput::PitchClasses(vec![0,4,7])` and `HarmonizeOptions::default()`. Actual defaults are `melody_octave:5`, `top_voice_offset:-12`, `duality:Both`, `k:10`. They target physical top pitches `[60,64,67]`.

All returned four-voice tuples, edge costs and totals are printed. The first progression is `[[45,50,56,60],[45,50,58,64],[45,50,59,67]]`, edge movements `[6,4]`, total 10, trajectory Ascent. The next is `[[45,50,56,60],[45,50,59,64],[45,50,59,67]]`, edges `[7,3]`, total 10, trajectory Mixed. The ten totals are `[10,10,10,10,10,10,10,10,11,11]`.

The constructor-validated result exposes `chords()`, `per_step_movements()` and `total_movement()`; these are calculated from the actual selected progression. `classify_trajectory` refers to graph-degree trends, not the ascending top melody. The finite selected candidate policies do not search every possible spacing or impose a classical harmonic grammar. Equal costs use the implementation's stable colexicographic candidate-index tie rule, so displaying equal totals alone would miss relevant identity/order.

## Compare scopes at raw MIDI 14

Each request uses `MelodyInput::Pitches(vec![14])`, `top_voice_offset:0`, `k:200`, and the named scope. The scientific melody octave is unused for raw MIDI input.

| Scope | Actual result |
| --- | --- |
| QuintalOnly | `NoCandidatesForPosition { position:0, top_midi:14 }` |
| QuartalOnly | 31 placements, beginning `[0,4,6,14]`, then `[0,4,7,14]`, ending `[1,8,10,14]` |
| Both | The same 31 surviving placements in this request |

The complete ordered arrays are retained in `C-output.txt`. Every result has one chord, `per_step_movements:[]` and `total_movement:0`; a singleton has no movement edge. Raw 14 is valid MIDI, but the selected quintal recipes have no finite placement that low. The error establishes candidate absence at that position under that scope, not universal impossibility for every imaginable chord/voicing. Quartal/Both success establishes legal selected finite placements, not stylistic suitability.

The raw request `[128]` fails `InvalidMidiPitch { position:0, pitch:128 }`; the default offset cannot rescue invalid raw input. An empty PC request fails `EmptyMelody`. These are request failures before a successful progression exists.

## Realize numeric figures

For G3, written bass sound 55, in C Ionian:

| Requested whole list | Actual upper Notes | Sounds |
| --- | --- | --- |
| 6,4 | C4, E4 | `[60,64]` |
| 10 | B4 | `[71]` |

The exact 6/4 shorthand produces two upper voices and sorts by numeric interval number, fourth then sixth. A standalone 10 is a compound third: ten letter-count positions above G3 lands on B4. It does not invoke the 3/5 shorthand or create an extra fifth. Bass Notes are preserved in their full records.

For D4 in D Ionian, a third-only request implies a fifth as well:

| Third delta | Actual upper Notes | Sounds |
| --- | --- | --- |
| −1 | F4, A4 | `[65,69]` |
| 0 | F#4, A4 | `[66,69]` |
| +1 | F##4, A4 | `[67,69]` |

The accidental field is a signed delta relative to the target letter's key default. D major supplies F-sharp, so −1 removes its sharp and +1 raises it to double-sharp. Figured bass retains these letter-aware spellings even where the general chord constructor has a bounded fallback policy.

A zero figure returns `InvalidInterval { bass_index:0, figure_index:0, interval:0 }`. One bass and no figure lists returns `LengthMismatch { bass_notes:1, figures:0 }`. Success realizes the specified intervals above each bass in a supported key/mode, with exact symbolic sounds; it does not supply voice leading, doublings, a full continuo solution or automatic finite MIDI conversion.

## Read counterpoint reports as reports

The actual short exercises and results are:

| Cantus | Counterpoint | Actual report |
| --- | --- | --- |
| C4, C4 | C5, C5 | `valid:true`, `violations:[]` |
| C4, D4 | C5, D5 | `valid:false`, one violation at position 1, rule `parallel_perfect` |
| C4, C4, D4 | C5, E4, D5 | `valid:true`, `violations:[]` |
| C4, C4, D4 | C5, Fb4, D5 | `valid:false`, one violation at position 1, rule `dissonance` |

The stationary octave pair has zero movement in each voice. The implemented successive-perfect predicate requires nonzero same-direction movement in both voices; an unchanged octave is therefore accepted. Moving C4/C5 to D4/D5 meets that predicate.

The interior E4 and Fb4 both sound at 64. C4→E4 is a major third; C4→Fb4 is a diminished fourth, with staff-step difference 3 and signed sound difference +4. The latter produces the actual description `Dissonant written interval at position 1 (staff steps 3, signed sound +4)`. Enharmonic sound alone would miss the distinction. The endpoints are held fixed as accepted octaves, isolating the interior spelling result.

Unequal lengths return `CounterpointError::LengthMismatch { cantus_firmus:2, counterpoint:1 }`, an actual `Err`. Equal-length exercises with musical violations still return `Ok(CounterpointResult)`, whose `valid` field equals whether the violation vector is empty. The full output retains descriptions, positions and rules; a count would lose the diagnostic.

This checker covers five documented predicates: full written-quality consonance, bounded opening, bounded closing, same-direction perfect families and crossing relative to the first strict sounding side. It does not certify all first-species practice. Reports preserve category order: vertical findings first (dissonance before crossing at a shared position), opening, closing, then chronological perfect-family transitions. Passive report deserialization, when serde is enabled, does not rerun the musical check.

Guides used: assignment/harmonization (09), figured bass/counterpoint (10), representations (02) and their source/test maps. Current module ownership and test wiring were inspected. The final consumer Clippy run passes with warnings denied after replacing an unnecessary cloned figure vector with `std::slice::from_ref`; the failed lint attempt is retained.
