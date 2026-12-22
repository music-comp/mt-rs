# Physical voices, inversion cycles and spacing · Local acceptance

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sophie accepted S01–S05 after CDC's independent decision. Provider `e715c3c16e17875d72904c168fbb3c36b88381e6`, mt-rs `974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c`. Each assignment shared across two plans has a single delivery and one joint decision. The records below preserve CC's proposed status at handoff. Temporary file and log names in the contributor records refer to private scratch. The committed source and tests are the delivered change.

## Manager verification

Sophie ran from the two Git archives. Locked metadata located the direct provider at the intended export. The actual composite action shell block ran against a detached local clone of its declared revision. Both Cargo versions selected that clone and the action refused to overwrite its previous configuration. Hosted CI remains a separate gate.

Formatting, make lint, make docs and make coverage-check passed with 8,377 of 8,656 lines covered (96.78%). Stable 1.95.0 and exact 1.91.0 passed locked workspace tests with all features plus separate default, midi, serde and midi,serde library runs per toolchain with warnings denied.

Source and extracted libraries matched the 0.7.3 reference byte for byte across 162,663 transcript rows. These overlap in musical coverage. They comprise 25,714 public observations, 20,736 ordered dyad inputs, 9,569 coordinates, 35,280 spelling results, 6,161 voicings, 25,610 finite and harmony records 495 adjacency rows, 28,224 pivot comparisons and 10,874 stack records. Eight CLI calls, all 14 orbits, 9,600 directed transports and Four Returns agreed, including the 49-row walk and 52 attacks in the identical MIDI. The added stack comparison includes 648 recipes, 2,016 names, 495 quartets, 256 byte inputs, 5,472 orderings and 1,987 physical examples. Each transcript and the three musical outputs were compared directly.

The unpatched registry check still fails on the unpublished music-comp-discrete-maths 0.1.0. The isolated three-package stage passed. The three packaged lock edges match the actual archive hashes. CLI and external client metadata select the extractions. Each Rust file was compared with the source and extraction.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | 0a99b13523eb7e51eff52aee791e789037f39da7e8943606c72b66ccbe4e96ae |
| music-comp-mt-0.7.3 | b1e32c7227de3ec9f70cca7e76e4b774cb7e6c547a166c01ff72bcb429bcb007 |
| music-comp-mt-cli-0.7.3 | 27ef4977c53deb21993159b5865599c8d32fec66ae4774349e51a24a93efb6e4 |

### Complete four-voice domain

Sophie also compared all 10,668,000 strictly ascending four-pitch inputs in MIDI 0 through 127 on the old and new release builds. A semitone scan provides an independent oracle for each direction. It checks the physical gaps, first range or duplicate error, three forward steps, both complete cycles where defined and the exact relative octave. The successor on the lifted periodic set is strictly increasing, so the oracle never sorts its results.

Each direction gave 5,819,100 valid single moves, 4,266,890 duplicate projections and 582,010 range failures. Forward failures were all on voice 3 and backward failures all on voice 0, with zero-based indices. Exactly 3,494,016 inputs supported both three-step cycles. In 471,849 cases a valid forward cycle would have failed had we demanded a fourth advance, which raises the initial voicing by twelve semitones.

The Project08 physical slice preserves the standalone client in artifacts/all-voices.rs. Run cargo build --locked --release -p music-comp-mt on each source revision with its own target directory, configuring the provider as in the development guide only for the migrated checkout. Set d to the absolute release output directory and run from the slice directory.

```sh
rustc -D warnings -O --edition 2021 -L "dependency=$d/deps" --extern "music_comp_mt=$d/libmusic_comp_mt.rlib" artifacts/all-voices.rs -o "$d/all-voices"
"$d/all-voices"
```


### One-command source replay

The [replay script](artifacts/replay.sh) uses the two planning checkouts and the release commits in their Git object stores. Run from this slice directory on stable Rust. Adjust the provider planning path if needed.

```sh
bash artifacts/replay.sh "$HOME/lab/music-comp/discrete-maths/.worktrees/planning"
```

The script exports the reference and final pair, runs nine transcript clients, the exhaustive MIDI check and eight CLI calls, and prints its temporary directory. It needs a Cargo registry cache or access to the registry for existing third-party dependencies. The first rehearsal exposed a Git archive command run from a project subdirectory. Running it from the planning root fixed the export. The corrected script passed on fresh release builds from an isolated planning copy. Package staging and the musical replay are verified separately.

## Contributor evidence

### CC intake — physical voices

Role CC, GPT-6 Luna High, under Sophie's Arc04 paired assignment. Read the issued Project01 slice03 and Project08 slice02 prompts, slice plans and ledgers, both arc plans and ledgers, planning AGENTS and project proof boundaries, predecessor Arc03 reports, collaboration-framework, rust-guidelines, testing and work-verification guidance, manifests, CI, notices and native routing. Inspected the named source modules, direct uses and tests. The private read records and historical follow, blame and fork witnesses are retained beside this file.

The immutable provider is e715c3c16e17875d72904c168fbb3c36b88381e6. The adopter is 4a79cdc1b7cda7a97a198e966ab09c0647f7c965. Both source worktrees were clean at intake. Planning pins are 09d70c8 and e37904d. Private scratch is /private/tmp/physical-voices-cc-koEoXgSH. The source and provider are Git archive exports. Only the registry cache is linked into the private Cargo home. A disposable gate copy supplies the versioned provider path patch and resolves its local lock. The returned patch contains neither manifest nor lock changes.

The binding scope is physical construction, ordered projection and differences, cyclic lifting, exact physical equivalence and independent dyad spacing, with focused tests. Preserve public APIs, error precedence, scientific octave and MIDI bounds, the selected quintal traversal for both root factories, wire forms, musical policy and the four-entry cycle. No graph, ranking, L1, later-arc, publication or remote work. Sophie owns shared checkout changes, commits and complete paired gates. CDC independently reviews the integrated result.

At intake the principal implementation choice was the shared private signed stack adapter and canonical representative builder. The provider's checked fixed-array operations suffice for the other calculations. Direct quartal voiced input can legitimately repeat pitch classes. The independent dyad rule must remain local. No unresolved musical interpretation was found.

### CC proposed close — physical voices

#### Delivery

Patch mt.patch, SHA-256 acdb96a5d80c3a5af9d3dff2b0d6a7f7089ee1172269368bad7ea4d5f59bd2c2. Base 4a79cdc1b7cda7a97a198e966ab09c0647f7c965, provider e715c3c16e17875d72904c168fbb3c36b88381e6. Applied to a pristine export with git apply --check and git apply, then diff -qr against the tested source, all exit 0. No shared worktree or index writes.

#### Proposed ledger dispositions

| Row | Proposed status | Evidence |
|---|---|---|
| S01 | Done for CC scope | Signed integrate adapter returns root and three destinations. Quintal and derived quartal roots preserve selected ordering, signed scientific octaves and first invalid voice. Direct quartal construction retains duplicates and its own range errors. Both verifiers share the ascending PC trial at 48 and projection check. Ordered PC projection, native reversal and checked differences preserve compound physical intervals. Existing independent constructor tests cover 228 legal sets × 11 octaves × 2 perspectives (5,016), 256 signed octave values for each perspective, and 128 direct roots. |
| S02 | Done for CC scope | Provider neighbour_displacements receives canonical PCs in voice order. Its only possible error here is a duplicate. Signed lifts are checked in original voice order before sorting. New independent arithmetic oracle covers 228 sets × 3 required advances × 2 directions, 1,368 transitions. New upper-edge example has a valid three-advance cycle and a failing fourth at voice 3, pitch 129. Existing error and wrapper tests cover lower bounds and aliases. |
| S03 | Done for CC scope | Reversal compares zero shift then exact negative 12 shift in the expected direction. OTH safe-register search and single common translation remain. Stack spacing checks bass first and uses a uniform octave shift. Dyads retain their original independent internal-gap rule through physical differences. Existing OTH stack, dyad and quartal integration tests exercise the different interpretations. |
| S04 | Manager verification outstanding | Private focused checks below passed. Sophie owns full locked stable/MSRV matrices, action pin, native and staged/extracted package checks, CLI and music/MIDI comparisons. No result is claimed for those gates here. |
| S05 | Proposed, independent review outstanding | Source ownership and residuals below. CDC and Sophie must reconcile the actual pair and release limitations. No release, registry, hosted or publication claim. |

#### Commands and results

All Cargo commands used stable in the private gate copy with CARGO_HOME pointing at the private home, CARGO_NET_OFFLINE=true and CARGO_TARGET_DIR pointing at the private target. The gate copy's root manifest has only the disposable provider patch. Cargo's first resolution updates its scratch lock. The returned source retains the original manifest and lock.

| Command | Exit | Result |
|---|---:|---|
| cargo fmt --all -- --check | 0 | Final source formatting |
| cargo test --locked -p music-comp-mt --all-features --test tests quintal:: | 0 | 306 passed before the additive oracle |
| cargo test --locked -p music-comp-mt --all-features --test tests quartal:: | 0 | 114 passed |
| cargo test --locked -p music-comp-mt --all-features --test tests oth:: | 0 | 12 passed, repeated after restoring original dyad code |
| cargo test --locked -p music-comp-mt --all-features --lib | 0 | 115 passed |
| cargo test --locked -p music-comp-mt --all-features --test tests quintal::physical_voices | 0 | 4 passed on final test source |
| cargo clippy --locked -p music-comp-mt --all-targets --all-features -- -D warnings | 0 | Repeated after final changes |
| git apply --check; git apply; diff -qr | 0 | Patch reproduces source byte for byte |

The deliberately checked fourth advance fails as expected. An initial implementation validated chord_scale before calling the provider; this duplicated work and was removed in favour of mapping the provider's only possible error for canonical coordinates. An initial dyad implementation used two uniform shifts. The original independent gap check was restored because the physical interval accessor now uses checked differences. Relevant checks were repeated. The first focused run had three tests before the additive all-set oracle. No unexpected test failures occurred.

#### Ownership and provenance

The private *.history and *.blame files record git log --follow and blame for the affected modules, with fork.txt recording git show at 20c9f2a. The fork predates the quintal, quartal and OTH modules. Relevant origin witnesses include Duncan McGreggor's f723791 inversion and chord-scale work, fbd7cd0 quintal verification, 8d6cfc8 quartal vocabulary, e21204c quartal traversal, a58463f quartal verification, c5b8af8 physical versus ordered stack correction, 7b26537 scientific octave alignment, df9fab8 OTH identification, 2439924 dyad readings, and 87f3d08 checked carriers. Recent changes 11459b2, 43427eb and 4a79cdc supplied the immediate cyclic, identity and traversal predecessors. Historical musical sources and notices remain in the provider and existing attribution.

The shared physical_stack owns integration for both root factories, direct quartal construction, the canonical representative search and OTH safe-register construction. The representative search owns trial order and equality checks. VoicedChord owns MIDI validity, order, projection and physical difference narrowing. ChordScale retains its public canonical set and wire validation. The fiber owns signed range checks, sorting and the finite cycle length. Quartal wrappers retain direction and error conversion. Duality owns the exact octave relation. OTH owns bass identity, safe-register search, scientific octave selection and uniform shift. DyadPair retains independent placement of each dyad. Musical classification, L1, graph traversal, ranking and harmonisation remain with their existing owners. No public API or wire changes are proposed.

Sophie owns the integrated comparison of complete musical outputs, 0.7.3 dyads, source and extracted clients, package and native gates. CDC owns independent reproduction. Registry availability, unpatched release checks, hosted CI and publication remain separate release obligations.
