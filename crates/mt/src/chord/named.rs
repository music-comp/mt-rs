//! One written vocabulary for generation, ordered reading and identification.
use super::{Number, Quality, Stack, StackStep};
use crate::{interval::Interval, note::Pitch};
use music_comp_discrete_maths::finite::rooted_steps;
use std::sync::LazyLock;

const MAJOR: StackStep = StackStep::third(4);
const MINOR: StackStep = StackStep::third(3);
const DIM: StackStep = StackStep::third(2);
const AUG: StackStep = StackStep::third(5);
const SECOND: StackStep = StackStep::new(1, 2);
const FOURTH: StackStep = StackStep::fourth(5);

// Each row extends an unaltered base one written interval at a time.
// A major seventh token can request a different third step.
pub(super) fn steps(quality: Quality, number: Number) -> &'static [StackStep] {
    use Number::*;
    use Quality::*;
    let row: &'static [StackStep] = match (quality, number) {
        (Suspended2, _) => &[SECOND, FOURTH, MINOR],
        (Suspended4, _) => &[FOURTH, SECOND, MINOR],
        (Dominant, MajorSeventh) | (Major, _) => &[MAJOR, MINOR, MAJOR, MINOR, MINOR, MAJOR],
        (Dominant, _) => &[MAJOR, MINOR, MINOR, MAJOR, MINOR, MAJOR],
        (Minor, MajorSeventh) => &[MINOR, MAJOR, MAJOR],
        (Minor, _) => &[MINOR, MAJOR, MINOR, MAJOR, MINOR, MAJOR],
        (Augmented, MajorSeventh) => &[MAJOR, MAJOR, MINOR],
        (Augmented, _) => &[MAJOR, MAJOR, DIM, MAJOR, MINOR, MAJOR],
        (Diminished | HalfDiminished, MajorSeventh) => &[MINOR, MINOR, AUG],
        (Diminished, _) => &[MINOR, MINOR, MINOR, AUG, MINOR, MAJOR],
        (HalfDiminished, _) => &[MINOR, MINOR, MAJOR, MAJOR, MINOR, MAJOR],
    };
    &row[..match realised_number(quality, number) {
        Triad => 2,
        Seventh | MajorSeventh => 3,
        Ninth => 4,
        Eleventh => 5,
        Thirteenth => 6,
    }]
}

pub(super) fn realised_number(quality: Quality, number: Number) -> Number {
    match (quality, number) {
        (Quality::Suspended2 | Quality::Suspended4, n) if n != Number::Seventh => Number::Triad,
        _ => number,
    }
}

pub(super) fn intervals(steps: &[StackStep]) -> Vec<Interval> {
    steps
        .iter()
        .map(|s| Interval::from_semitone(s.semitones as u8).expect("small named interval"))
        .collect()
}

pub(super) struct Pattern {
    pub quality: Quality,
    pub number: Number,
    pub steps: &'static [StackStep],
    pub gaps: Vec<u8>,
    pub rooted: Vec<u32>,
}

// Retain the first spelling of each alias, including Major/Seventh,
// Major/Triad and Diminished/Triad. Never infer a named root from PC order.
static VOCABULARY: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
    use Number::*;
    use Quality::*;
    let mut patterns: Vec<Pattern> = Vec::new();
    for quality in [
        Major,
        Minor,
        Augmented,
        Diminished,
        HalfDiminished,
        Dominant,
        Suspended2,
        Suspended4,
    ] {
        for number in [Triad, Seventh, MajorSeventh, Ninth, Eleventh, Thirteenth] {
            let steps = steps(quality, number);
            if patterns.iter().any(|p| p.steps == steps) {
                continue;
            }
            let recipe = Stack::new(Pitch::from_u8(0), steps.iter().copied()).expect("named steps");
            let pcs = recipe.pitch_classes();
            let rooted = signature(&pcs, 0);
            let gaps = steps.iter().map(|s| s.semitones as u8).collect();
            patterns.push(Pattern {
                quality,
                number,
                steps,
                gaps,
                rooted,
            });
        }
    }
    patterns
});

pub(super) fn patterns() -> &'static [Pattern] {
    &VOCABULARY
}

pub(super) fn signature(pcs: &[u8], index: usize) -> Vec<u32> {
    let others: Vec<_> = pcs
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != index)
        .map(|(_, pc)| u32::from(*pc))
        .collect();
    rooted_steps(12, pcs[index].into(), &others).expect("positive period")
}
