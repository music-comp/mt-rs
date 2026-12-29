# Use the CLI and MIDI examples

Choose `mt` for note lists, OTH mode/parent queries and machine-readable metadata. Choose a Cargo example for an orbit progression, a physically voiced geodesic, fixed-melody harmonization or a finite graph report. There is no `mt harmonize` command in the inspected command enum; use `harmonize_melody` below ([command declarations](../../../../crates/mt-cli/src/cli.rs)).

CLI blocks assume the intended `mt` executable is on PATH. From a repository checkout, the equivalent launcher is `cargo run -p music-comp-mt-cli --locked -- <mt arguments>`. Cargo-example blocks run from the repository root; put Cargo options before `--` and example arguments after it. The six examples use the library package's existing development dependencies, including `midly`; their inspected manifests require no optional library `midi` or `serde` feature for these invocations ([library manifest](../../../../crates/mt/Cargo.toml), [CLI binary](../../../../crates/mt-cli/Cargo.toml)).

## Compare harmonics with notes

Use the [release branch setup](../../../discrete-maths-development.md#run-the-release-branch)
for this command. The 0.8 CLI predates `harmonics`.

```sh
cargo run --locked -p music-comp-mt-cli -- harmonics --frequency 110 --reference-pitch 415 --with-midi --max-partial 3 --format json
```

Read `metadata` for the tuning and `series` for the ordered partials.
The first row is the fundamental. The third row is 330 Hz. At A4 = 415 Hz,
that partial sits 3.23 cents above F4. Why does its MIDI field say E4?
MIDI uses A4 = 440 Hz here, where 330 Hz is 1.96 cents above E4.
A positive `deviation_cents` means the partial lies above that note.
Remove `--with-midi` here to omit
the field. At 440 Hz the CLI includes it automatically. A JSON `null`
means the projection was requested but falls outside MIDI range.
See the [row definition](../../../../crates/mt/src/acoustics/comparison.rs)
and the [first project](../../../getting-started.md) for the library API.

## Ask for notes or OTH metadata

G11-1 exercises ordinary commands. Put `--descending` before the scale's text arguments. These commands print numbered pitch spellings, without octave labels; a spelled B# stays B# rather than being rewritten as C. A successful C major seventh has the four entries C, E, G, B ([integration literals](../../../../crates/mt-cli/tests/cli_tests.rs)).

```sh
# G11-1 — complete exercise
set -eu
mt scale list
mt chord list
mt scale C major
mt scale --descending C major
mt chord C Major Seventh
```

The OTH command surface is:

| Task | Command / flags |
| --- | --- |
| Convert an OTH symbol to canonical, ASCII, interval and jazz names | `mt oth name 'C<5 b3 b4>/Ab'` |
| Identify an exact formal voicing in ascending MIDI order | `mt oth name --midi 48,55,62,69` |
| Inspect the generating stack, dual, inversion, orbit, scale and jazz name | `mt oth identify D3 A3 G4 C5` or `mt oth identify --midi 50,57,67,72` |
| Test voice order without verifying spacing | `mt oth identify D A G C` |
| Find compatible parents of an altered stack at its actual transposition | `mt oth identify C G Db Ab` |
| Identify two fourths and inspect their possible parents | `mt oth identify G C B E` |
| Show the dyads even when a formal voicing fits | `mt oth identify --dyads C G B 'F#'` |
| Read a [dyad pair](05-oth-sets-and-stacks.md#ordered-dyads-and-possible-parents) and its jazz name | `mt oth name 'G[4]\|B[4]'` |
| List the 14 orbit identities | `mt oth orbits` |
| List all 52 distinct modes by provisional cluster | `mt oth modes` |
| Select one orbit's modes | `mt oth modes --orbit Q777` |
| Select an opening step in semitones | `mt oth modes --opening 1` |
| Query containing named parent scales | `mt oth parent-scales`, optionally `--orbit Q777` |
| Run the bounded verifier presentation | `mt oth verify` |
| Export all orbit/mode/parent metadata as JSON | `mt oth export` |
| Profile shortest paths from one source | `mt oth geodesic-distribution`, with source/format flags below |

`--opening` and `--orbit` are not an intersection. A supplied Orbit is validated first; invalid input fails even when an opening is supplied. When both inputs are valid, the opening-filter output takes precedence. Use one filter per query for a single selection policy. An opening value with no matching mode gives an empty selection, not a new mode family. Clusters describe step vocabulary; their grouping is provisional, separate from functional terrain and from proof of a theoretical category ([mode handler](../../../../crates/mt-cli/src/cli.rs)).

**Orbit parsing:** CLI orbit filters and the argument examples share `Orbit::from_str`. It accepts exactly these short names, case-insensitively with surrounding whitespace trimmed:

```text
Q777 Q767 Q787 Q676 Q686 Q878 Q868 Q776 Q877 Q867 Q876 Q788 Q786 Q688
```

Human output may display `Q(7,7,7) [major]`; that display string is not an input token. Empty strings, `Q`, prefixes/suffixes such as `Q777suffix`, and unknown `Q999` fail. This corrects the old CLI substring matcher; it does not broaden the separate note-token grammar ([shared parser](../../../../crates/mt/src/quintal/orbit.rs), [Orbit filter parser](../../../../crates/mt-cli/src/cli.rs)).

```sh
# G11-2 — complete exercise
set -eu
mt oth modes --orbit ' q777 '
mt oth modes --opening 1
mt oth parent-scales --orbit Q777
mt oth verify
```

**Verification limit:** a zero exit can include a known informational multiset collision. It must say uniqueness **did not pass**. Only these unordered pairs with these exact sorted multisets are allowed that exception:

| Pair | Shared step multiset |
| --- | --- |
| Q777 / Q877 | [2,2,3,5] |
| Q787 / Q786 | [2,3,3,4] |
| Q686 / Q688 | [2,2,4,4] |
| Q878 / Q876 | [1,3,3,5] |

The public uniqueness verifier returns its first collision; one command does not discover all four. An unexpected pair/payload, a different verification error or a fiber-mode mismatch must fail. This is a narrow presentation policy, not universal theory certification. The private result renderer rejects other verifier failures instead of turning them into successful text ([verification renderer](../../../../crates/mt-cli/src/cli.rs), [actual first-collision API](../../../../crates/mt/src/quintal/modes.rs)).

## Preserve the meaning of exported arrays

**JSON migration in 0.7:** `prime_form` becomes the actual T/I set-class prime form; the old representative moves to the added `representative_pcs` key. For Q777, the intended values are:

| Field | Value / meaning |
| --- | --- |
| `representative_pcs` | [0,2,7,9], the sorted PC representative built from the orbit recipe |
| `prime_form` | [0,2,5,7], the library's canonical set-class prime form |
| first mode `steps` | [2,5,2,3], cyclic gaps around that sorted representative |
| first mode `pcs_from_c` | [0,2,7,9], cumulative modal projection normalized to C |
| a parent `pcs` | Sorted containing scale set, with its own recorded root/type |
| parent `coverage_ratio` | Exact unreduced [4,cardinality], such as [4,5] |

None of these arrays is a physical MIDI tuple. The selected quintal stack order for that set is [0,7,2,9], while a C3 physical root is [48,55,62,69]. Exported note names use the existing sharps-only PC display. Prime form removes transposition/inversion identity; representative and mode data retain their separate roles. Preserve JSON numbers and array order when consuming it. Do not infer prime form from a field's old name ([export assignment](../../../../crates/mt-cli/src/cli.rs), [current prime algorithm](../../../../crates/mt/src/set_class/mod.rs), [14-orbit literal controls](../../../../crates/mt/tests/set_class/test_set_class.rs)).

```sh
# G11-3 — complete exercise
set -eu
mt oth export > oth-modes.json
```

The complete export contains 14 orbit records and 52 distinct modes grouped into clusters. It preserves the parent-query order and integer coverage ratios; its application DTO is separate from the library's validated metadata wire types. Shell redirection creates or truncates its file before `mt` starts. It does not acquire the prevalidation protection of an example's `--export-midi` option.

## Inspect graph distance without choosing a register

`geodesic-distribution` defaults to source set [0,2,7,9] and format `md`. Select four comma-separated note names with `--from`, or four PCs in 0–11 with `--from-pcs`; the two flags conflict. Note tokens here are uppercase A–G with at most one ASCII/Unicode sharp or flat, trimmed around commas. They have no octave; lowercase letters and double accidentals are not accepted by this particular helper. Four distinct PCs must also belong to the base space. `--format` accepts `md` or `json` ([geodesic source parser](../../../../crates/mt-cli/src/cli.rs), [command flags](../../../../crates/mt-cli/src/cli.rs)).

```sh
# G11-4 — complete exercise
set -eu
mt oth geodesic-distribution
mt oth geodesic-distribution --from 'C,G,D,A' --format json > cgda-profile.json
mt oth geodesic-distribution --from-pcs '0,2,6,8' --format md
```

The default profile describes 227 **other** chords; the source is excluded from buckets and `per_chord`. The default source has eccentricity 7. Read each bucket's distance field rather than treating its vector index as distance. `per_chord` orders distance ascending, geodesic count descending, then PC set ascending; tied maximum chords in a bucket use PC order. These graph distances count atomic PC-set edges, not physical semitone totals or played voices ([profile contract](../../../../crates/mt/src/quintal/geodesics.rs), [CLI profile test](../../../../crates/mt-cli/src/cli.rs)).

## Make and hear an orbit progression

`orbit_progression` reads one complete Orbit token per line. Blank lines and lines whose trimmed first character is `#` are ignored; an empty/comment-only file fails. Inline annotations after a token are not part of this grammar. Errors identify the input line where applicable. The required value flag is `--input`; defaults are `--root-pitch C3`, `--inversion 0`, `--duration whole`, `--bpm 120`. `--export-midi` is optional ([orbit file reader](../../../../crates/mt/examples/orbit_progression.rs), [argument owner](../../../../crates/mt/examples/orbit_progression.rs)).

G11-5 uses a temporary directory for its input and MIDI destination. Q777 at A7 with inversion 0 has the exact finite tuple [105,112,119,126], so the four played notes are A7, E8, B8, F#9. Quarter duration at 120 BPM is 480 ticks and 500,000 microseconds per quarter. The generated directory remains available for listening.

```sh
# G11-5 — complete exercise
set -eu
example_dir=$(mktemp -d)
printf 'Q777\n' > "$example_dir/orbits.txt"
cargo run --release -p music-comp-mt --locked --example orbit_progression -- \
  --input "$example_dir/orbits.txt" --root-pitch A7 --inversion 0 \
  --duration quarter --bpm 120 --export-midi "$example_dir/orbit-a7.mid"
printf 'MIDI destination: %s\n' "$example_dir/orbit-a7.mid"
```

The first chord matches the requested bottom pitch in its exact register, using the existing root-position matching order and, when needed, its first permitted matching inversion. Subsequent choices are greedy minimum-L1 root-position candidates in the finite register window; ties use cost, then bottom MIDI pitch, then lexicographic PC set. Requested inversion 0–3 is applied afterward to every selected chord. This is not a global optimizer over every possible register or inversion.

**Finite failures:** changing that A7 request to inversion 1 fails at zero-based voice 3 with computed MIDI pitch 129. It does not wrap, clamp or choose a different register. Malformed/negative/overflow numbers, missing values, duplicate/unknown flags, inversion 4 and invalid duration/BPM values fail recoverably. Values are validated even without export. A boolean cannot consume another option as its value; this example itself has no boolean flags. Existing scientific C4 is MIDI 60; C3 is 48 and C−1 is 0 ([checked fiber step](../../../../crates/mt/src/quintal/fiber.rs), [physical endpoint tests](../../../../crates/mt/examples/orbit_progression.rs)).

## Separate a graph geodesic from its physical rendering

`geodesic` requires `--start-orbit`, `--start-pitch`, `--end-orbit` and `--end-pitch`. Pitches are absolute MIDI note strings such as C3, Bb3 or C-1, parsed by the checked pitch parser. Optional booleans `--allow-inversions` and `--list-all` take no values. Duration/BPM/export options and defaults match the orbit example. `--list-all` prints every rendered shortest graph path, stably sorted by rendered total cost; MIDI export still chooses only the best one ([endpoint resolver](../../../../crates/mt/examples/geodesic.rs), [MIDI pitch parser](../../../../crates/mt/src/note/mod.rs)).

**Zero-edge rule:** equal endpoint PC sets produce a one-vertex graph path. If the resolved physical tuples are identical, return that one chord and movement 0. Q777 C3→C3 therefore gives [48,55,62,69] once. Q777 C3→C4 has the same set but different physical tuples, so it fails `ZeroEdgeEndpointMismatch` before opening a MIDI destination. An empty graph path is `NoPath`, not a zero-cost success. The renderer checks physical endpoint equality before accepting the one-vertex result ([physical renderer](../../../../crates/mt/examples/geodesic.rs)).

```sh
# G11-6 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q777 --end-pitch C3
cargo run --release -p music-comp-mt --locked --example geodesic -- \
  --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 \
  --allow-inversions --list-all --duration half --bpm 120
```

Intermediate voicings are selected greedily along each shortest **graph** path while preserving resolved endpoints. The geodesic tie policy is cost, bottom pitch, then first encountered candidate in ascending octave/inversion-cycle order; it does not use a full-tuple lexical tie rule. That differs from orbit progression's PC-set tie rule. Only a widened translated placement outside MIDI is ordinary candidate absence. Genuine checked construction/cycle failures propagate with their typed sources. The existing low-register three-vertex fixture renders [0,7,14,21] → [0,6,14,21] → [0,6,14,20], total physical movement 2; it is a concrete fixture, not a universal cost for all such queries ([renderer fixtures](../../../../crates/mt/examples/geodesic.rs)).

## Explore the fixed melody under three scopes

`harmonize_melody` uses the fixed raw MIDI melody [60,62,64,62,67,69,72], or C4–D4–E4–D4–G4–A4–C5. It requests K=5 with both voicing perspectives, then K=3 quintal-only and K=3 quartal-only. The default top-voice offset is −12, so harmony's top voice is one octave below each melody note. The example calls the library harmonizer; it adds no separate search algorithm ([harmonizer defaults](../../../../crates/mt/src/harmonize/mod.rs), [example scopes](../../../../crates/mt/examples/harmonize_melody.rs)).

Only `--sort=movement` and `--sort=functional` are supported sort forms; the default is movement. Keep the equals sign: `--sort functional` is not an alternative interface. Functional sorting ranks the returned results by descending count of contiguous canonical pathway matches, then ascending movement. It changes presentation/ranking among those results, not the harmonizer's movement objective. Trajectory labels describe graph-degree motion, not melodic register. Optional `--export-midi` concatenates every returned progression from all three sections in their displayed order.

```sh
# G11-7 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example harmonize_melody -- \
  --sort=functional --export-midi harmonizations.mid
```

There is no melody, BPM, duration, K or scope flag on this example. Its MIDI is fixed at 120 BPM, 240-tick eighth notes and 7/8: seven melody/chord positions take 1,680 ticks per returned progression. The file has a conductor, melody track on channel 0 at velocity 80, and harmony track on channel 1 at velocity 70; both use program 0. Track indices and MIDI channels are separate: track 0 contains conductor metadata, track 1 carries the melody on channel 0, and track 2 carries harmony on channel 1. Select the harmony track by that actual layout when decoding; channel 1 does not mean track index 1. The exporter validates the raw melody independently of the already checked chord carriers ([SMF exporter](../../../../crates/mt/examples/harmonize_melody.rs)).

## Read the other three finite reports

```sh
# G11-8 — complete exercise
set -eu
cargo run --release -p music-comp-mt --locked --example distance_matrix > chord-distances.csv
cargo run --release -p music-comp-mt --locked --example farthest
cargo run --release -p music-comp-mt --locked --example oth_ridge_verify
```

| Example | What to look for |
| --- | --- |
| `distance_matrix` | CSV header `source_pcs,source_orbit,target_pcs,target_orbit,distance`; 51,756 ordered non-self rows plus one header, iterating sorted source then sorted target sets. Orbit names use short Debug labels to avoid commas. |
| `farthest` | Distance distribution from [0,2,7,9], farthest chords/counts, and six saddle chords with normalized betweenness. Its distribution includes the source at d=0, total 228; 227 are other chords and the source's eccentricity is 7. HashMap-dependent order inside ties is not promised. |
| `oth_ridge_verify` | Layered reports of cardinality/orbits, degree-8 ridge, betweenness/inversion stability, connector profiles, ridge walks and set-versus-voicing distinctions. It retains `[FAIL]` for “Q686 is the unique max-inversion-stability orbit.” Read individual marks; process success does not turn every printed claim into a pass. |

These are reports about this finite graph and selected constructions. The ridge example's local register searches do not enumerate every possible voicing or establish a universal theorem about musical motion. Its Summit/Plateau/Saddle labels do not make the Summit the unique maximum-degree orbit: three orbits tie at degree 8 ([CSV owner](../../../../crates/mt/examples/distance_matrix.rs), [farthest owner](../../../../crates/mt/examples/farthest.rs), [retained ridge check](../../../../crates/mt/examples/oth_ridge_verify.rs)).

## Understand MIDI timing and failure boundaries

**Checked SMF contract:**

| Value | Accepted range / interpretation |
| --- | --- |
| Raw MIDI key | 0–127 before conversion to a restricted 7-bit integer |
| Positive note duration | 1–268,435,455 ticks before restricted 28-bit conversion |
| Tempo | 1–16,777,215 microseconds per quarter before restricted 24-bit conversion |
| User BPM on orbit/geodesic | Integer 4–60,000,000 inclusive; tempo is floor(60,000,000 / BPM) |
| Named duration on orbit/geodesic | whole=1,920, half=960, quarter=480 ticks at 480 ticks per quarter |
| Time-signature numerator | Checked before conversion to u8; the fixed harmonize numerator is 7 |

BPM 0 fails before division. BPM 1, 2 and 3 would produce tempos too large for the field; 4 produces 15,000,000, 120 produces 500,000, and 60,000,000 produces 1. Larger BPM values produce zero tempo and fail. This range follows representability, not an arbitrary musical ceiling. No custom tick-duration or raw-melody flag is added to expose helper boundaries.

Positive **note duration** is different from each event's delta. Simultaneous NoteOns use zero deltas; after the first NoteOff advances by the duration, the remaining NoteOffs use zero, as do appropriate meta/end markers. Those zeros are legal. Orbit/geodesic SMFs use Parallel format, 480 TPQ, conductor plus piano channel-0 track, NoteOn velocity 80 and NoteOff velocity 0. Harmonize has the three tracks described above. A file's existence or a printed export message does not establish its event contents.

Each of the three argument examples completes argument/domain work, validates and encodes the entire requested SMF, then performs the requested path write, and only afterward writes stdout. An invalid argument, domain request or encoding must leave an absent MIDI destination absent and an existing destination unchanged. Genuine file-write failures retain their path/operation context and fail; a later filesystem failure has no promised rollback. These protections concern the `--export-midi` destination, not files already opened by shell redirection.

**Process outcomes:** normal completion is 0; application errors, file/encoding errors and non-BrokenPipe stdout errors are 1; the CLI's Clap structural-usage errors retain 2. Only a **direct stdout** `Output(BrokenPipe)` is quiet success 0. A file error with a nested BrokenPipe is still an error. Arguments/domain/file failures happen first even if stdout is closed; a valid requested export has already been written when a later stdout cancellation succeeds quietly. Do not interpret every error containing the words “broken pipe” as success. The entrypoint classifies only the named stdout error and retains best-effort diagnostics ([entrypoint](../../../../crates/mt-cli/src/main.rs)).

## Teach and maintain the distinctions

For a lesson, start with C major seventh's numbered spellings. Then compare Q777's representative, prime form, selected stack and C3 MIDI tuple: one set can support several useful orders and registers. Compare geodesic C3→C3 with C3→C4 before playing a progression. Finally change quarter to half duration at fixed BPM, asking which event deltas change and why simultaneous-note zeros remain zero.

For maintenance, preserve actual command vocabularies/defaults, complete line parsing, known-collision limits, JSON field meanings/order, both selection policies and exact physical endpoints. Keep argument/file/encoding/stdout errors distinct; retain write-and-flush behavior and prevalidation file safety. Verify actual decoded SMF headers, tracks, notes, velocities, deltas and ending ticks. The six example purposes and useful existing tests must survive; an unrelated library/parser/feature change requires current API reconciliation rather than guessed getters or an extra user-facing flag.

After changing a command, recheck its owning declaration, exact valid and invalid arguments, full JSON or decoded MIDI, and stdout/file-error boundaries. An earlier successful example run does not prove a changed command or a later package. [Maintenance](12-maintenance-and-release.md) separates native source checks, CI, archive verification and publication evidence.
