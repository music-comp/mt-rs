# Physical fibers and the PC graph

Static partial specimen at4871c6b; complete programs are unexecuted here. Final authoring must add the full geodesic/group/orbit/verification routes from actual final complete owner reads. This specimen covers the inspected fiber, canonical graph, BFS distance and centrality contracts.

The graph forgets register: vertices are legal four-PC sets, and an edge changes one PC by a semitone while preserving three PCs and legality. A shortest graph path counts those edges. It does not specify registered endpoint voicings or a unique minimum-MIDI-movement realization. A single vertex can support several physical realizations, and a zero-edge graph path does not encode a free register change.

A ChordScale instead stores sorted PCs and four cyclic gaps summing to12. Those gaps are neither the three harmonic stack steps nor every physical voice gap. A successor step moves every voice to its next PC in that periodic scale and sorts the result. It does not move only the bottom note up an octave.

```rust
use music_comp_mt::quintal::{chord_scale, inversion_cycle, l1_distance, project, t1, t_minus1,
    QuintalError, VoicedChord};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let u0 = VoicedChord::new([48, 55, 62, 69])?;
    let scale = chord_scale(&u0)?;
    assert_eq!(scale.pcs(), [0, 2, 7, 9]);
    assert_eq!(scale.steps(), [2, 5, 2, 3]);
    let cycle = inversion_cycle(&u0)?;
    assert_eq!(cycle.map(|v| v.pitches()), [
        [48, 55, 62, 69], [50, 57, 67, 72], [55, 60, 69, 74], [57, 62, 72, 79]]);
    assert_eq!(l1_distance(&cycle[0], &cycle[1]), 12);
    assert_eq!(l1_distance(&cycle[1], &cycle[2]), 12);
    assert_eq!(l1_distance(&cycle[2], &cycle[3]), 12);
    assert_eq!(l1_distance(&cycle[3], &cycle[0]), 36);
    let u4 = t1(&cycle[3])?;
    assert_eq!(u4.pitches(), [60, 67, 74, 81]);
    assert_eq!(project(&u4)?, project(&u0)?);
    assert_ne!(u4, u0);
    assert_eq!(l1_distance(&cycle[3], &u4), 12);
    assert_eq!(min_voiced_chord_l1(&u0, &cycle[1]), l1_distance(&u0, &cycle[1]));
    let low = VoicedChord::new([0, 7, 14, 21])?;
    assert_eq!(t_minus1(&low), Err(QuintalError::MidiPitchOutOfRange { voice: 0, pitch: -3 }));
    assert_eq!(low.pitches(), [0, 7, 14, 21]);
    Ok(())
}
```

The cycle contains the root plus three steps. Closing its array back to the original physical root costs36, while a genuine fourth successor step costs12 and reaches the root shifted by12. PC projection closes; finite MIDI need not. `QuartalVoicedChord` wraps the same ascending physical carrier and marks the opposite fiber direction. `t_quartal` delegates to predecessor motion for every voice. It does not promise fourth-sized physical gaps or equality of reversed finite tuples.

`l1_distance` pairs stored ascending MIDI voices positionally. For valid ascending four-voice values, rank pairing is already the one-dimensional absolute-distance minimum, so `min_voiced_chord_l1` has the same numeric result despite retaining its bounded24-permutation implementation. Generic `minimal_movement` is a different symbolic-Note API, with arbitrary equal voice count, signed sound and deterministic index ties; it does not impose MIDI range.

The canonical BaseSpace has228 legal vertices and600 undirected edges. PcChord itself validates any four distinct PCs (495 possible sets); graph membership is stronger. Queries on absent vertices return their documented None/empty result. BaseSpace serde reconstructs and checks the exact indexed vertex/adjacency arrays; it does not accept an arbitrary graph with valid indices.

```rust
use music_comp_mt::quintal::{betweenness_centrality, center, diameter, distance,
    BaseSpace, PcChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = BaseSpace::new();
    let cgda = PcChord::new([0, 2, 7, 9])?;
    let saddle = PcChord::new([0, 2, 6, 8])?;
    assert_eq!(graph.len(), 228);
    assert!(graph.is_connected());
    assert_eq!(graph.degree_distribution().into_iter().collect::<Vec<_>>(),
        [(4, 90), (5, 48), (6, 60), (8, 30)]);
    assert_eq!(diameter(&graph), 8);
    assert_eq!(center(&graph).len(), 54);
    assert_eq!(distance(&graph, &cgda, &saddle), Some(2));
    assert_eq!(distance(&graph, &cgda, &cgda), Some(0));
    let absent = PcChord::new([0, 1, 2, 3])?;
    assert_eq!(graph.chord_index(&absent), None);
    assert_eq!(distance(&graph, &cgda, &absent), None);
    let centrality = betweenness_centrality(&graph);
    let value = centrality.get(&saddle).ok_or("saddle missing")?;
    assert!((*value - 0.045638334234672145).abs() < 1e-12);
    Ok(())
}
```

Normalized undirected betweenness sums the fraction of shortest paths through v for every unordered endpoint pair excluding v, then divides by C(n−1,2). Brandes accumulates both endpoint directions; the implementation divides that doubled value by(n−1)(n−2). At228 vertices those denominators are25651 and51302 respectively. In0.7 the normalized values are half the previous doubled values; topology and score ranking are retained. Avoid inventing a stable order among equal scores from a HashMap unless the actual owning API defines one.

Read graph-theory output within its scope. A structural saddle or a provisional functional-region name is not a universal perceptual claim. Exploratory examples and their falsified hypotheses remain inspectable investigations; they are not mathematical acceptance certificates for every musical statement.

Owners: [fiber/cyclic scale](../../../../crates/mt/src/quintal/fiber.rs), [quartal direction](../../../../crates/mt/src/quartal/voicing.rs), [canonical graph](../../../../crates/mt/src/quintal/base_space.rs), [BFS metrics](../../../../crates/mt/src/quintal/distance.rs), [centrality](../../../../crates/mt/src/quintal/centrality.rs), [bounded assignment](../../../../crates/mt/src/voice_leading/min_l1.rs). Tests: [fiber](../../../../crates/mt/tests/quintal/test_fiber.rs), [graph](../../../../crates/mt/tests/quintal/test_base_space.rs), [distance](../../../../crates/mt/tests/quintal/test_distance.rs), [centrality](../../../../crates/mt/tests/quintal/test_centrality.rs), and the inline global-unordered-identity/maximum-oracle tests in centrality.rs. Follow exact source test symbols rather than treating this draft's unrun expected values as receipts.
