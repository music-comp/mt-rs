# Runnable studies

Start with Rust 1.91 or newer and Git. Run the examples from the root of
the cloned repository.

```sh
git clone --branch release/0.9.x https://github.com/music-comp/mt-rs.git
cd mt-rs
```

Each link opens the complete program. The commands use the workspace
lockfile and need no extra features. Arguments after `--` go to the example.

## Harmonic walks

[Harmonic walk](../crates/mt/examples/harmonic_walk.rs) asks what remains
visible after a move and a hold. Run
`cargo run --locked -p music-comp-mt --example harmonic_walk` with default
features. The [walk how-to](harmonic-walk.md) builds a fresh caller.

## Note names and sound

Which fields change when B3 is written C♭4? [One key, two names](../crates/mt/examples/one_key_two_names.rs)
compares ASCII and Unicode spellings, then asks which notes fit MIDI
and which fit the written octave of a Rust `Note`. Run
`cargo run --locked -p music-comp-mt --example one_key_two_names` with default features
on a checkout containing this study. It is new since 0.9.0.

## Harmonic spaces

Which chords are next to C major? Predict the answer if two pitches must
stay, then try moving the root by a perfect fifth. [Neighbours of C](../crates/mt/examples/neighbours_of_c.rs)
also keeps the move fixed and changes the vocabulary around D–F–A–C.
Run `cargo run --locked -p music-comp-mt --example neighbours_of_c` on a
checkout with harmonic spaces. This example needs no extra features and
is new since 0.9.0.

## Chord construction

In [Which notes follow C?](../crates/mt/examples/which_notes_follow_c.rs),
four players start on C4, E4, G4 and B4. Change the first player's starting
note to C♯4. Predict which players follow when two independent fifths are
interleaved. Run `cargo run --locked -p music-comp-mt --example which_notes_follow_c`
on a checkout with voice recipes. Compare the result with two ways of using
thirds. The example requires no extra features and is new since 0.9.0.

On a checkout containing [Chord stacks](../crates/mt/examples/chord_stacks.rs),
run `cargo run --locked -p music-comp-mt --example chord_stacks` without extra
features. This study is new since the 0.9.0 release.

Which seventh chords of C major can also be built with OTH fifths?
Predict the result for D–F–A–C before running the study. Compare the two
spellings, then try changing the tonic. The example preserves the original
recipe while asking the unordered pitch-class set for another reading.
See how `ToRecipe` exposes the scale degree's construction and
`PitchContent` compares it directly with an OTH symbol.

## Acoustics and tuning

| Study | Question and command |
|---|---|
| [Pure fifths](../crates/mt/examples/pure_fifths.rs) | How does a rising chain of pure fifths drift from equal temperament? `cargo run --locked -p music-comp-mt --example pure_fifths` |
| [Two routes to E](../crates/mt/examples/two_routes_to_e.rs) | How do a fifth stack and its fourth dual meet, and how do the two E pitches differ? `cargo run --locked -p music-comp-mt --example two_routes_to_e` |
| [Periodic harmonics](../crates/mt/examples/periodic_harmonics.rs) | How does a caller-defined periodic grid compare with physical partials? `cargo run --locked -p music-comp-mt --example periodic_harmonics` |

## Voice leading and OTH

| Study | Question and command |
|---|---|
| [Voicing space](../crates/mt/examples/voicing_space.rs) | How do finite ranks relate to a sounding register? `cargo run --locked -p music-comp-mt --example voicing_space` |
| [Registered motion](../crates/mt/examples/registered_motion.rs) | How do semitone shifts, scalar shifts and anchored mappings differ? `cargo run --locked -p music-comp-mt --example registered_motion` |
| [Harmonic connection](../crates/mt/examples/harmonic_connection.rs) | Where do the two halves of *Four Returns* arrive? `cargo run --locked -p music-comp-mt --example harmonic_connection` |
| [Harmonic return](../crates/mt/examples/harmonic_return.rs) | What happens to the players over four laps of *Four Returns* by Duncan McGreggor and Sofie? `cargo run --locked -p music-comp-mt --example harmonic_return` |
| [The Borrowed Step](../crates/mt/examples/borrowed_step.rs) | How does an added midpoint step change the quartet study by Duncan McGreggor and Sofie? `cargo run --locked -p music-comp-mt --example borrowed_step` |
| [Musical actions](../crates/mt/examples/musical_actions.rs) | Which actions preserve a chord and exchange its dyads? `cargo run --locked -p music-comp-mt --example musical_actions` |
| [Geodesic](../crates/mt/examples/geodesic.rs) | Which shortest chord routes connect two endpoints? `cargo run --locked -p music-comp-mt --example geodesic -- --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3` |
| [Orbit progression](../crates/mt/examples/orbit_progression.rs) | How can a list of orbits become a voice-led progression? `cargo run --locked -p music-comp-mt --example orbit_progression -- --input crates/mt/examples/data/orbit_progressions/cadence.txt --root-pitch C3` |
| [Harmonize melody](../crates/mt/examples/harmonize_melody.rs) | How do the supported scopes rank harmonizations of a melody? `cargo run --locked -p music-comp-mt --example harmonize_melody` |

To save a MIDI file, append `--export-midi study.mid` to the geodesic
or orbit progression command. For the melody example, append
`-- --export-midi study.mid`. For *The Borrowed Step*, append
`-- --midi study.mid`. To rank melodies by function, try
`-- --sort=functional` on the melody example.

## Graph studies

| Study | Question and command |
|---|---|
| [Farthest](../crates/mt/examples/farthest.rs) | How are distances and saddle chords distributed from C–D–G–A? `cargo run --locked -p music-comp-mt --example farthest` |
| [Distance matrix](../crates/mt/examples/distance_matrix.rs) | What are the distances between distinct base-space chords? `cargo run --release --locked -p music-comp-mt --example distance_matrix` |
| [Ridge verification](../crates/mt/examples/oth_ridge_verify.rs) | Do the orbit and saddle properties follow from the public graph operations? `cargo run --release --locked -p music-comp-mt --example oth_ridge_verify` |

The matrix prints CSV to standard output. The ridge verification evaluates
many sources, so use the release build for a shorter run. For API contracts
and advanced representations, see the [library field manual](skills/library/SKILL.md)
and [advanced studies](advanced-studies.md).
