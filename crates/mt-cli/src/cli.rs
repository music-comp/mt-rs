use clap::{Parser, Subcommand, ValueEnum};
use music_comp_mt::chord::Chord;
use music_comp_mt::note::{NoteLetter, Notes, Pitch};
use music_comp_mt::oth::{JazzStyle, OthReading};
use music_comp_mt::quintal::{
    all_modes, geodesic_distribution, modes_by_opening_interval, modes_in_cluster, orbit_modes,
    pc_to_note_name, render_chord_dashed, step_vocabulary_cluster, verify_fiber_mode_connection,
    verify_multiset_uniqueness, BaseSpace, GeodesicDistribution, ModeError, Orbit, PcChord,
    StepVocabularyCluster,
};
use music_comp_mt::scale::{Direction, Scale};
use music_comp_mt::set_class::PitchClassSet;
use std::{error::Error, fmt, io};

mod harmonics;
mod identify;

const AVAILABLE_SCALES: [&str; 14] = [
    "Major|Ionian",
    "Minor|Aeolian",
    "Dorian",
    "Phrygian",
    "Lydian",
    "Mixolydian",
    "Locrian",
    "Harmonic Minor",
    "Melodic Minor",
    "Pentatonic Major",
    "Pentatonic Minor",
    "Blues",
    "Chromatic",
    "Whole Tone",
];

const AVAILABLE_CHORDS: [&str; 22] = [
    "Major Triad",
    "Minor Triad",
    "Suspended2",
    "Suspended4",
    "Augmented Triad",
    "Diminished Triad",
    "Major Seventh",
    "Minor Seventh",
    "Augmented Seventh",
    "Augmented Major Seventh",
    "Diminished Seventh",
    "Half Diminished Seventh",
    "Minor Major Seventh",
    "Dominant Seventh",
    "Dominant Ninth",
    "Major Ninth",
    "Dominant Eleventh",
    "Major Eleventh",
    "Minor Eleventh",
    "Dominant Thirteenth",
    "Major Thirteenth",
    "Minor Thirteenth",
];

#[derive(Parser)]
#[command(
    name = "mt",
    version = env!("CARGO_PKG_VERSION"),
    about = "A music theory command-line tool"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Compare physical harmonics with 12-EDO notes
    #[command(
        after_help = "Examples:\n  mt harmonics A2 --max-partial 7\n  mt harmonics --frequency 256 --format md\n  mt harmonics A4 --reference-pitch 415 --with-midi"
    )]
    Harmonics {
        #[command(flatten)]
        args: harmonics::HarmonicsArgs,
    },
    /// Provides information for the specified scale
    Scale {
        #[command(subcommand)]
        action: Option<ScaleAction>,

        /// Scale args, e.g. "C melodic minor", "D# dorian"
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,

        /// List scale in descending order
        #[arg(short, long)]
        descending: bool,
    },
    /// Provides information for the specified chord
    Chord {
        #[command(subcommand)]
        action: Option<ChordAction>,

        /// Chord args, e.g. "C minor", "Ab augmented major seventh"
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// OTH (Open Tone Harmony) mode and scale analysis
    Oth {
        #[command(subcommand)]
        action: OthAction,
    },
}

#[derive(Subcommand)]
pub enum ScaleAction {
    /// Prints out the available scales
    List,
}

#[derive(Subcommand)]
pub enum ChordAction {
    /// Prints out the available chords
    List,
}

#[derive(Subcommand)]
pub enum OthAction {
    /// Identify a formal OTH voicing or two dyads, their possible parents and jazz name
    Identify {
        /// Four distinct pitch classes in voice order, e.g. D3 A3 G4 C5 or D A G C
        #[arg(required = true, num_args = 1..=4, value_delimiter = ',')]
        notes: Vec<String>,
        /// Read four ascending MIDI numbers, e.g. --midi 50,57,67,72
        #[arg(long)]
        midi: bool,
        /// Read voices 1–2 and 3–4 as dyads even when a formal stack fits
        #[arg(long)]
        dyads: bool,
    },
    /// Show canonical, ASCII and jazz names for a stack, dyad pair or voicing
    Name {
        #[arg(
            required_unless_present = "midi",
            conflicts_with = "midi",
            help = r#"OTH symbol, e.g. "C<5>/D", "C⟨5 ♭3 ♭4⟩/A♭" or "G[4]|B[4]""#
        )]
        symbol: Option<OthReading>,
        /// Four ascending MIDI pitches, e.g. 48,55,62,69
        #[arg(long)]
        midi: Option<String>,
    },
    /// List all OTH modes across 14 orbits
    Modes {
        /// Filter by orbit (e.g., Q777)
        #[arg(long)]
        orbit: Option<String>,
        /// Filter by opening interval
        #[arg(long)]
        opening: Option<u8>,
    },
    /// Summary of all 14 orbits with step-size multisets
    Orbits,
    /// Parent scale analysis for orbits
    ParentScales {
        /// Filter by orbit (e.g., Q777)
        #[arg(long)]
        orbit: Option<String>,
    },
    /// Run all verification checks
    Verify,
    /// Full JSON export of all mode data
    Export,
    /// §6 geodesic-distribution profile from a source chord
    GeodesicDistribution {
        /// Source chord as note names, e.g. "C,G,D,A". Conflicts with `--from-pcs`.
        #[arg(long, conflicts_with = "from_pcs")]
        from: Option<String>,
        /// Source chord as pitch classes, e.g. "0,2,7,9".
        #[arg(long = "from-pcs")]
        from_pcs: Option<String>,
        /// Output format.
        #[arg(long, default_value = "md")]
        format: GeodesicFormat,
    },
}

/// Output format for the geodesic-distribution subcommand.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum GeodesicFormat {
    /// Markdown table — paste-into-paper consumption.
    Md,
    /// Pretty-printed JSON — machine-readable / piping.
    Json,
}

/// CLI error type.
#[derive(Debug)]
pub enum CliError {
    Harmonics(String),
    Scale(String),
    Chord(String),
    MissingArgs(String),
    Oth(String),
    InvalidOrbit { input: String, reason: String },
    Verification(ModeError),
    Output(io::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CliError::Harmonics(msg) => write!(f, "{msg}"),
            CliError::Scale(msg) => write!(f, "{}", msg),
            CliError::Chord(msg) => write!(f, "{}", msg),
            CliError::MissingArgs(msg) => write!(f, "{}", msg),
            CliError::Oth(msg) => write!(f, "{}", msg),
            CliError::InvalidOrbit { input, reason } => {
                write!(f, "invalid orbit {:?}: {}", input, reason)
            }
            CliError::Verification(error) => write!(f, "verification failed: {error}"),
            CliError::Output(error) => write!(f, "output failed: {error}"),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CliError::Verification(error) => Some(error),
            CliError::Output(error) => Some(error),
            CliError::Harmonics(_)
            | CliError::Scale(_)
            | CliError::Chord(_)
            | CliError::MissingArgs(_)
            | CliError::Oth(_)
            | CliError::InvalidOrbit { .. } => None,
        }
    }
}

/// Run the CLI with parsed arguments and return the rendered output text.
///
/// # Errors
///
/// Returns the typed application failure for invalid arguments, parsing,
/// verification, or OTH analysis. This function does not write stdout, so
/// output-stream failures are reported by the process boundary instead.
pub fn run(cli: Cli) -> Result<String, CliError> {
    match cli.command {
        Commands::Harmonics { args } => harmonics::run(args),
        Commands::Scale {
            action,
            args,
            descending,
        } => run_scale(action, args, descending),
        Commands::Chord { action, args } => run_chord(action, args),
        Commands::Oth { action } => run_oth(action),
    }
}

fn run_scale(
    action: Option<ScaleAction>,
    args: Vec<String>,
    descending: bool,
) -> Result<String, CliError> {
    if let Some(ScaleAction::List) = action {
        let mut output = String::from("Available Scales:\n");
        for scale in &AVAILABLE_SCALES {
            output.push_str(&format!(" - {}\n", scale));
        }
        return Ok(output);
    }

    if args.is_empty() {
        return Err(CliError::MissingArgs(
            "no scale arguments provided\nusage: mt scale <note> <mode>\nexample: mt scale C Ionian".into(),
        ));
    }

    let scale_args = args.join(" ");
    let direction = if descending {
        Direction::Descending
    } else {
        Direction::Ascending
    };

    match Scale::from_regex_in_direction(&scale_args, direction) {
        Ok(scale) => scale
            .format_notes()
            .map_err(|e| CliError::Scale(e.to_string())),
        Err(e) => Err(CliError::Scale(format!("{}", e))),
    }
}

fn run_chord(action: Option<ChordAction>, args: Vec<String>) -> Result<String, CliError> {
    if let Some(ChordAction::List) = action {
        let mut output = String::from("Available chords:\n");
        for chord in &AVAILABLE_CHORDS {
            output.push_str(&format!(" - {}\n", chord));
        }
        return Ok(output);
    }

    if args.is_empty() {
        return Err(CliError::MissingArgs(
            "no chord arguments provided\nusage: mt chord <note> <quality> [number]\nexample: mt chord C Major".into(),
        ));
    }

    let chord_args = args.join(" ");
    match Chord::from_regex(&chord_args) {
        Ok(chord) => chord
            .format_notes()
            .map_err(|e| CliError::Chord(e.to_string())),
        Err(e) => Err(CliError::Chord(format!("{}", e))),
    }
}

// ─── OTH subcommands ────────────────────────────────────────────────────

/// Parse an Orbit using the library's exact, trimmed, case-insensitive grammar.
///
/// # Errors
///
/// Returns [`CliError::InvalidOrbit`] with the original input and parser reason
/// when the value is not one of the fourteen named OTH orbits.
fn parse_orbit(s: &str) -> Result<Orbit, CliError> {
    s.parse::<Orbit>().map_err(|reason| CliError::InvalidOrbit {
        input: s.to_owned(),
        reason,
    })
}

/// Parse a single note name into its pitch class. Accepts ASCII (`b`, `#`)
/// and Unicode (`♭`, `♯`) accidentals; rejects double accidentals and
/// anything outside `[A-G][b#♭♯]?`.
fn note_name_to_pc(s: &str) -> Option<u8> {
    let trimmed = s.trim();
    let mut chars = trimmed.chars();
    let letter = chars.next()?;
    let acc = chars.next();
    if chars.next().is_some() {
        // More than two characters → reject (no double accidentals).
        return None;
    }
    let letter = match letter {
        'C' => NoteLetter::C,
        'D' => NoteLetter::D,
        'E' => NoteLetter::E,
        'F' => NoteLetter::F,
        'G' => NoteLetter::G,
        'A' => NoteLetter::A,
        'B' => NoteLetter::B,
        _ => return None,
    };
    let offset: i8 = match acc {
        None => 0,
        Some('#' | '♯') => 1,
        Some('b' | '♭') => -1,
        _ => return None,
    };
    Some(Pitch::new(letter, offset).as_u8())
}

fn run_oth(action: OthAction) -> Result<String, CliError> {
    match action {
        OthAction::Identify { notes, midi, dyads } => identify::run(&notes, midi, dyads),
        OthAction::Name { symbol, midi } => {
            let reading = match (symbol, midi) {
                (Some(name), None) => name,
                (None, Some(input)) => {
                    let pitches = parse_four(&input, |t| t.parse().ok(), "MIDI pitch")?;
                    let voiced = music_comp_mt::quintal::VoicedChord::new(pitches)
                        .map_err(|e| CliError::Oth(e.to_string()))?;
                    OthReading::try_from(voiced).map_err(|e| CliError::Oth(e.to_string()))?
                }
                _ => return Err(CliError::Oth("supply one symbol or --midi".into())),
            };
            match reading {
                OthReading::Dyads(pair) => Ok(format!(
                    "Dyads: {pair}\nASCII: {}\nNotes: {}\nJazz: {}\n",
                    pair.ascii(), pair.pitches().map(|p| p.to_string()).join(" "), pair.jazz()
                )),
                OthReading::Stack(name) => Ok(format!(
                    "OTH: {name}\nASCII: {}\nIntervals: {}\nJazz: {}\nBass as root: {}\nStack root: {}\n",
                    name.ascii(), name.interval_name(), name.jazz(),
                    name.jazz_with(JazzStyle::BassAsRoot), name.jazz_with(JazzStyle::PreserveRoot)
                )),
            }
        }
        OthAction::Modes { orbit, opening } => run_oth_modes(orbit, opening),
        OthAction::Orbits => run_oth_orbits(),
        OthAction::ParentScales { orbit } => run_oth_parent_scales(orbit),
        OthAction::Verify => run_oth_verify(),
        OthAction::Export => run_oth_export(),
        OthAction::GeodesicDistribution {
            from,
            from_pcs,
            format,
        } => run_oth_geodesic_distribution(from, from_pcs, format),
    }
}

/// Render OTH modes using the optional exact orbit and opening filters.
///
/// # Errors
///
/// Returns `CliError::InvalidOrbit` with the original input and parser reason
/// if a supplied orbit is not one of the fourteen exact names. The orbit is
/// validated before the opening-filter result is selected.
fn run_oth_modes(
    orbit_filter: Option<String>,
    opening_filter: Option<u8>,
) -> Result<String, CliError> {
    let mut output = String::new();
    let parsed_orbit = orbit_filter.as_deref().map(parse_orbit).transpose()?;

    if let Some(opening) = opening_filter {
        let modes = modes_by_opening_interval(opening);
        output.push_str(&format!("OTH modes with opening interval {}:\n\n", opening));
        for mode in &modes {
            let notes: Vec<&str> = mode
                .pcs_from_c()
                .iter()
                .map(|&pc| pc_to_note_name(pc))
                .collect();
            output.push_str(&format!(
                "  {} M{}  {:?}  {}\n",
                mode.orbit(),
                mode.rotation() + 1,
                mode.steps(),
                notes.join(" ")
            ));
        }
        return Ok(output);
    }

    if let Some(orbit) = parsed_orbit {
        let om = orbit_modes(&orbit);
        output.push_str(&format!(
            "{} — {} distinct modes, cluster: {}\n",
            orbit,
            om.distinct_count(),
            om.step_cluster()
        ));
        if let Some(forte) = om.forte_number() {
            output.push_str(&format!("  Forte: {}\n", forte));
        }
        output.push_str(&format!(
            "  Step multiset: {:?}\n\n",
            om.step_size_multiset()
        ));
        for mode in om.modes() {
            let notes: Vec<&str> = mode
                .pcs_from_c()
                .iter()
                .map(|&pc| pc_to_note_name(pc))
                .collect();
            output.push_str(&format!(
                "  M{}  {:?}  {}  opening: {}\n",
                mode.rotation() + 1,
                mode.steps(),
                notes.join(" "),
                mode.opening_interval()
            ));
        }
        return Ok(output);
    }

    // Default: show all modes grouped by cluster
    let all = all_modes();
    let total: usize = all.iter().map(|om| om.modes().len()).sum();
    output.push_str(&format!(
        "OTH Modes: {} distinct modes across 14 orbits\n\n",
        total
    ));

    // Group by cluster
    for cluster in &[
        StepVocabularyCluster::NoSemitoneNoTritone,
        StepVocabularyCluster::ContainsSemitone,
        StepVocabularyCluster::EvenStepsOnly,
        StepVocabularyCluster::ContainsTritoneStep,
    ] {
        let in_cluster = modes_in_cluster(*cluster);
        if in_cluster.is_empty() {
            continue;
        }
        output.push_str(&format!(
            "Cluster: {} ({} orbits, provisional grouping)\n",
            cluster,
            in_cluster.len()
        ));
        for om in &in_cluster {
            let forte = om.forte_number().unwrap_or_default();
            output.push_str(&format!(
                "  {} ({}) — multiset {:?}: {} modes\n",
                om.orbit(),
                forte,
                om.step_size_multiset(),
                om.distinct_count()
            ));
            for mode in om.modes() {
                let notes: Vec<&str> = mode
                    .pcs_from_c()
                    .iter()
                    .map(|&pc| pc_to_note_name(pc))
                    .collect();
                output.push_str(&format!(
                    "    M{}  {:?}  {}  opening: {}\n",
                    mode.rotation() + 1,
                    mode.steps(),
                    notes.join(" "),
                    mode.opening_interval()
                ));
            }
        }
        output.push('\n');
    }

    Ok(output)
}

fn run_oth_orbits() -> Result<String, CliError> {
    let mut output = String::from("OTH Orbits: 14 orbits in the base space B\n\n");
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        let forte = om.forte_number().unwrap_or_default();
        let cluster = step_vocabulary_cluster(orbit);
        output.push_str(&format!(
            "  {} ({}) — {} modes, multiset {:?}, cluster: {}\n",
            orbit,
            forte,
            om.distinct_count(),
            om.step_size_multiset(),
            cluster
        ));
    }
    Ok(output)
}

fn run_oth_parent_scales(orbit_filter: Option<String>) -> Result<String, CliError> {
    use music_comp_mt::quintal::{all_parent_scales, parent_scales};

    if let Some(orbit_str) = orbit_filter {
        let orbit = parse_orbit(&orbit_str)?;
        let om = orbit_modes(&orbit);
        let repr_pcs = om.modes()[0].pcs_from_c();
        let scales = parent_scales(&repr_pcs)
            .map_err(|e| CliError::Oth(format!("parent-scale analysis failed: {e}")))?;
        let mut output = format!("Parent scales for {} (PCs {:?}):\n\n", orbit, repr_pcs);
        for ps in &scales {
            output.push_str(&format!(
                "  {} root={} — coverage {}/{} ({:.0}%), PCs {:?}\n",
                ps.scale_type(),
                pc_to_note_name(ps.root()),
                ps.coverage_ratio().0,
                ps.coverage_ratio().1,
                ps.coverage() * 100.0,
                ps.pcs()
            ));
        }
        return Ok(output);
    }

    let all = all_parent_scales();
    let mut output = String::from("Parent scale analysis for all 14 orbits:\n\n");
    for (orbit, scales) in &all {
        output.push_str(&format!("  {} — {} parent scales\n", orbit, scales.len()));
        for ps in scales.iter().take(3) {
            output.push_str(&format!(
                "    {} root={} — {}/{}\n",
                ps.scale_type(),
                pc_to_note_name(ps.root()),
                ps.coverage_ratio().0,
                ps.coverage_ratio().1,
            ));
        }
        if scales.len() > 3 {
            output.push_str(&format!("    ... and {} more\n", scales.len() - 3));
        }
    }
    Ok(output)
}

/// Serialize the complete OTH mode and parent-scale export as JSON.
///
/// # Errors
///
/// Returns `CliError::Oth` if a representative parent-scale analysis or JSON
/// serialization fails. The caller writes the completed string separately.
fn run_oth_export() -> Result<String, CliError> {
    use music_comp_mt::quintal::parent_scales;
    use serde::Serialize;

    #[derive(Serialize)]
    struct ExportRoot {
        meta: ExportMeta,
        clusters: Vec<ExportCluster>,
    }

    #[derive(Serialize)]
    struct ExportMeta {
        total_modes: u32,
        total_orbits: u32,
        generated_by: String,
        version: String,
    }

    #[derive(Serialize)]
    struct ExportCluster {
        id: String,
        label: String,
        description: String,
        provisional_note: String,
        orbits: Vec<ExportOrbit>,
    }

    #[derive(Serialize)]
    struct ExportOrbit {
        quintal_label: String,
        forte: String,
        prime_form: Vec<u8>,
        representative_pcs: [u8; 4],
        step_size_multiset: [u8; 4],
        step_cluster: String,
        parent_scales: Vec<ExportParentScale>,
        modes: Vec<ExportMode>,
    }

    #[derive(Serialize)]
    struct ExportParentScale {
        scale_type: String,
        root: u8,
        pcs: Vec<u8>,
        coverage_ratio: (u8, u8),
    }

    #[derive(Serialize)]
    struct ExportMode {
        rotation: u8,
        steps: [u8; 4],
        pcs_from_c: [u8; 4],
        spelled_from_c: Vec<String>,
        opening_interval: u8,
    }

    let cluster_info: Vec<(StepVocabularyCluster, &str, &str)> = vec![
        (
            StepVocabularyCluster::NoSemitoneNoTritone,
            "no_semitone_no_tritone",
            "Steps from {2,3,4,5} — no semitone or tritone step",
        ),
        (
            StepVocabularyCluster::ContainsSemitone,
            "contains_semitone",
            "Step vocabulary includes semitone (1) but not tritone step (6)",
        ),
        (
            StepVocabularyCluster::EvenStepsOnly,
            "even_steps_only",
            "Step vocabulary ⊆ {2,4} — all steps are even",
        ),
        (
            StepVocabularyCluster::ContainsTritoneStep,
            "contains_tritone_step",
            "Step vocabulary includes tritone step (6)",
        ),
    ];

    let all = all_modes();
    let total_modes: u32 = all.iter().map(|om| om.distinct_count() as u32).sum();

    let mut clusters = Vec::new();
    for (cluster, id, desc) in &cluster_info {
        let in_cluster: Vec<_> = all
            .iter()
            .filter(|om| om.step_cluster() == *cluster)
            .collect();
        if in_cluster.is_empty() {
            continue;
        }

        let mut orbits = Vec::new();
        for om in &in_cluster {
            let repr_pcs = om.modes()[0].pcs_from_c();
            let scales = parent_scales(&repr_pcs)
                .map_err(|e| CliError::Oth(format!("parent-scale analysis failed: {e}")))?;

            let export_scales: Vec<ExportParentScale> = scales
                .iter()
                .map(|ps| ExportParentScale {
                    scale_type: format!("{}", ps.scale_type()),
                    root: ps.root(),
                    pcs: ps.pcs().to_vec(),
                    coverage_ratio: ps.coverage_ratio(),
                })
                .collect();

            let export_modes: Vec<ExportMode> = om
                .modes()
                .iter()
                .map(|m| ExportMode {
                    rotation: m.rotation(),
                    steps: m.steps(),
                    pcs_from_c: m.pcs_from_c(),
                    spelled_from_c: m
                        .pcs_from_c()
                        .iter()
                        .map(|&pc| pc_to_note_name(pc).to_string())
                        .collect(),
                    opening_interval: m.opening_interval(),
                })
                .collect();

            orbits.push(ExportOrbit {
                quintal_label: format!("{:?}", om.orbit()),
                forte: om.forte_number().unwrap_or_default(),
                prime_form: PitchClassSet::new(&repr_pcs).prime_form(),
                representative_pcs: repr_pcs,
                step_size_multiset: om.step_size_multiset(),
                step_cluster: id.to_string(),
                parent_scales: export_scales,
                modes: export_modes,
            });
        }

        clusters.push(ExportCluster {
            id: id.to_string(),
            label: format!("{}", cluster),
            description: desc.to_string(),
            provisional_note:
                "Grouping by step vocabulary only — not a proven theoretical category.".to_string(),
            orbits,
        });
    }

    let root = ExportRoot {
        meta: ExportMeta {
            total_modes,
            total_orbits: 14,
            generated_by: "mt-cli oth export".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
        clusters,
    };

    serde_json::to_string_pretty(&root).map_err(|e| CliError::Oth(format!("JSON error: {}", e)))
}

/// Render verifier outcomes, allowing only the exact known collision payloads.
///
/// # Errors
///
/// Returns `CliError::Verification` for every unrecognized collision or any
/// other uniqueness or fiber-mode verifier failure.
fn render_verification_results(
    uniqueness: Result<(), ModeError>,
    fiber: Result<(), ModeError>,
) -> Result<String, CliError> {
    let mut output = String::new();
    match uniqueness {
        Ok(()) => output.push_str("  multiset uniqueness: PASS\n"),
        Err(ModeError::MultisetCollision { a, b, multiset }) if known_collision(a, b, multiset) => {
            output.push_str(&format!(
                "  multiset uniqueness: KNOWN INFORMATIONAL COLLISION — {} / {}; {:?}. Uniqueness did not pass.\n",
                a, b, multiset
            ));
        }
        Err(error) => return Err(CliError::Verification(error)),
    }
    match fiber {
        Ok(()) => output.push_str("  fiber-mode connection: PASS\n"),
        Err(error) => return Err(CliError::Verification(error)),
    }
    Ok(output)
}

fn known_collision(a: Orbit, b: Orbit, multiset: [u8; 4]) -> bool {
    let pair_matches = |left, right| (a == left && b == right) || (a == right && b == left);
    (pair_matches(Orbit::Q777, Orbit::Q877) && multiset == [2, 2, 3, 5])
        || (pair_matches(Orbit::Q787, Orbit::Q786) && multiset == [2, 3, 3, 4])
        || (pair_matches(Orbit::Q686, Orbit::Q688) && multiset == [2, 2, 4, 4])
        || (pair_matches(Orbit::Q878, Orbit::Q876) && multiset == [1, 3, 3, 5])
}

/// Run the public OTH verification checks and render their real outcomes.
///
/// # Errors
///
/// Returns [`CliError::Verification`] for every unrecognized collision or
/// other verifier failure. The documented known collision is informational;
/// it does not mean uniqueness passed.
fn run_oth_verify() -> Result<String, CliError> {
    render_verification_results(verify_multiset_uniqueness(), verify_fiber_mode_connection())
}

// ─── geodesic-distribution ──────────────────────────────────────────────────

/// Default source chord: C–G–D–A (pcs `[0, 2, 7, 9]`), per the spec.
const DEFAULT_SOURCE_PCS: [u8; 4] = [0, 2, 7, 9];

/// Comma-split a string and parse each token through `parse_token`. Returns
/// an error if the count is not 4 or any token fails.
fn parse_four<F>(input: &str, parse_token: F, label: &str) -> Result<[u8; 4], CliError>
where
    F: Fn(&str) -> Option<u8>,
{
    let tokens: Vec<&str> = input.split(',').map(str::trim).collect();
    if tokens.len() != 4 {
        return Err(CliError::Oth(format!(
            "expected 4 comma-separated {label}s, got {}: {:?}",
            tokens.len(),
            tokens
        )));
    }
    let mut out = [0u8; 4];
    for (i, tok) in tokens.iter().enumerate() {
        out[i] =
            parse_token(tok).ok_or_else(|| CliError::Oth(format!("invalid {label} {:?}", tok)))?;
    }
    Ok(out)
}

/// Resolve `--from` / `--from-pcs` / default into a `PcChord`.
fn resolve_source_chord(
    from: Option<String>,
    from_pcs: Option<String>,
) -> Result<PcChord, CliError> {
    let pcs: [u8; 4] = match (from, from_pcs) {
        (Some(notes), None) => parse_four(&notes, note_name_to_pc, "note name")?,
        (None, Some(pcs)) => parse_four(
            &pcs,
            |t| t.parse::<u8>().ok().filter(|n| *n <= 11),
            "pitch class",
        )?,
        (None, None) => DEFAULT_SOURCE_PCS,
        (Some(_), Some(_)) => {
            // Unreachable in practice: clap's `conflicts_with` rejects this
            // combination at parse time. Branch retained for match
            // exhaustiveness; exempt from the coverage gate.
            return Err(CliError::Oth(
                "--from and --from-pcs are mutually exclusive".into(),
            ));
        }
    };
    PcChord::from_unsorted(&pcs)
        .map_err(|e| CliError::Oth(format!("invalid source chord {:?}: {e:?}", pcs)))
}

/// Markdown formatter — extends the §6 paper table with one extra column for
/// the max-σ chord identity at each distance.
fn format_distribution_md(dist: &GeodesicDistribution) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Geodesic distribution from {} ({:?})\n",
        render_chord_dashed(&dist.source),
        dist.source_orbit
    ));
    out.push_str(&format!(
        "eccentricity = {}, reachable_chords = {}\n\n",
        dist.eccentricity, dist.reachable_chords
    ));
    out.push_str("| Distance | Chords at d | Avg geodesics | Max geodesics | Max-σ chord(s) |\n");
    out.push_str("| -------- | :---------: | :-----------: | :-----------: | -------------- |\n");
    for bucket in &dist.buckets {
        let max_chords = bucket
            .max_chords
            .iter()
            .map(|(c, o)| format!("{} ({:?})", render_chord_dashed(c), o))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "| {} | {} | {:.1} | {} | {} |\n",
            bucket.distance,
            bucket.chords_at_d,
            bucket.avg_geodesics,
            bucket.max_geodesics,
            max_chords,
        ));
    }
    out
}

fn run_oth_geodesic_distribution(
    from: Option<String>,
    from_pcs: Option<String>,
    format: GeodesicFormat,
) -> Result<String, CliError> {
    let source = resolve_source_chord(from, from_pcs)?;
    let space = BaseSpace::new();
    let dist = geodesic_distribution(&space, &source)
        .ok_or_else(|| CliError::Oth("source chord is not in the base space".into()))?;
    match format {
        GeodesicFormat::Md => Ok(format_distribution_md(&dist)),
        GeodesicFormat::Json => serde_json::to_string_pretty(&dist)
            .map(|mut s| {
                s.push('\n');
                s
            })
            .map_err(|e| CliError::Oth(format!("json serialization failed: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_accepts_a_symbol_or_an_exact_midi_voicing() {
        let read = |args: &[&str]| run(Cli::try_parse_from(args).unwrap());
        let expected = "OTH: C⟨5⟩/A\nASCII: C<5>/A\nIntervals: <7,7,7>\nJazz: D7sus4/A\nBass as root: Am7(add11,no5)\nStack root: C6/9(no3)/A\n";
        assert_eq!(read(&["mt", "oth", "name", "C<5>/A"]).unwrap(), expected);
        assert_eq!(
            read(&["mt", "oth", "name", "--midi", "57,62,72,79"]).unwrap(),
            expected
        );
        assert!(read(&["mt", "oth", "name", "--midi", "48,50,55,57"]).is_err());
        assert!(read(&["mt", "oth", "name", "--midi", "48,55,62,128"]).is_err());
        assert!(Cli::try_parse_from(["mt", "oth", "name"]).is_err());
        assert!(Cli::try_parse_from(["mt", "oth", "name", "C<5>/E"]).is_err());
        assert!(
            Cli::try_parse_from(["mt", "oth", "name", "C<5>", "--midi", "48,55,62,69"]).is_err()
        );
    }

    // ─── pc_to_note_name ────────────────────────────────────────────────

    #[test]
    fn test_pc_to_note_name_naturals() {
        assert_eq!(pc_to_note_name(0), "C");
        assert_eq!(pc_to_note_name(2), "D");
        assert_eq!(pc_to_note_name(4), "E");
        assert_eq!(pc_to_note_name(5), "F");
        assert_eq!(pc_to_note_name(7), "G");
        assert_eq!(pc_to_note_name(9), "A");
        assert_eq!(pc_to_note_name(11), "B");
    }

    #[test]
    fn test_pc_to_note_name_sharps() {
        assert_eq!(pc_to_note_name(1), "C#");
        assert_eq!(pc_to_note_name(3), "D#");
        assert_eq!(pc_to_note_name(6), "F#");
        assert_eq!(pc_to_note_name(8), "G#");
        assert_eq!(pc_to_note_name(10), "A#");
    }

    #[test]
    fn test_pc_to_note_name_wraps_mod_12() {
        assert_eq!(pc_to_note_name(12), "C");
        assert_eq!(pc_to_note_name(14), "D");
    }

    // ─── parse_orbit ────────────────────────────────────────────────────

    #[test]
    fn test_parse_orbit_q777() {
        let orbit = parse_orbit("Q777").unwrap();
        assert_eq!(orbit, Orbit::Q777);
    }

    #[test]
    fn test_parse_orbit_q686() {
        let orbit = parse_orbit("Q686").unwrap();
        assert_eq!(orbit, Orbit::Q686);
    }

    #[test]
    fn test_parse_orbit_unknown() {
        assert!(matches!(
            parse_orbit("Q999"),
            Err(CliError::InvalidOrbit { input, .. }) if input == "Q999"
        ));
    }

    #[test]
    fn orbit_parser_accepts_exact_names_case_and_outer_whitespace() {
        let names = [
            "Q777", "Q767", "Q787", "Q676", "Q686", "Q878", "Q868", "Q776", "Q877", "Q867", "Q876",
            "Q788", "Q786", "Q688",
        ];
        for name in names {
            let orbit = parse_orbit(name).unwrap();
            assert_eq!(parse_orbit(&name.to_ascii_lowercase()).unwrap(), orbit);
            assert_eq!(parse_orbit(&format!("  {name}\t")).unwrap(), orbit);
        }
    }

    #[test]
    fn orbit_parser_rejects_substrings_display_forms_and_empty_input() {
        for input in ["", "Q", "Q777suffix", "prefixQ777", "Q(7,7,7)", "Q999"] {
            assert!(
                matches!(
                    parse_orbit(input),
                    Err(CliError::InvalidOrbit { input: ref actual, .. }) if actual == input
                ),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn invalid_orbit_retains_input_reason_without_fabricated_source() {
        let error = parse_orbit("Q777suffix").unwrap_err();
        assert!(matches!(&error, CliError::InvalidOrbit { input, reason }
            if input == "Q777suffix" && !reason.is_empty()));
        assert!(Error::source(&error).is_none());
    }

    // ─── run_oth_verify ─────────────────────────────────────────────────

    #[test]
    fn test_run_oth_verify_contains_expected_output() {
        let output = run_oth_verify().unwrap();
        assert!(output.contains("fiber-mode connection: PASS"));
        assert!(output.contains("multiset uniqueness: KNOWN INFORMATIONAL COLLISION"));
        assert!(output.contains("Uniqueness did not pass."));
    }

    // ─── run_oth_orbits ─────────────────────────────────────────────────

    #[test]
    fn test_run_oth_orbits_lists_14() {
        let output = run_oth_orbits().unwrap();
        assert!(output.contains("14 orbits"));
        // Should mention at least the Summit orbit
        assert!(output.contains("Q(7,7,7)"));
    }

    // ─── run_oth_modes ──────────────────────────────────────────────────

    #[test]
    fn test_run_oth_modes_all() {
        let output = run_oth_modes(None, None).unwrap();
        assert!(output.contains("52 distinct modes"));
        assert!(output.contains("No Semitone, No Tritone"));
    }

    #[test]
    fn test_run_oth_modes_by_orbit() {
        let output = run_oth_modes(Some("Q777".into()), None).unwrap();
        assert!(output.contains("4 distinct modes"));
        assert!(output.contains("M1"));
        assert!(output.contains("M4"));
    }

    #[test]
    fn test_run_oth_modes_by_opening_interval() {
        let output = run_oth_modes(None, Some(1)).unwrap();
        assert!(output.contains("opening interval 1"));
        let expected = [
            ("Q(7,6,7)", 1, [1, 6, 1, 4]),
            ("Q(7,6,7)", 3, [1, 4, 1, 6]),
            ("Q(6,7,6)", 1, [1, 5, 1, 5]),
            ("Q(8,7,8)", 4, [1, 3, 5, 3]),
            ("Q(7,7,6)", 3, [1, 4, 2, 5]),
            ("Q(8,6,7)", 3, [1, 3, 2, 6]),
            ("Q(8,7,6)", 3, [1, 3, 3, 5]),
            ("Q(7,8,8)", 4, [1, 3, 4, 4]),
        ];
        let rows: Vec<_> = output.lines().skip(2).collect();
        assert_eq!(rows.len(), expected.len());
        for (line, (orbit, rotation, steps)) in rows.iter().zip(expected) {
            let prefix = format!("  {orbit}");
            let steps = format!(" M{rotation}  {steps:?}  ");
            assert!(
                line.starts_with(&prefix) && line.contains(&steps),
                "expected orbit prefix {prefix:?} and row values {steps:?}, got {line:?}"
            );
        }
    }

    #[test]
    fn test_run_oth_modes_unknown_orbit() {
        let result = run_oth_modes(Some("Q999".into()), None);
        assert!(matches!(result, Err(CliError::InvalidOrbit { .. })));
    }

    #[test]
    fn provided_orbit_is_validated_before_opening_selection() {
        for invalid in ["prefixQ777", "Q777suffix", ""] {
            assert!(matches!(
                run_oth_modes(Some(invalid.to_owned()), Some(1)),
                Err(CliError::InvalidOrbit { .. })
            ));
        }
        let opening = run_oth_modes(None, Some(1)).unwrap();
        for valid in ["Q777", "q777", "  Q777  "] {
            assert_eq!(
                run_oth_modes(Some(valid.to_owned()), Some(1)).unwrap(),
                opening
            );
        }
    }

    #[test]
    fn only_exact_known_verification_collisions_are_informational() {
        let pairs = [
            (Orbit::Q777, Orbit::Q877, [2, 2, 3, 5]),
            (Orbit::Q787, Orbit::Q786, [2, 3, 3, 4]),
            (Orbit::Q686, Orbit::Q688, [2, 2, 4, 4]),
            (Orbit::Q878, Orbit::Q876, [1, 3, 3, 5]),
        ];
        for (a, b, multiset) in pairs {
            for (left, right) in [(a, b), (b, a)] {
                let output = render_verification_results(
                    Err(ModeError::MultisetCollision {
                        a: left,
                        b: right,
                        multiset,
                    }),
                    Ok(()),
                )
                .unwrap();
                assert!(output.contains("KNOWN INFORMATIONAL COLLISION"));
                assert!(output.contains("Uniqueness did not pass."));
            }
        }
    }

    #[test]
    fn unexpected_verification_errors_remain_typed_failures() {
        let collisions = [
            (Orbit::Q777, Orbit::Q787, [2, 2, 3, 5]),
            (Orbit::Q777, Orbit::Q877, [2, 3, 3, 5]),
            (Orbit::Q777, Orbit::Q877, [2, 3, 2, 5]),
            (Orbit::Q777, Orbit::Q777, [2, 2, 3, 5]),
        ];
        for (a, b, multiset) in collisions {
            let error = render_verification_results(
                Err(ModeError::MultisetCollision { a, b, multiset }),
                Ok(()),
            )
            .unwrap_err();
            assert!(matches!(
                error,
                CliError::Verification(ModeError::MultisetCollision {
                    a: actual_a,
                    b: actual_b,
                    multiset: actual_multiset,
                }) if actual_a == a && actual_b == b && actual_multiset == multiset
            ));
        }

        for error in [
            ModeError::InvalidRotation(4),
            ModeError::InvalidStepSum {
                orbit: Orbit::Q777,
                steps: [2, 5, 2, 4],
                sum: 13,
            },
            ModeError::FiberModeMismatch {
                orbit: Orbit::Q777,
                rotation: 0,
                expected: [2, 5, 2, 3],
                actual: [3, 5, 2, 2],
            },
        ] {
            let error = render_verification_results(Ok(()), Err(error)).unwrap_err();
            assert!(matches!(error, CliError::Verification(_)));
            assert!(Error::source(&error).is_some());
        }
    }

    // ─── run_oth_parent_scales ──────────────────────────────────────────

    #[test]
    fn test_run_oth_parent_scales_all() {
        let output = run_oth_parent_scales(None).unwrap();
        assert!(output.contains("14 orbits"));
    }

    #[test]
    fn test_run_oth_parent_scales_by_orbit() {
        let output = run_oth_parent_scales(Some("Q777".into())).unwrap();
        assert!(output.contains("Parent scales for"));
        assert!(output.contains("PentatonicMajor"));
    }

    #[test]
    fn metadata_cli_parent_results_keep_checked_counts_and_context() {
        let q777 = run_oth_parent_scales(Some("Q777".into())).unwrap();
        assert!(q777.starts_with("Parent scales for Q(7,7,7)"));
        assert_eq!(
            q777.lines().filter(|line| line.starts_with("  ")).count(),
            13
        );
        let q686 = run_oth_parent_scales(Some("Q686".into())).unwrap();
        assert!(q686.starts_with("Parent scales for Q(6,8,6)"));
        assert_eq!(
            q686.lines().filter(|line| line.starts_with("  ")).count(),
            16
        );

        let all = run_oth_parent_scales(None).unwrap();
        let counts: Vec<usize> = all
            .lines()
            .filter_map(|line| {
                line.split_once(" — ")
                    .and_then(|(_, rest)| rest.split_once(" parent scales"))
                    .and_then(|(count, _)| count.parse().ok())
            })
            .collect();
        assert_eq!(counts, [13, 2, 16, 8, 16, 10, 9, 4, 8, 11, 9, 3, 14, 9]);
    }

    // ─── run_oth_export ─────────────────────────────────────────────────

    #[test]
    fn test_run_oth_export_produces_valid_json() {
        let output = run_oth_export().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["meta"]["total_orbits"], 14);
        assert_eq!(parsed["meta"]["total_modes"], 52);
        // Count orbits across all clusters
        let orbits: usize = parsed["clusters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["orbits"].as_array().unwrap().len())
            .sum();
        assert_eq!(orbits, 14);
    }

    #[test]
    fn test_run_oth_export_modes_sum_to_12() {
        let output = run_oth_export().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        for cluster in parsed["clusters"].as_array().unwrap() {
            for orbit in cluster["orbits"].as_array().unwrap() {
                for mode in orbit["modes"].as_array().unwrap() {
                    let sum: u64 = mode["steps"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|s| s.as_u64().unwrap())
                        .sum();
                    assert_eq!(sum, 12, "steps {:?} don't sum to 12", mode["steps"]);
                }
            }
        }
    }

    #[test]
    fn export_separates_representative_pitch_classes_from_prime_form() {
        let expected = [
            ("Q777", [0, 2, 7, 9], [0, 2, 5, 7]),
            ("Q767", [0, 1, 7, 8], [0, 1, 5, 6]),
            ("Q787", [0, 3, 7, 10], [0, 3, 5, 8]),
            ("Q676", [0, 1, 6, 7], [0, 1, 6, 7]),
            ("Q686", [0, 2, 6, 8], [0, 2, 6, 8]),
            ("Q878", [0, 3, 8, 11], [0, 3, 4, 7]),
            ("Q868", [0, 2, 8, 10], [0, 2, 4, 6]),
            ("Q776", [0, 2, 7, 8], [0, 1, 5, 7]),
            ("Q877", [0, 3, 8, 10], [0, 2, 4, 7]),
            ("Q867", [0, 2, 8, 9], [0, 1, 4, 6]),
            ("Q876", [0, 3, 8, 9], [0, 1, 4, 7]),
            ("Q788", [0, 3, 7, 11], [0, 1, 4, 8]),
            ("Q786", [0, 3, 7, 9], [0, 2, 5, 8]),
            ("Q688", [0, 2, 6, 10], [0, 2, 4, 8]),
        ];
        let output = run_oth_export().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        let orbits: Vec<_> = parsed["clusters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|cluster| cluster["orbits"].as_array().unwrap())
            .collect();
        assert_eq!(orbits.len(), expected.len());
        for (label, representative, prime) in expected {
            let orbit = orbits
                .iter()
                .find(|orbit| orbit["quintal_label"] == label)
                .unwrap();
            assert_eq!(
                orbit["representative_pcs"],
                serde_json::json!(representative.to_vec())
            );
            assert_eq!(orbit["prime_form"], serde_json::json!(prime.to_vec()));
        }
    }

    // ─── run (dispatch) ─────────────────────────────────────────────────

    #[test]
    fn test_run_oth_dispatch_verify() {
        let cli = Cli::parse_from(["mt", "oth", "verify"]);
        let output = run(cli).unwrap();
        assert!(output.contains("fiber-mode connection: PASS"));
    }

    #[test]
    fn test_run_oth_dispatch_orbits() {
        let cli = Cli::parse_from(["mt", "oth", "orbits"]);
        let output = run(cli).unwrap();
        assert!(output.contains("14 orbits"));
    }

    // ─── CliError display ───────────────────────────────────────────────

    #[test]
    fn test_cli_error_display() {
        let err = CliError::Oth("test error".into());
        assert_eq!(format!("{}", err), "test error");
    }

    // ─── note_name_to_pc ────────────────────────────────────────────────

    #[test]
    fn test_note_name_to_pc_ascii_naturals() {
        assert_eq!(note_name_to_pc("C"), Some(0));
        assert_eq!(note_name_to_pc("D"), Some(2));
        assert_eq!(note_name_to_pc("E"), Some(4));
        assert_eq!(note_name_to_pc("F"), Some(5));
        assert_eq!(note_name_to_pc("G"), Some(7));
        assert_eq!(note_name_to_pc("A"), Some(9));
        assert_eq!(note_name_to_pc("B"), Some(11));
    }

    #[test]
    fn test_note_name_to_pc_ascii_accidentals() {
        assert_eq!(note_name_to_pc("C#"), Some(1));
        assert_eq!(note_name_to_pc("D#"), Some(3));
        assert_eq!(note_name_to_pc("F#"), Some(6));
        assert_eq!(note_name_to_pc("Db"), Some(1));
        assert_eq!(note_name_to_pc("Eb"), Some(3));
        assert_eq!(note_name_to_pc("Bb"), Some(10));
        assert_eq!(note_name_to_pc("Ab"), Some(8));
    }

    #[test]
    fn test_note_name_to_pc_unicode_accidentals() {
        assert_eq!(note_name_to_pc("C♯"), Some(1));
        assert_eq!(note_name_to_pc("F♯"), Some(6));
        assert_eq!(note_name_to_pc("B♭"), Some(10));
        assert_eq!(note_name_to_pc("E♭"), Some(3));
    }

    #[test]
    fn test_note_name_to_pc_whitespace_tolerant() {
        assert_eq!(note_name_to_pc(" C "), Some(0));
        assert_eq!(note_name_to_pc("  Bb"), Some(10));
        assert_eq!(note_name_to_pc("F#  "), Some(6));
    }

    #[test]
    fn test_note_name_to_pc_wraparound_edges() {
        // Cb = B-natural (= 11) via rem_euclid wraparound
        assert_eq!(note_name_to_pc("Cb"), Some(11));
        // B# = C-natural (= 0)
        assert_eq!(note_name_to_pc("B#"), Some(0));
    }

    #[test]
    fn test_note_name_to_pc_rejects() {
        assert_eq!(note_name_to_pc(""), None);
        assert_eq!(note_name_to_pc("c"), None);
        assert_eq!(note_name_to_pc("h"), None);
        assert_eq!(note_name_to_pc("H"), None);
        assert_eq!(note_name_to_pc("C##"), None);
        assert_eq!(note_name_to_pc("Cbb"), None);
        assert_eq!(note_name_to_pc("C#x"), None);
        assert_eq!(note_name_to_pc("CC"), None);
    }

    #[test]
    fn note_name_to_pc_preserves_exact_cli_vocabulary() {
        for (letter, natural) in [
            ('C', 0i16),
            ('D', 2),
            ('E', 4),
            ('F', 5),
            ('G', 7),
            ('A', 9),
            ('B', 11),
        ] {
            for (accidental, offset) in [("", 0), ("#", 1), ("♯", 1), ("b", -1), ("♭", -1)] {
                let token = format!(" {letter}{accidental} ");
                assert_eq!(
                    note_name_to_pc(&token),
                    Some((natural + offset).rem_euclid(12) as u8)
                );
            }
        }
        for token in ["", "c", "c#", "H", "C##", "Cbb", "C#x", "CC", "C♯♯", "C x"] {
            assert_eq!(note_name_to_pc(token), None, "{token}");
        }
    }

    // ─── geodesic-distribution handler ──────────────────────────────────

    /// Smoke test: default source produces a header that names C-G-D-A.
    #[test]
    fn test_run_oth_geodesic_distribution_default_source() {
        let cli = Cli::parse_from(["mt", "oth", "geodesic-distribution"]);
        let output = run(cli).unwrap();
        let first = output.lines().find(|l| !l.is_empty()).unwrap();
        assert!(
            first.starts_with("Geodesic distribution from C–G–D–A"),
            "first line: {first}"
        );
    }

    /// `--from "C,G,D,A"` produces the same MD output as the default.
    #[test]
    fn test_run_oth_geodesic_distribution_from_notes_matches_default() {
        let default_cli = Cli::parse_from(["mt", "oth", "geodesic-distribution"]);
        let default_out = run(default_cli).unwrap();
        let from_cli = Cli::parse_from(["mt", "oth", "geodesic-distribution", "--from", "C,G,D,A"]);
        let from_out = run(from_cli).unwrap();
        assert_eq!(default_out, from_out);
    }

    /// `--from-pcs "0,2,7,9"` produces the same MD output as the default.
    #[test]
    fn test_run_oth_geodesic_distribution_from_pcs_matches_default() {
        let default_cli = Cli::parse_from(["mt", "oth", "geodesic-distribution"]);
        let default_out = run(default_cli).unwrap();
        let pcs_cli = Cli::parse_from([
            "mt",
            "oth",
            "geodesic-distribution",
            "--from-pcs",
            "0,2,7,9",
        ]);
        let pcs_out = run(pcs_cli).unwrap();
        assert_eq!(default_out, pcs_out);
    }

    /// Transposition isometry via the CLI surface: `--from "Db,Ab,Eb,Bb"`
    /// (T₁ of C-G-D-A) produces buckets matching the default's by
    /// (distance, chords_at_d, max_geodesics) triples. Exercises the
    /// flat-accidental parse path *and* the §6.4 isometry guarantee.
    #[test]
    fn test_run_oth_geodesic_distribution_transposition_isometry() {
        // Use JSON so we can parse, then compare structurally rather than
        // string-matching translated chord names.
        let default_cli =
            Cli::parse_from(["mt", "oth", "geodesic-distribution", "--format", "json"]);
        let transposed_cli = Cli::parse_from([
            "mt",
            "oth",
            "geodesic-distribution",
            "--from",
            "Db,Ab,Eb,Bb",
            "--format",
            "json",
        ]);
        let default_dist: GeodesicDistribution =
            serde_json::from_str(&run(default_cli).unwrap()).unwrap();
        let transposed_dist: GeodesicDistribution =
            serde_json::from_str(&run(transposed_cli).unwrap()).unwrap();
        let default_triples: Vec<_> = default_dist
            .buckets
            .iter()
            .map(|b| (b.distance, b.chords_at_d, b.max_geodesics))
            .collect();
        let transposed_triples: Vec<_> = transposed_dist
            .buckets
            .iter()
            .map(|b| (b.distance, b.chords_at_d, b.max_geodesics))
            .collect();
        assert_eq!(default_triples, transposed_triples);
    }

    /// 3-token `--from` is a parse error mentioning "expected 4".
    #[test]
    fn test_run_oth_geodesic_distribution_three_tokens_error() {
        let cli = Cli::parse_from(["mt", "oth", "geodesic-distribution", "--from", "C,G,D"]);
        let err = run(cli).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("expected 4"), "msg: {msg}");
    }

    /// Invalid note token returns a `CliError::Oth` mentioning the failure.
    #[test]
    fn test_run_oth_geodesic_distribution_invalid_note_error() {
        let cli = Cli::parse_from(["mt", "oth", "geodesic-distribution", "--from", "X,Y,Z,W"]);
        let err = run(cli).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("invalid note name"), "msg: {msg}");
    }

    /// Out-of-space source returns the documented Oth error message.
    #[test]
    fn test_run_oth_geodesic_distribution_out_of_space_source_error() {
        let cli = Cli::parse_from([
            "mt",
            "oth",
            "geodesic-distribution",
            "--from-pcs",
            "0,1,2,3",
        ]);
        let err = run(cli).unwrap_err();
        let msg = format!("{err}");
        assert_eq!(msg, "source chord is not in the base space");
    }

    /// Invalid pitch-class token via `--from-pcs` returns a `CliError::Oth`
    /// mentioning "invalid pitch class". Covers the `parse_four` error path
    /// from the pcs branch of `resolve_source_chord`.
    #[test]
    fn test_run_oth_geodesic_distribution_invalid_pc_error() {
        // 15 is out of the 0..=11 pitch-class range.
        let cli = Cli::parse_from([
            "mt",
            "oth",
            "geodesic-distribution",
            "--from-pcs",
            "0,2,15,7",
        ]);
        let err = run(cli).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("invalid pitch class"), "msg: {msg}");
    }

    /// JSON output round-trips through `GeodesicDistribution` via serde.
    #[test]
    fn test_run_oth_geodesic_distribution_json_roundtrips() {
        let cli = Cli::parse_from(["mt", "oth", "geodesic-distribution", "--format", "json"]);
        let output = run(cli).unwrap();
        let parsed: GeodesicDistribution = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed.reachable_chords, 227);
        assert_eq!(parsed.eccentricity, 7);
        assert_eq!(parsed.per_chord.len(), 227);
    }
}
