# Figured bass and bounded counterpoint

> **Held author draft for future14.** This guide teaches the planned Slice10/11 contracts, using immutable source `e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d` to establish existing types and historical repair points. Those successor packets are unissued; their changes are not accepted product behavior. Every complete Rust program below is **UNCOMPILED / UNRUN**, with static expected values. The programs require the planned Result APIs and error types, which do not exist at e0d. Reconcile accepted10/11 and final accepted13, refresh every locator and execute the complete examples before publishing this guide.

Use figured bass when you have a spelled bass line and want specified numeric intervals above each note. Use counterpoint when you already have two aligned note lines and want a report about five particular predicates. Realizing a figure does not select doublings, connect voices between chords or certify an exercise. Checking an exercise does not realize figures or invent missing notes.

The existing public modules are `music_comp_mt::figured_bass` and `music_comp_mt::counterpoint` ([historical exposure](../../../../crates/mt/src/lib.rs#L39)). The signatures this draft targets are:

```text
realize(&[Note], &[Vec<Figure>], Pitch, Mode)
    -> Result<Vec<Realization>, FiguredBassError>
check_first_species(&[Note], &[Note])
    -> Result<CounterpointResult, CounterpointError>
```

Programs G10-1 through G10-3 need the library with no optional features; G10-4 needs library feature `serde` and the consumer dependency `serde_json = "1"`. The package is `music-comp-mt`; the Rust import is `music_comp_mt` ([historical manifest](../../../../crates/mt/Cargo.toml#L1)). Each block is a complete independent `main.rs`, not a fragment to concatenate. Successful execution would produce no output: its assertions express the expected result. No execution is claimed here.

## Realize written intervals without losing their spelling

Construct `Note` from its written letter, signed accidental and octave. `Pitch::new(F, 2)` is F double sharp; `Note::new(..., 4)` retains written octave 4. In these APIs `Note.octave` is `u8`, accidental is `i8`, and `absolute_semitones()` is a signed `i16` sound coordinate. Scientific C4 is 60 and C3 is 48. Symbolic Notes can exceed MIDI's 0–127 range. Preserve the full Note when spelling or register matters: a pitch class discards both octave and distinctions such as E4 versus Fb4. `Note`'s current Display omits the octave, so the examples assert full Notes and sound values ([historical Note contract](../../../../crates/mt/src/note/mod.rs#L18), [letter/Pitch representation](../../../../crates/mt/src/note/pitch.rs#L25)).

A `Figure { interval, accidental }` requests a whole positive interval number, 1–255. Count letters from the bass, including the bass as 1; compound numbers retain their octaves. The accidental is a signed semitone **delta from that target letter's key/mode default**. In D Ionian the third above D4 is F#4: deltas 0, +1 and −1 therefore mean F#4, F-double-sharp4 and F-natural4. They are not three glyph categories named natural, sharp and flat.

The key supplies one default accidental for each of seven letters. Planned realization supports Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian, HarmonicMinor and **ascending** MelodicMinor. PentatonicMajor, PentatonicMinor, Blues, Chromatic and WholeTone are unsupported for this operation, even though they are valid library modes elsewhere. `ScaleType::Octatonic` does not imply a `Mode::Octatonic` variant ([historical modes](../../../../crates/mt/src/scale/mode.rs#L53), [patterns](../../../../crates/mt/src/scale/mod.rs#L184)). The chosen bass need not itself be in the key: its written letter determines the interval, rather than a chromatic approximation from an absent scale degree.

Shorthand matches the **complete supplied list of numbers**, ignoring request order while retaining each explicit delta. Implied numbers have delta 0:

| Complete request numbers | Resolved upper interval numbers |
| --- | --- |
| empty; 3; 5; 3,5 | 3,5 |
| 6; 3,6 | 3,6 |
| 4,6 | 4,6 |
| 7; 3,5,7 | 3,5,7 |
| 5,6; 3,5,6 | 3,5,6 |
| 3,4; 3,4,6 | 3,4,6 |
| 2; 2,4; 2,4,6 | 2,4,6 |
| Every other distinct positive complete list | Exactly that list, numerically sorted |

Thus [4] requests one fourth, [10] one tenth, and [53] one fifty-third. [3,4,10] does not acquire a sixth. A 6/4 above G3 in C gives exactly C4 and E4, two upper voices. The historical generic implied-third helper and its three-voice coverage expectation are repair targets, not the rule taught here ([old helper](../../../../crates/mt/src/figured_bass/mod.rs#L70), [old coverage assertion](../../../../crates/mt/tests/coverage.rs#L715)).

G10-1 checks that ordinary 6/4, then keeps deltas attached when the request arrives as altered 6 then altered 4. Cb4 and E#4 sound at 59 and 65, both above G3 at 55. The result is in **numeric interval order**. It need not ascend acoustically: a sufficiently raised third can sound above a fifth, and distinct requested intervals may sound equal. Every individual returned upper Note must still sound strictly above its bass. No sound-based sorting or deduplication follows.

```rust
use music_comp_mt::figured_bass::{realize, Figure};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure { interval, accidental }
}
fn sounds(notes: &[Note]) -> Vec<i16> {
    notes.iter().map(Note::absolute_semitones).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{A, C, E, F, G};
    let key_c = Pitch::new(C, 0);
    let bass = [n(G, 0, 3)];
    let plain = realize(&bass, &[vec![f(6, 0), f(4, 0)]], key_c, Mode::Ionian)?;
    assert_eq!(plain[0].bass, bass[0]);
    assert_eq!(plain[0].upper_voices, vec![n(C, 0, 4), n(E, 0, 4)]);
    assert_eq!(sounds(&plain[0].upper_voices), vec![60, 64]);

    let altered = realize(&bass, &[vec![f(6, 1), f(4, -1)]], key_c, Mode::Ionian)?;
    assert_eq!(altered[0].upper_voices, vec![n(C, -1, 4), n(E, 1, 4)]);
    assert_eq!(sounds(&altered[0].upper_voices), vec![59, 65]);
    // Numeric fourth then sixth; explicit deltas remain attached after reordering.
    assert!(altered[0].upper_voices.iter().all(|v| v.absolute_semitones() > 55));

    for (delta, accidental, sound) in [(0, 1, 66), (1, 2, 67), (-1, 0, 65)] {
        let result = realize(
            &[n(NoteLetter::D, 0, 4)], &[vec![f(3, delta)]],
            Pitch::new(NoteLetter::D, 0), Mode::Ionian,
        )?;
        assert_eq!(result[0].upper_voices, vec![n(F, accidental, 4), n(A, 0, 4)]);
        assert_eq!(sounds(&result[0].upper_voices), vec![sound, 69]);
    }

    let reverse = realize(&[n(C, 0, 4)], &[vec![f(5, 0), f(3, 12)]], key_c, Mode::Ionian)?;
    assert_eq!(reverse[0].upper_voices, vec![n(E, 12, 4), n(G, 0, 4)]);
    assert_eq!(sounds(&reverse[0].upper_voices), vec![76, 67]);
    let tied = realize(&[n(C, 0, 4)], &[vec![f(10, 0), f(3, 12)]], key_c, Mode::Ionian)?;
    assert_eq!(tied[0].upper_voices, vec![n(E, 12, 4), n(E, 0, 5)]);
    assert_eq!(sounds(&tied[0].upper_voices), vec![76, 76]);

    let compound = realize(&[n(C, 0, 0)], &[vec![f(255, 0)]], key_c, Mode::Ionian)?;
    assert_eq!(compound[0].upper_voices, vec![n(E, 0, 36)]);
    assert_eq!(sounds(&compound[0].upper_voices), vec![448]);
    Ok(())
}
```

The 255th example counts 254 letter steps from C0: 36 full seven-letter cycles plus two steps gives E36, sound 448. It is a symbolic result; sending it to MIDI requires a separate checked conversion. An extremely large requested written octave or final accidental can fail even though the interval number itself is valid.

## Handle requests as a whole, with deterministic failures

Planned `realize` borrows both inputs, preserves every bass verbatim and returns a whole vector or an error. It neither truncates mismatched lines nor returns a successful prefix. Check these phases when explaining an unexpected diagnostic:

1. Compare the two outer lengths.
2. Reject an unsupported mode, including for two empty inputs. Supported empty inputs return an empty vector.
3. Visit lists in bass order. Within each list, reject its first zero in original request order; only after that pass reject its first repeated number's second occurrence. Deltas do not make repeated numbers distinct. Finish all lists before physical realization.
4. Realize bass positions in order and resolved intervals numerically. For each tone check final accidental representability, then written octave representability, then strict sound above bass.

This is per-list zero-then-duplicate validation. An earlier list's duplicate can precede a later list's zero; a later raw fault can precede an earlier physical equal-sound failure. Indices in raw errors are zero-based original input indices. Physical errors identify the resolved interval number, including an implied one.

| Known planned error | Useful caller interpretation |
| --- | --- |
| `LengthMismatch { bass_notes, figures }` | Supply one figure list per bass Note. |
| `UnsupportedKeyMode(Mode)` | Select one of the nine seven-letter contexts above. |
| `InvalidInterval { bass_index, figure_index, interval }` | A raw zero is not a positive interval. |
| `DuplicateInterval { bass_index, figure_index, interval }` | Remove the repeated number; do not silently merge deltas. |
| `AccidentalOutOfRange { bass_index, interval, accidental }` | The final signed accidental cannot fit `i8`. |
| `OctaveOutOfRange { bass_index, interval, octave }` | The requested written octave cannot fit `u8`. |
| `NotAboveBass { bass_index, interval, bass_semitones, upper_semitones }` | The exact spelling/register sounds equal to or below the bass. |

No octave is added to rescue an equal-sound B#3-to-C4 second. No respelling, clamping or fallback key rescues a request. Both planned error enums implement standard `Error`/Display and are `#[non_exhaustive]`; external matches need a fallback. G10-2 handles expected errors explicitly and propagates unexpected ones. It also distinguishes accidental failure from a simultaneous octave failure: a second above B255 in D Ionian requests C256 with accidental +128, so accidental failure wins.

```rust
use music_comp_mt::figured_bass::{realize, Figure, FiguredBassError};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn f(interval: u8, accidental: i8) -> Figure {
    Figure { interval, accidental }
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{B, C, D};
    let key = Pitch::new(C, 0);
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[], key, Mode::Chromatic),
        Err(FiguredBassError::LengthMismatch { bass_notes: 1, figures: 0 })
    ));
    assert!(matches!(
        realize(&[], &[], key, Mode::Chromatic),
        Err(FiguredBassError::UnsupportedKeyMode(Mode::Chromatic))
    ));
    assert!(realize(&[], &[], key, Mode::Ionian)?.is_empty());
    // Within one list, its zero pass precedes its duplicate pass.
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[vec![f(3, 0), f(3, 1), f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 0, figure_index: 2, interval: 0 })
    ));
    // Lists are visited in order: an earlier duplicate precedes a later zero.
    assert!(matches!(
        realize(&[n(C, 0, 4), n(C, 0, 4)], &[vec![f(3, 0), f(3, 1)], vec![f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::DuplicateInterval { bass_index: 0, figure_index: 1, interval: 3 })
    ));
    // All lists are preflighted before the earlier unison's physical failure.
    assert!(matches!(
        realize(&[n(C, 0, 4), n(C, 0, 4)], &[vec![f(1, 0)], vec![f(0, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 1, figure_index: 0, interval: 0 })
    ));
    // F's D-major default is +1: +127 would require accidental +128.
    assert!(matches!(
        realize(&[n(D, 0, 4)], &[vec![f(3, 127)]], Pitch::new(D, 0), Mode::Ionian),
        Err(FiguredBassError::AccidentalOutOfRange { bass_index: 0, interval: 3, accidental: 128 })
    ));
    // Here accidental fails before the also-invalid written octave 256.
    assert!(matches!(
        realize(&[n(B, 0, 255)], &[vec![f(2, 127)]], Pitch::new(D, 0), Mode::Ionian),
        Err(FiguredBassError::AccidentalOutOfRange { bass_index: 0, interval: 2, accidental: 128 })
    ));
    assert!(matches!(
        realize(&[n(B, 0, 255)], &[vec![f(2, 0)]], key, Mode::Ionian),
        Err(FiguredBassError::OctaveOutOfRange { bass_index: 0, interval: 2, octave: 256 })
    ));
    // Written C4 above B#3 is the same sound, so no octave is silently added.
    match realize(&[n(B, 1, 3)], &[vec![f(2, 0)]], key, Mode::Ionian) {
        Err(FiguredBassError::NotAboveBass {
            bass_index: 0, interval: 2, bass_semitones: 60, upper_semitones: 60,
        }) => {}
        Err(other) => return Err(other.into()), // Includes future non_exhaustive variants.
        Ok(_) => return Err("expected an equal-sound NotAboveBass error".into()),
    }
    // The first physical error follows resolved numeric order, not request order.
    assert!(matches!(
        realize(&[n(C, 0, 4)], &[vec![f(5, -128), f(3, -128)]], key, Mode::Ionian),
        Err(FiguredBassError::NotAboveBass {
            bass_index: 0, interval: 3, bass_semitones: 60, upper_semitones: -64,
        })
    ));
    Ok(())
}
```

The old e0d `realize` instead returns a Vec and takes the minimum length; it has no `FiguredBassError`. Its PC-based spelling and compound-register behavior must not be treated as evidence that this successor program passes ([historical boundary](../../../../crates/mt/src/figured_bass/mod.rs#L26), [historical tests](../../../../crates/mt/tests/figured_bass/test_figured_bass.rs#L14)).

## Check two aligned lines and interpret the five predicates

Supply one Note per position in each line. Unequal lengths are a planned `CounterpointError::LengthMismatch { cantus_firmus, counterpoint }`; equal empty inputs give a valid empty report. Every equal-length symbolic pair is analyzable without MIDI conversion. A musically problematic pair returns **`Ok(CounterpointResult)`**, with `valid == violations.is_empty()`. Use `?` for input-shape failure, then inspect the report.

Written quality and sounding side answer different questions. For vertical quality, order the pair by written staff position (breaking a written-position tie by sound). Let D be the nonnegative difference in staff steps and C the **signed** sound difference in that written order. With D = 7q + r, the accepted interior families are:

| Written remainder r | Required full signed sound difference C | Family |
| --- | --- | --- |
| 0 | 12q | Perfect unison/octave family |
| 4 | 12q + 7 | Perfect fifth family |
| 2 | 12q + 3 or 12q + 4 | Minor/major third family |
| 5 | 12q + 8 or 12q + 9 | Minor/major sixth family |
| Otherwise, or a mismatching C | — | Dissonant |

C4–E4 is a third with (D,C)=(2,4). C4–Fb4 sounds the same but is a diminished fourth, (3,4), and is dissonant here. C4–E5 is a compound third (9,16); C4–E+12@4 keeps D=2 and is dissonant despite the same sound. Taking absolute C or reducing sound modulo 12 before matching would erase these distinctions. This is an explanation of the planned private relation, not a new public classifier API.

| Predicate / report rule ID | Exact scope |
| --- | --- |
| Vertical consonance / `dissonance` | Each position must have one of the four full-quality families above; a perfect fourth is dissonant in this subset. |
| Opening / `opening` | Exact P1 or single P8 on either sounding side, or exact P5 with CP sounding above CF. A lower fifth fails. |
| Closing / `closing` | Exact P1 or single P8 on either side. A fifth, twelfth or double octave fails. Both endpoint checks apply to a singleton. |
| Successive perfect families / `parallel_perfect` | Both voices move nonzero in the same sounding direction, and the previous/current relations are the same perfect family: unison/octave or fifth. Octave displacement is included. |
| Crossing / `voice_crossing` | The first strict sounding separation anywhere establishes CP's intended side; each later strict separation on the opposite side is a crossing. Touches, including enharmonic equal sounds, neither establish nor reset a side. |

For the motion predicate, stationary, oblique and contrary motion do not qualify. P8-to-P5 changes perfect family; an imperfect-to-perfect direct approach is also outside this predicate. A P5-to-P12 with both voices ascending does qualify. Crossing is checked independently, so it does not suppress a simultaneous perfect-family fault. This deliberately bounded detector does not implement every historical meaning of parallel or hidden perfect intervals.

The report preserves category order: chronological vertical positions, dissonance before crossing at a shared position; then opening, closing, and chronological perfect-family transitions. Positions are zero-based; a motion violation uses the destination position. Descriptions are nonempty explanatory prose, with no fixed literal wording promised. Keep the supplied vector if callers need the API's order; a globally position-sorted presentation is a separate application view.

G10-3 first checks a clean five-position exercise and its swapped lines. Its second exercise has P5 at positions 0 and 1, then D4 below E4 at position 2. That last beat is dissonant, crosses the established upper side and fails closing; the earlier ascending fifths still report a motion fault at position 1. The expected vector therefore ends with position 1. Further assertions distinguish E4 from Fb4, apply closing to a singleton fifth and preserve the first strict side through touches.

```rust
use music_comp_mt::counterpoint::{check_first_species, CounterpointError, CounterpointResult};
use music_comp_mt::note::{Note, NoteLetter, Pitch};

fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
    Note::new(Pitch::new(letter, accidental), octave)
}
fn sequence(report: &CounterpointResult) -> Vec<(usize, &str)> {
    report.violations.iter().map(|v| (v.position, v.rule.as_str())).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use NoteLetter::{A, B, C, D, E, F, G};
    let cf = [n(C, 0, 4), n(D, 0, 4), n(E, 0, 4), n(D, 0, 4), n(C, 0, 4)];
    let cp = [n(C, 0, 5), n(B, 0, 4), n(C, 0, 5), n(B, 0, 4), n(C, 0, 5)];
    let clean = check_first_species(&cf, &cp)?;
    assert!(clean.valid);
    assert!(clean.violations.is_empty());
    assert!(check_first_species(&cp, &cf)?.valid);
    assert!(check_first_species(&[], &[])?.valid);

    let category_cf = [n(C, 0, 4), n(D, 0, 4), n(E, 0, 4)];
    let category_cp = [n(G, 0, 4), n(A, 0, 4), n(D, 0, 4)];
    let report = check_first_species(&category_cf, &category_cp)?;
    assert!(!report.valid);
    assert_eq!(sequence(&report), vec![
        (2, "dissonance"), (2, "voice_crossing"),
        (2, "closing"), (1, "parallel_perfect"),
    ]);
    assert!(report.violations.iter().all(|v| !v.description.is_empty()));

    let frame_cf = [n(C, 0, 4), n(C, 0, 4), n(D, 0, 4)];
    let third = [n(C, 0, 5), n(E, 0, 4), n(D, 0, 5)];
    let fourth = [n(C, 0, 5), n(F, -1, 4), n(D, 0, 5)];
    assert_eq!(third[1].absolute_semitones(), fourth[1].absolute_semitones());
    assert!(check_first_species(&frame_cf, &third)?.valid);
    assert_eq!(sequence(&check_first_species(&frame_cf, &fourth)?), vec![(1, "dissonance")]);

    let singleton = check_first_species(&[n(C, 0, 4)], &[n(G, 0, 4)])?;
    assert_eq!(sequence(&singleton), vec![(0, "closing")]);
    let touching = check_first_species(
        &[n(C, -1, 4), n(C, 0, 4)], &[n(B, 0, 3), n(G, 0, 4)],
    )?;
    assert_eq!(sequence(&touching), vec![(0, "dissonance"), (0, "opening"), (1, "closing")]);
    let leading_touch = check_first_species(
        &[n(C, 0, 4), n(C, 0, 4), n(C, 0, 4), n(C, 0, 4)],
        &[n(C, 0, 4), n(E, 0, 4), n(C, 0, 4), n(A, 0, 3)],
    )?;
    assert_eq!(sequence(&leading_touch), vec![(3, "voice_crossing"), (3, "closing")]);

    match check_first_species(&[n(C, 0, 4)], &[]) {
        Err(error @ CounterpointError::LengthMismatch { cantus_firmus: 1, counterpoint: 0 }) => {
            assert_eq!(error.to_string(), "counterpoint length mismatch: cantus firmus has 1 notes, counterpoint has 0 notes");
        }
        Err(other) => return Err(other.into()), // Future non_exhaustive variants.
        Ok(_) => return Err("expected a length mismatch".into()),
    }
    Ok(())
}
```

`valid` only means that none of these five predicates reported a violation. It does not assess rhythm, key, cantus quality, melodic leaps, repetition, spacing, interior-unison bans, cadence approach, voice overlap, direct/hidden perfects or a complete style curriculum. For example, the planned checker can accept a consonant E255 middle note above C0: there is no global spacing or MIDI-range rule. Teach such a result as a limit of the checker, not a recommendation for an exercise.

The historical e0d checker returns the report directly, truncates unequal lengths, uses PC-only qualities, omits singleton closing and has broader false perfect-motion detections. Its original positive ends on a fifth; the successor contract retains those Notes as a closing-only negative and supplies the clean five-position positive above ([old checker](../../../../crates/mt/src/counterpoint/mod.rs#L50), [original exercise](../../../../crates/mt/tests/counterpoint/test_counterpoint.rs#L14)). These are documented repair origins, not successor proof.

## Exchange passive records without mistaking them for certificates

`Figure`, `Realization`, `Violation` and `CounterpointResult` retain public editable fields and optional serde derives. A decoded Figure with interval 0 is a valid request record that `realize` must reject. A decoded Realization can put an upper voice below its bass. A decoded CounterpointResult can say `valid:true` while carrying a violation at position 999. Only actual successful calls promise the stated return invariants; deserialization and subsequent field edits do not rerun analysis.

G10-4 uses literal JSON keys rather than treating semantic example fixtures as a wire schema. Enable `serde` on the library and add `serde_json` to the consumer. Primitive width errors still belong to serde; semantic figure validation belongs to `realize`. Neither planned error enum acquires a serde protocol.

```rust
use music_comp_mt::counterpoint::{CounterpointResult, Violation};
use music_comp_mt::figured_bass::{realize, Figure, FiguredBassError, Realization};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use music_comp_mt::scale::Mode;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let figure = Figure { interval: 3, accidental: 1 };
    assert_eq!(serde_json::to_value(&figure)?, json!({"interval":3,"accidental":1}));
    let invalid: Figure = serde_json::from_value(json!({"interval":0,"accidental":0}))?;
    let bass = Note::new(Pitch::new(NoteLetter::C, 0), 3);
    assert!(matches!(
        realize(&[bass], &[vec![invalid]], Pitch::new(NoteLetter::C, 0), Mode::Ionian),
        Err(FiguredBassError::InvalidInterval { bass_index: 0, figure_index: 0, interval: 0 })
    ));
    let report_wire = json!({
        "bass":{"pitch":{"letter":"C","accidental":0},"octave":3},
        "upper_voices":[{"pitch":{"letter":"B","accidental":0},"octave":2}]
    });
    let realization: Realization = serde_json::from_value(report_wire.clone())?;
    assert_eq!(serde_json::to_value(&realization)?, report_wire);
    assert!(realization.upper_voices[0].absolute_semitones() < realization.bass.absolute_semitones());

    let violation = Violation { position: 2, rule: "closing".into(), description: "example".into() };
    assert_eq!(serde_json::to_value(&violation)?, json!({"position":2,"rule":"closing","description":"example"}));
    let unchecked = json!({"valid":true,"violations":[{"position":999,"rule":"custom","description":"external"}]});
    let mut report: CounterpointResult = serde_json::from_value(unchecked.clone())?;
    assert_eq!(serde_json::to_value(&report)?, unchecked);
    assert!(report.valid && !report.violations.is_empty());
    report.valid = false;
    assert!(!report.valid);
    Ok(())
}
```

Historical record definitions: [Figure/Realization](../../../../crates/mt/src/figured_bass/mod.rs#L4), [Violation/report](../../../../crates/mt/src/counterpoint/mod.rs#L3), [Note wire fields](../../../../crates/mt/src/note/mod.rs#L18). The plain-data distinction lets applications retain imported or edited reports without inventing a new validated-report factory.

## Teach, extend and maintain these boundaries

For a lesson, begin with G3 and plain 6/4, asking learners to count written fourth/sixth and check C4/E4. Then alter those explicit figures and compare numeric order with sound order. In counterpoint, compare the E4 and Fb4 middle frames before introducing the five predicates. Finally ask why position 1 appears after position 2 in the category-order example: it exposes independent analyses rather than one undifferentiated “invalid” verdict.

For application work, retain full Notes until a task actually needs pitch classes or MIDI. Keep figure requests, realized reports and two-line checks as distinct operations; extracting a single melodic line from chord reports requires an application policy for voice selection and continuity. Numeric realization supplies neither a full continuo solution nor a voice-leading optimizer. Add future musical rules through an explicit adopted contract: name their inputs, rule IDs, interactions, report order and limits rather than silently expanding what `valid` promises.

For maintenance, preserve literal full Note vectors, signed sounds, exact error payloads and complete `(position,rule)` sequences. PC `contains` checks and octave-only checks miss spelling/register/order; a test for “some violation exists” misses category order and coexistence. Keep controls for compound numbers, reversed/tied upper sounds, per-list versus all-list preflight, simultaneous range failures, spelling-sensitive quality, singleton endpoints, first-strict-side touches, stationary/contrary motion and octave-displaced perfect families. The current [figured integration owner](../../../../crates/mt/tests/figured_bass/test_figured_bass.rs#L1), [counterpoint integration owner](../../../../crates/mt/tests/counterpoint/test_counterpoint.rs#L1) and [wide/enharmonic inline regression](../../../../crates/mt/src/counterpoint/mod.rs#L142) identify where existing intent must survive.

Before promotion into the manual, Root/future14 must reconcile these planned signatures, variants, wording and literals against actual independently accepted10/11 and the final accepted13 API. Replace the historical-only owner/test locators with verified current anchors, resolve sibling-guide navigation in the installed manual, and compile/execute each complete program as an external consumer in its declared feature state. Reconcile README/module documentation, passive wire and scientific-octave teaching; retain actual failures and any revised expectations with their source rationale. Static arithmetic here is supporting expectation evidence, not Rust, serde, profile or independent-acceptance proof. This draft closes no slice, audit finding, release gate or Operator obligation.
