use music_comp_mt::quintal::{
    all_distances_from, betweenness_centrality, count_geodesics, saddle_chords, BaseSpace, PcChord,
};

fn run() -> String {
    let space = BaseSpace::new();
    let from = PcChord::from_unsorted(&[0, 2, 7, 9]).unwrap();
    let dists = all_distances_from(&space, &from);
    let mut by_dist: std::collections::BTreeMap<u8, Vec<PcChord>> = Default::default();
    for (chord, distance) in &dists {
        by_dist.entry(*distance).or_default().push(*chord);
    }
    for chords in by_dist.values_mut() {
        chords.sort_unstable();
    }
    let mut text = format!("Distance distribution from C-D-G-A {:?}:\n", from.pcs());
    let mut total = 0;
    for (distance, set) in &by_dist {
        text.push_str(&format!("  d={}: {} chords\n", distance, set.len()));
        total += set.len();
    }
    text.push_str(&format!("  total: {}\n", total));
    let dmax = *by_dist.keys().max().unwrap();
    text.push_str(&format!("\nFarthest chords (d={}):\n", dmax));
    for chord in &by_dist[&dmax] {
        text.push_str(&format!(
            "  {:?} - {} geodesics\n",
            chord.pcs(),
            count_geodesics(&space, &from, chord)
        ));
    }
    if let Some(set) = by_dist.get(&6) {
        let max_g = set
            .iter()
            .map(|chord| count_geodesics(&space, &from, chord))
            .max()
            .unwrap_or(0);
        text.push_str(&format!("\nMax geodesics at d=6: {}\n", max_g));
    }
    let bc = betweenness_centrality(&space);
    let central = saddle_chords(&space);
    text.push_str(&format!("\nSaddle chords (n={}):\n", central.len()));
    for chord in &central {
        let value = bc.get(chord).copied().unwrap_or(0.0);
        text.push_str(&format!("  {:?} bc={:.6}\n", chord.pcs(), value));
    }
    text
}

fn finish(text: String) -> std::process::ExitCode {
    use std::io::Write as _;
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            let mut stderr = std::io::stderr().lock();
            let _ = writeln!(stderr, "error: stdout write/flush failed: {error}");
            let _ = stderr.flush();
            std::process::ExitCode::from(1)
        }
    }
}

fn main() -> std::process::ExitCode {
    finish(run())
}
