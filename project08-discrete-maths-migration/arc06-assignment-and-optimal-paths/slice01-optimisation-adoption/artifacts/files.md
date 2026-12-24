# mt-rs file dispositions

Project01 and Project08 · Arc06. Tree inventories use git ls-tree -r at the exact revisions. The inherited tree has 65 Rust files, the original project reference has 153, and the final pair has 161. This is a file index. Operation counts and site-level decisions live in the [owning close](../closing-report.md).

## Timing disposition

Two methods occur only in retired MIDI playback code. In the inherited revision see src/midi/duration.rs (Duration::to_ticks, including nested 3/2 dots and 2/3 triplets) and src/midi/playback/timing.rs (duration_to_ms, fixed PPQ, integer milliseconds per beat). Removal was in 352a2b9. There are zero live sites for those two methods. Current MIDI file encoding is a separate concern.

Duncan has been asked to decide whether to commission a checked timing API. This historical candidate remains open for that decision. Before implementation specify rounding for nested ratios and non-divisible PPQ, zero-tempo handling, overflow and ticks-to-time accuracy. Preserve credit and test exact values and non-integral boundaries. No playback product or deleted code restored.

## Historical witness

Inherited tree `20c9f2ad846eb3126106c44b4f8b80bb6873fed3`. The destination identifies the present owner or the removal commit. A successor suite covers the named subject and need not have the same test bodies. The [provider notice](https://github.com/music-comp/discrete-maths/blob/release/0.1.x/NOTICE.md) preserves licence and derivation information.

| Original path | Successor or retirement | Disposition |
|---|---|---|
| `examples/hypnotic_techno.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/midi_cc_demo.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/nocturne.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/nocturne_duo.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/simple_midi_test.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/synth_chords.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/techno_bass.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/bin/rustmt.rs` | `crates/mt-cli/src/cli.rs` | Command dispatch through cb053f5 and d906a88. Keep presentation and parsing. |
| `src/chord.rs` | `crates/mt/src/chord/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/chord.rs` | `crates/mt/src/chord/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/errors.rs` | `crates/mt/src/chord/errors.rs` | Type, parser or domain error. |
| `src/chord/number.rs` | `crates/mt/src/chord/number.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/quality.rs` | `crates/mt/src/chord/quality.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/interval.rs` | `crates/mt/src/interval/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/interval/errors.rs` | `crates/mt/src/interval/errors.rs` | Type, parser or domain error. |
| `src/interval/interval.rs` | `crates/mt/src/interval/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/lib.rs` | `crates/mt/src/lib.rs` | Rust exports and workspace split. |
| `src/midi.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/builder.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/duration.rs` | `352a2b9` | Deleted rhythm and tempo calculations. See the timing disposition above. |
| `src/midi/event.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/export.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/file.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/error.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/player.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/ports.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/scheduler.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/timing.rs` | `352a2b9` | Deleted rhythm and tempo calculations. See the timing disposition above. |
| `src/midi/types.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/note.rs` | `crates/mt/src/note/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/errors.rs` | `crates/mt/src/note/errors.rs` | Type, parser or domain error. |
| `src/note/key_signature.rs` | `crates/mt/src/note/key_signature.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/note.rs` | `crates/mt/src/note/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/pitch.rs` | `crates/mt/src/note/pitch.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/pitch_symbol.rs` | `crates/mt/src/note/pitch_symbol.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale.rs` | `crates/mt/src/scale/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/errors.rs` | `crates/mt/src/scale/errors.rs` | Type, parser or domain error. |
| `src/scale/mode.rs` | `crates/mt/src/scale/mode.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/scale.rs` | `crates/mt/src/scale/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/scale_type.rs` | `crates/mt/src/scale/scale_type.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/wasm/chords.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/mod.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/parsers.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/scales.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/types.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/utils.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `tests/chord/test_chord.rs` | `crates/mt/tests/chord/test_chord.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_enharmonics.rs` | `crates/mt/tests/chord/test_enharmonics.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_number.rs` | `crates/mt/tests/chord/test_number.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_quality.rs` | `crates/mt/tests/chord/test_quality.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_regex.rs` | `crates/mt/tests/chord/test_regex.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/interval/test_interval.rs` | `crates/mt/tests/interval/test_interval.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/midi_integration.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `tests/midi_playback_integration.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `tests/note/test_key_signature.rs` | `crates/mt/tests/note/test_key_signature.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_note.rs` | `crates/mt/tests/note/test_note.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_notes_trait.rs` | `crates/mt/tests/note/test_notes_trait.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_pitch.rs` | `crates/mt/tests/note/test_pitch.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_pitch_symbol.rs` | `crates/mt/tests/note/test_pitch_symbol.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_additional_scales.rs` | `crates/mt/tests/scale/test_additional_scales.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_exotic_scales.rs` | `crates/mt/tests/scale/test_exotic_scales.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_regex.rs` | `crates/mt/tests/scale/test_regex.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_scale.rs` | `crates/mt/tests/scale/test_scale.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/tests.rs` | `crates/mt/tests/tests.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |

## Active files

Final candidate `201904aa3839ca167e4ec9439985611cf7d9b29a`. Compare to `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`. Added paths appear with a plus. Removed paths since that reference are listed below. Each row indicates the owning arc or range and identifies regression evidence separately from production code.

| Current path | Arc | Disposition |
|---|---|---|
| `crates/mt-cli/src/cli.rs` | 01–06 | Command parsing and rendering, public library operations delegated. |
| `crates/mt-cli/src/cli/identify.rs` | 01–06 | Command parsing and rendering, public library operations delegated. |
| `crates/mt-cli/src/main.rs` | 01–06 | Command parsing and rendering, public library operations delegated. |
| `crates/mt-cli/tests/cli_tests.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/examples/distance_matrix.rs` | 05–06 | Provider graph views and musical classifications. |
| `crates/mt/examples/farthest.rs` | 05–06 | Provider graph views and musical classifications. |
| `crates/mt/examples/geodesic.rs` | 04–06 | Physical projections, motion and tie policy in examples. |
| `crates/mt/examples/harmonize_melody.rs` | 04–06 | Physical projections, motion and tie policy in examples. |
| `crates/mt/examples/orbit_progression.rs` | 04–06 | Physical projections, motion and tie policy in examples. |
| `crates/mt/examples/oth_ridge_verify.rs` | 05–06 | Provider graph views and musical classifications. |
| `crates/mt/examples/support/mod.rs` | 06 | MIDI encoding, field ranges, time and I/O policy. |
| `crates/mt/src/analysis/mod.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/analysis/roman.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/analysis/secondary.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/chord/errors.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/chord/mod.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/chord/number.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/chord/quality.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/counterpoint/mod.rs` | 02, 06 | Coordinate calculations and named musical rules. See Arc06 inventory. |
| `crates/mt/src/figured_bass/mod.rs` | 02, 06 | Coordinate calculations and named musical rules. See Arc06 inventory. |
| `crates/mt/src/harmonize/candidates.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/harmonize/canonicalize.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/harmonize/functional.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/harmonize/mod.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/harmonize/viterbi.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/harmony/common_tones.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/harmony/compatibility.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/harmony/diatonic.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/harmony/mod.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/harmony/pivot.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/interval/errors.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/interval/mod.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/lib.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/neo_riemannian/mod.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| +`crates/mt/src/note/directed_tests.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/src/note/errors.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/note/key_signature.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/note/mod.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/note/pitch.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/note/pitch_symbol.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| +`crates/mt/src/note/register_tests.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/src/oth/dyad.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/oth/identify.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/oth/jazz.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/oth/mod.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/centrality.rs` | 05 | Canonical graph adapters, public distributions and views. |
| `crates/mt/src/quartal/constructors.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/conversion.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/display.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/duality.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/error.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/quartal/functional.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/interval.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/mod.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/quartal/modes.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/orbit.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/types.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quartal/verification.rs` | 04, 06 | Physical and inversion laws, movement and register policy. |
| `crates/mt/src/quartal/voicing.rs` | 04, 06 | Physical and inversion laws, movement and register policy. |
| `crates/mt/src/quintal/base_space.rs` | 05 | Canonical graph adapters, public distributions and views. |
| `crates/mt/src/quintal/centrality.rs` | 05 | Canonical graph adapters, public distributions and views. |
| `crates/mt/src/quintal/constructors.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/display.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/distance.rs` | 05 | Canonical graph adapters, public distributions and views. |
| `crates/mt/src/quintal/duality.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/error.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/quintal/fiber.rs` | 04, 06 | Physical and inversion laws, movement and register policy. |
| `crates/mt/src/quintal/functional.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/geodesics.rs` | 05 | Canonical graph adapters, public distributions and views. |
| `crates/mt/src/quintal/group.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/mod.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/quintal/modes.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/orbit.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/stack.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/types.rs` | 01–05 | Finite actions, stacks, orbit classification, chord naming and musical views. |
| `crates/mt/src/quintal/verification.rs` | 04, 06 | Physical and inversion laws, movement and register policy. |
| `crates/mt/src/scale/errors.rs` | 01–06 | Exports, domain types and errors. |
| `crates/mt/src/scale/mod.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/scale/mode.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/scale/scale_type.rs` | 01–03 | Cyclic, coordinate and finite laws. Keep spelling, quality, recipes and parsing. |
| `crates/mt/src/set_class/forte.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/set_class/mod.rs` | 01–03 | Finite actions, template selection and musical labels or tables. |
| `crates/mt/src/voice_leading/min_l1.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/src/voice_leading/mod.rs` | 02, 04, 06 | Checked assignment and movement, layered ranking, candidate or trajectory policy. |
| `crates/mt/tests/analysis/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/analysis/test_roman.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/analysis/test_secondary.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_chord.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_enharmonics.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_identify.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_number.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_quality.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/chord/test_regex.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/counterpoint/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/counterpoint/test_counterpoint.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/coverage.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/figured_bass/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/figured_bass/test_figured_bass.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/tests/finite_actions.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmonize/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmonize/test_harmonize.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmony/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmony/test_common_tones.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmony/test_compatibility.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmony/test_diatonic.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/harmony/test_pivot.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/tests/identification_harmony.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/interval/test_between.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/interval/test_compound.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/interval/test_interval.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/neo_riemannian/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/neo_riemannian/test_nr.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_enharmonic.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_key_signature.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_note.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_notes_trait.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_pitch.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/note/test_pitch_symbol.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/tests/ordered_stack_identity.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/tests/oth/dyads.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/oth/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_centrality.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_constructors.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_display.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_duality.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_functional.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_modes.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_quartal_quintal_identity.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_root_constructors.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_types.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_verification.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quartal/test_voicing.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| +`crates/mt/tests/quintal/physical_voices.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_base_space.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_centrality.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_constructors.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_display.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_distance.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_distance_matrix.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_duality.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_fiber.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_fiber_orbits.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_geodesics.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_modes.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_orbit.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_stack_contract.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_types.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/quintal/test_verification.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/scale/test_additional_scales.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/scale/test_exotic_scales.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/scale/test_identify.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/scale/test_regex.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/scale/test_scale.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/set_class/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/set_class/test_set_class.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/tests.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/voice_leading/mod.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/voice_leading/test_min_l1.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |
| `crates/mt/tests/voice_leading/test_voice_leading.rs` | Tests | Behavioural oracle or fixture. Keep independent of production implementations. |

Removed since original reference — none.
