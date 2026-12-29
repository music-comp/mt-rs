//! OTH mode analysis: step sequences, cyclic rotations, modal families,
//! parent-scale identification, and fiber-mode verification for all 14 orbits.

use std::error;
use std::fmt;

use super::{chord_scale, t1, Orbit, PcChord, QuintalError, VoicedChord};
use crate::scale::ScaleType;
use crate::set_class::PitchClassSet;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An error arising from OTH mode computation or verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeError {
    /// A mode rotation must be one of the orbit's four step positions.
    InvalidRotation(u8),
    /// The fiber-mode connection failed for a specific orbit and rotation.
    FiberModeMismatch {
        orbit: Orbit,
        rotation: u8,
        expected: [u8; 4],
        actual: [u8; 4],
    },
    /// Two distinct orbits share the same step-size multiset.
    MultisetCollision {
        a: Orbit,
        b: Orbit,
        multiset: [u8; 4],
    },
    /// Step sequence does not sum to 12.
    InvalidStepSum {
        orbit: Orbit,
        steps: [u8; 4],
        sum: u8,
    },
}

impl fmt::Display for ModeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ModeError::InvalidRotation(rotation) => {
                write!(f, "invalid OTH mode rotation {rotation} (expected 0..=3)")
            }
            ModeError::FiberModeMismatch {
                orbit,
                rotation,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "fiber-mode mismatch for {} rotation {}: expected {:?}, got {:?}",
                    orbit, rotation, expected, actual
                )
            }
            ModeError::MultisetCollision { a, b, multiset } => {
                write!(
                    f,
                    "multiset collision between {} and {}: {:?}",
                    a, b, multiset
                )
            }
            ModeError::InvalidStepSum { orbit, steps, sum } => {
                write!(
                    f,
                    "step sequence {:?} for {} sums to {} (expected 12)",
                    steps, orbit, sum
                )
            }
        }
    }
}

impl error::Error for ModeError {}

// ─── StepVocabularyCluster ───────────────────────────────────────────────

/// Provisional step-vocabulary cluster for an orbit.
///
/// IMPORTANT: These clusters are descriptive groupings based on which step sizes
/// appear in the orbit's step-size multiset. They are NOT proven theoretical
/// categories. The only established scalar relationship is:
///   - Summit \[7,7,7\] → pentatonic major
///
/// All other cluster assignments are observations awaiting formal justification.
/// The classification rules are purely mechanical (based on step-size membership)
/// and do not account for harmonic connections between orbits in B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum StepVocabularyCluster {
    /// Steps from {2, 3, 4, 5}, no semitone (1) or tritone step (6).
    NoSemitoneNoTritone,
    /// Step vocabulary includes 1 (semitone) but not 6 (tritone step).
    ContainsSemitone,
    /// Step vocabulary ⊆ {2, 4} — all steps are even, no semitones.
    EvenStepsOnly,
    /// Step vocabulary includes 6 (tritone step).
    ContainsTritoneStep,
}

impl fmt::Display for StepVocabularyCluster {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StepVocabularyCluster::NoSemitoneNoTritone => write!(f, "No Semitone, No Tritone"),
            StepVocabularyCluster::ContainsSemitone => write!(f, "Contains Semitone"),
            StepVocabularyCluster::EvenStepsOnly => write!(f, "Even Steps Only"),
            StepVocabularyCluster::ContainsTritoneStep => write!(f, "Contains Tritone Step"),
        }
    }
}

// ─── OthMode ────────────────────────────────────────────────────────────

/// A mode of an OTH orbit: a cyclic rotation of the chord-scale step sequence.
///
/// `rotation` is 0-3, indicating which PC of the representative chord-scale
/// is treated as the starting note. The opening interval is derived from
/// `steps[0]` and is not independently settable. `pcs_from_c` is the cumulative
/// pitch-class projection of those steps, normalized to C; it is not stack order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct OthMode {
    orbit: Orbit,
    rotation: u8,
    steps: [u8; 4],
    pcs_from_c: [u8; 4],
}

impl OthMode {
    /// Creates an OTH mode by deriving its step and normalized-C pitch-class arrays.
    ///
    /// # Examples
    ///
    /// ```
    /// # use music_comp_mt::quintal::{Orbit, OthMode};
    /// let mode = OthMode::new(Orbit::Q777, 0)?;
    /// assert_eq!(mode.steps(), [2, 5, 2, 3]);
    /// # Ok::<(), music_comp_mt::quintal::ModeError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ModeError::InvalidRotation`] when `rotation` is outside `0..=3`.
    ///
    pub fn new(orbit: Orbit, rotation: u8) -> Result<Self, ModeError> {
        if rotation > 3 {
            return Err(ModeError::InvalidRotation(rotation));
        }
        let steps = rotate_steps(&orbit_step_sequence(&orbit), rotation as usize);
        // Orbit recipes have four positive gaps totaling 12. Their partial
        // sums are below 12, so the inverse returns the same four starts
        // without wrapping, and each result fits in u8.
        let pcs_from_c =
            music_comp_discrete_maths::cyclic::points_from_gaps(12, 0, &steps.map(u32::from))
                .expect("validated orbit steps form one positive octave")
                .map(|pc| u8::try_from(pc).expect("pitch classes below 12 fit in u8"));
        Ok(Self {
            orbit,
            rotation,
            steps,
            pcs_from_c,
        })
    }

    pub fn orbit(&self) -> Orbit {
        self.orbit
    }

    pub fn rotation(&self) -> u8 {
        self.rotation
    }

    pub fn steps(&self) -> [u8; 4] {
        self.steps
    }

    /// Returns the cumulative pitch-class projection normalized to C.
    pub fn pcs_from_c(&self) -> [u8; 4] {
        self.pcs_from_c
    }

    /// Opening interval (first step) — derived, not stored.
    pub fn opening_interval(&self) -> u8 {
        self.steps[0]
    }
}

impl fmt::Display for OthMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} M{} {:?}", self.orbit, self.rotation + 1, self.steps)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for OthMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            orbit: Orbit,
            rotation: u8,
            steps: [u8; 4],
            pcs_from_c: [u8; 4],
        }

        let wire = Wire::deserialize(deserializer)?;
        let mode = Self::new(wire.orbit, wire.rotation).map_err(serde::de::Error::custom)?;
        if mode.steps != wire.steps || mode.pcs_from_c != wire.pcs_from_c {
            return Err(serde::de::Error::custom(
                "OTH mode steps and normalized-C pitch classes must match its orbit and rotation",
            ));
        }
        Ok(mode)
    }
}

// ─── Core computation functions ─────────────────────────────────────────

/// Build the representative `PcChord` for an orbit by stacking its interval
/// structure forward from pitch class 0.
/// Compute the chord-scale step sequence for any PcChord (4 PCs in ascending order).
pub fn pc_chord_step_sequence(chord: &PcChord) -> [u8; 4] {
    chord.cyclic_steps()
}

/// Compute the chord-scale step sequence for an orbit from its representative PcChord.
/// Works entirely in pitch-class space — no VoicedChord needed.
pub fn orbit_step_sequence(orbit: &Orbit) -> [u8; 4] {
    let repr = super::orbit::orbit_representative(*orbit);
    pc_chord_step_sequence(&repr)
}

/// Compute the step-size multiset for a step sequence (sorted, rotation-invariant).
/// The four cyclic gaps include the return from the last pitch class
/// to the first. A generating stack has only three steps.
pub fn step_size_multiset(steps: &[u8; 4]) -> [u8; 4] {
    let mut sorted = *steps;
    sorted.sort();
    sorted
}

/// Rotate a step sequence by `n` positions to the left.
fn rotate_steps(steps: &[u8; 4], n: usize) -> [u8; 4] {
    let mut result = *steps;
    result.rotate_left(n % 4);
    result
}

/// Classify a sorted step multiset into a StepVocabularyCluster.
fn step_vocabulary_cluster_from_multiset(multiset: &[u8; 4]) -> StepVocabularyCluster {
    let has_tritone_step = multiset.contains(&6);
    let has_semitone = multiset.contains(&1);
    let all_even = multiset.iter().all(|&s| s % 2 == 0);

    if has_tritone_step {
        StepVocabularyCluster::ContainsTritoneStep
    } else if all_even {
        StepVocabularyCluster::EvenStepsOnly
    } else if has_semitone {
        StepVocabularyCluster::ContainsSemitone
    } else {
        StepVocabularyCluster::NoSemitoneNoTritone
    }
}

/// Assign a step-vocabulary cluster to an orbit based on its step-size multiset.
///
/// This is a PROVISIONAL classification — see [`StepVocabularyCluster`] docs.
/// Rules (applied in order — first match wins):
/// 1. If step vocabulary includes 6 → ContainsTritoneStep
/// 2. If step vocabulary ⊆ {2, 4} → EvenStepsOnly
/// 3. If step vocabulary includes 1 → ContainsSemitone
/// 4. Otherwise → NoSemitoneNoTritone
pub fn step_vocabulary_cluster(orbit: &Orbit) -> StepVocabularyCluster {
    let steps = orbit_step_sequence(orbit);
    let multiset = step_size_multiset(&steps);
    step_vocabulary_cluster_from_multiset(&multiset)
}

// ─── ParentScale ────────────────────────────────────────────────────────

/// A validated named scale pattern at a pitch-class root.
///
/// The pitch classes are stored as a sorted set. Cardinality and the unreduced
/// coverage ratio `4 / cardinality` are derived from that set. For
/// [`ScaleType::Diatonic`], `root` is the tonic of the existing Ionian template.
/// A `ParentScale` validates that named pattern at its root; it does not by
/// itself assert that an unspecified chord is contained in the scale. The
/// [`parent_scales`] query and nested [`OrbitModes`] records establish target
/// and representative containment separately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentScale {
    scale_type: ScaleType,
    root: u8,
    pcs: Vec<u8>,
}

/// A failure while constructing a named parent scale or finding parents for a target set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParentScaleError {
    /// A scale root must be a pitch class in `0..=11`.
    RootOutOfRange(u8),
    /// The input length differs from the pattern size. Duplicates are checked separately.
    WrongCardinality { expected: u8, actual: usize },
    /// A raw pitch-class value must be in `0..=11`.
    PitchClassOutOfRange(u8),
    /// A named scale cannot contain duplicate pitch classes.
    DuplicatePitchClasses,
    /// The supplied pitch-class set is not the named pattern at this root.
    PatternMismatch { scale_type: ScaleType, root: u8 },
    /// The target pitch-class chord could not be validated.
    InvalidTarget(QuintalError),
}

impl fmt::Display for ParentScaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RootOutOfRange(root) => write!(f, "scale root {root} is outside 0..=11"),
            Self::WrongCardinality { expected, actual } => {
                write!(
                    f,
                    "scale requires {expected} pitch-class entries, got {actual}"
                )
            }
            Self::PitchClassOutOfRange(pc) => write!(f, "pitch class {pc} is outside 0..=11"),
            Self::DuplicatePitchClasses => f.write_str("scale pitch classes must be distinct"),
            Self::PatternMismatch { scale_type, root } => {
                write!(f, "pitch classes do not match {scale_type} at root {root}")
            }
            Self::InvalidTarget(source) => write!(f, "invalid parent-scale target: {source}"),
        }
    }
}

impl error::Error for ParentScaleError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::InvalidTarget(source) => Some(source),
            _ => None,
        }
    }
}

impl From<QuintalError> for ParentScaleError {
    fn from(value: QuintalError) -> Self {
        Self::InvalidTarget(value)
    }
}

impl ParentScale {
    /// Constructs a named scale after validating its root, size, pitch classes and pattern.
    ///
    /// The input pitch classes may be unordered; the stored set is sorted. Coverage is the
    /// unreduced ratio `4 / cardinality`. Values are raw pitch classes, never modulo-normalized.
    /// Validation checks root, cardinality, pitch-class range, duplicates, then named pattern.
    /// For [`ScaleType::Diatonic`], the root denotes the tonic of the existing Ionian template;
    /// it is not a selector for another diatonic mode. This factory validates that named pattern
    /// only. [`parent_scales`] and nested [`OrbitModes`] records separately validate containment
    /// of a target chord or orbit representative. The unordered input is normalized to a sorted
    /// set here, while serialized `ParentScale` records require that sorted set and the exact,
    /// unreduced `(4, cardinality)` cache.
    ///
    /// # Examples
    ///
    /// ```
    /// # use music_comp_mt::{quintal::ParentScale, scale::ScaleType};
    /// let scale = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 0, 7, 2, 4])?;
    /// assert_eq!(scale.pcs(), &[0, 2, 4, 7, 9]);
    /// # Ok::<(), music_comp_mt::quintal::ParentScaleError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ParentScaleError`] for an invalid root, cardinality, pitch class, duplicate,
    /// or a set that does not match the named pattern at that root.
    ///
    pub fn new(
        scale_type: ScaleType,
        root: u8,
        mut pcs: Vec<u8>,
    ) -> Result<Self, ParentScaleError> {
        if root > 11 {
            return Err(ParentScaleError::RootOutOfRange(root));
        }
        let expected = pattern_cardinality(scale_type);
        if pcs.len() != expected as usize {
            return Err(ParentScaleError::WrongCardinality {
                expected,
                actual: pcs.len(),
            });
        }
        if let Some(&pc) = pcs.iter().find(|&&pc| pc > 11) {
            return Err(ParentScaleError::PitchClassOutOfRange(pc));
        }
        pcs.sort_unstable();
        if pcs.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(ParentScaleError::DuplicatePitchClasses);
        }
        if !pattern_matches(scale_type, root, &pcs) {
            return Err(ParentScaleError::PatternMismatch { scale_type, root });
        }
        Ok(Self {
            scale_type,
            root,
            pcs,
        })
    }

    /// Returns the named scale type.
    pub fn scale_type(&self) -> ScaleType {
        self.scale_type
    }

    /// Returns the recorded raw root pitch class.
    ///
    /// For [`ScaleType::Diatonic`], this is the tonic of the existing Ionian template. It does
    /// not select another diatonic mode or establish containment of an unspecified chord.
    pub fn root(&self) -> u8 {
        self.root
    }

    /// Returns the number of distinct pitch classes in this scale.
    pub fn cardinality(&self) -> u8 {
        self.pcs.len() as u8
    }

    /// Returns the sorted pitch-class set.
    pub fn pcs(&self) -> &[u8] {
        &self.pcs
    }

    /// Returns coverage as a float ratio (for example, 4/5 = 0.8), for display only.
    pub fn coverage(&self) -> f32 {
        4.0 / self.pcs.len() as f32
    }

    /// Returns the exact, unreduced integer coverage ratio `(4, cardinality)`.
    pub fn coverage_ratio(&self) -> (u8, u8) {
        (4, self.pcs.len() as u8)
    }
}

#[cfg(feature = "serde")]
impl Serialize for ParentScale {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        #[derive(Serialize)]
        struct Wire<'a> {
            scale_type: ScaleType,
            root: u8,
            cardinality: u8,
            pcs: &'a [u8],
            coverage_num: u8,
            coverage_den: u8,
        }
        Wire {
            scale_type: self.scale_type,
            root: self.root,
            cardinality: self.cardinality(),
            pcs: &self.pcs,
            coverage_num: 4,
            coverage_den: self.cardinality(),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for ParentScale {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            scale_type: ScaleType,
            root: u8,
            cardinality: u8,
            pcs: Vec<u8>,
            coverage_num: u8,
            coverage_den: u8,
        }

        let wire = Wire::deserialize(deserializer)?;
        let canonical = Self::new(wire.scale_type, wire.root, wire.pcs.clone())
            .map_err(serde::de::Error::custom)?;
        if canonical.pcs != wire.pcs
            || wire.cardinality != canonical.cardinality()
            || wire.coverage_num != 4
            || wire.coverage_den != canonical.cardinality()
        {
            return Err(serde::de::Error::custom(
                "parent scale fields and coverage must match the canonical named scale",
            ));
        }
        Ok(canonical)
    }
}

// ─── OrbitModes ─────────────────────────────────────────────────────────

/// Canonical mode data for one orbit, with an optional validated parent-scale subset.
///
/// Cannot derive `Copy` because of `Vec` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct OrbitModes {
    orbit: Orbit,
    step_size_multiset: [u8; 4],
    step_cluster: StepVocabularyCluster,
    modes: Vec<OthMode>,
    parent_scales: Vec<ParentScale>,
}

impl OrbitModes {
    pub fn orbit(&self) -> Orbit {
        self.orbit
    }

    /// Forte number computed on demand via existing set_class infrastructure.
    pub fn forte_number(&self) -> Option<String> {
        let repr = super::orbit::orbit_representative(self.orbit);
        let pcs = repr.pcs();
        let pcs_set = PitchClassSet::new(&pcs);
        pcs_set.forte_number()
    }

    pub fn step_size_multiset(&self) -> [u8; 4] {
        self.step_size_multiset
    }

    pub fn step_cluster(&self) -> StepVocabularyCluster {
        self.step_cluster
    }

    pub fn modes(&self) -> &[OthMode] {
        &self.modes
    }

    /// Number of distinct modes: 2 for T₆-symmetric orbits, 4 otherwise.
    pub fn distinct_count(&self) -> u8 {
        self.modes.len() as u8
    }

    /// Returns the supplied parent subset; canonical generation leaves it empty.
    pub fn parent_scales(&self) -> &[ParentScale] {
        &self.parent_scales
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for OrbitModes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            orbit: Orbit,
            step_size_multiset: [u8; 4],
            step_cluster: StepVocabularyCluster,
            modes: Vec<OthMode>,
            parent_scales: Vec<ParentScale>,
        }

        let mut wire = Wire::deserialize(deserializer)?;
        let mut canonical = orbit_modes(&wire.orbit);
        if canonical.step_size_multiset != wire.step_size_multiset
            || canonical.step_cluster != wire.step_cluster
            || canonical.modes != wire.modes
        {
            return Err(serde::de::Error::custom(
                "orbit modes must exactly match the canonical orbit snapshot",
            ));
        }

        let target =
            crate::set_class::cyclic_set(super::orbit::orbit_representative(wire.orbit).pcs());
        let mut identities = std::collections::BTreeSet::new();
        for parent in &wire.parent_scales {
            if !target.is_subset(&crate::set_class::cyclic_set(parent.pcs.iter().copied())) {
                return Err(serde::de::Error::custom(
                    "nested parent scales must contain the orbit representative pitch classes",
                ));
            }
            if !identities.insert((parent.scale_type, parent.root, parent.pcs.clone())) {
                return Err(serde::de::Error::custom(
                    "nested parent scales must not repeat a type/root/pitch-class identity",
                ));
            }
        }
        wire.parent_scales.sort_by(|a, b| {
            a.cardinality()
                .cmp(&b.cardinality())
                .then_with(|| a.scale_type().cmp(&b.scale_type()))
                .then_with(|| a.root().cmp(&b.root()))
                .then_with(|| a.pcs().cmp(b.pcs()))
        });
        canonical.parent_scales = wire.parent_scales;
        Ok(canonical)
    }
}

// ─── orbit_modes ────────────────────────────────────────────────────────

/// Compute all distinct modes for an orbit.
///
/// Generates all 4 cyclic rotations of the step sequence, deduplicates
/// (T₆-symmetric orbits produce only 2 distinct modes), and computes
/// pitch classes transposed to start on C (pc 0).
pub fn orbit_modes(orbit: &Orbit) -> OrbitModes {
    let base_steps = orbit_step_sequence(orbit);
    let multiset = step_size_multiset(&base_steps);
    let cluster = step_vocabulary_cluster_from_multiset(&multiset);

    let mut modes = Vec::with_capacity(4);
    for index in music_comp_discrete_maths::finite::distinct_rotation_indices(&base_steps) {
        let rot = u8::try_from(index).expect("rotation index below four");
        // The loop's closed range proves every generated rotation is in 0..=3.
        modes.push(OthMode::new(*orbit, rot).expect("orbit_modes only uses rotations 0..=3"));
    }

    OrbitModes {
        orbit: *orbit,
        step_size_multiset: multiset,
        step_cluster: cluster,
        modes,
        parent_scales: Vec::new(),
    }
}

// ─── Collection / filter functions ──────────────────────────────────────

/// Get all modes across all 14 orbits.
pub fn all_modes() -> Vec<OrbitModes> {
    Orbit::all().iter().map(orbit_modes).collect()
}

/// Get all modes with a given opening interval size.
/// Returns owned OthMode values (OthMode is Copy).
pub fn modes_by_opening_interval(interval: u8) -> Vec<OthMode> {
    let mut result = Vec::new();
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            if mode.opening_interval() == interval {
                result.push(*mode);
            }
        }
    }
    result
}

// ─── Verification functions ──────────────────────────────────────────────

/// Verify that no two distinct orbits share the same step-size multiset.
pub fn verify_multiset_uniqueness() -> Result<(), ModeError> {
    let orbits = Orbit::all();
    for i in 0..orbits.len() {
        for j in (i + 1)..orbits.len() {
            let si = step_size_multiset(&orbit_step_sequence(&orbits[i]));
            let sj = step_size_multiset(&orbit_step_sequence(&orbits[j]));
            if si == sj {
                return Err(ModeError::MultisetCollision {
                    a: orbits[i],
                    b: orbits[j],
                    multiset: si,
                });
            }
        }
    }
    Ok(())
}

/// Verify that mode rotation is the PC-level projection of the t₁ fiber action.
///
/// For each orbit: voice the representative in a reference register, apply t₁ k
/// times, and verify that the step sequence *starting from the lowest voiced pitch*
/// equals the k-th rotation of the root step sequence.
///
/// The key insight: `chord_scale()` always sorts PCs ascending, which erases the
/// rotation. But the voicing order tracks which PC is the "starting point" — the
/// lowest MIDI pitch identifies which rotation we're in.
pub fn verify_fiber_mode_connection() -> Result<(), ModeError> {
    for orbit in Orbit::all() {
        let base_steps = orbit_step_sequence(orbit);
        let repr = super::orbit::orbit_representative(*orbit);
        let pcs = repr.pcs();

        let pitches: [u8; 4] = [48 + pcs[0], 48 + pcs[1], 48 + pcs[2], 48 + pcs[3]];
        let voiced = VoicedChord::new(pitches).expect("orbit representative should be valid");

        let mut current = voiced;
        for rot in 0..4u8 {
            // Get the chord scale (PCs sorted ascending)
            let expected = rotate_steps(&base_steps, rot as usize);
            let cs = chord_scale(&current).map_err(|_| ModeError::FiberModeMismatch {
                orbit: *orbit,
                rotation: rot,
                expected,
                actual: [0; 4],
            })?;
            // Find which rotation matches: the lowest MIDI pitch's PC tells us
            // which position in the sorted PC set is the "root" of this voicing.
            let lowest_pc = current.pitches()[0] % 12;
            let pcs = cs.pcs();
            let root_idx =
                pcs.iter()
                    .position(|&p| p == lowest_pc)
                    .ok_or(ModeError::FiberModeMismatch {
                        orbit: *orbit,
                        rotation: rot,
                        expected,
                        actual: [0; 4],
                    })?;

            // The step sequence starting from root_idx should be the rotation
            let actual_steps = rotate_steps(&cs.steps(), root_idx);

            if actual_steps != expected {
                return Err(ModeError::FiberModeMismatch {
                    orbit: *orbit,
                    rotation: rot,
                    expected,
                    actual: actual_steps,
                });
            }
            current = t1(&current).map_err(|_| ModeError::FiberModeMismatch {
                orbit: *orbit,
                rotation: rot,
                expected,
                actual: [0; 4],
            })?;
        }
    }
    Ok(())
}

// ─── Parent-scale analysis ───────────────────────────────────────────────

/// Scale patterns as offsets from their root, in the legacy search order.
fn scale_library() -> &'static [(ScaleType, &'static [u8])] {
    use ScaleType::*;
    const PATTERNS: &[(ScaleType, &[u8])] = &[
        (PentatonicMajor, &[0, 2, 4, 7, 9]),
        (PentatonicMinor, &[0, 3, 5, 7, 10]),
        (Diatonic, &[0, 2, 4, 5, 7, 9, 11]),
        (MelodicMinor, &[0, 2, 3, 5, 7, 9, 11]),
        (HarmonicMinor, &[0, 2, 3, 5, 7, 8, 11]),
        (WholeTone, &[0, 2, 4, 6, 8, 10]),
        (Blues, &[0, 3, 5, 6, 7, 10]),
        (Octatonic, &[0, 1, 3, 4, 6, 7, 9, 10]),
        (Octatonic, &[0, 2, 3, 5, 6, 8, 9, 11]),
    ];
    PATTERNS
}

fn pattern_cardinality(scale_type: ScaleType) -> u8 {
    if scale_type == ScaleType::Chromatic {
        12
    } else {
        scale_library()
            .iter()
            .find_map(|(kind, pattern)| (*kind == scale_type).then_some(pattern.len() as u8))
            .expect("every searchable ScaleType has a pattern")
    }
}

fn transposed_pattern(offsets: &[u8], root: u8) -> Vec<u8> {
    let shifted = crate::set_class::cyclic_set(offsets.iter().copied()).translated(i64::from(root));
    crate::set_class::pitch_classes(shifted.points())
}

fn pattern_matches(scale_type: ScaleType, root: u8, pcs: &[u8]) -> bool {
    if scale_type == ScaleType::Chromatic {
        return pcs == (0..12).collect::<Vec<_>>();
    }
    scale_library()
        .iter()
        .any(|(kind, offsets)| *kind == scale_type && transposed_pattern(offsets, root) == pcs)
}

/// Find the supported named scales that contain all four distinct target pitch classes.
///
/// Results retain the historical template/root tie order after sorting by ascending
/// cardinality and [`ScaleType`] declaration order. This query order is distinct from
/// the normalization of caller-supplied nested parent subsets in [`OrbitModes`] serde.
///
/// # Examples
///
/// ```
/// # use music_comp_mt::quintal::parent_scales;
/// let parents = parent_scales(&[0, 2, 7, 9])?;
/// assert_eq!(parents.len(), 13);
/// # Ok::<(), music_comp_mt::quintal::ParentScaleError>(())
/// ```
///
/// # Errors
///
/// Returns [`ParentScaleError::InvalidTarget`] when `pcs` is not a valid distinct
/// four-PC chord. Valid non-OTH pitch-class sets are supported.
///
pub fn parent_scales(pcs: &[u8; 4]) -> Result<Vec<ParentScale>, ParentScaleError> {
    let target = PcChord::new(*pcs)?;
    let target = crate::set_class::cyclic_set(target.pcs());
    let mut results = Vec::new();

    for (scale_type, offsets) in scale_library() {
        let template = crate::set_class::cyclic_set(offsets.iter().copied());
        for root in template.translated_containing(&target) {
            let root = u8::try_from(root).expect("root below twelve");
            let scale_pcs =
                crate::set_class::pitch_classes(template.translated(i64::from(root)).points());
            // The closed template and its translation already establish the
            // same invariants checked by ParentScale::new.
            results.push(ParentScale {
                scale_type: *scale_type,
                root,
                pcs: scale_pcs,
            });
        }
    }

    // Sort by cardinality, then type and root; stable ties preserve template order.
    results.sort_by(|a, b| {
        a.cardinality()
            .cmp(&b.cardinality())
            .then_with(|| a.scale_type().cmp(&b.scale_type()))
            .then_with(|| a.root().cmp(&b.root()))
    });

    Ok(results)
}

/// Compute parent scales for all 14 orbit representatives.
///
/// Each closed orbit recipe produces a valid distinct four-PC representative, so
/// the validated parent query cannot fail for these internal targets.
pub fn all_parent_scales() -> Vec<(Orbit, Vec<ParentScale>)> {
    Orbit::all()
        .iter()
        .map(|orbit| {
            let repr = super::orbit::orbit_representative(*orbit);
            (
                *orbit,
                parent_scales(&repr.pcs())
                    .expect("an OTH representative is a valid four-PC parent-scale target"),
            )
        })
        .collect()
}

/// Get all orbits in a given step-vocabulary cluster.
pub fn modes_in_cluster(cluster: StepVocabularyCluster) -> Vec<OrbitModes> {
    all_modes()
        .into_iter()
        .filter(|om| om.step_cluster() == cluster)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ─── OthMode ────────────────────────────────────────────────────────

    #[test]
    fn test_oth_mode_new_and_accessors() {
        let mode = OthMode::new(Orbit::Q777, 0).unwrap();
        assert_eq!(mode.orbit(), Orbit::Q777);
        assert_eq!(mode.rotation(), 0);
        assert_eq!(mode.steps(), [2, 5, 2, 3]);
        assert_eq!(mode.pcs_from_c(), [0, 2, 7, 9]);
        assert_eq!(mode.opening_interval(), 2);
    }

    #[test]
    fn test_oth_mode_display() {
        let mode = OthMode::new(Orbit::Q777, 0).unwrap();
        let s = format!("{}", mode);
        assert!(s.contains("M1"));
    }

    // ─── StepVocabularyCluster display ──────────────────────────────────

    #[test]
    fn test_cluster_display() {
        assert_eq!(
            format!("{}", StepVocabularyCluster::NoSemitoneNoTritone),
            "No Semitone, No Tritone"
        );
        assert_eq!(
            format!("{}", StepVocabularyCluster::ContainsSemitone),
            "Contains Semitone"
        );
        assert_eq!(
            format!("{}", StepVocabularyCluster::EvenStepsOnly),
            "Even Steps Only"
        );
        assert_eq!(
            format!("{}", StepVocabularyCluster::ContainsTritoneStep),
            "Contains Tritone Step"
        );
    }

    // ─── ModeError display ──────────────────────────────────────────────

    #[test]
    fn test_mode_error_fiber_mismatch_display() {
        let err = ModeError::FiberModeMismatch {
            orbit: Orbit::Q777,
            rotation: 1,
            expected: [5, 2, 3, 2],
            actual: [2, 5, 2, 3],
        };
        let s = format!("{}", err);
        assert!(s.contains("fiber-mode mismatch"));
        assert!(s.contains("rotation 1"));
    }

    #[test]
    fn test_mode_error_multiset_collision_display() {
        let err = ModeError::MultisetCollision {
            a: Orbit::Q777,
            b: Orbit::Q877,
            multiset: [2, 2, 3, 5],
        };
        let s = format!("{}", err);
        assert!(s.contains("multiset collision"));
    }

    #[test]
    fn test_mode_error_invalid_step_sum_display() {
        let err = ModeError::InvalidStepSum {
            orbit: Orbit::Q777,
            steps: [2, 5, 2, 4],
            sum: 13,
        };
        let s = format!("{}", err);
        assert!(s.contains("sums to 13"));
    }

    #[test]
    fn test_mode_error_is_error() {
        let err = ModeError::InvalidStepSum {
            orbit: Orbit::Q777,
            steps: [2, 5, 2, 4],
            sum: 13,
        };
        // Verify std::error::Error is implemented
        let _: &dyn std::error::Error = &err;
    }

    // ─── ParentScale ────────────────────────────────────────────────────

    #[test]
    fn test_parent_scale_accessors() {
        let ps = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0, 2, 4, 7, 9]).unwrap();
        assert_eq!(ps.scale_type(), ScaleType::PentatonicMajor);
        assert_eq!(ps.root(), 0);
        assert_eq!(ps.cardinality(), 5);
        assert_eq!(ps.pcs(), &[0, 2, 4, 7, 9]);
        assert_eq!(ps.coverage_ratio(), (4, 5));
        assert!((ps.coverage() - 0.8).abs() < f32::EPSILON);
    }

    // ─── OrbitModes ─────────────────────────────────────────────────────

    #[test]
    fn test_orbit_modes_accessors() {
        let om = orbit_modes(&Orbit::Q777);
        assert_eq!(om.orbit(), Orbit::Q777);
        assert_eq!(om.distinct_count(), 4);
        assert_eq!(
            om.step_cluster(),
            StepVocabularyCluster::NoSemitoneNoTritone
        );
        assert_eq!(om.step_size_multiset(), [2, 2, 3, 5]);
        assert!(om.forte_number().is_some());
        assert!(!om.modes().is_empty());
        // parent_scales is empty by default (populated separately)
        assert!(om.parent_scales().is_empty());
    }

    // ─── Core computation ───────────────────────────────────────────────

    #[test]
    fn test_orbit_step_sequence_summit() {
        assert_eq!(orbit_step_sequence(&Orbit::Q777), [2, 5, 2, 3]);
    }

    #[test]
    fn test_step_size_multiset_sorts() {
        assert_eq!(step_size_multiset(&[2, 5, 2, 3]), [2, 2, 3, 5]);
    }

    #[test]
    fn test_all_step_sequences_sum_to_12() {
        for orbit in Orbit::all() {
            let steps = orbit_step_sequence(orbit);
            assert_eq!(steps.iter().sum::<u8>(), 12, "{}", orbit);
        }
    }

    #[test]
    fn test_total_distinct_modes_is_52() {
        let total: u32 = Orbit::all()
            .iter()
            .map(|o| orbit_modes(o).distinct_count() as u32)
            .sum();
        assert_eq!(total, 52);
    }

    #[test]
    fn test_all_modes_returns_14_orbits() {
        assert_eq!(all_modes().len(), 14);
    }

    #[test]
    fn test_modes_by_opening_interval() {
        let m = modes_by_opening_interval(1);
        assert!(!m.is_empty());
        for mode in &m {
            assert_eq!(mode.opening_interval(), 1);
        }
    }

    #[test]
    fn test_modes_in_cluster_even() {
        let even = modes_in_cluster(StepVocabularyCluster::EvenStepsOnly);
        assert!(!even.is_empty());
        for om in &even {
            assert_eq!(om.step_cluster(), StepVocabularyCluster::EvenStepsOnly);
        }
    }

    #[test]
    fn test_verify_fiber_mode_connection() {
        assert!(verify_fiber_mode_connection().is_ok());
    }

    #[test]
    fn test_verify_multiset_uniqueness_detects_collisions() {
        assert!(verify_multiset_uniqueness().is_err());
    }

    #[test]
    fn test_parent_scales_summit() {
        let scales = parent_scales(&[0, 2, 7, 9]).unwrap();
        let pent = scales
            .iter()
            .find(|s| s.scale_type() == ScaleType::PentatonicMajor && s.root() == 0);
        assert!(pent.is_some());
        assert_eq!(pent.unwrap().coverage_ratio(), (4, 5));
    }

    #[test]
    fn test_all_parent_scales_covers_14_orbits() {
        let all = all_parent_scales();
        assert_eq!(all.len(), 14);
    }

    #[test]
    fn test_pc_chord_step_sequence() {
        let chord = PcChord::new([0, 2, 7, 9]).unwrap();
        assert_eq!(pc_chord_step_sequence(&chord), [2, 5, 2, 3]);
    }

    #[test]
    fn test_rotate_steps() {
        assert_eq!(rotate_steps(&[2, 5, 2, 3], 0), [2, 5, 2, 3]);
        assert_eq!(rotate_steps(&[2, 5, 2, 3], 1), [5, 2, 3, 2]);
        assert_eq!(rotate_steps(&[2, 5, 2, 3], 4), [2, 5, 2, 3]);
        let steps = [2, 5, 2, 3];
        for n in [0, 1, 4, usize::MAX] {
            let expected = std::array::from_fn(|i| steps[(i + n % 4) % 4]);
            assert_eq!(rotate_steps(&steps, n), expected);
        }
    }

    #[test]
    fn test_step_vocabulary_cluster_function() {
        assert_eq!(
            step_vocabulary_cluster(&Orbit::Q777),
            StepVocabularyCluster::NoSemitoneNoTritone
        );
        assert_eq!(
            step_vocabulary_cluster(&Orbit::Q686),
            StepVocabularyCluster::EvenStepsOnly
        );
    }
}

#[cfg(test)]
mod cyclic_adapter_tests {
    use super::{pc_chord_step_sequence, PcChord};

    #[test]
    fn every_pc_chord_matches_a_clockwise_walk() {
        let mut count = 0;
        for a in 0..12 {
            for b in a + 1..12 {
                for c in b + 1..12 {
                    for d in c + 1..12 {
                        let points = [a, b, c, d];
                        let chord = PcChord::new(points).unwrap();
                        let mut expected = [0; 4];
                        for i in 0..4 {
                            let mut cursor = points[i];
                            loop {
                                cursor = (cursor + 1) % 12;
                                expected[i] += 1;
                                if cursor == points[(i + 1) % 4] {
                                    break;
                                }
                            }
                        }
                        assert_eq!(pc_chord_step_sequence(&chord), expected, "{points:?}");
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 495);
    }
}
