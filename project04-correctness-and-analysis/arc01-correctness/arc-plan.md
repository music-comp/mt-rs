# Music theory correctness

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md`. Resolve preserved bytes via the migration manifest.

## Part I: Code Correctness Audit + Fixes

### Phase 1: Write the Audit Report

**Output**: `./workbench/music-theory-audit.md`

Query the MCP server systematically to verify every hardcoded music theory fact in the library. The report will document each finding with MCP evidence.

#### Bugs Confirmed (to be documented with MCP evidence)

**CRITICAL — Wrong musical output:**

1. **Minor chord enharmonic spelling** (`src/chord/chord.rs:221`)
   - Root cause: `Chord::notes()` calls `KeySignature::new(self.root)` with NO mode context
   - G minor outputs [G, A#, D] instead of [G, Bb, D]
   - Bb minor outputs [Bb, C#, F] instead of [Bb, Db, F]
   - Eb minor outputs [Eb, F#, Bb] instead of [Eb, Gb, Bb]
   - Ab minor outputs [Ab, B, Eb] instead of [Ab, Cb, Eb]
   - Tests in `tests/chord/test_enharmonics.rs:64-88` encode the WRONG values
   - **Fix**: Pass chord quality context to KeySignature; minor chords use the minor key's relative major

2. **Harmonic minor scale spelling** (KeySignature falls through to `_ =>` for HarmonicMinor)
   - C harmonic minor outputs D#, G# instead of Eb, Ab
   - **Fix**: Add HarmonicMinor/MelodicMinor mode handling in `get_preferred_spelling()`

3. **Melodic minor scale spelling** — same root cause as #2

4. **Blues scale spelling** — C blues outputs D#, F#, A# instead of Eb, Gb, Bb
   - **Fix**: Blues mode should use flat-biased spelling

5. **Dominant 11th chord pattern** (`src/chord/chord.rs:134`)
   - Library: `[4,3,3,4,4]` = C-E-G-Bb-D-**F#** (augmented 11th, 18 semitones)
   - Correct: `[4,3,3,4,3]` = C-E-G-Bb-D-**F** (perfect 11th, 17 semitones)
   - MCP evidence: "C11 = C-E-G-Bb-D-F" (Hutchinson, Ch. 31, p. 447)
   - Also inconsistent: the Dominant 13th `[4,3,3,4,3,4]` correctly has perfect 11th

**MODERATE — Missing/redundant representations:**

1. **Missing `PitchSymbol::Fb`** (`src/note/pitch_symbol.rs`)
   - Only 20 variants; Fb is needed for Db minor (Db-Fb-Ab), Gb major degree 4, Cb major
   - **Fix**: Add `Fb` variant with `Pitch::new(NoteLetter::F, -1)`

2. **Redundant/meaningless chord types** (`src/chord/chord.rs:111-112,115,123-125`)
   - `(HalfDiminished, Triad)` = `[3,3]` = same as `(Diminished, Triad)` — half-dim is a 7th chord concept
   - `(Dominant, Triad)` = `[4,3]` = same as `(Major, Triad)` — dominant quality only manifests at 7th
   - `(Major, Seventh)` = `(Major, MajorSeventh)` = `(Dominant, MajorSeventh)` = `[4,3,4]` — triple duplicate
   - `(Diminished, MajorSeventh)` = `(HalfDiminished, MajorSeventh)` = `[3,3,5]` — duplicate
   - **Fix**: Remove meaningless types, document the canonical mappings

3. **Suspended chord extensions** (`src/chord/chord.rs:148-149`)
   - Sus2/Sus4 always return triad regardless of Number parameter
   - C7sus4 (C-F-G-Bb) is a real, common chord type
   - **Fix**: Add suspended seventh patterns

**LOW — Design/readability:**

1. **Aeolian/Locrian rotation direction** (`src/scale/scale.rs:61-62`)
   - `rotate_right(2)` and `rotate_right(1)` are correct but break the left-rotation pattern
   - **Fix**: Change to `rotate_left(5)` and `rotate_left(6)` for consistency

2. **Descending melodic minor** — uses ascending pattern; traditional practice uses natural minor descending
    - **Fix**: Detect MelodicMinor + Descending and use Aeolian intervals

### Phase 2: Implement Fixes

**Order of implementation** (each fix builds on the previous):

#### Step 1: Add `PitchSymbol::Fb` (prerequisite for correct flat-key spelling)

- **Files**: `src/note/pitch_symbol.rs` — add variant, Display, From<PitchSymbol> for Pitch
- **Tests**: Add Fb to existing pitch symbol tests

#### Step 2: Fix KeySignature for minor/modal chord context

- **Files**: `src/note/key_signature.rs`
  - Add a `quality: Option<Quality>` parameter or separate method for chord-quality-aware spelling
  - For minor chords: compute relative major from the minor key (root - 3 semitones = relative major)
  - For diminished chords: use the relative major of the associated minor key
  - Add HarmonicMinor and MelodicMinor mode handling (use Aeolian-equivalent relative major)
  - Add Blues mode handling (always prefer flats for blue notes)
- **Files**: `src/chord/chord.rs:221` — pass quality context to KeySignature

#### Step 3: Fix Chord::notes() to use quality-aware spelling

- **Files**: `src/chord/chord.rs:210-245`
  - Change `KeySignature::new(self.root)` to quality-aware variant
  - Minor chord roots → use minor key signature (relative major)
  - Diminished chord roots → use diminished context
- **Tests**: Update `tests/chord/test_enharmonics.rs` lines 64-88 with CORRECT values:
  - G minor = [G, Bb, D], Bb minor = [Bb, Db, F], Eb minor = [Eb, Gb, Bb], etc.

#### Step 4: Fix scale spelling for HarmonicMinor, MelodicMinor, Blues

- **Files**: `src/note/key_signature.rs` — add mode cases for HarmonicMinor, MelodicMinor, Blues
- **Tests**: Update scale tests that assert wrong spellings

#### Step 5: Fix Dominant 11th interval pattern

- **Files**: `src/chord/chord.rs:134` — change `[4,3,3,4,4]` to `[4,3,3,4,3]`
- **Files**: `src/chord/chord.rs:89` — update `from_interval` match for `[4,3,3,4,3]`
- **Tests**: Add test verifying C dominant 11th = C-E-G-Bb-D-F

#### Step 6: Clean up redundant chord types

- **Files**: `src/chord/chord.rs:100-152` — remove/consolidate duplicate patterns
- Document which Quality+Number combinations are canonical

#### Step 7: Add suspended seventh chords

- **Files**: `src/chord/chord.rs:148-149` — add `(Suspended4, Seventh)` = `[5,2,3]` (C-F-G-Bb)

#### Step 8: Fix rotation direction consistency

- **Files**: `src/scale/scale.rs:61-62` — change to `rotate_left(5)` and `rotate_left(6)`

#### Step 9: Fix descending melodic minor

- **Files**: `src/scale/scale.rs` — when MelodicMinor + Descending, use natural minor intervals

### Phase 3: Verification

- `cargo test` — all 114+ tests pass (some updated with correct values, new tests added)
- `cargo clippy` — clean (4 expected module_inception warnings)
- Run MCP queries to confirm library output matches authoritative sources
- All-keys sweep: test every chord quality and scale type across all 15 standard keys

---

## Slice decomposition

- [Correctness audit](slice01-theory-audit/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.
