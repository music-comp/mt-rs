# C — Bounded composition tools

Run `consumer/src/bin/c_bounded.rs` with no optional library features. It prints all selected chord tuples and report fields; full output is preserved in the `c-offline` attempt, not reduced to counts.

## Default harmonization

Defaults are `top_voice_offset:-12`, `melody_octave:5`, `duality:Both`, `k:10`. PC melody C/E/G (`[0,4,7]`) therefore targets physical top voices `[60,64,67]`. Observed ranked output:

| Rank | MIDI chord path | Edge movements | Total |
| --- | --- | --- | ---: |
| 0 | `[45,50,56,60] → [45,50,58,64] → [45,50,59,67]` | `[6,4]` | 10 |
| 1 | `[45,50,56,60] → [45,50,59,64] → [45,50,59,67]` | `[7,3]` | 10 |
| 2 | `[46,50,56,60] → [46,50,59,64] → [46,50,59,67]` | `[7,3]` | 10 |
| 3 | `[45,51,56,60] → [45,51,58,64] → [45,51,59,67]` | `[6,4]` | 10 |
| 4 | `[45,51,56,60] → [45,51,59,64] → [45,51,59,67]` | `[7,3]` | 10 |
| 5 | `[46,51,56,60] → [46,51,59,64] → [46,51,59,67]` | `[7,3]` | 10 |
| 6 | `[46,53,56,60] → [46,53,56,64] → [46,53,59,67]` | `[4,6]` | 10 |
| 7 | `[46,53,56,60] → [46,53,57,64] → [46,53,59,67]` | `[5,5]` | 10 |
| 8 | `[45,50,56,60] → [45,50,60,64] → [45,50,60,67]` | `[8,3]` | 11 |
| 9 | `[45,50,56,60] → [45,50,58,64] → [45,50,60,67]` | `[6,5]` | 11 |

Success means validated finite ascending legal OTH progressions, ranked by the defined movement objective over the selected candidate policy. It is not a search over all possible spacings or a stylistic certification. Equal costs use the documented colexicographic candidate-index policy, reading the last melody position first.

## Low MIDI note, three scopes

With raw MIDI `[14]`, offset 0 and k=200, QuintalOnly fails `NoCandidatesForPosition { position:0, top_midi:14 }`. QuartalOnly returns 31 paths and Both returns the same 31 ordered paths. Each is one chord with `per_step_movements:[]` and `total_movement:0`. First tuples are `[0,4,6,14]`, `[0,4,7,14]`, `[0,4,8,14]`; the final tuple is `[1,8,10,14]`. Every tuple and its fields appears in raw stdout.

MIDI 14 is a valid raw target; absence means no playable selected quintal placement fits that finite lower boundary. It does not establish that no conceivable musical voicing exists. Raw `[128]` instead fails `InvalidMidiPitch { position:0, pitch:128 }` before search; an offset cannot legalize an invalid raw MIDI input.

## Numeric figures

G3 has signed sound 55. The complete list `[6,4]` realizes upper notes C4/E4 at `[60,64]`, in numeric interval order. `[10]` requests exactly a tenth: B4 at 71. It does not acquire implied thirds or fifths.

In D Ionian, a third above D4 defaults to F#4. A figure's accidental is a signed delta from that letter's key default:

| Third delta | Returned upper voices | Sounds |
| ---: | --- | --- |
| −1 | F4, A4 | `[65,69]` |
| 0 | F#4, A4 | `[66,69]` |
| +1 | F##4, A4 | `[67,69]` |

The complete singleton `[3]` activates shorthand `[3,5]`, explaining A4. Results preserve the bass Note and spelled/register-bearing upper Notes; they are not a voice-leading plan, doubling choice, or counterpoint approval. Upper voices are in numeric interval order, not necessarily sound-sorted for arbitrary alterations.

A zero figure fails `InvalidInterval { bass_index:0, figure_index:0, interval:0 }`. One bass with no outer figure list fails `LengthMismatch { bass_notes:1, figures:0 }`; empty inner list and absent outer list are different requests.

## Counterpoint reports

The stationary pair CF `[C4,C4]`, CP `[C5,C5]` returns `CounterpointResult { valid:true, violations:[] }`. The successive-perfect predicate requires both voices to move nonzero in the same sounding direction. Repeated stationary octaves do not satisfy that predicate.

For CF `[C4,C4,D4]`, CP `[C5,E4,D5]` is valid with no violations. Replacing E4 with Fb4 keeps sound 64 but yields `valid:false` and exactly:

`Violation { position:1, rule:"dissonance", description:"Dissonant written interval at position 1 (staff steps 3, signed sound +4)" }`.

Spelling distinguishes a major third from a diminished fourth. The returned description is observed text, not a promised stable wire literal. The unequal request, three CF Notes against one CP Note, returns `LengthMismatch { cantus_firmus:3, counterpoint:1 }`.

An analyzable but musically flagged exercise is an Ok report, not a Result error. Check both the Result and `valid`/`violations`. This detector implements five bounded predicates: vertical full-quality consonance, exact opening, exact closing, same-family parallel perfects with actual similar motion, and crossing relative to the first strict sounding separation. It does not implement every first-species or historical stylistic rule. A passed report certifies only those implemented checks for those supplied Notes.

Sources used: assignment/harmonization and figured-bass/counterpoint guides; source public signature discovery and module exports; complete runnable consumer observations. No algorithm changes were made.
