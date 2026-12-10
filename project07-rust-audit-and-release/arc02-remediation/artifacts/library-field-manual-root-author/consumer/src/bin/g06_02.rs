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
