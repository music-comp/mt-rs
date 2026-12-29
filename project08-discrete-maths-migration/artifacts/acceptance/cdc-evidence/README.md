# CDC independent replay evidence

29 December 2026 · CDC `/root/cdc`. These are inspectable source programs and concise outputs, shared by Project01 and Project08. The owning project-level cdc-verification.md gives the verdict and scope. Detailed test logs, executable files and raw transcripts remain in `/private/tmp/cdc-paired-acceptance-0MGTLX`; they are reproducible rather than copied into planning.

## What the files establish

| Source/output | Purpose |
|---|---|
| math-oracle.rs; math01-rerun.log; math02.log | Fresh independent graph/finite/assignment/top-K expectations on exact provider source exports. |
| math-packaged01.log; math-packaged02.log | Same fresh oracle against the actual extracted registry archives verified by Sophie. |
| gates.rs; gates-summary.tsv | Twenty-eight successful native tests across both release pairs, both compilers and feature states. Detailed logs are written into the selected scratch root’s evidence directory. |
| replay.rs; replay-summary-rerun.tsv | Ten unchanged archived public probes compiled against three independently built libraries; complete stdout compared in Rust. |
| original-replay.rs; original-final-summary.txt | Original harmony/transport, fresh original MIDI, strict reader and independent pitch/onset/cutoff controls on three versions. The renderer is CC’s separately preserved cc-four-returns.rs, copied into scratch as an input. |
| anchors.rs; anchors.log | Actual old/new target text for the 14 inaccurate current field-manual source links. This inspects the reviewed mapping; it is not a general Markdown parser. |
| lineage-rerun.log | CDC rerun of the reviewed coordinator lineage.rs against actual registers and Git objects. The runner and original log retain coordinator authorship in the parent acceptance directory. |
| transcript-sha256.txt | Fingerprints of the ten common outputs plus freshly generated original walk/MIDI. Candidate bytes were compared before these hashes were recorded. |
| math01.log; replay-summary.tsv | Preserved first harness failures: incorrect HalfTurn variant/type inference, and omitted external provider for actions.rs. The successful reruns and corrected sources remain distinct. No product repair occurred. |

The Rust programs assert finite populations, errors and exact outputs. They do not claim every possible public input or listening quality. Common-API probe inputs come from the initial planning revisions `e7c1f57d199e4ef99644dc76840e07fdd5c6ee5c` (provider planning) and `e9c4c194a9fc67af2cb9f08e99a1a0a168ef3fb2` (adopter planning). Those preserved inputs are not rewritten by this acceptance review.

## Fresh reproduction

Required: Rust 1.95.0 and 1.91.0, the host SDK, cached Cargo dependencies, Git and tar. Use standard tools directly. Custom verification is Rust only. No historical Python or shell replay helper is executed. The inherited fixture renderer is read as a format reference; CC’s Rust renderer replaces that active step.

Set D/M to full source clones, P/Q to provider/adopter planning roots and E to this evidence directory. Create W with mktemp, outside both repositories. The source commits below are the exact reviewed inputs. Git archives avoid modifying any checkout. P/Q may instead be disposable exports of the planning revisions named above.

```console
W=$(mktemp -d /private/tmp/cdc-replay.XXXXXX)
mkdir -p "$W"/{dm01,dm02,mt08,mt09,reference,evidence}
git -C "$D" archive 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae -o "$W/dm01.tar"
git -C "$D" archive 8aa82260acb8352100c041dd85f25df7531a9b37 -o "$W/dm02.tar"
git -C "$M" archive 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef -o "$W/reference.tar"
git -C "$M" archive 99dfc2d3467dce4cdadc79dd3065912e9bc434d5 -o "$W/mt08.tar"
git -C "$M" archive f52038140b11a9008de622356bb6ddf3116bdc36 -o "$W/mt09.tar"
tar -xf "$W/dm01.tar" -C "$W/dm01"
tar -xf "$W/dm02.tar" -C "$W/dm02"
tar -xf "$W/reference.tar" -C "$W/reference"
tar -xf "$W/mt08.tar" -C "$W/mt08"
tar -xf "$W/mt09.tar" -C "$W/mt09"
export CDC_REPLAY_ROOT="$W"
export CDC_MT_PROJECT="$Q/project08-discrete-maths-migration"
export CDC_DM_ARTIFACTS="$P/artifacts"
```

The normal adopter lock resolves the registry provider. Do not add a patch to these builds. The provider source gets its own standalone consumer. Cargo new/add below create only disposable client files; use the same source program for both versions. The client target paths supply explicit provider linkage for actions.rs, including the baseline that has no production provider dependency.

```console
cargo +1.95.0 new --edition 2024 --vcs none "$W/client01"
cargo +1.95.0 new --edition 2024 --vcs none "$W/client02"
cp "$E/math-oracle.rs" "$W/client01/src/main.rs"
cp "$E/math-oracle.rs" "$W/client02/src/main.rs"
cargo +1.95.0 add --manifest-path "$W/client01/Cargo.toml" --rename dm --path "$W/dm01" --offline music-comp-discrete-maths
cargo +1.95.0 add --manifest-path "$W/client02/Cargo.toml" --rename dm --path "$W/dm02" --offline music-comp-discrete-maths
cargo +1.95.0 run --release --offline --manifest-path "$W/client01/Cargo.toml"
cargo +1.95.0 run --release --offline --manifest-path "$W/client02/Cargo.toml"
cargo +1.95.0 build --release --workspace --all-features --locked --offline --lib --bins --examples --manifest-path "$W/reference/Cargo.toml" --target-dir "$W/replay-target-reference"
cargo +1.95.0 build --release --workspace --all-features --locked --offline --lib --bins --examples --manifest-path "$W/mt08/Cargo.toml" --target-dir "$W/replay-target-mt08"
cargo +1.95.0 build --release --workspace --all-features --locked --offline --lib --bins --examples --manifest-path "$W/mt09/Cargo.toml" --target-dir "$W/replay-target-mt09"
rustc +1.95.0 --edition 2024 -Dwarnings "$E/gates.rs" -o "$W/gates"
rustc +1.95.0 --edition 2024 -Dwarnings "$E/replay.rs" -o "$W/replay"
rustc +1.95.0 --edition 2024 -Dwarnings "$E/original-replay.rs" -o "$W/original-replay"
rustc +1.95.0 --edition 2024 -Dwarnings "$E/anchors.rs" -o "$W/anchors"
cp "$Q/project08-discrete-maths-migration/artifacts/acceptance/cc-four-returns.rs" "$W/cc-four-returns.rs"
"$W/gates" > "$W/evidence/gates-summary.tsv"
"$W/replay" > "$W/evidence/replay-summary.tsv"
"$W/original-replay" > "$W/evidence/original-summary.txt"
"$W/anchors" > "$W/evidence/anchors.log"
```

Every successful probe produces the PASS summaries recorded here. All three release outputs are compared automatically by replay.rs. The original replay compares fresh candidate walk/MIDI against preserved fixtures and requires three corruptions to fail the archived strict reader. It restores the valid MIDI after the adverse controls.

For packaged mathematical runs, repeat the two disposable consumer steps with paths to the verified unpacked registry provider archives instead of dm01/dm02. Do not substitute a source patch for archive identity; the parent acceptance packages.rs and packages.log establish the actual published archive hashes and bytes.

The evidence directory contains no generated audio, executables, package archives or target directories. The score and MIDI fixtures remain in their original homes. No new source, release, publication or project acceptance is authorised by running these checks.
