# CC technical verification · paired Project01/08

29 December 2026 · Proposed result for independent review

## Scope and disposition

The musical consumer comparison supports proposed acceptance of the Project08 migration and Project01 provider as exercised by these consumers. Duncan retains acceptance authority. DM-05 and MT-05 remain deferred to Project06 · Rhythm and Musical Time. No source changes, publication or closure were performed.

| Domain | Observation | Disposition |
|---|---|---|
| Musical coordinates and intervals | Archived public musical oracle agrees byte for byte, including extreme accidental and octave spellings in the voice-leading cases. | Pass for tested public projections |
| Finite chords and transformations | Independent growth reconstructs the 228-chord graph. All adjacency rows and 51,984 ordered endpoint pairs agree, including all 2,101,092 enumerated shortest paths, maximum 1,136. Independent closure and path counts agree. | Pass |
| Graph scores and missing endpoints | Centrality agrees with independently accumulated path interiors within 1e-12. Score bits, order, saddle and orbit outputs match between releases. Missing chord behavior checked. | Pass |
| Wire contract | Debug projections, canonical JSON, round trip and 14 malformed variants are compared, including error text. | Pass |
| Ordered voices and assignment | 4,369 voice-list pairs and 26,244 physical tetrad pairs checked against permutation optima. The second oracle adds 1,225 boundary tetrad pairs against all 24 permutations. | Pass |
| Harmonisation | 108 cases and 228 returned paths checked for step sums and ordering. Independent enumeration checks 384 singleton scope/target combinations and complete three-note candidate rankings for three scopes. Inputs include invalid pitches, empty melody and k=0. | Pass |
| CLI | Nine cases across three releases include successful commands and invalid inputs. Eight match status, stdout and stderr exactly. Export matches after removing only its version value. Version and top-level help intentionally differ with the new harmonics command. | Pass with intended metadata and command additions |
| MIDI | Fresh return, melody, functional melody, fixed and inversion-allowed geodesic MIDI and transcripts match all three releases. Fixed, route, return, melody and functional scores also match preserved fixtures. | Pass |
| Four Returns | New public API client connects dyads, action, origin, scalar target, registered route, comparison and return map. Successor finite/registered 12/12, octave 0/48, group sizes 4/1, 60 physical edges checked. Independent decoder checks 49 original stops, 52 attacks and releases at tick 32640 and 40 study stops, 52 attacks and releases at tick 24960. Three corrupted MIDI controls rejected. | Pass for current added API and score |
| Historical boundary | Current Four Returns client cannot compile against 0.7.3 or 0.8.0 because its public API was added later. This is intended scope. The older common APIs and MIDI were checked separately. | Expected addition |

## Pins and execution

Apple Silicon, rustc 1.95.0. Local scratch was /private/tmp/cc-paired.yYomFm. The exact source commits are

- reference mt 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef (0.7.3)
- previous mt 99dfc2d3467dce4cdadc79dd3065912e9bc434d5 (0.8.0), maths 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae (0.1.0)
- current mt f52038140b11a9008de622356bb6ddf3116bdc36 (0.9.0), maths 8aa82260acb8352100c041dd85f25df7531a9b37 (0.2.0)

Builds used Git archives in private scratch and a path patch to the corresponding maths source. Cargo updated the temporary lockfiles to reflect that patch. This establishes local source-pair behavior, not registry identity. Dependencies were already cached and Cargo ran offline. The source checkout and planning index were untouched.

The following commands reproduce the common probes. Set M and D to the local clones, P to the mt planning worktree, and W to a fresh absolute temporary directory. Commands run from a shell. No custom shell program is required.

```console
M=/Users/oubiwann/lab/music-comp/mt-rs
D=/Users/oubiwann/lab/music-comp/discrete-maths
P="$M/.worktrees/planning"
W=$(mktemp -d /private/tmp/cc-replay.XXXXXX)
A="$P/project08-discrete-maths-migration/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts"
mkdir -p "$W"/{reference,previous,current}/{mt,dm}
git -C "$M" archive 2439924a | tar -xf - -C "$W/reference/mt"
git -C "$M" archive 99dfc2d3 | tar -xf - -C "$W/previous/mt"
git -C "$M" archive f5203814 | tar -xf - -C "$W/current/mt"
git -C "$D" archive 1f81cad | tar -xf - -C "$W/previous/dm"
git -C "$D" archive 8aa8226 | tar -xf - -C "$W/current/dm"
mkdir -p "$W"/{previous,current}/mt/.cargo
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/previous/dm" }\n' "$W" > "$W/previous/mt/.cargo/config.toml"
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/current/dm" }\n' "$W" > "$W/current/mt/.cargo/config.toml"
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$W/target"
```

For each of reference, previous and current set V to the label, then run

```console
(cd "$W/$V/mt" && cargo +1.95.0 build --release --all-features -p music-comp-mt -p music-comp-mt-cli --lib --bins --examples)
mkdir -p "$W/$V/bin" "$W/$V/deps"
cp "$W/target/release/mt" "$W/target/release/libmusic_comp_mt.rlib" "$W/$V/bin/"
cp "$W/target/release/examples/"{orbit_progression,harmonize_melody,geodesic} "$W/$V/bin/"
cp -R "$W/target/release/deps/." "$W/$V/deps/"
rustc +1.95.0 --edition 2021 -O -Dwarnings -L "dependency=$W/$V/deps" --extern "music_comp_mt=$W/$V/bin/libmusic_comp_mt.rlib" "$A/musical-oracle.rs" -o "$W/$V/bin/musical-oracle"
rustc +1.95.0 --edition 2021 -O -Dwarnings -L "dependency=$W/$V/deps" --extern "music_comp_mt=$W/$V/bin/libmusic_comp_mt.rlib" "$A/graph-proof.rs" -o "$W/$V/bin/graph-proof"
rustc +1.95.0 --edition 2021 -O -Dwarnings -L "dependency=$W/$V/deps" --extern "music_comp_mt=$W/$V/bin/libmusic_comp_mt.rlib" "$A/music6.rs" -o "$W/$V/bin/music6"
"$W/$V/bin/musical-oracle" > "$W/$V/musical.txt"
"$W/$V/bin/graph-proof" > "$W/$V/graph.bin"
"$W/$V/bin/music6" > "$W/$V/music6.txt"
```

The archived wire.rs additionally needs the matching serde_json rlib from that version's deps directory, supplied with --extern serde_json=PATH. Compare outputs with cmp against reference. The expected SHA-256 values are

- graph.bin a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b
- musical.txt 1ec7511d845f56a94e1c36e97f45fb8b74639cdee6eaf0da6ed2a5a8b7734779
- music6.txt e05e4109e6345d07bc0068436eff1f54e5860541073c58af726d790f15b01710
- wire.txt c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6

Run the included cc-cli.rs with the scratch root as its argument after compiling it with rustc. Its export mismatch is resolved by cc-export.rs after saving each release's mt oth export to V/export.txt. The version string alone is normalized.

For each release in a fresh output directory, run orbit_progression --input orbits.txt --root-pitch C3 --export-midi return.mid with the nine lines Q777 Q786 Q686 Q776 Q787 Q786 Q686 Q786 Q777, one per line. Run harmonize_melody --export-midi melody.mid and harmonize_melody --sort=functional --export-midi functional.mid. The fixed and inversion geodesic commands use --start-orbit Q777 --start-pitch C3 --end-orbit Q686 --end-pitch C3 and respectively --export-midi fixed.mid and --allow-inversions --export-midi route.mid. Compare both output transcripts and MIDI.

## MIDI fingerprints and independent checks

- return.mid 5aff3b6f94f674ed777f0261402a3b5918c642fbc84c5662ec80564ac7782a23
- melody.mid and functional.mid 58b8c57f642b1d5a1b2693ffd040727774f5ea8fa7cf24e6b9b39bff0dceb55c
- fixed.mid 960708416f3390a5cf0c51182c4b0d48257db0345980573294d72ca00354ea07
- route.mid bec19409851bcfee0c830e7ed2564f111f64cb643eacce0d7132dd064f1f2be3
- borrowed.mid 61661c001019ed6d769c624c8ed107f1a955bed70a29cb77becc10d3449d2803

The current borrowed_step --midi borrowed.mid example generated the study. The archived Project11 acceptance/journey.rs client was compiled against current and reproduced opening [48,55,62,69], target [50,57,67,72] and basses [48,50,55,57,60]. The archived Arc06 performance.rs, negative.rs and compare.rs were compiled with Rust 2024, linking midly from the example build for the first two. The reference walk is the current library's examples/four_returns/walk.txt and reference MIDI is the maths release's examples/four_returns/Four-returns.mid. The performance executable takes walk, original MIDI, study MIDI and a temporary WAV path. The negative executable takes walk, original MIDI, study MIDI and the performance executable path. It rejected pitch, onset and cutoff corruption. The compare executable takes study stdout, performance stdout and walk. All 49 tuples and 40 printed stops with times matched. The score checks do not establish perceived resolution or listening quality.

## Limits

These are selected archived Rust oracles plus fresh CLI and MIDI replay, with overlap among checks. They are not a count of unique tests or proof of every API input. The MIDI comparison establishes exact bytes for these examples and fixtures. The provider's independent mathematical domains, package custody and full project ledger remain with the independent reviewer and coordinator. Only Duncan can accept the projects.
