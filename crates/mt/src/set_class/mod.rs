mod forte;

use std::collections::BTreeSet;

/// An unordered set of pitch classes (integers mod 12).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PitchClassSet {
    pcs: BTreeSet<u8>,
}

impl PitchClassSet {
    /// Create from a slice of pitch values (reduced mod 12).
    pub fn new(pitches: &[u8]) -> Self {
        PitchClassSet {
            pcs: pitches.iter().map(|&p| p % 12).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.pcs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pcs.is_empty()
    }

    pub fn contains(&self, pc: u8) -> bool {
        self.pcs.contains(&(pc % 12))
    }

    /// T_n: transpose all pitch classes by n.
    pub fn transpose(&self, n: u8) -> Self {
        let n = n % 12;
        PitchClassSet {
            pcs: self.pcs.iter().map(|&pc| (pc + n) % 12).collect(),
        }
    }

    /// I_n: invert then transpose. Each pc becomes (n - pc) mod 12.
    pub fn invert(&self, n: u8) -> Self {
        let n = n % 12;
        PitchClassSet {
            pcs: self.pcs.iter().map(|&pc| (n + 12 - pc) % 12).collect(),
        }
    }

    /// Return the canonical normal order as actual pitch classes in cyclic ascending order.
    ///
    /// Among cyclic rotations, this minimizes the outer span, then the complete
    /// ascending zero-based offsets lexicographically from left to right. If the
    /// entire offset pattern ties, the rotation with the smallest starting pitch
    /// class wins. The returned values are the original pitch classes, so the
    /// sequence may wrap once from 11 to 0; it is not the zero-based prime form,
    /// an input stack order, or a MIDI voicing. Empty sets return an empty vector,
    /// and singleton sets return their sole pitch class.
    pub fn normal_form(&self) -> Vec<u8> {
        if self.pcs.is_empty() {
            return vec![];
        }
        let sorted: Vec<u8> = self.pcs.iter().copied().collect();
        let n = sorted.len();

        let mut best = sorted.clone();
        let mut best_offsets = zero_based(&best);
        let mut best_span = best_offsets[n - 1];

        for rotation in 1..n {
            let rotated: Vec<u8> = (0..n).map(|i| sorted[(rotation + i) % n]).collect();
            let offsets = zero_based(&rotated);
            let span = offsets[n - 1];
            if (span, offsets.as_slice(), rotated[0])
                < (best_span, best_offsets.as_slice(), best[0])
            {
                best = rotated;
                best_offsets = offsets;
                best_span = span;
            }
        }
        best
    }

    /// Lexicographically smallest normal form across all transpositions and inversions.
    pub fn prime_form(&self) -> Vec<u8> {
        if self.pcs.is_empty() {
            return vec![];
        }
        let mut best: Option<Vec<u8>> = None;

        for n in 0..12u8 {
            let nf = self.transpose(n).normal_form();
            let zeroed = zero_based(&nf);
            if best.is_none() || zeroed < *best.as_ref().unwrap() {
                best = Some(zeroed);
            }
        }
        for n in 0..12u8 {
            let nf = self.invert(n).normal_form();
            let zeroed = zero_based(&nf);
            if zeroed < *best.as_ref().unwrap() {
                best = Some(zeroed);
            }
        }

        best.unwrap_or_default()
    }

    /// Count of each interval class (ic1 through ic6).
    pub fn interval_vector(&self) -> [u8; 6] {
        let pcs: Vec<u8> = self.pcs.iter().copied().collect();
        let mut iv = [0u8; 6];
        for i in 0..pcs.len() {
            for j in (i + 1)..pcs.len() {
                let diff = (pcs[j] + 12 - pcs[i]) % 12;
                let ic = if diff > 6 { 12 - diff } else { diff };
                if (1..=6).contains(&ic) {
                    iv[(ic - 1) as usize] += 1;
                }
            }
        }
        iv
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

fn zero_based(nf: &[u8]) -> Vec<u8> {
    if nf.is_empty() {
        return vec![];
    }
    let base = nf[0];
    nf.iter().map(|&pc| (pc + 12 - base) % 12).collect()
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
