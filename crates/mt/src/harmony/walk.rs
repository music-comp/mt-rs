use super::HarmonicSpace;

/// One recorded transition between catalogue occurrences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkStep {
    /// Index before the transition.
    pub from: usize,
    /// Index after the transition.
    pub to: usize,
}

impl WalkStep {
    /// Whether this step explicitly held its current occurrence.
    pub fn is_hold(self) -> bool {
        self.from == self.to
    }
}

/// A rejected walk construction or move.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WalkError {
    /// The graph and catalogue have different sizes.
    #[error("space has {members} members but {vertices} graph vertices")]
    MismatchedSpace {
        /// Number of catalogue occurrences.
        members: usize,
        /// Number of graph vertices.
        vertices: usize,
    },
    /// An index is outside the catalogue.
    #[error("index {index} is outside a catalogue of length {len}")]
    InvalidIndex {
        /// Rejected index.
        index: usize,
        /// Catalogue length.
        len: usize,
    },
    /// A requested move has no graph edge.
    #[error("no edge from {from} to {to}")]
    NotAdjacent {
        /// Current index.
        from: usize,
        /// Requested destination.
        to: usize,
    },
}

/// A finite, caller-directed walk through an owned harmonic space.
///
/// Indices identify catalogue occurrences even when their musical content is
/// equal. The walk retains every visit, including explicit holds. The space
/// remains available for inspection throughout the walk.
///
/// ```
/// use music_comp_mt::harmony::{CommonPracticeSpace, DiatonicRelation, HarmonicWalk};
/// use music_comp_mt::scale::Mode;
///
/// let space = CommonPracticeSpace::sevenths(
///     "C".parse()?, Mode::Ionian, DiatonicRelation::OneClassApart,
/// )?;
/// let mut walk = HarmonicWalk::new(space, 1)?;
/// assert!(walk.choices().contains(&3));
/// walk.advance_to(3)?;
/// assert!(walk.hold().is_hold());
/// assert_eq!(walk.indices(), [1, 3, 3]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct HarmonicWalk<S: HarmonicSpace> {
    space: S,
    indices: Vec<usize>,
    steps: Vec<WalkStep>,
}

impl<S: HarmonicSpace> HarmonicWalk<S> {
    /// Start at a zero-based catalogue index, with no recorded steps.
    ///
    /// # Errors
    ///
    /// Returns [`WalkError::MismatchedSpace`] if graph and catalogue sizes
    /// differ, or [`WalkError::InvalidIndex`] if the start is outside the
    /// catalogue, including an empty catalogue.
    pub fn new(space: S, start: usize) -> Result<Self, WalkError> {
        let members = space.members().len();
        let vertices = space.graph().vertex_count();
        if members != vertices {
            return Err(WalkError::MismatchedSpace { members, vertices });
        }
        if start >= members {
            return Err(WalkError::InvalidIndex {
                index: start,
                len: members,
            });
        }
        Ok(Self {
            space,
            indices: vec![start],
            steps: Vec::new(),
        })
    }

    /// Borrow the original space and its relation.
    pub fn space(&self) -> &S {
        &self.space
    }

    /// The initial catalogue index.
    pub fn start_index(&self) -> usize {
        self.indices[0]
    }

    /// The most recently visited catalogue index.
    pub fn current_index(&self) -> usize {
        self.steps.last().map_or(self.start_index(), |step| step.to)
    }

    /// Borrow the original member at the current index.
    pub fn current(&self) -> &S::Member {
        &self.space.members()[self.current_index()]
    }

    /// All visits in order, including the start and every hold.
    pub fn indices(&self) -> &[usize] {
        &self.indices
    }

    /// All transitions in order. Each joins consecutive entries in [`Self::indices`].
    pub fn steps(&self) -> &[WalkStep] {
        &self.steps
    }

    /// Adjacent indices in ascending catalogue order. Isolates have no choices.
    pub fn choices(&self) -> &[usize] {
        self.space
            .graph()
            .neighbors(self.current_index())
            .expect("validated catalogue index")
    }

    /// Move across an edge and record the destination.
    ///
    /// # Errors
    ///
    /// Returns [`WalkError::InvalidIndex`] for an out-of-range destination,
    /// or [`WalkError::NotAdjacent`] when there is no edge, including a move
    /// to the current index. Errors leave the walk unchanged.
    pub fn advance_to(&mut self, destination: usize) -> Result<WalkStep, WalkError> {
        let len = self.space.members().len();
        if destination >= len {
            return Err(WalkError::InvalidIndex {
                index: destination,
                len,
            });
        }
        let from = self.current_index();
        if self.choices().binary_search(&destination).is_err() {
            return Err(WalkError::NotAdjacent {
                from,
                to: destination,
            });
        }
        Ok(self.record(destination))
    }

    /// Record another visit to the current index. A hold uses no graph edge.
    pub fn hold(&mut self) -> WalkStep {
        self.record(self.current_index())
    }

    fn record(&mut self, to: usize) -> WalkStep {
        let step = WalkStep {
            from: self.current_index(),
            to,
        };
        self.indices.push(to);
        self.steps.push(step);
        step
    }
}
