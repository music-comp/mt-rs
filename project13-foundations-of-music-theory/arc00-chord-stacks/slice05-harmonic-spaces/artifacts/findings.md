# Which chords are neighbours?

[Slice05](../slice-plan.md) · [Ledger](../ledger.md) · [Study output](study.txt) · [Release comparison](compatibility.txt)

**31 December 2026.** Local mt-rs revision `80f6dccbbdc43b445b83660a1fa51fca8f7210b9` on feature/chord-stacks. The library before this slice already generated scale-degree chords and could transform a major or minor triad. It lacked a common space interface and a corresponding catalogue with connections for those chords.

## Change the relation

Keep C major and the same seven triads. Ask a student to predict the neighbours of I. Which note could depart, and which note would enter?

| Connection | Neighbours of C major | Explanation |
|---|---|---|
| Keep two classes | E minor and A minor | C can give way to B, or G to A |
| Require a semitone too | E minor | G to A spans a whole tone |
| Roots a perfect fifth apart in either direction | F major and G major | A different question about the roots |

The three graphs have seven, two and six edges respectively. B–F fails the perfect-fifth test. A disconnected pair under one rule may be very close under another. Distance counts applications of the selected rule. None of these tests ranks progressions.

The across-key alternative uses the existing P, L and R transformations to connect 24 major and minor triads with 36 edges. C minor joins E minor and A minor as a neighbour of C major. The diatonic diminished triad drops out of this vocabulary. Both membership and the interpretation of the move now differ.

## Change only the catalogue

Hold D–F–A–C fixed. Keep three distinct pitch classes and move the fourth one semitone either way. Among diatonic seventh chords in C major only C→B survives. The resulting B–D–F–A is B half-diminished seventh. In OTH all eight alternatives survive, including that one. The [output](study.txt) uses canonical pitch-class names. The experiment concerns content. It specifies no octave, held voice, fingering or direction of resolution.

This gives a small, reproducible cross-system observation. It does not imply that a minor seventh chord was generated from fifths. The original tertian instructions survive separately. Finding eight voicing states of the original tetrad in VoicingSpace answers yet another question. Those eight states are distinct from the eight adjacent tetrads.

## Representation and alternatives

- **HarmonicCatalogue** exposes members and all indices matching supplied pitch content. Index each occurrence so alternative constructions, spellings, repeated entries and doublings survive. Collapsing to a set of sets would destroy the evidence for the earlier [player experiment](../../slice03-shared-language/artifacts/one-voicing.md).
- **HarmonicSpace** adds one undirected graph over those indices. Generic code can borrow neighbours, graph distances and paths. **ChordSpace** accepts either explicit pairs or a symmetric rule evaluated once per unordered pair. Use explicit pairs for sparse catalogues. The rule is evaluated at construction. Keep the musical explanation with the caller or specialised type.
- **CommonPracticeSpace** keeps the tonic, mode, scale degrees, original recipes and chosen relation. Its triad and seventh collections use the seven diatonic modes. Aeolian supplies natural minor only. This first study leaves variable minor degrees, borrowed chords, applied dominants, chromatic alterations and directed harmonic function open. A seventh chord here does not imply a tetrad-based system.
- **BaseSpace** uses ChordSpace for the shared quartal and quintal catalogue. **DyadSpace** uses it for opposite-rank pairing and keeps its chord labels. **HeldDyadSpace** borrows its existing induced graph. Its members are moving partners. **VoicingSpace** supplies a catalogue in successor order. The caller chooses any undirected relation to explore there. Family projections, directed actions and transport retain their existing contracts.
- **connect_by** lets a caller compare another rule on the same indices without cloning the musical objects. The [client](client/src/main.rs) uses C–G–D–A and A–D–G–C. Same-content connects the two readings. Same construction leaves them separate.

The domain remains finite and uses twelve pitch classes. Equal content is one possible comparison. It cannot recover provenance. A useful next experiment would compare the same chords with a labelled, directed account of resolution and audit which distinctions the symmetric graphs lose. This belongs in the functional harmony discussion before choosing a representation for it.

## Verification

Author checked the default and all-feature workspace suites, 78 library doctests, Clippy with warnings denied across targets and features, formatting, rustdoc and package verification. The eight new integration tests and example also passed on Rust 1.91.0. The [provider register](../../../mathematics.md) identifies the existing discrete-maths 0.2.0 operations. Cargo resolved one copy. No change to provider or version.

From the source root with the planning worktree present, run the following with the default package output directory.

```text
cargo test --locked --workspace
cargo test --locked --workspace --all-features
cargo +1.91.0 test --locked -p music-comp-mt --all-features --test harmonic_spaces
cargo run --locked -p music-comp-mt --example neighbours_of_c
cargo package --locked -p music-comp-mt
cargo run --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice05-harmonic-spaces/artifacts/client/Cargo.toml
```

Repeat the final command with `--example neighbours_of_c`. The extracted and checkout outputs matched byte for byte. The [manifest](client/Cargo.toml) distinguishes the registry release from this unshipped local package, which still carries the baseline version. All tetrad indices and neighbours, BaseSpace JSON bytes, formal dyad neighbours, parent tetrad content and local held-partner neighbours matched the release. This comparison does not establish equivalence of every specialist operation. Independent review and release decisions remain open.
