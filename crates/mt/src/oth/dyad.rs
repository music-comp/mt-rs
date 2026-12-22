//! Two-note stacks and possible sources for independently borrowed pairs.

use super::{identify::spell, OthSymbol, SymbolError};
use crate::note::{pitch_class_distance, transpose_pitch_class, NoteLetter, Pitch};
use crate::quintal::{enumerate_all, PcChord, StackKind, VoicedChord};
use std::{collections::BTreeMap, fmt, str::FromStr, sync::LazyLock};

/// One oriented fourth or fifth, possibly altered at the second member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dyad {
    root: Pitch,
    kind: StackKind,
    step: u8,
}

impl Dyad {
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
        Ok(Self { root, kind, step })
    }

    /// Spell both notes in the selected family.
    #[must_use]
    pub fn pitches(self) -> [Pitch; 2] {
        let stride = match self.kind {
            StackKind::Quartal => 3,
            StackKind::Quintal => 4,
        };
        let letter = NoteLetter::from_index(self.root.letter as u8 + stride);
        [
            self.root,
            spell(
                letter,
                transpose_pitch_class(self.root.as_u8(), i64::from(self.step)),
            ),
        ]
    }

    /// Keyboard spelling, e.g. `C[5 b2]`.
    #[must_use]
    pub fn ascii(self) -> String {
        let body = match (self.kind, self.step) {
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

    fn neighbours(self) -> &'static BTreeMap<[u8; 2], OthSymbol> {
        let mut key = self.pitches().map(|p| p.as_u8());
        key.sort_unstable();
        &PARENTS[&key]
    }

    /// One selected quintal symbol per parent set, pure stacks first.
    /// The dyad must be a formal pair in the parent, in either orientation.
    #[must_use]
    pub fn parents(self) -> Vec<OthSymbol> {
        let mut parents: Vec<_> = self.neighbours().values().copied().collect();
        parents.sort_by_key(|s| !is_pure(*s));
        parents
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
        Ok(Self { root, kind, step })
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
        PcChord::new(pair.pitches().map(|p| p.as_u8()))?;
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

    /// Low-to-high pitches, with no assumption about the gap between dyads.
    #[must_use]
    pub fn pitches(self) -> [Pitch; 4] {
        let [[a, b], [c, d]] = self.0.map(Dyad::pitches);
        [a, b, c, d]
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
            || [a, b] != self.0.map(|d| d.step)
        {
            return Err(SymbolError::DyadSpacing);
        }
        Ok(())
    }

    /// All common neighbours, by decreasing number of pure parents and
    /// then ascending shared pitch classes. These are possible derivations.
    #[must_use]
    pub fn lineages(self) -> Vec<DyadLineage> {
        let [lower, upper] = self.0.map(Dyad::neighbours);
        let mut paths = Vec::new();
        for (&shared, &first) in lower {
            if let Some(&second) = upper.get(&shared) {
                paths.push(DyadLineage {
                    shared,
                    parents: [first, second],
                });
            }
        }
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

fn is_pure(symbol: OthSymbol) -> bool {
    matches!(
        symbol.stack().intervals_upward_mod12(),
        [7, 7, 7] | [5, 5, 5]
    )
}

// A legal stack visits cyclic ranks 0,2,1,3 up to rotation. Its two
// opposite-rank pairs survive inversion, duality and generator ambiguity.
type Neighbours = BTreeMap<[u8; 2], OthSymbol>;
static PARENTS: LazyLock<BTreeMap<[u8; 2], Neighbours>> = LazyLock::new(|| {
    let mut graph = BTreeMap::<_, Neighbours>::new();
    for chord in enumerate_all() {
        let [u, v, w, x] = chord.pcs();
        let symbol = OthSymbol::from(chord.quintal_stack().expect("enumerated legal set"));
        graph.entry([u, w]).or_default().insert([v, x], symbol);
        graph.entry([v, x]).or_default().insert([u, w], symbol);
    }
    graph
});
