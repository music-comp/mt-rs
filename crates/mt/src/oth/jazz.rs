//! Jazz names describe pitch content and bass. They deliberately leave the
//! register, upper voice order and generating perspective to the performer.

use super::{DyadPair, OthSymbol};
use crate::note::Pitch;

/// How to choose the jazz root for an OTH symbol.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum JazzStyle {
    /// Prefer 7sus4. For other sets use the shortest exact suffix in the
    /// vocabulary, breaking ties in generating-stack order.
    #[default]
    Suspended,
    /// Interpret the sounding bass as the jazz root.
    BassAsRoot,
    /// Keep the OTH generating root even when another tone is in the bass.
    PreserveRoot,
}

impl OthSymbol {
    /// The default lead-sheet symbol, e.g. `D7sus4/C` for `C⟨5⟩`.
    #[must_use]
    pub fn jazz(self) -> String {
        self.jazz_with(JazzStyle::default())
    }

    /// Render an exact four-tone reading with a slash only when needed.
    /// Jazz accidentals use ASCII. A jazz symbol cannot recover OTH spacing.
    #[must_use]
    pub fn jazz_with(self, style: JazzStyle) -> String {
        let pcs = self.stack.pitch_classes_in_stack_order();
        let suffix_for =
            |root| suffix(pcs, root).expect("validated OTH stack with a member as root");
        let (root, quality) = match style {
            JazzStyle::BassAsRoot => (self.bass, suffix_for(self.bass.as_u8())),
            JazzStyle::PreserveRoot => (self.root, suffix_for(self.root.as_u8())),
            JazzStyle::Suspended => {
                let choices = pcs.map(suffix_for);
                let mut best = 0;
                for i in 1..4 {
                    if rank(choices[i]) < rank(choices[best]) {
                        best = i;
                    }
                }
                (self.member(best), choices[best])
            }
        };
        lead_sheet(root, quality, self.bass)
    }
}

impl DyadPair {
    /// Exact pitch content and bass. Prefer 7sus4, then the shortest
    /// available quality. Break ties in the supplied voice order.
    #[must_use]
    pub fn jazz(self) -> String {
        let pitches = self.pitches();
        let pcs = pitches.map(|p| p.as_u8());
        let (root, quality) = pitches
            .into_iter()
            .filter_map(|p| suffix(pcs, p.as_u8()).map(|quality| (p, quality)))
            .min_by_key(|(_, quality)| rank(quality))
            .expect("every disjoint dyad pair has an exact reading");
        lead_sheet(root, quality, pitches[0])
    }
}

fn rank(quality: &str) -> (bool, usize) {
    (quality != "7sus4", quality.len())
}

fn lead_sheet(root: Pitch, quality: &str, bass: Pitch) -> String {
    if root.is_enharmonic_to(&bass) {
        format!("{bass}{quality}")
    } else {
        format!("{root}{quality}/{bass}")
    }
}

// All 76 rooted interval sets in OTH, plus one exact reading per
// additional transposition class reached by disjoint dyads.
// Keys are sorted non-root semitone offsets. "add" implies no seventh.
fn suffix(pcs: [u8; 4], root: u8) -> Option<&'static str> {
    let mut offsets = pcs.map(|p| crate::note::pitch_class_distance(root, p));
    offsets.sort_unstable();
    Some(match [offsets[1], offsets[2], offsets[3]] {
        [3, 4, 11] => "maj7(#9,no5)",
        [3, 6, 9] => "dim7",
        [4, 7, 11] => "maj7",
        [1, 4, 6] => "(b5,addb9)",
        [1, 4, 7] => "(addb9)",
        [1, 4, 8] => "aug(addb9)",
        [1, 4, 9] => "6(addb9,no5)",
        [1, 5, 6] => "sus4(b5,addb9)",
        [1, 5, 7] => "sus4(addb9)",
        [1, 5, 9] => "6sus4(addb9,no5)",
        [1, 6, 7] => "5(addb9,add#11)",
        [1, 6, 8] => "aug(addb9,add#11,no3)",
        [1, 6, 9] => "6(b5,addb9,no3)",
        [1, 7, 8] => "5(addb9,addb13)",
        [1, 7, 9] => "6(addb9,no3)",
        [2, 4, 6] => "(b5,add9)",
        [2, 4, 7] => "add9",
        [2, 4, 8] => "aug(add9)",
        [2, 4, 9] => "6/9(no5)",
        [2, 4, 10] => "9(no5)",
        [2, 5, 6] => "sus4(b5,add9)",
        [2, 5, 7] => "sus4(add9)",
        [2, 5, 8] => "sus4(#5,add9)",
        [2, 5, 9] => "6sus4(add9,no5)",
        [2, 5, 10] => "9sus4(no5)",
        [2, 6, 7] => "sus2(add#11)",
        [2, 6, 8] => "sus2(#5,add#11)",
        [2, 6, 9] => "6/9(b5,no3)",
        [2, 6, 10] => "7sus2(b5)",
        [2, 7, 8] => "sus2(addb13)",
        [2, 7, 9] => "6/9(no3)",
        [2, 7, 10] => "7sus2",
        [2, 8, 9] => "6/9(#5,no3)",
        [2, 8, 10] => "7sus2(#5)",
        [3, 4, 7] => "(add#9)",
        [3, 4, 8] => "aug(add#9)",
        [3, 4, 9] => "6(add#9,no5)",
        [3, 4, 10] => "7(#9,no5)",
        [3, 5, 7] => "m(add11)",
        [3, 5, 8] => "m(#5,add11)",
        [3, 5, 9] => "m6(add11,no5)",
        [3, 5, 10] => "m7(add11,no5)",
        [3, 5, 11] => "m(maj7,add11,no5)",
        [3, 6, 7] => "m(add#11)",
        [3, 6, 8] => "m(#5,add#11)",
        [3, 6, 10] => "m7b5",
        [3, 6, 11] => "dim(maj7)",
        [3, 7, 9] => "m6",
        [3, 7, 10] => "m7",
        [3, 7, 11] => "m(maj7)",
        [3, 8, 9] => "m6(#5)",
        [3, 8, 10] => "m7(#5)",
        [3, 8, 11] => "m(maj7,#5)",
        [4, 5, 8] => "aug(add11)",
        [4, 5, 10] => "7(add11,no5)",
        [4, 5, 11] => "maj7(add11,no5)",
        [4, 6, 8] => "aug(add#11)",
        [4, 6, 9] => "6(b5)",
        [4, 6, 10] => "7(b5)",
        [4, 6, 11] => "maj7(b5)",
        [4, 7, 8] => "(addb13)",
        [4, 7, 9] => "6",
        [4, 7, 10] => "7",
        [4, 8, 9] => "6(#5)",
        [4, 8, 10] => "7(#5)",
        [4, 8, 11] => "maj7(#5)",
        [5, 6, 9] => "6sus4(b5)",
        [5, 6, 10] => "7sus4(b5)",
        [5, 6, 11] => "maj7sus4(b5)",
        [5, 7, 9] => "6sus4",
        [5, 7, 10] => "7sus4",
        [5, 7, 11] => "maj7sus4",
        [5, 8, 9] => "6sus4(#5)",
        [5, 8, 10] => "7sus4(#5)",
        [5, 8, 11] => "maj7sus4(#5)",
        [6, 7, 10] => "7(#11,no3)",
        [6, 7, 11] => "maj7(#11,no3)",
        [6, 8, 10] => "7(#5,#11,no3)",
        [6, 8, 11] => "maj7(#5,#11,no3)",
        _ => return None,
    })
}
