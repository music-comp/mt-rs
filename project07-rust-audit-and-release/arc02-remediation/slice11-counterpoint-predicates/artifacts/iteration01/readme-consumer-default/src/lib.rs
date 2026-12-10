//! Readme public consumer generated from the frozen README.md.
//! Each following code block is an unchanged Rust-class fence.

//! ### Fence 01 (README lines 28–59, rust)
//! ```rust
//! use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
//! use music_comp_mt::chord::{Chord, Quality, Number};
//! use music_comp_mt::scale::{Scale, ScaleType, Mode, Direction};
//! use music_comp_mt::interval::Interval;
//!
//! // Notes and chords
//! let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
//! assert_eq!(chord.format_notes().unwrap(), "Notes:\n  1: C\n  2: E\n  3: G\n");
//!
//! // Correct enharmonic spelling everywhere
//! let gm = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
//! let notes = gm.notes().unwrap();  // G, Bb, D — not G, A#, D
//!
//! // Identify chords from notes
//! let matches = Chord::identify(&[Pitch::from(E), Pitch::from(G), Pitch::from(C)]);
//! // Finds: C major, first inversion
//!
//! // Calculate intervals between pitches (letter-aware)
//! let interval = Interval::between(
//!     &Pitch::from(F),
//!     &Pitch::from(B),
//! ).unwrap();
//! // Augmented 4th (not diminished 5th — letters matter)
//!
//! // Find scales containing a set of notes
//! let scales = Scale::identify(&[
//!     Pitch::from(C), Pitch::from(D), Pitch::from(E),
//!     Pitch::from(Fs), Pitch::from(G), Pitch::from(A), Pitch::from(B),
//! ]);
//! // Matches: C Lydian, G Ionian, ...
//! ```

//! ### Fence 02 (README lines 142–167, rust)
//! ```rust
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     use music_comp_mt::counterpoint::check_first_species;
//!     use music_comp_mt::note::{Note, NoteLetter, Pitch};
//!
//!     let note = |letter, octave| Note::new(Pitch::new(letter, 0), octave);
//!     let cantus = [
//!         note(NoteLetter::C, 4),
//!         note(NoteLetter::D, 4),
//!         note(NoteLetter::E, 4),
//!         note(NoteLetter::D, 4),
//!         note(NoteLetter::C, 4),
//!     ];
//!     let counterpoint = [
//!         note(NoteLetter::C, 5),
//!         note(NoteLetter::B, 4),
//!         note(NoteLetter::C, 5),
//!         note(NoteLetter::B, 4),
//!         note(NoteLetter::C, 5),
//!     ];
//!     let result = check_first_species(&cantus, &counterpoint)?;
//!     assert!(result.valid);
//!     assert!(result.violations.is_empty());
//!     Ok(())
//! }
//! ```

//! ### Fence 03 (README lines 187–205, rust)
//! ```rust
//! use music_comp_mt::quartal::{from_stacked_fourths_voiced, quartal_root};
//! use music_comp_mt::quintal::{quintal_root, PcChord};
//!
//! let cgda = PcChord::new([0, 2, 7, 9]).unwrap();
//! assert_eq!(quintal_root(&cgda, 4).unwrap().pitches(), [60, 67, 74, 81]);
//! assert_eq!(quartal_root(&cgda, 4).unwrap().pitches(), [69, 74, 79, 84]);
//! assert_eq!(quintal_root(&cgda, -1).unwrap().pitches(), [0, 7, 14, 21]);
//!
//! // C–F–Bb–Eb is a different set with a C-rooted selected quartal stack.
//! let c_f_bb_eb = PcChord::new([0, 3, 5, 10]).unwrap();
//! assert_eq!(quartal_root(&c_f_bb_eb, 4).unwrap().pitches(), [60, 65, 70, 75]);
//!
//! // This constructor's root is absolute MIDI and remains unchanged.
//! assert_eq!(
//!     from_stacked_fourths_voiced(57, &[5, 5, 5]).unwrap().pitches(),
//!     [57, 62, 67, 72]
//! );
//! ```

//! ### Fence 04 (README lines 237–266, rust)
//! ```rust
//! use std::error::Error;
//! use music_comp_mt::chord::{Chord, Number, Quality};
//! use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};
//! use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     let mut chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
//!     let chord_notes = chord.notes()?;
//!     assert_eq!(chord_notes.len(), 3);
//!     assert_eq!(chord.pitch_classes_in_chord_order(), [0, 4, 7]);
//!     chord.set_octave(5);
//!     assert_eq!(chord.octave(), 5);
//!     assert_eq!(chord.root(), Pitch::from(C));
//!
//!     let mut scale = Scale::new(
//!         ScaleType::Diatonic,
//!         Pitch::from(C),
//!         4,
//!         Some(Mode::Ionian),
//!         Direction::Ascending,
//!     )?;
//!     let scale_notes = scale.notes()?;
//!     assert_eq!(scale_notes.len(), 8);
//!     assert_eq!(scale.pitch_classes_in_traversal_order(), [0, 2, 4, 5, 7, 9, 11, 0]);
//!     scale.set_octave(5);
//!     assert_eq!(scale.octave(), 5);
//!     Ok(())
//! }
//! ```

//! ### Fence 05 (README lines 270–288, rust)
//! ```rust
//! use music_comp_mt::chord::{Chord, Number, Quality};
//! use music_comp_mt::note::{Pitch, PitchSymbol::*};
//! use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
//!
//! let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
//! assert_eq!(chord.root(), Pitch::from(C));
//! assert_eq!(chord.intervals().len(), 2);
//!
//! let scale = Scale::new(
//!     ScaleType::Diatonic,
//!     Pitch::from(C),
//!     4,
//!     Some(Mode::Ionian),
//!     Direction::Ascending,
//! ).unwrap();
//! assert_eq!(scale.tonic(), Pitch::from(C));
//! assert_eq!(scale.intervals().len(), 7);
//! ```

//! ### Fence 06 (README lines 314–335, rust)
//! ```rust
//! use std::error::Error;
//! use music_comp_mt::figured_bass::{realize, Figure};
//! use music_comp_mt::note::{Note, NoteLetter, Pitch};
//! use music_comp_mt::scale::Mode;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     let bass = [Note::new(Pitch::new(NoteLetter::G, 0), 3)];
//!     let figures = vec![vec![
//!         Figure { interval: 6, accidental: 0 },
//!         Figure { interval: 4, accidental: 0 },
//!     ]];
//!     let result = realize(&bass, &figures, Pitch::new(NoteLetter::C, 0), Mode::Ionian)?;
//!     assert_eq!(result[0].bass, bass[0]);
//!     assert_eq!(result[0].upper_voices, [
//!         Note::new(Pitch::new(NoteLetter::C, 0), 4),
//!         Note::new(Pitch::new(NoteLetter::E, 0), 4),
//!     ]);
//!     assert_eq!(result[0].upper_voices.iter().map(Note::absolute_semitones).collect::<Vec<_>>(), [60, 64]);
//!     Ok(())
//! }
//! ```

//! ### Fence 07 (README lines 359–377, rust)
//! ```rust
//! use music_comp_mt::chord::{Chord, Number, Quality};
//! use music_comp_mt::note::{Notes, Pitch};
//! use std::str::FromStr;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let chord = Chord::from_regex(" C♯ minor major seventh ")?;
//!     assert_eq!(chord.root(), Pitch::from_str("C#")?);
//!     assert_eq!(chord.quality(), Quality::Minor);
//!     assert_eq!(chord.number(), Number::MajorSeventh);
//!     let notes = chord.notes()?;
//!     assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(), ["C#", "E", "G#", "B#"]);
//!
//!     let major_seventh = Chord::from_regex("C Major Seventh")?;
//!     assert_eq!(major_seventh.quality(), Quality::Major);
//!     assert_eq!(major_seventh.number(), Number::Seventh);
//!     Ok(())
//! }
//! ```

//! ### Fence 08 (README lines 381–387, compile_fail)
//! ```compile_fail
//! use music_comp_mt::chord::{Chord, Number, Quality};
//! use music_comp_mt::note::{Pitch, PitchSymbol::*};
//!
//! let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
//! let _root = chord.root;
//! ```

//! ### Fence 09 (README lines 389–401, compile_fail)
//! ```compile_fail
//! use music_comp_mt::note::{Pitch, PitchSymbol::*};
//! use music_comp_mt::scale::{Direction, Mode, Scale, ScaleType};
//!
//! let mut scale = Scale::new(
//!     ScaleType::Diatonic,
//!     Pitch::from(C),
//!     4,
//!     Some(Mode::Ionian),
//!     Direction::Ascending,
//! ).unwrap();
//! scale.intervals[0] = scale.intervals[1];
//! ```

//! ### Fence 10 (README lines 416–435, rust)
//! ```rust
//! use std::error::Error;
//! use music_comp_mt::note::{Note, NoteLetter::{C, D}, Pitch};
//! use music_comp_mt::voice_leading::{minimal_movement, VoiceLeadingError};
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     let from = [Note::new(Pitch::new(C, 0), 4), Note::new(Pitch::new(C, 1), 4)];
//!     let to = [Note::new(Pitch::new(D, 1), 4), Note::new(Pitch::new(D, 0), 4)];
//!     let result = minimal_movement(&from, &to)?;
//!     let total: u64 = result.total_distance;
//!     let first_movement: i16 = result.movements[0].semitones;
//!     assert_eq!(total, 4);
//!     assert_eq!(first_movement, 2);
//!     assert_eq!(result.movements[0].to, to[1]);
//!     assert_eq!(result.movements[1].to, to[0]);
//!     assert!(matches!(minimal_movement(&from, &to[..1]),
//!         Err(VoiceLeadingError::LengthMismatch { from: 2, to: 1 })));
//!     Ok(())
//! }
//! ```

//! ### Fence 11 (README lines 446–473, rust)
//! ```rust
//! use music_comp_mt::harmony;
//! use music_comp_mt::analysis;
//! use music_comp_mt::note::{Pitch, PitchSymbol::*};
//! use music_comp_mt::chord::{Chord, Quality, Number};
//! use music_comp_mt::scale::Mode;
//!
//! // Diatonic chords in C major
//! let chords = harmony::diatonic_triads(Pitch::from(C), Mode::Ionian);
//! // I=C maj, ii=D min, iii=E min, IV=F maj, V=G maj, vi=A min, vii°=B dim
//!
//! // Roman numeral analysis
//! let g7 = Chord::new(Pitch::from(G), Quality::Dominant, Number::Seventh);
//! let rn = analysis::roman_numeral(Pitch::from(C), Mode::Ionian, &g7).unwrap();
//! assert_eq!(rn.label, "V7");
//!
//! // Secondary dominant detection
//! let d_major = Chord::new(Pitch::from(D), Quality::Major, Number::Triad);
//! let sd = analysis::secondary_dominant(Pitch::from(C), Mode::Ionian, &d_major).unwrap();
//! assert_eq!(sd.label, "V/V");
//!
//! // Pivot chords between C major and G major
//! let pivots = harmony::pivot_chords(
//!     Pitch::from(C), Mode::Ionian,
//!     Pitch::from(G), Mode::Ionian,
//! );
//! // G major is V in C, I in G; C major is I in C, IV in G; etc.
//! ```

//! ### Fence 12 (README lines 477–492, rust)
//! ```rust
//! use music_comp_mt::neo_riemannian::{transform, transform_chain, NROperation};
//! use music_comp_mt::chord::{Chord, Quality, Number};
//! use music_comp_mt::note::{Pitch, PitchSymbol::*};
//!
//! let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
//!
//! // P (Parallel): C major → C minor
//! let c_minor = transform(&c_major, NROperation::P).unwrap();
//!
//! // R (Relative): C major → A minor
//! let a_minor = transform(&c_major, NROperation::R).unwrap();
//!
//! // Chain operations: C major → P → R → L
//! let path = transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L]).unwrap();
//! ```

//! ### Fence 13 (README lines 508–528, rust)
//! ```rust
//! use music_comp_mt::set_class::PitchClassSet;
//!
//! let major_triad = PitchClassSet::new(&[0, 4, 7]);
//! assert_eq!(major_triad.normal_form(), vec![0, 4, 7]);
//! assert_eq!(major_triad.prime_form(), vec![0, 3, 7]);
//! assert_eq!(major_triad.forte_number(), Some("3-11".to_string()));
//! assert_eq!(major_triad.interval_vector(), [0, 0, 1, 1, 1, 0]);
//!
//! let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
//! assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
//! assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
//! assert_eq!(wrapped.forte_number(), Some("4-20".to_string()));
//!
//! let deeper_tie = PitchClassSet::new(&[0, 1, 5, 6, 8]);
//! assert_eq!(deeper_tie.normal_form(), vec![5, 6, 8, 0, 1]);
//!
//! // Transpose and invert
//! let transposed = major_triad.transpose(5);  // T_5
//! let inverted = major_triad.invert(0);       // I_0
//! ```

//! ### Fence 14 (README lines 540–604, rust)
//! ```rust
//! use music_comp_mt::quintal::{
//!     BaseSpace, PcChord, VoicedChord, Orbit, betweenness_centrality,
//!     enumerate_all, classify_orbit, distance, diameter, center,
//!     saddle_chords, count_geodesics, geodesic_distribution,
//!     render_chord_dashed, render_pcset_dashed,
//!     chord_scale, inversion_cycle, l1_distance, t1,
//!     verify_universal_l1_law, verify_all_orbits_self_dual,
//! };
//!
//! // The 228-chord base space
//! let space = BaseSpace::new();
//! assert_eq!(space.len(), 228);
//! assert_eq!(diameter(&space), 8);
//! assert_eq!(center(&space).len(), 54);
//!
//! // Orbit classification
//! let cgda = PcChord::new([0, 2, 7, 9]).unwrap();  // C-G-D-A
//! assert_eq!(classify_orbit(&cgda), Some(Orbit::Q777));   // "major analogue"
//!
//! // Geodesic distances
//! let saddle = PcChord::new([0, 2, 6, 8]).unwrap();
//! assert_eq!(distance(&space, &cgda, &saddle), Some(2));
//!
//! // 6 saddle chords with highest betweenness centrality
//! // (legacy `crossroads_chords` is still available as a deprecated alias)
//! assert_eq!(saddle_chords(&space).len(), 6);
//! // For each unordered endpoint pair {s, t}, s != t and v != s and v != t,
//! // sigma(s,t) counts shortest paths and sigma(s,t;v) those through v.
//! // Raw B(v) sums sigma(s,t;v) / sigma(s,t) over those pairs.
//! // Two tied shortest paths with only one through v contribute 1/2.
//! // Public normalized b(v) = B(v) / C(n-1,2).
//! // Brandes accumulates 2B(v), so its divisor is (n-1)(n-2).
//! // At n=228, C(n-1,2)=25,651 and (n-1)(n-2)=51,302.
//! let centrality = betweenness_centrality(&space);
//! assert!((centrality[&saddle] - 0.045638334234672145).abs() < 1e-12);
//!
//! // Single-source geodesic-distribution profile (one BFS pass).
//! // `per_chord` excludes the source itself — one row per *other* chord.
//! // For the include-source view, use `distances_and_geodesic_counts`.
//! let dist = geodesic_distribution(&space, &cgda).unwrap();
//! assert_eq!(dist.reachable_chords, 227);                  // |B| − 1
//! assert_eq!(dist.eccentricity, 7);
//! assert_eq!(dist.per_chord.len(), 227);                   // source excluded
//! let bucket_counts: Vec<usize> = dist.buckets.iter().map(|b| b.chords_at_d).collect();
//! assert_eq!(bucket_counts, vec![8, 18, 36, 45, 66, 44, 10]);  // §6 paper table
//!
//! // Two paired chord-rendering helpers — pick by identity you want.
//! assert_eq!(render_chord_dashed(&cgda), "C–G–D–A");        // root chord (stack) form
//! assert_eq!(render_pcset_dashed(&cgda), "C–D–G–A");        // pcset (ascending) form
//!
//! // Tymoczko inversion cycle: C3-G3-D4-A4
//! let root = VoicedChord::new([48, 55, 62, 69]).unwrap();
//! let cs = chord_scale(&root).unwrap();
//! assert_eq!(cs.steps(), [2, 5, 2, 3]);  // chord-scale step sizes
//!
//! let cycle = inversion_cycle(&root).unwrap();
//! assert_eq!(cycle[1].pitches(), [50, 57, 67, 72]);  // 1st inversion
//!
//! // Universal L1 Law: [12, 12, 12, 36] for every chord
//! assert!(verify_universal_l1_law(&space).is_ok());
//!
//! // All 14 orbits are self-dual under quartal/quintal duality
//! assert!(verify_all_orbits_self_dual(&space));
//! ```

//! ### Fence 15 (README lines 608–639, rust)
//! ```rust
//! use music_comp_mt::quartal::{
//!     QuartalVoicedChord, QuartalOrbit, QuartalIntervalStructure,
//!     pure_quartal_stack, from_stacked_fourths,
//!     quartal_inversion_cycle, quartal_l1_distances,
//!     quintal_to_quartal_structure, pc_chord_quartal_intervals,
//!     BaseSpace, PcChord,
//! };
//! use music_comp_mt::quintal::{self, Orbit, VoicedChord};
//!
//! // Same 228 chords, dual vocabulary
//! let space = BaseSpace::new();  // re-exported from quintal
//! assert_eq!(space.len(), 228);
//!
//! // Build a stack with ordered PCs [9,2,7,0] (sorted set [0,2,7,9])
//! let quartal_a = pure_quartal_stack(9);  // {0, 2, 7, 9}
//! // Same pitch-class set as quintal C-G-D-A, with a different root/order.
//! assert_eq!(quartal_a.pcs(), [0, 2, 7, 9]);
//!
//! // Upward modular steps of the selected quintal-stack dual: (5,5,5)
//! let qis = pc_chord_quartal_intervals(&quartal_a).unwrap();
//! assert_eq!(qis, QuartalIntervalStructure(5, 5, 5));
//!
//! // Quartal orbits biject with quintal orbits
//! assert_eq!(QuartalOrbit::Q555.to_quintal(), Orbit::Q777);  // major analogue
//!
//! // Quartal cycle has the reverse pitch-class projections
//! let root = VoicedChord::new([48, 55, 62, 69]).unwrap();
//! let qvc = QuartalVoicedChord::from_voiced(root);
//! let q_dists = quartal_l1_distances(&qvc).unwrap();
//! assert_eq!(q_dists, [12, 12, 12, 36]);  // Universal L1 Law, both directions
//! ```

//! ### Fence 16 (README lines 643–666, rust)
//! ```rust
//! use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};
//! use music_comp_mt::quartal::QuartalVoicedChord;
//!
//! let set = PcChord::new([0, 2, 7, 9]).unwrap();
//! let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9]).unwrap();
//! assert_eq!(set.pcs(), [0, 2, 7, 9]);
//! assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
//! assert_eq!(stack.to_pc_chord(), set);
//! assert_eq!(set.quartal_stack_from_quintal().unwrap(), stack.dual());
//! // An MCP `chord_notes` field that means stack order uses the ordered stack,
//! // not `set.pcs()` (which remains ascending set data).
//! let chord_notes: Vec<_> = stack
//!     .pitch_classes_in_stack_order()
//!     .into_iter()
//!     .map(music_comp_mt::quintal::pc_to_note_name)
//!     .collect();
//! assert_eq!(chord_notes, ["C", "G", "D", "A"]);
//!
//! let voiced = VoicedChord::new([48, 55, 62, 69]).unwrap();
//! assert_eq!(voiced.adjacent_intervals_upward(), [7, 7, 7]);
//! let quartal_direction = QuartalVoicedChord::from_voiced(voiced);
//! assert_eq!(quartal_direction.adjacent_intervals_upward(), [7, 7, 7]);
//! ```

//! ### Fence 17 (README lines 674–716, rust)
//! ```rust
//! use music_comp_mt::quintal::{
//!     orbit_modes, orbit_step_sequence, step_vocabulary_cluster,
//!     all_modes, parent_scales, verify_fiber_mode_connection,
//!     Orbit, StepVocabularyCluster,
//! };
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!
//! // Step sequence: chromatic intervals between sorted PCs of orbit representative
//! let summit_steps = orbit_step_sequence(&Orbit::Q777);
//! assert_eq!(summit_steps, [2, 5, 2, 3]);  // from {C, D, G, A}
//!
//! // Modes: cyclic rotations of the step sequence
//! let om = orbit_modes(&Orbit::Q777);
//! assert_eq!(om.distinct_count(), 4);   // 4 distinct rotations
//! assert_eq!(om.modes()[0].steps(), [2, 5, 2, 3]);  // M1
//! assert_eq!(om.modes()[1].steps(), [5, 2, 3, 2]);  // M2
//!
//! // Step-vocabulary clusters (provisional grouping by step-size membership)
//! assert_eq!(
//!     step_vocabulary_cluster(&Orbit::Q777),
//!     StepVocabularyCluster::NoSemitoneNoTritone
//! );
//!
//! // 52 total distinct modes across all 14 orbits
//! // (2 T₆-symmetric orbits have 2 modes each, rest have 4)
//! let total: usize = all_modes().iter().map(|om| om.modes().len()).sum();
//! assert_eq!(total, 52);
//!
//! // Parent-scale analysis: which traditional scales contain the orbit's PC set?
//! let scales = parent_scales(&[0, 2, 7, 9])?;  // Summit PCs; malformed sets return ParentScaleError
//! let pentatonic = scales.iter().find(|s| {
//!     s.scale_type() == music_comp_mt::scale::ScaleType::PentatonicMajor && s.root() == 0
//! });
//! assert!(pentatonic.is_some());
//! assert_eq!(pentatonic.unwrap().coverage_ratio(), (4, 5));  // 4 of 5 notes
//!
//! // Fiber-mode connection: mode rotation = projection of t₁ fiber action
//! verify_fiber_mode_connection()?;
//! Ok(())
//! }
//! ```

//! ### Fence 18 (README lines 728–742, rust)
//! ```rust
//! use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
//!
//! // Harmonize a C–E–G melody with default options (K=10, both dualities).
//! let results = harmonize_melody(
//!     MelodyInput::PitchClasses(vec![0, 4, 7]),
//!     HarmonizeOptions::default(),
//! ).unwrap();
//!
//! // Results sorted by ascending total voice-leading cost.
//! println!("Best progression: {} semitones total movement", results[0].total_movement());
//! for chord in results[0].chords() {
//!     println!("  {:?}", chord.pitches());
//! }
//! ```

