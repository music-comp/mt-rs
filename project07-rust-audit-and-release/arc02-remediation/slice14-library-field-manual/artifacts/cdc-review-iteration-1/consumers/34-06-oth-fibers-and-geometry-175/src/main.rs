use music_comp_mt::quintal::{
    all_distances_from, center, count_geodesics, diameter, distance,
    distances_and_geodesic_counts, eccentricity, geodesic_distribution, geodesics,
    is_adjacent, passing_chords, BaseSpace, PcChord,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let graph = BaseSpace::new();
    let a = PcChord::new([0, 2, 7, 9])?;
    let b = PcChord::new([0, 2, 6, 8])?;
    let m1 = PcChord::new([0, 2, 6, 9])?;
    let m2 = PcChord::new([0, 2, 7, 8])?;
    assert_eq!(graph.len(), 228);
    assert!(graph.is_connected());
    assert_eq!(graph.degree_distribution().into_iter().collect::<Vec<_>>(),
        [(4, 90), (5, 48), (6, 60), (8, 30)]);
    let degree_sum: usize = graph.chords().iter()
        .map(|c| graph.degree(c).ok_or("member has no degree"))
        .collect::<Result<Vec<_>, _>>()?.into_iter().sum();
    assert_eq!(degree_sum / 2, 600);
    assert_eq!(diameter(&graph), 8);
    assert_eq!(eccentricity(&graph, &a), Some(7));
    assert_eq!(center(&graph).len(), 54);
    assert!(center(&graph).contains(&a));

    assert_eq!(distance(&graph, &a, &b), Some(2));
    assert_eq!(count_geodesics(&graph, &a, &b), 2);
    let mut actual = geodesics(&graph, &a, &b);
    actual.sort();
    let mut expected = vec![vec![a, m1, b], vec![a, m2, b]];
    expected.sort();
    assert_eq!(actual, expected);
    assert!(actual.iter().all(|p| p.windows(2).all(|w| is_adjacent(&w[0], &w[1]))));
    assert_eq!(passing_chords(&graph, &a, &b), vec![m1, m2]);
    assert_eq!(geodesics(&graph, &a, &a), vec![vec![a]]);
    assert_eq!(count_geodesics(&graph, &a, &a), 1);
    assert!(passing_chords(&graph, &a, &a).is_empty());

    let counts = distances_and_geodesic_counts(&graph, &a).ok_or("missing source")?;
    assert_eq!(counts.distances.len(), 228);
    assert_eq!(counts.distances[&a], 0);
    assert_eq!(counts.geodesic_counts[&a], 1);
    let profile = geodesic_distribution(&graph, &a).ok_or("missing profile")?;
    assert_eq!(profile.reachable_chords, 227);
    assert_eq!(profile.per_chord.len(), 227);
    assert_eq!(profile.buckets.iter().map(|r| (r.distance, r.chords_at_d))
        .collect::<Vec<_>>(), [(1, 8), (2, 18), (3, 36), (4, 45), (5, 66), (6, 44), (7, 10)]);

    let absent = PcChord::new([0, 1, 2, 3])?;
    assert_eq!(graph.chord_index(&absent), None);
    assert_eq!(distance(&graph, &a, &absent), None);
    assert_eq!(count_geodesics(&graph, &absent, &absent), 0);
    assert!(geodesics(&graph, &a, &absent).is_empty());
    assert!(all_distances_from(&graph, &absent).is_empty());
    assert!(geodesic_distribution(&graph, &absent).is_none());
    Ok(())
}
