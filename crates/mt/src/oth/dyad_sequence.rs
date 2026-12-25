//! Ordered observations and evidence for comparisons across time.

use super::{dyad::is_pure, DyadLineage, DyadSpace, OthSymbol, PcDyad};
use crate::quintal::PcChord;
use music_comp_discrete_maths::sequence::{pairs_within, strided_pairs};
use std::{num::NonZeroUsize, ops::Range};

/// Invalid event data, selection or generating stack.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SequenceError {
    /// A supplied half-open span is empty or reversed.
    #[error("event {index} has an empty or reversed span")]
    InvalidSpan {
        /// Zero-based event index.
        index: usize,
    },
    /// A selected event does not exist.
    #[error("event index {index} is outside a sequence of length {len}")]
    Index {
        /// Invalid index.
        index: usize,
        /// Number of events.
        len: usize,
    },
    /// Selected indices must be strictly increasing.
    #[error("event indices {indices:?} must be strictly increasing")]
    Order {
        /// Selected indices.
        indices: [usize; 2],
    },
    /// A generating pitch lies outside 0 through 11.
    #[error("pitch class {value} at source index {index} is out of range")]
    Pitch {
        /// Zero-based source index.
        index: usize,
        /// Invalid pitch class.
        value: u8,
    },
    /// Consecutive source positions cannot form a formal dyad.
    #[error("cannot form a dyad at source indices {indices:?}")]
    Pair {
        /// Source positions in traversal order.
        indices: [usize; 2],
    },
}

/// One supplied attack, with optional duration and part evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DyadEvent {
    /// The observed unordered pair.
    pub dyad: PcDyad,
    /// Nonempty half-open span in caller-defined common ticks, if known.
    pub span: Option<Range<u64>>,
    /// Caller-supplied part identifier, if known.
    pub part: Option<u32>,
}

/// Events in supplied order, with validated spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DyadSequence {
    events: Vec<DyadEvent>,
}

impl DyadSequence {
    /// Retain dyads in order, with unknown timing and part information.
    #[must_use]
    pub fn new(dyads: impl IntoIterator<Item = PcDyad>) -> Self {
        Self {
            events: dyads
                .into_iter()
                .map(|dyad| DyadEvent {
                    dyad,
                    span: None,
                    part: None,
                })
                .collect(),
        }
    }

    /// Retain supplied events without sorting or merging.
    ///
    /// # Errors
    /// Returns InvalidSpan for the first empty or reversed span.
    pub fn from_events(events: impl IntoIterator<Item = DyadEvent>) -> Result<Self, SequenceError> {
        let events = events
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                if event.span.as_ref().is_some_and(|s| s.start >= s.end) {
                    Err(SequenceError::InvalidSpan { index })
                } else {
                    Ok(event)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { events })
    }

    /// Borrow the original observations in source order.
    #[must_use]
    pub fn events(&self) -> &[DyadEvent] {
        &self.events
    }

    fn select(&self, indices: [usize; 2]) -> Result<[&DyadEvent; 2], SequenceError> {
        for index in indices {
            if index >= self.events.len() {
                return Err(SequenceError::Index {
                    index,
                    len: self.events.len(),
                });
            }
        }
        if indices[0] >= indices[1] {
            return Err(SequenceError::Order { indices });
        }
        Ok(indices.map(|i| &self.events[i]))
    }
}

/// A comparison of two observations, including unsuccessful formal comparisons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DyadReading {
    /// Original event indices.
    pub indices: [usize; 2],
    /// Dyads in event order.
    pub dyads: [PcDyad; 2],
    /// The chord only when this exact partition is a formal edge.
    pub chord: Option<PcChord>,
    /// Whether supplied spans overlap, or unknown if either span is missing.
    pub overlap: Option<bool>,
}

impl DyadReading {
    /// Whether the selected quintal representative is an unaltered stack.
    #[must_use]
    pub fn is_pure(self) -> bool {
        self.chord
            .and_then(|c| c.quintal_stack())
            .is_some_and(|stack| is_pure(OthSymbol::from(stack)))
    }
}

/// A possible shared dyad and its actual occurrences between observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connector {
    /// Both selected parent symbols, in endpoint order.
    pub lineage: DyadLineage,
    /// All matching event indices strictly between the endpoints.
    pub between: Vec<usize>,
}

impl DyadSpace {
    /// Compare two supplied events in increasing index order.
    ///
    /// # Errors
    /// Returns the first out-of-bounds index, or Order if
    /// both indices exist and are not strictly increasing.
    pub fn analyse(
        &self,
        seq: &DyadSequence,
        indices: [usize; 2],
    ) -> Result<DyadReading, SequenceError> {
        let [a, b] = seq.select(indices)?;
        let overlap = a
            .span
            .as_ref()
            .zip(b.span.as_ref())
            .map(|(x, y)| x.start < y.end && y.start < x.end);
        Ok(DyadReading {
            indices,
            dyads: [a.dyad, b.dyad],
            chord: self.chord(a.dyad, b.dyad),
            overlap,
        })
    }

    /// Compare adjacent observations, retaining failed comparisons.
    #[must_use]
    pub fn implied_chords(&self, seq: &DyadSequence) -> Vec<DyadReading> {
        self.at_stride(seq, NonZeroUsize::MIN)
    }

    /// Compare observations at exactly the supplied index stride.
    #[must_use]
    pub fn at_stride(&self, seq: &DyadSequence, stride: NonZeroUsize) -> Vec<DyadReading> {
        strided_pairs(seq.events.len(), stride)
            .map(|indices| {
                self.analyse(seq, indices)
                    .expect("ordered in-bounds indices")
            })
            .collect()
    }

    /// Compare all observations within an explicit maximum index gap.
    #[must_use]
    pub fn within_gap(&self, seq: &DyadSequence, max_gap: usize) -> Vec<DyadReading> {
        pairs_within(seq.events.len(), max_gap)
            .map(|indices| {
                self.analyse(seq, indices)
                    .expect("ordered in-bounds indices")
            })
            .collect()
    }

    /// Find every possible connector and its occurrences strictly between endpoints.
    ///
    /// # Errors
    /// Returns the first out-of-bounds index, or Order if
    /// both indices exist and are not strictly increasing.
    pub fn connectors(
        &self,
        seq: &DyadSequence,
        indices: [usize; 2],
    ) -> Result<Vec<Connector>, SequenceError> {
        let [a, b] = seq.select(indices)?;
        Ok(self
            .lineages(a.dyad, b.dyad)
            .into_iter()
            .map(|lineage| {
                let shared = lineage.shared;
                let between = (indices[0] + 1..indices[1])
                    .filter(|&i| seq.events[i].dyad.pcs() == shared)
                    .collect();
                Connector { lineage, between }
            })
            .collect())
    }
}
