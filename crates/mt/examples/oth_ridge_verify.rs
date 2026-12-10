//! Verification harness for OTH ridge / connector-profile claims.
//!
//! Independently re-derives the structural facts in
//! `oth_ridge_theoretical_roots.md` using only the public mt-rs `quintal`
//! API. Used to audit a previous Claude session whose Python helpers were
//! buggy — the goal is for every claim to be checked from primitives the
//! library is already known to compute correctly (`BaseSpace`,
//! `classify_orbit`, `betweenness_centrality`, `inversion_cycle`).
//!
//! Run with:
//!
//! ```bash
//! cargo run --release -p music-comp-mt --example oth_ridge_verify
//! ```

use std::collections::{BTreeMap, BTreeSet, HashMap};

use music_comp_mt::quintal::{
    betweenness_centrality, classify_orbit, inversion_cycle, BaseSpace, IntervalStructure, Orbit,
    PcChord, VoicedChord,
};

const RIDGE_ORBITS: [Orbit; 3] = [Orbit::Q777, Orbit::Q787, Orbit::Q686];

macro_rules! emit_line {
    ($out:expr, $($arg:tt)*) => {{
        $out.push_str(&format!($($arg)*));
        $out.push('\n');
    }};
}

fn header(out: &mut String, s: &str) {
    emit_line!(out, "\n=== {} ===", s);
}

fn section(out: &mut String, s: &str) {
    emit_line!(out, "\n--- {} ---", s);
}

fn check(out: &mut String, label: &str, ok: bool) {
    let mark = if ok { "PASS" } else { "FAIL" };
    emit_line!(out, "  [{mark}] {label}");
}

/// Try to build a [6,8] voicing for a given pcset by trying each pitch class
/// as the bottom note and checking that the inherited stacking lies in
/// {6, 7, 8}. Mirrors the private `pc_chord_to_voiced` helper in
/// `verification.rs` but exposed locally so we can reason about it.
fn pc_to_voicing(chord: &PcChord, base_octave: i8) -> Option<VoicedChord> {
    let is = chord.interval_structure()?;
    for &start_pc in &chord.pcs() {
        let base = 12 * (i16::from(base_octave) + 1) + i16::from(start_pc);
        let pitches = [
            base,
            base + i16::from(is.0),
            base + i16::from(is.0) + i16::from(is.1),
            base + i16::from(is.0) + i16::from(is.1) + i16::from(is.2),
        ];
        if pitches.iter().any(|pitch| !(0..=127).contains(pitch)) {
            continue;
        }
        if let Ok(vc) = VoicedChord::new(pitches.map(|pitch| pitch as u8)) {
            if let Ok(pc) = vc.to_pc_chord() {
                if pc == *chord {
                    return Some(vc);
                }
            }
        }
    }
    None
}

fn orbit_recipe(o: Orbit) -> IntervalStructure {
    o.representative()
}

fn recipe_str(is: IntervalStructure) -> String {
    format!("({},{},{})", is.0, is.1, is.2)
}

fn run() -> String {
    let mut output = String::new();
    let space = BaseSpace::new();

    // ------------------------------------------------------------------
    // 1. Cardinality of B and the orbit decomposition.
    // ------------------------------------------------------------------
    header(&mut output, "Layer 1 — base-space cardinality and orbits");
    emit_line!(&mut output, "|B| = {}", space.len());
    check(&mut output, "|B| = 228", space.len() == 228);

    let mut orbit_chords: BTreeMap<Orbit, Vec<PcChord>> = BTreeMap::new();
    for &c in space.chords() {
        let o = classify_orbit(&c).expect("every chord in B classifies");
        orbit_chords.entry(o).or_default().push(c);
    }
    check(&mut output, "# orbits = 14", orbit_chords.len() == 14);

    let total_from_orbits: usize = orbit_chords.values().map(|v| v.len()).sum();
    check(
        &mut output,
        "orbit sizes sum to 228",
        total_from_orbits == 228,
    );

    section(&mut output, "orbit table (size, declared degree, recipe)");
    let mut size_distribution: BTreeMap<usize, usize> = BTreeMap::new();
    for o in Orbit::all() {
        let chords = &orbit_chords[o];
        let declared_size = o.size();
        let declared_degree = o.degree();
        // Confirm declared size matches the actual orbit count in B.
        check(
            &mut output,
            &format!(
                "{} declared size {} matches actual {}",
                o,
                declared_size,
                chords.len()
            ),
            declared_size == chords.len(),
        );
        // Confirm every chord in the orbit has the same degree as declared.
        let actual_degrees: BTreeSet<usize> =
            chords.iter().map(|c| space.degree(c).unwrap()).collect();
        check(
            &mut output,
            &format!(
                "{} all chords have degree {} (saw {:?})",
                o, declared_degree, actual_degrees
            ),
            actual_degrees.len() == 1 && actual_degrees.contains(&declared_degree),
        );
        *size_distribution.entry(declared_size).or_insert(0) += 1;
        emit_line!(
            &mut output,
            "  {:5} size={:>2} degree={} recipe={}",
            format!("{:?}", o),
            declared_size,
            declared_degree,
            recipe_str(orbit_recipe(*o)),
        );
    }
    emit_line!(&mut output, "size distribution: {:?}", size_distribution);

    // ------------------------------------------------------------------
    // 2. Summit and ridge.
    // ------------------------------------------------------------------
    header(&mut output, "Layer 2 — Summit + ridge identification");
    let max_degree = Orbit::all().iter().map(|o| o.degree()).max().unwrap();
    check(&mut output, "max orbit degree = 8", max_degree == 8);

    let degree8_orbits: Vec<Orbit> = Orbit::all()
        .iter()
        .copied()
        .filter(|o| o.degree() == 8)
        .collect();
    emit_line!(&mut output, "degree-8 orbits: {:?}", degree8_orbits);
    check(
        &mut output,
        "degree-8 orbits = {Q777, Q787, Q686}",
        degree8_orbits.len() == 3
            && degree8_orbits.contains(&Orbit::Q777)
            && degree8_orbits.contains(&Orbit::Q787)
            && degree8_orbits.contains(&Orbit::Q686),
    );

    let ridge_size: usize = degree8_orbits.iter().map(|o| o.size()).sum();
    emit_line!(
        &mut output,
        "|ridge| (sum of degree-8 orbit sizes) = {}",
        ridge_size
    );
    check(
        &mut output,
        "|ridge| = 30 (= 12 + 12 + 6)",
        ridge_size == 30,
    );

    // Summit uniqueness as the orbit of *unique* maximum degree?
    // Strictly false: three orbits all hit degree 8. So "Summit" is a
    // distinguished point only after a second criterion is applied.
    emit_line!(
        &mut output,
        "  NOTE: 'Summit' is not the unique max-degree orbit — three orbits tie at degree 8."
    );
    emit_line!(
        &mut output,
        "        The Summit / Plateau / Saddle distinction must come from another property."
    );

    // ------------------------------------------------------------------
    // 3. Saddle triple property.
    // ------------------------------------------------------------------
    header(&mut output, "Layer 3 — Saddle triple-property check");
    let bc: HashMap<PcChord, f64> = betweenness_centrality(&space);

    // Aggregate betweenness by orbit.
    let mut orbit_bc_sum: BTreeMap<Orbit, f64> = BTreeMap::new();
    let mut orbit_bc_count: BTreeMap<Orbit, usize> = BTreeMap::new();
    for (chord, &val) in &bc {
        let o = classify_orbit(chord).unwrap();
        *orbit_bc_sum.entry(o).or_insert(0.0) += val;
        *orbit_bc_count.entry(o).or_insert(0) += 1;
    }
    section(&mut output, "orbit-level betweenness (mean over orbit)");
    let mut orbit_bc_mean: Vec<(Orbit, f64)> = orbit_bc_sum
        .iter()
        .map(|(o, sum)| (*o, sum / orbit_bc_count[o] as f64))
        .collect();
    orbit_bc_mean.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    for (o, mean) in &orbit_bc_mean {
        emit_line!(&mut output, "  {:?}  {:.6}", o, mean);
    }

    let max_bc_orbit = orbit_bc_mean[0].0;
    emit_line!(
        &mut output,
        "orbit of max mean betweenness: {:?}",
        max_bc_orbit
    );
    check(
        &mut output,
        "max-betweenness orbit is Q686 (Saddle)",
        max_bc_orbit == Orbit::Q686,
    );

    // Inversion stability: how many of the four T1-cycle inversions of a
    // representative voicing land in B (i.e., have an interval structure
    // in [6,8]). Class B chords give 2; Class A chords give 1.
    section(
        &mut output,
        "inversion stability per orbit (count of inversions whose stacking is legal)",
    );
    let mut inv_in_base: BTreeMap<Orbit, usize> = BTreeMap::new();
    for o in Orbit::all() {
        let rep_pc = orbit_chords[o][0];
        let voicing = pc_to_voicing(&rep_pc, 3).expect("orbit reps voice cleanly from C3");
        let cycle = inversion_cycle(&voicing)
            .expect("scientific octave 3 is within the proven full-cycle MIDI bounds");
        let count = cycle
            .iter()
            .filter(|v| v.interval_structure().is_legal())
            .count();
        inv_in_base.insert(*o, count);
        emit_line!(
            &mut output,
            "  {:?}  recipe={}  inversions-in-B={}",
            o,
            recipe_str(orbit_recipe(*o)),
            count
        );
    }
    let max_inv_stability = *inv_in_base.values().max().unwrap();
    let max_inv_orbits: Vec<Orbit> = inv_in_base
        .iter()
        .filter(|(_, &v)| v == max_inv_stability)
        .map(|(o, _)| *o)
        .collect();
    emit_line!(
        &mut output,
        "max inversion stability = {} achieved by: {:?}",
        max_inv_stability,
        max_inv_orbits
    );
    check(
        &mut output,
        "Q686 attains max inversion stability",
        max_inv_orbits.contains(&Orbit::Q686),
    );
    let q686_unique = max_inv_orbits.len() == 1 && max_inv_orbits[0] == Orbit::Q686;
    check(
        &mut output,
        "Q686 is the *unique* max-inversion-stability orbit",
        q686_unique,
    );

    // Max degree among all orbits is 8 — Q686 ties; not strictly maximum.
    let q686_degree = Orbit::Q686.degree();
    emit_line!(
        &mut output,
        "Q686 degree = {}, global max degree = {}",
        q686_degree,
        max_degree
    );
    check(
        &mut output,
        "Q686 has max degree (tied with Q777, Q787)",
        q686_degree == max_degree,
    );

    // ------------------------------------------------------------------
    // 4. Orbit-adjacency multigraph (foundational for connector profiles).
    // ------------------------------------------------------------------
    header(&mut output, "Layer 4 — orbit-adjacency multigraph");
    // For each pair (i, j), edge_count[(i,j)] = number of *unordered* edges
    // in B with one endpoint in orbit i and the other in orbit j.
    // For directed-adjacency-from-orbit-i, we use directed_count[(i,j)].
    let mut directed_count: BTreeMap<(Orbit, Orbit), usize> = BTreeMap::new();
    for &c in space.chords() {
        let oi = classify_orbit(&c).unwrap();
        let neigh = space.neighbors(&c).unwrap();
        for &nidx in neigh {
            let oj = classify_orbit(&space.chords()[nidx]).unwrap();
            *directed_count.entry((oi, oj)).or_insert(0) += 1;
        }
    }
    // Per-chord neighbor count from orbit i to orbit j is
    // directed_count[(i,j)] / |orbit i| because the orbit acts transitively.
    let per_chord_count = |from: Orbit, to: Orbit| -> f64 {
        let total = *directed_count.get(&(from, to)).unwrap_or(&0);
        total as f64 / from.size() as f64
    };

    // Sanity: per-chord total neighbors should equal declared degree for
    // every orbit.
    section(
        &mut output,
        "sanity: sum of per-chord neighbor counts = declared degree",
    );
    for &from in Orbit::all() {
        let total: f64 = Orbit::all()
            .iter()
            .map(|&to| per_chord_count(from, to))
            .sum();
        check(
            &mut output,
            &format!("{:?} per-chord neighbor sum = {}", from, from.degree()),
            (total - from.degree() as f64).abs() < 1e-9,
        );
    }

    // ------------------------------------------------------------------
    // 5. Connector-profile theorem (Theorem D).
    // ------------------------------------------------------------------
    header(
        &mut output,
        "Layer 5 — connector-profile theorem (Theorem D)",
    );
    let connectors = [Orbit::Q776, Orbit::Q786, Orbit::Q867, Orbit::Q877];
    section(
        &mut output,
        "per-chord neighbor counts FROM each connector orbit TO each ridge orbit",
    );
    emit_line!(
        &mut output,
        "  {:>5} | {:>6} {:>6} {:>6}",
        "from",
        "Q777",
        "Q787",
        "Q686"
    );
    for &c in &connectors {
        let to_summit = per_chord_count(c, Orbit::Q777);
        let to_plateau = per_chord_count(c, Orbit::Q787);
        let to_saddle = per_chord_count(c, Orbit::Q686);
        emit_line!(
            &mut output,
            "  {:>5} | {:>6.2} {:>6.2} {:>6.2}",
            format!("{:?}", c),
            to_summit,
            to_plateau,
            to_saddle
        );
    }

    let theorem_d = [
        (Orbit::Q776, [1.0, 0.0, 1.0]),
        (Orbit::Q786, [1.0, 2.0, 1.0]),
        (Orbit::Q867, [1.0, 0.0, 0.0]),
        (Orbit::Q877, [1.0, 1.0, 0.0]),
    ];
    section(&mut output, "verifying Theorem D values exactly");
    for (c, [s, p, sa]) in theorem_d {
        let to_s = per_chord_count(c, Orbit::Q777);
        let to_p = per_chord_count(c, Orbit::Q787);
        let to_sa = per_chord_count(c, Orbit::Q686);
        check(
            &mut output,
            &format!(
                "{:?} -> (Summit={:.2}, Plateau={:.2}, Saddle={:.2}) expected ({}, {}, {})",
                c, to_s, to_p, to_sa, s, p, sa
            ),
            (to_s - s).abs() < 1e-9 && (to_p - p).abs() < 1e-9 && (to_sa - sa).abs() < 1e-9,
        );
    }

    // ------------------------------------------------------------------
    // 6. Ridge-edge theorem and length-2 ridge walks.
    // ------------------------------------------------------------------
    header(
        &mut output,
        "Layer 6 — ridge-edge theorem + length-2 ridge walks",
    );
    let ridge_set: BTreeSet<PcChord> = RIDGE_ORBITS
        .iter()
        .flat_map(|o| orbit_chords[o].iter().copied())
        .collect();
    emit_line!(&mut output, "|ridge_set| = {}", ridge_set.len());

    // Direct ridge-to-ridge edges in B?
    let mut ridge_to_ridge_edges = 0usize;
    for &r in &ridge_set {
        for &nidx in space.neighbors(&r).unwrap() {
            let n = space.chords()[nidx];
            if ridge_set.contains(&n) {
                ridge_to_ridge_edges += 1;
            }
        }
    }
    check(
        &mut output,
        "no atomic edges between ridge chords (ridge-edge theorem)",
        ridge_to_ridge_edges == 0,
    );

    // Length-2 walks: ridge -> connector -> ridge.
    // Catalog by (orbit_of_endpoint_a, orbit_of_endpoint_b, connector_orbit),
    // canonicalizing endpoint pair to be unordered.
    let mut walk_catalog: BTreeMap<(Orbit, Orbit, Orbit), usize> = BTreeMap::new();
    let mut total_walks_ordered = 0usize;
    for &a in &ridge_set {
        let oa = classify_orbit(&a).unwrap();
        for &mid_idx in space.neighbors(&a).unwrap() {
            let m = space.chords()[mid_idx];
            let om = classify_orbit(&m).unwrap();
            for &b_idx in space.neighbors(&m).unwrap() {
                let b = space.chords()[b_idx];
                if a == b {
                    continue;
                }
                if !ridge_set.contains(&b) {
                    continue;
                }
                let ob = classify_orbit(&b).unwrap();
                let pair = if (oa as u8) <= (ob as u8) {
                    (oa, ob)
                } else {
                    (ob, oa)
                };
                *walk_catalog.entry((pair.0, pair.1, om)).or_insert(0) += 1;
                total_walks_ordered += 1;
            }
        }
    }

    section(
        &mut output,
        "length-2 ordered walks by (endpoint-orbit-pair, connector orbit)",
    );
    let mut walk_rows: Vec<((Orbit, Orbit, Orbit), usize)> =
        walk_catalog.iter().map(|(k, v)| (*k, *v)).collect();
    walk_rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    for ((oa, ob, om), count) in &walk_rows {
        emit_line!(
            &mut output,
            "  {{{:?}, {:?}}} via {:?}  count = {}",
            oa,
            ob,
            om,
            count
        );
    }
    emit_line!(
        &mut output,
        "total ordered length-2 ridge walks = {}",
        total_walks_ordered
    );
    check(
        &mut output,
        "total ordered length-2 ridge walks = 384",
        total_walks_ordered == 384,
    );
    check(
        &mut output,
        "# distinct walk types = 6",
        walk_catalog.len() == 6,
    );

    // Q786-mediated walks fraction.
    let via_q786: usize = walk_catalog
        .iter()
        .filter(|((_, _, om), _)| *om == Orbit::Q786)
        .map(|(_, c)| *c)
        .sum();
    let frac = via_q786 as f64 / total_walks_ordered as f64;
    emit_line!(
        &mut output,
        "ordered walks via Q786 = {} / {} = {:.4}",
        via_q786,
        total_walks_ordered,
        frac
    );
    check(
        &mut output,
        "Q786 mediates 75% of all length-2 ridge walks (NOT 87.5%)",
        (frac - 0.75).abs() < 1e-9,
    );

    // ------------------------------------------------------------------
    // 7. Recipe-perturbation graph at the orbit level.
    // ------------------------------------------------------------------
    header(
        &mut output,
        "Layer 7 — recipe-perturbation reachability per orbit",
    );
    section(
        &mut output,
        "R(orbit) := {orbit' : exists chord in orbit with a B-neighbor in orbit'}",
    );
    for &from in Orbit::all() {
        let mut reachable: BTreeSet<Orbit> = BTreeSet::new();
        for &c in &orbit_chords[&from] {
            for &nidx in space.neighbors(&c).unwrap() {
                let n = space.chords()[nidx];
                let to = classify_orbit(&n).unwrap();
                reachable.insert(to);
            }
        }
        let r_str: Vec<String> = reachable.iter().map(|o| format!("{:?}", o)).collect();
        emit_line!(&mut output, "  R({:?}) = {{{}}}", from, r_str.join(", "));
    }

    // Universal connector check: which orbits lie in R(Q777) ∩ R(Q787) ∩ R(Q686)?
    let mut tri_intersection: BTreeSet<Orbit> = BTreeSet::new();
    for &candidate in Orbit::all() {
        let in_all = RIDGE_ORBITS.iter().all(|&ridge| {
            orbit_chords[&ridge].iter().any(|c| {
                space
                    .neighbors(c)
                    .unwrap()
                    .iter()
                    .any(|&nidx| classify_orbit(&space.chords()[nidx]) == Some(candidate))
            })
        });
        if in_all {
            tri_intersection.insert(candidate);
        }
    }
    emit_line!(
        &mut output,
        "R(Q777) ∩ R(Q787) ∩ R(Q686) = {:?}",
        tri_intersection.iter().collect::<Vec<_>>()
    );
    check(
        &mut output,
        "Q786 is the unique orbit reachable from all three ridge orbits in 1 step",
        tri_intersection.len() == 1 && tri_intersection.contains(&Orbit::Q786),
    );

    // Saddle wing-asymmetry: is Q877 ∉ R(Q686)?
    let q877_from_q686 = orbit_chords[&Orbit::Q686].iter().any(|c| {
        space
            .neighbors(c)
            .unwrap()
            .iter()
            .any(|&nidx| classify_orbit(&space.chords()[nidx]) == Some(Orbit::Q877))
    });
    check(
        &mut output,
        "Saddle (Q686) cannot reach Q877 in one step (wing asymmetry)",
        !q877_from_q686,
    );

    // ------------------------------------------------------------------
    // 8. Pcset-vs-voicing distinction at the [6,8] level.
    // ------------------------------------------------------------------
    header(
        &mut output,
        "Layer 8 — pcset adjacency vs single-voice register-stable voicing motion",
    );
    // For each ridge chord, build a [6,8] voicing from the retained C3 anchor. Then for each
    // pcset-neighbor (single-voice perturbation in B), determine whether
    // *some* [6,8] voicing of the neighbor is reachable from the source
    // voicing by changing exactly one voice (i.e., 3 of the 4 voicing
    // pitches stay identical). If not, the move requires a fiber-rotation
    // of the destination voicing.
    let mut total_pcset_edges = 0usize;
    let mut requires_rotation = 0usize;
    let mut sample_witnesses: Vec<(PcChord, PcChord, [u8; 4], [u8; 4])> = Vec::new();
    for &src in &ridge_set {
        let src_v = pc_to_voicing(&src, 3).unwrap();
        for &nidx in space.neighbors(&src).unwrap() {
            total_pcset_edges += 1;
            let dst = space.chords()[nidx];
            // Try every legal stacking of dst at every base octave that is
            // close enough; for our purpose, accept "single-voice motion"
            // if ANY [6,8] voicing of dst at scientific octave 2, 3, or 4 differs
            // from src_v in exactly one of the four pitch positions
            // (treating the four positions as bottom..top order).
            let mut found_single_voice = false;
            'outer: for octave in 2..=4i8 {
                if let Some(dst_v) = pc_to_voicing(&dst, octave) {
                    let diff = src_v
                        .pitches()
                        .iter()
                        .zip(dst_v.pitches().iter())
                        .filter(|(a, b)| a != b)
                        .count();
                    if diff == 1 {
                        found_single_voice = true;
                        break 'outer;
                    }
                }
                // Also try alternate stackings (e.g., when an interval is
                // forced to be 6 or 8 at a different rotation): we must
                // search over interval-structure rotations of dst that are
                // legal in [6,8]. The default voicing builder picks the
                // first legal rotation; here we enumerate.
                if let Some(is) = dst.interval_structure() {
                    let rotations = [
                        IntervalStructure(is.0, is.1, is.2),
                        IntervalStructure(is.1, is.2, is.0),
                        IntervalStructure(is.2, is.0, is.1),
                    ];
                    for rot in rotations {
                        if !rot.is_legal() {
                            continue;
                        }
                        for &start_pc in &dst.pcs() {
                            let base = 12 * (i16::from(octave) + 1) + i16::from(start_pc);
                            let pitches = [
                                base,
                                base + i16::from(rot.0),
                                base + i16::from(rot.0) + i16::from(rot.1),
                                base + i16::from(rot.0) + i16::from(rot.1) + i16::from(rot.2),
                            ];
                            if pitches.iter().any(|pitch| !(0..=127).contains(pitch)) {
                                continue;
                            }
                            if let Ok(vc) = VoicedChord::new(pitches.map(|pitch| pitch as u8)) {
                                if let Ok(pc) = vc.to_pc_chord() {
                                    if pc == dst {
                                        let diff = src_v
                                            .pitches()
                                            .iter()
                                            .zip(vc.pitches().iter())
                                            .filter(|(a, b)| a != b)
                                            .count();
                                        if diff == 1 {
                                            found_single_voice = true;
                                            break 'outer;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if !found_single_voice {
                requires_rotation += 1;
                if sample_witnesses.len() < 5 {
                    let src_pcs = src.pcs();
                    let dst_pcs = dst.pcs();
                    sample_witnesses.push((src, dst, src_pcs, dst_pcs));
                }
            }
        }
    }
    emit_line!(
        &mut output,
        "of {} pcset edges out of ridge chords, {} require fiber rotation at the voicing level",
        total_pcset_edges,
        requires_rotation
    );
    check(
        &mut output,
        "AT LEAST ONE pcset edge needs voicing rotation (pcset-vs-voicing distinction is real)",
        requires_rotation > 0,
    );
    if !sample_witnesses.is_empty() {
        section(
            &mut output,
            "witness pairs (pcset adjacency requiring fiber rotation)",
        );
        for (src, dst, sp, dp) in sample_witnesses {
            emit_line!(
                &mut output,
                "  {:?}  pcs={:?} -- atomic --> {:?}  pcs={:?}",
                classify_orbit(&src).unwrap(),
                sp,
                classify_orbit(&dst).unwrap(),
                dp,
            );
        }
    }

    emit_line!(&mut output, "\nDone.");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_octave_contract_manual_voicing_bounds_and_seed() {
        let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
        assert_eq!(pc_to_voicing(&cgda, 3).unwrap().pitches(), [48, 55, 62, 69]);
        assert_eq!(pc_to_voicing(&cgda, 4).unwrap().pitches(), [60, 67, 74, 81]);
        assert_eq!(pc_to_voicing(&cgda, -1).unwrap().pitches(), [0, 7, 14, 21]);
        assert!(pc_to_voicing(&cgda, i8::MIN).is_none());
        assert!(pc_to_voicing(&cgda, i8::MAX).is_none());
    }
}
