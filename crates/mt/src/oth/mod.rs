//! Open Tone Harmony (OTH) takes the tetrad as its basic chord. In a tetrad
//! symbol, the brackets describe the generating stack of fourths (quartal)
//! or fifths (quintal). The optional slash selects the sounding bass from
//! the four positions in the inversion cycle.
//!
//! ```
//! use music_comp_mt::oth::{JazzStyle, OthSymbol};
//! let chord: OthSymbol = "C<5>/A".parse()?;
//! assert_eq!(chord.to_string(), "C⟨5⟩/A");
//! assert_eq!(chord.voicing(3)?.pitches(), [57, 62, 72, 79]);
//! assert_eq!(chord.interval_name(), "<7,7,7>");
//! assert_eq!(chord.jazz(), "D7sus4/A");
//! assert_eq!(chord.jazz_with(JazzStyle::BassAsRoot), "Am7(add11,no5)");
//! assert_eq!(chord.jazz_with(JazzStyle::PreserveRoot), "C6/9(no3)/A");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod chord_action;
mod dyad;
mod dyad_sequence;
mod dyad_space;
mod harmonic_connection;
mod harmonic_return;
mod held_dyad_space;
mod identify;
mod jazz;
mod reading_frames;
mod voicing_space;
pub use chord_action::{ActionError, ChordAction, SlotPairing, SlotPermutation};
pub use dyad::{Dyad, DyadLineage, DyadPair};
pub use dyad_sequence::{Connector, DyadEvent, DyadReading, DyadSequence, SequenceError};
pub use dyad_space::{DyadSpace, PcDyad};
pub use harmonic_connection::{
    FixedIndexRegister, HarmonicComparison, HarmonicConnection, HarmonicError, HarmonicRoute,
    HarmonicRule, HarmonicTrace, RegisteredComparison, RegisteredConnection, RegisteredRoute,
    RegisteredTrace, RouteDirection, RoutePolicy,
};
pub use harmonic_return::{
    ClosedHarmonicWalk, FramedReturns, HarmonicReturn, LocalLabels, LocalReturnMap, ReturnMap,
    ReturnTree,
};
pub use held_dyad_space::{HeldDyadError, HeldDyadSpace};
pub use identify::{NaturalScale, OthReading};
pub use jazz::JazzStyle;
pub use reading_frames::{IndexedDyad, ReadingFrame};
pub use voicing_space::{VoicingError, VoicingOrigin, VoicingSpace, VoicingState};

use crate::chord::{HarmonicSystem, Stack};
use crate::note::Pitch;
use crate::quintal::{t1, t_minus1, PcStack, QuintalError, StackError, StackKind, VoicedChord};
use std::{fmt, str::FromStr};

/// Failure to read, name or realize an OTH chord.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SymbolError {
    /// Malformed brackets, root, alteration or bass token.
    #[error("expected an OTH symbol such as C⟨5 ♭3 ♭4⟩/A♭ or C<5 b3 b4>/Ab")]
    Syntax,
    /// Malformed square-bracket notation.
    #[error("expected a dyad such as G[4] or a pair such as G[4]|B[4]")]
    DyadSyntax,
    /// Neither family admits this upward interval.
    #[error("not a formal OTH order or dyad pair (dyad step {0} outside 4–8 semitones)")]
    DyadStep(u8),
    /// The physical voicing does not realise the two directed intervals.
    #[error("notes or spacing within a dyad do not match the dyad symbol")]
    DyadSpacing,
    /// The altered members fail stack validation.
    #[error(transparent)]
    Stack(#[from] StackError),
    /// A slash must select an existing chord tone.
    #[error("bass pitch class {0} is not in this stack")]
    Bass(u8),
    /// The input or requested register cannot be represented.
    #[error(transparent)]
    Voice(#[from] QuintalError),
    /// The pitches do not form one of the eight formal OTH voicings.
    #[error("not an OTH stack or inversion in this spacing")]
    OutsideCycle,
}

/// A named stack and a sounding bass, independent of absolute register.
///
/// Construct from an explicit [`PcStack`] to retain its identity even if other
/// traversals of the same set exist. Parsing retains written pitch spellings.
/// Display normalizes alteration order and omits a redundant root bass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OthSymbol {
    stack: PcStack,
    root: Pitch,
    bass: Pitch,
}

/// Require a single OTH chain and preserve the starting spelling.
/// Written octave and system annotation are omitted.
impl TryFrom<&crate::chord::Recipe> for OthSymbol {
    type Error = crate::quintal::OthStackError;
    fn try_from(recipe: &crate::chord::Recipe) -> Result<Self, Self::Error> {
        let (stack, _) = recipe.as_stack().ok_or(Self::Error::NotChain)?;
        Self::try_from(&stack)
    }
}

/// Check the exact generating recipe and preserve its spelled root as bass.
/// Context labels neither enable nor prevent conversion.
impl TryFrom<&Stack> for OthSymbol {
    type Error = crate::quintal::OthStackError;
    fn try_from(stack: &Stack) -> Result<Self, Self::Error> {
        Ok(Self {
            stack: PcStack::try_from(stack)?,
            root: stack.root(),
            bass: stack.root(),
        })
    }
}

impl From<PcStack> for OthSymbol {
    fn from(stack: PcStack) -> Self {
        let root = Pitch::from_u8(stack.pitch_classes_in_stack_order()[0]);
        Self {
            stack,
            root,
            bass: root,
        }
    }
}

impl OthSymbol {
    /// Generating recipe with the original root spelling and OTH context.
    /// The bass and register belong to the voicing and are omitted.
    pub fn recipe(self) -> Stack {
        Stack::new(self.root, self.stack.steps())
            .expect("three OTH steps")
            .with_system(HarmonicSystem::OpenToneHarmony)
    }
    /// Open voices at the given written root octave. Slash bass and inversion
    /// are separate placement decisions. Use [Self::voicing] for those.
    pub fn voice_recipe(self, root_octave: u8) -> crate::chord::Recipe {
        self.recipe().recipe(root_octave)
    }

    /// The generating traversal, before inversion.
    #[must_use]
    pub fn stack(self) -> PcStack {
        self.stack
    }

    /// The written generating root.
    #[must_use]
    pub fn root(self) -> Pitch {
        self.root
    }

    /// The sounding bass, equal to the root for an uninverted stack.
    #[must_use]
    pub fn bass(self) -> Pitch {
        self.bass
    }

    /// Select a stack member by pitch class, spelling it in fourths or fifths.
    ///
    /// # Errors
    /// Returns [`SymbolError::Bass`] for a nonmember (including values above 11).
    pub fn with_bass(self, pc: u8) -> Result<Self, SymbolError> {
        let i = self
            .stack
            .pitch_classes_in_stack_order()
            .iter()
            .position(|&x| x == pc)
            .ok_or(SymbolError::Bass(pc))?;
        Ok(Self {
            bass: self.member(i),
            ..self
        })
    }

    fn member(self, i: usize) -> Pitch {
        self.open_pitches()[i]
    }

    /// Rootless generating intervals, independent of bass and register.
    #[must_use]
    pub fn interval_name(self) -> String {
        let [a, b, c] = self.stack.intervals_upward_mod12();
        format!("<{a},{b},{c}>")
    }

    /// Keyboard-friendly spelling, e.g. `C<5 b3 b4>/Ab`.
    #[must_use]
    pub fn ascii(self) -> String {
        let (family, step) = match self.stack.kind() {
            StackKind::Quintal => ('5', 7),
            StackKind::Quartal => ('4', 5),
        };
        let mut name = format!("{}<{family}", self.root);
        // A changed inner member affects two adjacent steps. Integrate the
        // step deviations to recover the displacements of individual members.
        let deviations = self
            .stack
            .intervals_upward_mod12()
            .map(|gap| i64::from(gap) - step);
        let displacements = music_comp_discrete_maths::traversal::integrate(0, deviations)
            .expect("validated stack deviations fit");
        for (i, delta) in displacements.into_iter().enumerate() {
            if delta != 0 {
                name.push(' ');
                name.push_str(
                    &if delta < 0 { "b" } else { "#" }.repeat(delta.unsigned_abs() as usize),
                );
                name.push(['2', '3', '4'][i]);
            }
        }
        name.push('>');
        if !self.bass.is_enharmonic_to(&self.root) {
            name.push('/');
            name.push_str(&self.bass.to_string());
        }
        name
    }

    /// Realize the exact inversion with its **bass** in a scientific octave.
    ///
    /// # Errors
    /// Returns a MIDI range error if the requested voicing would overflow.
    pub fn voicing(self, bass_octave: i8) -> Result<VoicedChord, SymbolError> {
        // Run the library's cycle in a safe register, then move all voices
        // together. An intermediate root may be out of range at the target.
        let r = 48 + self.root.as_u8();
        let pitches = crate::quintal::physical_stack(i16::from(r), self.stack.steps());
        let mut v = VoicedChord::from_signed(pitches)?;
        let advance = match self.stack.kind() {
            StackKind::Quintal => t1,
            StackKind::Quartal => t_minus1,
        };
        for _ in 0..4 {
            if v.pitches()[0] % 12 == self.bass.as_u8() {
                let target = 12 * (i64::from(bass_octave) + 1) + i64::from(self.bass.as_u8());
                let shifted = music_comp_discrete_maths::geometry::align(
                    v.pitches().map(i64::from),
                    0,
                    target,
                    0..=127,
                )
                .map_err(crate::quintal::geometry_error)?;
                return Ok(VoicedChord::from_signed(shifted.map(|p| p as i16))?);
            }
            v = advance(&v)?;
        }
        Err(SymbolError::OutsideCycle)
    }
}

/// Recognize the exact spacing up to a common octave shift. When a set admits
/// multiple generators, prefer a literal open stack, then the library's
/// selected quintal traversal and its paired dual. Use an explicit stack to
/// retain a different compositional interpretation.
impl TryFrom<VoicedChord> for OthSymbol {
    type Error = SymbolError;
    fn try_from(v: VoicedChord) -> Result<Self, SymbolError> {
        let name = Self::from_voice_order(v.pitch_classes_in_voice_order())?;
        name.check_spacing(v)?;
        Ok(name)
    }
}

impl fmt::Display for OthSymbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            &self
                .ascii()
                .replace('<', "⟨")
                .replace('>', "⟩")
                .replace('b', "♭")
                .replace('#', "♯"),
        )
    }
}

impl FromStr for OthSymbol {
    type Err = SymbolError;
    fn from_str(input: &str) -> Result<Self, SymbolError> {
        use SymbolError::Syntax;
        let input = input.trim();
        let (root, body, tail) = if let Some((root, rest)) = input.split_once('⟨') {
            let (body, tail) = rest.split_once('⟩').ok_or(Syntax)?;
            (root, body, tail)
        } else {
            let (root, rest) = input.split_once('<').ok_or(Syntax)?;
            let (body, tail) = rest.split_once('>').ok_or(Syntax)?;
            (root, body, tail)
        };
        let root = Pitch::try_parse(root).ok_or(Syntax)?;
        let mut tokens = body.split_whitespace();
        let (kind, step) = match tokens.next() {
            Some("5") => (StackKind::Quintal, 7),
            Some("4") => (StackKind::Quartal, 5),
            _ => return Err(Syntax),
        };
        let mut delta = [0i8; 4];
        for token in tokens {
            let mut chars = token.chars();
            let i = match chars.next_back() {
                Some('2') => 1,
                Some('3') => 2,
                Some('4') => 3,
                _ => return Err(Syntax),
            };
            if delta[i] != 0 {
                return Err(Syntax);
            }
            delta[i] = match chars.as_str() {
                "b" | "♭" => -1,
                "bb" | "♭♭" => -2,
                "#" | "♯" => 1,
                "##" | "♯♯" => 2,
                _ => return Err(Syntax),
            };
        }
        let displacements = [delta[1], delta[2], delta[3]].map(i64::from);
        let changes = music_comp_discrete_maths::traversal::differences(0, displacements)
            .expect("bounded member displacements");
        let gaps = changes.map(|change| u8::try_from(step + change).expect("bounded raw step"));
        let stack = PcStack::from_intervals(kind, root.as_u8(), gaps)?;
        let mut symbol = Self {
            stack,
            root,
            bass: root,
        };
        if !tail.is_empty() {
            let bass = Pitch::try_parse(tail.strip_prefix('/').ok_or(Syntax)?).ok_or(Syntax)?;
            if !stack.pitch_classes_in_stack_order().contains(&bass.as_u8()) {
                return Err(SymbolError::Bass(bass.as_u8()));
            }
            if !root.is_enharmonic_to(&bass) {
                symbol.bass = bass;
            }
        }
        Ok(symbol)
    }
}
