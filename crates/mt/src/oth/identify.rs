//! Recognition in low-to-high voice order and the seven-tone extension of a pure stack.

use super::{DyadPair, OthSymbol, SymbolError};
use crate::note::{pitch_class_distance, transpose_pitch_class, NoteLetter, Pitch};
use crate::quintal::{PcChord, PcStack, StackKind, VoicedChord};
use crate::scale::Mode;

/// A named four-voice reading. Automatic identification prefers formal
/// OTH orders. Explicit square brackets always retain the chosen dyads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OthReading {
    /// A generating stack or one of its inversions.
    Stack(OthSymbol),
    /// Two ordered dyads, with no implied common generating stack.
    Dyads(DyadPair),
}

impl OthReading {
    /// Identify four pitches from bass upwards, ignoring register.
    ///
    /// # Errors
    /// Rejects duplicate classes and orders that fit neither description.
    pub fn from_pitch_order(pitches: [Pitch; 4]) -> Result<Self, SymbolError> {
        Self::select(OthSymbol::from_pitch_order(pitches), pitches)
    }

    fn select(
        stack: Result<OthSymbol, SymbolError>,
        pitches: [Pitch; 4],
    ) -> Result<Self, SymbolError> {
        match stack {
            Ok(name) => Ok(Self::Stack(name)),
            Err(SymbolError::OutsideCycle) => DyadPair::from_pitch_order(pitches).map(Self::Dyads),
            Err(e) => Err(e),
        }
    }

    /// Verify the selected reading. A spacing error in a formal order
    /// cannot fall through to the less restrictive dyad spacing rule.
    ///
    /// # Errors
    /// Returns the selected reading's note or spacing error.
    pub fn check_spacing(self, v: VoicedChord) -> Result<(), SymbolError> {
        match self {
            Self::Stack(s) => s.check_spacing(v),
            Self::Dyads(d) => d.check_spacing(v),
        }
    }
}

impl TryFrom<VoicedChord> for OthReading {
    type Error = SymbolError;
    fn try_from(v: VoicedChord) -> Result<Self, Self::Error> {
        let pcs = v.pitch_classes_in_voice_order();
        let reading = Self::select(OthSymbol::from_voice_order(pcs), pcs.map(Pitch::from_u8))?;
        reading.check_spacing(v)?;
        Ok(reading)
    }
}

impl std::str::FromStr for OthReading {
    type Err = SymbolError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.contains('[') || input.contains('|') {
            input.parse().map(Self::Dyads)
        } else {
            input.parse().map(Self::Stack)
        }
    }
}

impl std::fmt::Display for OthReading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stack(s) => s.fmt(f),
            Self::Dyads(d) => d.fmt(f),
        }
    }
}

/// The diatonic collection obtained by continuing a perfect stack to seven
/// tones. Its parent major key describes the collection, not the key of a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NaturalScale {
    /// Tonic of the Ionian rotation.
    pub parent: Pitch,
    /// Lydian for fifths, Locrian for fourths.
    pub mode: Mode,
    /// Ascending from the generating root, without repeating the tonic.
    pub pitches: [Pitch; 7],
}

pub(super) fn spell(letter: NoteLetter, pc: u8) -> Pitch {
    let natural = Pitch::new(letter, 0).as_u8();
    let accidental = music_comp_discrete_maths::cyclic::centred_distance(
        12,
        u32::from(natural),
        u32::from(pc),
        music_comp_discrete_maths::cyclic::HalfTurn::Negative,
    )
    .expect("pitch classes are canonical") as i8;
    if accidental.abs() > 2 {
        Pitch::from_u8(pc)
    } else {
        Pitch::new(letter, accidental)
    }
}

impl OthSymbol {
    /// Identify a low-to-high ordering without inferring octave placement.
    /// Preserve the supplied spellings of the generating root and bass.
    /// Prefer a literal stack, then the selected quintal traversal and its dual.
    ///
    /// ```
    /// use music_comp_mt::note::{Pitch, PitchSymbol::*};
    /// use music_comp_mt::oth::OthSymbol;
    /// let name = OthSymbol::from_pitch_order([D, A, C, G].map(Pitch::from))?;
    /// assert_eq!(name.to_string(), "A⟨4⟩/D");
    /// assert_eq!(name.inversion(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Rejects repeated pitch classes and orders outside the two inversion cycles.
    pub fn from_pitch_order(pitches: [Pitch; 4]) -> Result<Self, SymbolError> {
        let mut name = Self::from_voice_order(pitches.map(|p| p.as_u8()))?;
        name.root = pitches
            .into_iter()
            .find(|p| p.is_enharmonic_to(&name.root))
            .ok_or(SymbolError::OutsideCycle)?;
        name.bass = pitches[0];
        Ok(name)
    }

    pub(super) fn from_voice_order(pcs: [u8; 4]) -> Result<Self, SymbolError> {
        let set = PcChord::new(pcs)?;
        for kind in [StackKind::Quintal, StackKind::Quartal] {
            if let Ok(stack) = PcStack::new(kind, pcs) {
                return Ok(stack.into());
            }
        }
        let selected = set.quintal_stack().ok_or(SymbolError::OutsideCycle)?;
        for stack in [selected, selected.dual()] {
            let name = Self::from(stack).with_bass(pcs[0])?;
            if name.voicing(3)?.pitch_classes_in_voice_order() == pcs {
                return Ok(name);
            }
        }
        Err(SymbolError::OutsideCycle)
    }

    /// Verify this interpretation against all four physical pitches up to
    /// a uniform octave displacement.
    ///
    /// # Errors
    /// Returns [`SymbolError::OutsideCycle`] on a wrong bass or spacing.
    pub fn check_spacing(self, v: VoicedChord) -> Result<(), SymbolError> {
        if self.bass.as_u8() != v.pitches()[0] % 12 {
            return Err(SymbolError::OutsideCycle);
        }
        let expected = self.voicing(3)?.pitches().map(i64::from);
        let actual = v.pitches().map(i64::from);
        use music_comp_discrete_maths::geometry::representative;
        let expected = representative(12, expected, 0).map_err(|_| SymbolError::OutsideCycle)?;
        let actual = representative(12, actual, 0).map_err(|_| SymbolError::OutsideCycle)?;
        if expected != actual {
            return Err(SymbolError::OutsideCycle);
        }
        Ok(())
    }

    /// Number of successor (fifths) or predecessor (fourths) steps from
    /// open position. Count chord-scale members passed by the bass.
    #[must_use]
    pub fn inversion(self) -> u8 {
        let root = self.root.as_u8();
        let distance = |pc: u8| match self.stack.kind() {
            StackKind::Quintal => pitch_class_distance(root, pc),
            StackKind::Quartal => pitch_class_distance(pc, root),
        };
        let end = distance(self.bass.as_u8());
        self.stack
            .pitch_classes_in_stack_order()
            .into_iter()
            .filter(|&pc| distance(pc) < end)
            .count() as u8
    }

    /// Spell the generating stack from bottom to top, before inversion.
    #[must_use]
    pub fn open_pitches(self) -> [Pitch; 4] {
        std::array::from_fn(|i| self.member(i))
    }

    /// The complementary open stack obtained by reversing this traversal.
    #[must_use]
    pub fn open_dual(self) -> Self {
        let root = self.member(3);
        Self {
            stack: self.stack.dual(),
            root,
            bass: root,
        }
    }

    /// Continue a pure stack to seven notes, then read in ascending scale order.
    /// Altered stacks have no prescribed extension. For those, query
    /// [`crate::quintal::parent_scales`] on the actual four pitch classes.
    #[must_use]
    pub fn natural_scale(self) -> Option<NaturalScale> {
        let (step, mode, parent_index) = match self.stack.intervals_upward_mod12() {
            [7, 7, 7] => (7, Mode::Lydian, 4),
            [5, 5, 5] => (5, Mode::Locrian, 1),
            _ => return None,
        };
        let mut offsets: [u8; 7] =
            std::array::from_fn(|i| transpose_pitch_class(0, i as i64 * i64::from(step)));
        offsets.sort_unstable();
        let mut pitches = std::array::from_fn(|i| {
            spell(
                NoteLetter::from_index(self.root.letter as u8 + i as u8),
                transpose_pitch_class(self.root.as_u8(), i64::from(offsets[i])),
            )
        });
        pitches[0] = self.root;
        Some(NaturalScale {
            parent: pitches[parent_index],
            mode,
            pitches,
        })
    }
}

#[cfg(test)]
mod spelling_tests {
    use super::*;

    #[test]
    fn every_letter_and_target_retains_the_original_spelling_rule() {
        for index in 0..7 {
            let letter = NoteLetter::from_index(index);
            let natural = Pitch::new(letter, 0).as_u8();
            for pc in 0..12 {
                let delta = (i16::from(pc) - i16::from(natural) + 6).rem_euclid(12) - 6;
                let expected = if delta.abs() > 2 {
                    Pitch::from_u8(pc)
                } else {
                    Pitch::new(letter, delta as i8)
                };
                assert_eq!(spell(letter, pc), expected, "{letter} to {pc}");
            }
        }
    }
}
