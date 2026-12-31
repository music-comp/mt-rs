//! Two-note stacks and possible sources for independently borrowed pairs.

use super::{DyadSpace, OthSymbol, PcDyad, SymbolError};
use crate::chord::{HarmonicSystem, Recipe, Stack, StackStep, Voice};
use crate::note::{pitch_class_distance, Note, Pitch};
use crate::quintal::{PcChord, StackKind, VoicedChord};
use std::{fmt, str::FromStr};

/// One oriented fourth or fifth, possibly altered at the second member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dyad {
    root: Pitch,
    kind: StackKind,
    step: StackStep,
}

/// Retain a single written dyad, discarding its octave and system label.
/// Two independent starts do not assert a generating interval.
impl TryFrom<&Recipe> for Dyad {
    type Error = crate::quintal::OthStackError;
    fn try_from(recipe: &Recipe) -> Result<Self, Self::Error> {
        let (stack, _) = recipe.as_stack().ok_or(Self::Error::NotChain)?;
        Self::try_from(&stack)
    }
}

/// Require one ascending OTH fourth or fifth, preserving its root spelling.
impl TryFrom<&Stack> for Dyad {
    type Error = crate::quintal::OthStackError;
    fn try_from(stack: &Stack) -> Result<Self, Self::Error> {
        let (kind, [step]) = crate::quintal::stack::oth_steps(stack)?;
        Ok(Self {
            root: stack.root(),
            kind,
            step: kind.step(step),
        })
    }
}

impl Dyad {
    fn directed(root: Pitch, kind: StackKind, step: u8) -> Result<Self, SymbolError> {
        let stack = Stack::dyad(root, kind.step(step)).map_err(|_| SymbolError::DyadStep(step))?;
        Self::try_from(&stack).map_err(|_| SymbolError::DyadStep(step))
    }

    /// Read an ascending interval modulo twelve. A spelled diminished fifth
    /// selects fifths at six semitones. Other tritones default to fourths.
    ///
    /// # Errors
    /// Rejects steps outside the two stack families.
    pub fn from_pitch_order([root, top]: [Pitch; 2]) -> Result<Self, SymbolError> {
        let step = pitch_class_distance(root.as_u8(), top.as_u8());
        let kind = match step {
            6 if root.letter.distance_to(top.letter) == 4 => StackKind::Quintal,
            4..=6 => StackKind::Quartal,
            7..=8 => StackKind::Quintal,
            _ => return Err(SymbolError::DyadStep(step)),
        };
        Self::directed(root, kind, step)
    }

    /// Recover the directed recipe in its OTH context.
    pub fn stack(self) -> Stack {
        Stack::new(self.root, [self.step])
            .expect("one dyad step")
            .with_system(HarmonicSystem::OpenToneHarmony)
    }

    /// The generating pair at the given written root octave.
    pub fn recipe(self, root_octave: u8) -> Recipe {
        self.stack().recipe(root_octave)
    }

    /// Spell both notes in the selected family.
    #[must_use]
    pub fn pitches(self) -> [Pitch; 2] {
        self.recipe(0)
            .legacy_pitches(2)
            .try_into()
            .expect("two dyad members")
    }

    /// Keyboard spelling, e.g. `C[5 b2]`.
    #[must_use]
    pub fn ascii(self) -> String {
        let body = match (self.kind, self.step.semitones) {
            (StackKind::Quartal, 4) => "4 b2",
            (StackKind::Quartal, 5) => "4",
            (StackKind::Quartal, 6) => "4 #2",
            (StackKind::Quintal, 6) => "5 b2",
            (StackKind::Quintal, 7) => "5",
            (StackKind::Quintal, 8) => "5 #2",
            _ => unreachable!("validated dyad"),
        };
        format!("{}[{body}]", self.root)
    }

    /// One selected quintal symbol per parent set, pure stacks first.
    /// The dyad must be a formal pair in the parent, in either orientation.
    #[must_use]
    pub fn parents(self) -> Vec<OthSymbol> {
        DyadSpace::default().parents(PcDyad::from(self))
    }
}

impl FromStr for Dyad {
    type Err = SymbolError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        use SymbolError::DyadSyntax;
        let (root, body) = input
            .trim()
            .strip_suffix(']')
            .and_then(|s| s.split_once('['))
            .ok_or(DyadSyntax)?;
        let root = Pitch::try_parse(root).ok_or(DyadSyntax)?;
        let mut tokens = body.split_whitespace();
        let (kind, step) = match tokens.next() {
            Some("4") => (StackKind::Quartal, 5),
            Some("5") => (StackKind::Quintal, 7),
            _ => return Err(DyadSyntax),
        };
        let step = match tokens.next() {
            None => step,
            Some("b2" | "♭2") => step - 1,
            Some("#2" | "♯2") => step + 1,
            _ => return Err(DyadSyntax),
        };
        if tokens.next().is_some() {
            return Err(DyadSyntax);
        }
        Self::directed(root, kind, step)
    }
}

impl fmt::Display for Dyad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.ascii().replace('b', "♭").replace('#', "♯"))
    }
}

/// Two ordered dyads with four distinct pitch classes.
///
/// `G[4]|B[4]` means G C followed by B E, low to high. This description
/// can also be used explicitly for a formal stack such as `C[5]|D[5]`.
///
/// ```
/// use music_comp_mt::oth::DyadPair;
/// let pair: DyadPair = "G[4]|B[4]".parse()?;
/// assert_eq!(pair.jazz(), "Cmaj7/G");
/// let sources = pair.lineages();
/// assert_eq!(sources.len(), 7);
/// assert_eq!(sources[0].shared, [2, 9]);
/// assert_eq!(sources[0].parents.map(|s| s.ascii()), ["C<5>", "D<5>"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DyadPair([Dyad; 2]);

impl DyadPair {
    /// Join two oriented dyads in voice order.
    ///
    /// # Errors
    /// Rejects any repeated pitch class.
    pub fn new(lower: Dyad, upper: Dyad) -> Result<Self, SymbolError> {
        let pair = Self([lower, upper]);
        PcChord::from_unsorted(&pair.recipe([0, 0]).pitch_classes())?;
        Ok(pair)
    }

    /// Keep positions 1–2 and 3–4 together, without trying other pairings.
    ///
    /// # Errors
    /// Rejects repeated classes or steps outside both families.
    pub fn from_pitch_order([a, b, c, d]: [Pitch; 4]) -> Result<Self, SymbolError> {
        Self::new(
            Dyad::from_pitch_order([a, b])?,
            Dyad::from_pitch_order([c, d])?,
        )
    }

    /// Lower and upper dyads in that order.
    #[must_use]
    pub fn dyads(self) -> [Dyad; 2] {
        self.0
    }

    /// Keep both generating starts independent. The two written octaves
    /// belong to the lower and upper dyad roots respectively. The caller
    /// chooses their spacing. No interval or ordering between pairs is imposed.
    pub fn recipe(self, octaves: [u8; 2]) -> Recipe {
        let [lower, upper] = self.0;
        Recipe::new([
            Voice::Start(Note::new(lower.root, octaves[0])),
            Voice::from_voice(0, lower.step),
            Voice::Start(Note::new(upper.root, octaves[1])),
            Voice::from_voice(2, upper.step),
        ])
        .expect("two independent dyads")
        .with_system(HarmonicSystem::OpenToneHarmony)
    }

    /// Low-to-high pitches, with no assumption about the gap between dyads.
    #[must_use]
    pub fn pitches(self) -> [Pitch; 4] {
        self.recipe([0, 0])
            .legacy_pitches(2)
            .try_into()
            .expect("two dyads")
    }

    /// Keyboard spelling of the two units, separated by a vertical bar.
    #[must_use]
    pub fn ascii(self) -> String {
        format!("{}|{}", self.0[0].ascii(), self.0[1].ascii())
    }

    /// Check both internal intervals, allowing independent octave placement.
    ///
    /// # Errors
    /// Rejects changed notes, order or spacing inside either dyad.
    pub fn check_spacing(self, v: VoicedChord) -> Result<(), SymbolError> {
        let [a, _, b] = v.adjacent_intervals_upward();
        if v.pitch_classes_in_voice_order() != self.pitches().map(|p| p.as_u8())
            || [a, b].map(i16::from) != self.0.map(|d| d.step.semitones)
        {
            return Err(SymbolError::DyadSpacing);
        }
        Ok(())
    }

    /// All common neighbours, by decreasing number of pure parents and
    /// then ascending shared pitch classes. These are possible derivations.
    #[must_use]
    pub fn lineages(self) -> Vec<DyadLineage> {
        let [lower, upper] = self.0.map(PcDyad::from);
        DyadSpace::default().lineages(lower, upper)
    }
}

impl DyadSpace {
    pub(super) fn lineages(&self, lower: PcDyad, upper: PcDyad) -> Vec<DyadLineage> {
        let mut paths: Vec<_> = self
            .common_neighbours(lower, upper)
            .into_iter()
            .map(|shared| DyadLineage {
                shared: shared.pcs(),
                parents: [
                    self.symbol(lower, shared).expect("formal edge"),
                    self.symbol(upper, shared).expect("formal edge"),
                ],
            })
            .collect();
        paths.sort_by_key(|path| std::cmp::Reverse(path.pure_count()));
        paths
    }
}

impl FromStr for DyadPair {
    type Err = SymbolError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (a, b) = input.split_once('|').ok_or(SymbolError::DyadSyntax)?;
        Self::new(a.parse()?, b.parse()?)
    }
}

impl fmt::Display for DyadPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}|{}", self.0[0], self.0[1])
    }
}

/// A pair of parent sets with the same complementary dyad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DyadLineage {
    /// Unordered shared pitch classes, stored in increasing order.
    pub shared: [u8; 2],
    /// Selected quintal representatives for the lower and upper dyads.
    pub parents: [OthSymbol; 2],
}

impl DyadLineage {
    /// Number of unaltered parent stacks, from zero through two.
    #[must_use]
    pub fn pure_count(self) -> usize {
        self.parents.into_iter().filter(|s| is_pure(*s)).count()
    }
}

pub(super) fn is_pure(symbol: OthSymbol) -> bool {
    matches!(
        symbol.stack().intervals_upward_mod12(),
        [7, 7, 7] | [5, 5, 5]
    )
}
