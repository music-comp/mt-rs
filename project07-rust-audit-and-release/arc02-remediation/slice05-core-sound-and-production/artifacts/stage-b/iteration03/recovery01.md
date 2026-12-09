# CC-B post-compaction recovery01 — planned STOP

## Readback and boundary

After compaction I reloaded the complete issued correction03 prompt (50 lines; SHA-256 `f5d5265b4a143041317b42a082ecfde6d6fb276965d1cf1ace9cb1968df98f7d`), the complete immutable initial prompt (93 lines; SHA-256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), all nine original ledger rows with first-five fields unchanged/open, and the complete current 60-line slice plan. The initial and correction03 planned recovery rule makes compaction a STOP boundary. Root confirmed no further dependent source edits or native commands until an explicit resume. This recovery record preserves prior intake and source edits; it does not claim new implementation authorization.

The actual current source is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x` on `release/0.7.x`, HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, Cargo.lock SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. The staged diff is empty. Target path `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target` exists; this turn started no build or native process and did not write to the target.

## Pin and exact delta

I enumerated and hashed every one of the 165 paths in Root's authoritative iteration02 pin. The pin patch was applied only to a temporary archive of HEAD to reconstruct the pin; all 165 reconstructed tuples matched the pin manifest. Current source remains 165 inputs, with 15 exact differing paths versus pin. The complete current path/bytes/SHA-256 table and every difference are in `recovery01.json`. No new product paths appeared. README and CLAUDE remain unchanged.

Only the three correction03-authorized production expression edits are present relative to the reconstructed pin:

```diff
--- pin/crates/mt/src/chord/mod.rs
+++ current/crates/mt/src/chord/mod.rs
@@ -426,5 +426,5 @@
             return Err(D::Error::custom("chord intervals do not match its kind"));
         }
-        if usize::from(wire.inversion) >= canonical.len() + 1 {
+        if usize::from(wire.inversion) > canonical.len() {
             return Err(D::Error::custom(
                 "chord inversion is outside its tone count",
--- pin/crates/mt/src/note/pitch.rs
+++ current/crates/mt/src/note/pitch.rs
@@ -214,5 +214,5 @@
         let new_pitch = (current_pitch + 12 - interval.semitone_count % 12) % 12;
 
-        Self::from_u8(new_pitch as u8)
+        Self::from_u8(new_pitch)
     }
 
@@ -238,5 +238,5 @@
         let current_pitch = pitch.as_u8();
         let new_pitch = (current_pitch + 12 - interval.semitone_count % 12) % 12;
-        Self::from_u8_with_scale_context(new_pitch as u8, mode, direction)
+        Self::from_u8_with_scale_context(new_pitch, mode, direction)
     }
 

```

The remaining 13 differences are permitted existing integration owners: crates/mt/tests/chord/test_chord.rs; crates/mt/tests/chord/test_enharmonics.rs; crates/mt/tests/chord/test_identify.rs; crates/mt/tests/chord/test_regex.rs; crates/mt/tests/coverage.rs; crates/mt/tests/interval/test_interval.rs; crates/mt/tests/neo_riemannian/test_nr.rs; crates/mt/tests/note/test_notes_trait.rs; crates/mt/tests/note/test_pitch.rs; crates/mt/tests/scale/test_additional_scales.rs; crates/mt/tests/scale/test_exotic_scales.rs; crates/mt/tests/scale/test_regex.rs; crates/mt/tests/scale/test_scale.rs. No other production file, private unit test, API, schema, lock or build configuration differs from the pin.

## Work state and remaining owner bodies

Completed or in progress before this STOP: chord, scale, Notes, Interval, NR and coverage Result/getter migrations; 1792 pitch spelling cases; 12×256 raw modular/contextual interval cases; 270 Scale type/mode/direction requests with observed 46/224 split; Scale ordered-view/physical-failure and dependent-wire tests; Major/Triad inversion2/3 serde discriminator; and external boxed NR error/chain tests. This is progress, not accepted proof.

Not yet completed: signed text parser full boundaries; eight physical interval literal oracles; external generic/dyn Notes consumer; complete independent chord/scale/wire and PitchClassSet controls; all CLI process proof and remaining integration callers/line dispositions; README/CLAUDE/crate docs and actual Rust fence execution; full self-review; all ten final gates and close. The existing private Note writer controls remain protected inherited A evidence and are not restated as B proof.

I did not reload a next owner body after compaction in this recovery turn; its pre-compaction read does not count as a current reload for a dependent edit. Root retains source, target and Git/index ownership. No native command ran; no raw gate attempt exists. Resume requires Root reconciliation and a fresh explicit instruction under issued03, then reloading the complete consequential API/failure contract and next complete owner before any dependent edit.

Full machine-readable inventory: `recovery01.json`.

## Recovery02 — complete owner reload and next proof group (read-only)

At Root’s request, I read the actual current `slice-plan.md` in full: **62 lines, 16,212 bytes**, SHA-256 `02c0ec9702d4ec4c82531eb4d263c7871c7c15215e7e360d0968ebf227777a91`. This corrects the earlier 60-line extent. The plan contains dated historical pending/transfer language; Root’s latest instruction is the current source/target ownership authority and says no edit/native resume. I reloaded the initial prompt (all93 lines) and correction03 (all50 lines) in the preceding recovery, and preserve that attribution; the complete nine-row ledger was likewise reloaded in recovery01, with all first-five fields/open statuses unchanged.

### Next coherent group

The next group is **complete the signed textual/MIDI coordinate cases and physical Interval literal/sequence boundaries** in the existing B test owners `note/test_note.rs`, `note/test_pitch.rs`, and `interval/test_interval.rs`. It is test-only; note/interval production owners and all private A unit tests remain protected. This closes concrete S02/S03 proof gaps without broadening correction03.

Before any resumed dependent edit, these complete actual owner bodies were loaded against Root’s intermediate pin:

| Owner | Actual loaded range | Lines / bytes | SHA-256 |
|---|---:|---:|---|
| `crates/mt/src/note/mod.rs` | 1–559 | 559 / 18,085 | `8894766e5b895813ac8e4529f895a49d09d95436bf7e571f25c63cfd231d8653` |
| `crates/mt/src/note/errors.rs` | 1–48 | 48 / 1,404 | `3b22225cbbd34ebb595d088b13cfdaf5fc288b8421595734bccca15ade802cf0` |
| `crates/mt/src/note/pitch.rs` | 1–332 | 332 / 11,296 | `23238d4c9eb44334d44d65499f4255945e3044ff4f04e4f7013624c088cdaeeb` |
| `crates/mt/src/interval/mod.rs` | 1–522 | 522 / 16,069 | `cf7216f43d6c2078a1263a932576239d7243914059539ce2a0af25e58f521e54` |
| `crates/mt/src/interval/errors.rs` | 1–16 | 16 / 350 | `563de3eba434cb02346fa009e6db439009a93a799f62e5041af30bf6f26be73d` |
| `crates/mt/tests/note/test_note.rs` | 1–76 | 76 / 2,748 | `9e9e5951caa1baf08b012816729a87178c71622dddf8943383b6d94b39a95c72` |
| `crates/mt/tests/note/test_pitch.rs` | 1–344 | 344 / 12,801 | `9cbcab161309ecd8c967292c8786489811662a266762ac4994ad8e6f13bf05c2` |
| `crates/mt/tests/interval/test_interval.rs` | 1–327 | 327 / 11,665 | `2fb014e02fc676226ef472d3e65916284805e283a0e2f294a019c385b83e5511` |
| `artifacts/core-delivery1-prerequisites/additional-literal-oracles.json` | 1–534 | 534 / 13,233 | `37051ae39c402f52986377356c0872b2b656d9689ae22af013bd22810bb458e6` |

All eight current B owners and the oracle directly match Root’s intermediate 165-input pin, tree `0e5500bc3471c816dd4dbedaae0f6a331d6975e12fdf29c5fdba7f76e5bd24df`; the complete current165 tuple inventory, not just selected owners, is retained in `recovery01.json` under this `recovery02_full_readback` entry. HEAD remains `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4` on `release/0.7.x`, Cargo.lock SHA-256 remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, and the staged diff is empty.

### Failure-policy readback

The Note contract keeps symbolic `Pitch` and `Note` distinct from MIDI: pitch-class operations reduce modularly, while `absolute_semitones` preserves written octave and accidental. `parse_midi_pitch` accepts signed i16 octave text; malformed syntax or an out-of-i16 octave is `InvalidPitch`, and a parsed coordinate outside0–127 returns `MidiPitchOutOfRange` with the exact signed absolute value. The B witness must retain exact values for C10, Cb−1, B#9, C32767=393216, C−32768=−393204, and reject C32768 as syntax/range-width input; existing normal MIDI controls stay. Extreme accidental acceptance/rejection remains separate from octave parsing.

Physical Interval operations preserve the exact root for zero. Nonzero operations compute signed target sound, use the prescribed canonical pitch-class spelling, then fail with `UnrepresentableNote { pitch, absolute_semitones }` if the written octave cannot be represented. `to_notes` and reverse generation preserve order, stop at the first error, and expose no partial vector. Do not clamp, wrap, or try alternate spellings. Test expected sound and errors from the eight literal oracle cases rather than deriving expected values through production helpers. The oracle’s later07 metric section was read and remains outside this group.

The current `test_note.rs` is still its original generic Note-control file; `test_pitch.rs` already contains the 1792 symbolic-class sweep, 12×256 modular/contextual interval sweep, three enharmonic register pairs and accidental extremes. `test_interval.rs` has migrated existing Result calls and a narrow zero/bounds core-sound test, but not all eight physical literals or a full sequence first-error witness. These are remaining tests, not compiler observations.

### Separate Root-reported issue and STOP

Root’s read-only inspection additionally reported that `neo_riemannian/test_nr.rs` around lines137–140 constructs one array from helper results with incompatible success types (`Result<Chord, BoxError>` and `Result<Vec<Chord>, BoxError>`). No compiler ran; this is a static self-review observation, not a native failure or scope change. Before any fix, reload the complete current NR test owner after compaction/new pin, then preserve the positive transform/chain checks and separate each typed error/downcast/message/sourceNone assertion.

This is read-only recovery only. Root retains all source, target and Git ownership. No source edit, formatter, Cargo/native command or build process occurred. I stop here pending Root’s explicit resume. The original54-line recovery prefix is preserved byte-for-byte.
