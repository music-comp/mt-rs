//! Distance matrix dump: all-pairs distances over the quintal base space.
//!
//! For every chord in the 228-chord base space, requests single-source distance labels via
//! [`all_distances_from`] and emits CSV rows of the form:
//!
//! ```text
//! source_pcs,source_orbit,target_pcs,target_orbit,distance
//! ```
//!
//! where `*_pcs` is a 4-tuple like `0-2-7-9` (dash-separated, sorted ascending —
//! the canonical form held inside [`PcChord`]). The source is excluded from its
//! own per-source rows (we emit `source != target` pairs only). Total output:
//! 228 × 227 = 51,756 data rows + 1 header row.
//!
//! Orbit identifiers are emitted via the [`Orbit`] enum's `Debug` format, which
//! is the variant name verbatim (e.g. `Q777`, `Q686`) — the same short form used
//! by external analyses (e.g. `oth_chord_graph.dot`). The `Display` impl is
//! deliberately *not* used here because it expands to `Q(7,7,7) [analogy]`,
//! which contains commas and would corrupt the CSV.
//!
//! Run with:
//! ```sh
//! cargo run --release -p music-comp-mt --example distance_matrix \
//!     > chord_distances.csv
//! ```
//!
//! Output is deterministic: rows are ordered by `BaseSpace::chords()` for the
//! source and then again for the target, so successive runs produce byte-for-byte
//! identical CSVs.

use music_comp_mt::quintal::{all_distances_from, classify_orbit, BaseSpace, PcChord};

fn pcs_to_str(pcs: &[u8; 4]) -> String {
    format!("{}-{}-{}-{}", pcs[0], pcs[1], pcs[2], pcs[3])
}

fn run() -> String {
    let space = BaseSpace::new();
    let chords: Vec<PcChord> = space.chords().to_vec();
    let mut output = String::from("source_pcs,source_orbit,target_pcs,target_orbit,distance\n");
    for source in &chords {
        let source_orbit = classify_orbit(source)
            .expect("every chord in the base space is classified into an orbit");
        let distances = all_distances_from(&space, source);
        for target in &chords {
            if target == source {
                continue;
            }
            let distance = distances
                .get(target)
                .copied()
                .expect("base space is connected; every other chord is reachable");
            let target_orbit = classify_orbit(target)
                .expect("every chord in the base space is classified into an orbit");
            output.push_str(&format!(
                "{},{:?},{},{:?},{}\n",
                pcs_to_str(&source.pcs()),
                source_orbit,
                pcs_to_str(&target.pcs()),
                target_orbit,
                distance
            ));
        }
    }
    output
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
