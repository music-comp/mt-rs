mod forte;

use std::collections::BTreeSet;

use music_comp_discrete_maths::finite::CyclicSet;

pub(crate) fn cyclic_set(points: impl IntoIterator<Item = u8>) -> CyclicSet {
    CyclicSet::new(12, points.into_iter().map(u32::from)).expect("positive period")
}

pub(crate) fn pitch_classes(points: &[u32]) -> Vec<u8> {
    points
        .iter()
        .map(|&point| u8::try_from(point).expect("pitch class below 12"))
        .collect()
}

/// An unordered set of pitch classes (integers mod 12).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PitchClassSet {
    pcs: BTreeSet<u8>,
}

impl PitchClassSet {
    /// Create from a slice of pitch values (reduced mod 12).
    pub fn new(pitches: &[u8]) -> Self {
        Self::from_cyclic(cyclic_set(pitches.iter().copied()))
    }

    pub fn len(&self) -> usize {
        self.pcs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pcs.is_empty()
    }

    pub fn contains(&self, pc: u8) -> bool {
        self.pcs
            .contains(&crate::note::transpose_pitch_class(0, pc.into()))
    }

    fn cyclic_set(&self) -> CyclicSet {
        cyclic_set(self.pcs.iter().copied())
    }

    fn from_cyclic(set: CyclicSet) -> Self {
        Self {
            pcs: pitch_classes(set.points()).into_iter().collect(),
        }
    }

    /// Return the departing and arriving pitch classes in `0..12` if one
    /// class is replaced. Equal sets, different sizes and multiple changes
    /// return `None`. The pair specifies no register or voice assignment.
    pub fn single_exchange(&self, other: &Self) -> Option<(u8, u8)> {
        self.cyclic_set()
            .single_exchange(&other.cyclic_set())
            .map(|(from, to)| (from as u8, to as u8))
    }

    /// T_n: transpose all pitch classes by n.
    pub fn transpose(&self, n: u8) -> Self {
        Self::from_cyclic(self.cyclic_set().translated(i64::from(n)))
    }

    /// I_n: invert then transpose. Each pc becomes (n - pc) mod 12.
    pub fn invert(&self, n: u8) -> Self {
        Self::from_cyclic(self.cyclic_set().reflected(i64::from(n)))
    }

    /// Return the canonical normal order as actual pitch classes in cyclic order.
    ///
    /// Minimize the outer span, complete ascending offsets, then starting
    /// coordinate. The result can wrap from 11 to 0.
    pub fn normal_form(&self) -> Vec<u8> {
        pitch_classes(&self.cyclic_set().normal_order())
    }

    /// Lexicographically smallest zero-based normal pattern across T/I.
    pub fn prime_form(&self) -> Vec<u8> {
        pitch_classes(self.cyclic_set().prime_form().points())
    }

    /// Count of each interval class (ic1 through ic6).
    pub fn interval_vector(&self) -> [u8; 6] {
        let counts = self.cyclic_set().interval_class_counts();
        std::array::from_fn(|index| {
            u8::try_from(*counts.get(&(index as u32 + 1)).unwrap_or(&0))
                .expect("a twelve-class interval count fits in u8")
        })
    }

    /// Look up the Forte number for this set class (e.g., "3-11").
    pub fn forte_number(&self) -> Option<String> {
        let pf = self.prime_form();
        forte::lookup(&pf)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PitchClassSet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct Wire {
            pcs: Vec<u8>,
        }
        use serde::de::Error as _;
        let wire = Wire::deserialize(deserializer)?;
        if wire.pcs.iter().any(|pc| *pc >= 12) {
            return Err(D::Error::custom("pitch classes must be in 0..12"));
        }
        Ok(Self {
            pcs: wire.pcs.into_iter().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_sound_contract_pitch_class_raw_arithmetic_and_wire_boundaries() {
        assert_eq!(PitchClassSet::new(&[255]).pcs, [3].into_iter().collect());
        let set = PitchClassSet::new(&[0, 11]);
        assert_eq!(set.transpose(u8::MAX).pcs, [2, 3].into_iter().collect());
        assert_eq!(set.invert(u8::MAX).pcs, [3, 4].into_iter().collect());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn core_sound_contract_pitch_class_set_wire_validation() {
        let set = PitchClassSet::new(&[0, 2, 7]);
        let value = serde_json::to_value(set).unwrap();
        let mut duplicate = value.clone();
        duplicate["pcs"] = serde_json::json!([7, 0, 7, 2]);
        let decoded: PitchClassSet = serde_json::from_value(duplicate).unwrap();
        assert_eq!(decoded, PitchClassSet::new(&[0, 2, 7]));
        let mut unknown = value.clone();
        unknown["ignored"] = serde_json::json!(true);
        assert!(serde_json::from_value::<PitchClassSet>(unknown).is_ok());
        let mut out_of_range = value.clone();
        out_of_range["pcs"] = serde_json::json!([255]);
        assert!(serde_json::from_value::<PitchClassSet>(out_of_range).is_err());
        let mut missing = value;
        missing.as_object_mut().unwrap().remove("pcs");
        assert!(serde_json::from_value::<PitchClassSet>(missing).is_err());
    }
}
