# Tonal 6.20.2 function inventory

[Benchmark and evidence](tonal.md) · [Task overview](coverage.md) · [Rust observations](tonal-observations.txt)

Each name in the published index occurs once below. Prefix with the namespace in its column, except for Root. Grouping is for review. A finding applies to the stated task and does not certify each name or option. Follow the [source map](coverage.md) for the 0.9.0 definitions.

**Sample** means the stated musical example works. **Partial** means public pieces exist, with a remaining limitation or an unchecked part. **Diff** identifies a reproduced discrepancy. **Gap** means no comparable public workflow was found. **Review** means the Rust or provider equivalent needs a design decision. **Legacy** tracks deprecated names separately. No group has passed full equivalence review.

Routes are proposed review destinations. F01–F08 denote [Foundations arcs](../../../../project13-foundations-of-music-theory/project-plan.md). A–F denote the [six successors](../../../decisions.md#candidate-projects). Open keeps work visible outside the current plans. DM denotes discrete-maths. The routing of a case does not commit a project to delivering it.

## Pitch and intervals

| ID | Namespace | Functions | Finding | Route | Musical check or limit |
|---|---|---|---|---|---|
| N01 | Root | note tokenizeNote stepToLetter accToAlt altToAcc chroma height | Partial | F01 | Pitch, RegisteredNote and sound coordinates exist. Check tokens, repeated accidentals and origin conventions. |
| N02 | Root | isNamedPitch isPitch | Review | F01 | Rust input types and checked parsing can discharge dynamic object guards. |
| N03 | Root | coordinates pitch coordToNote coordToInterval | Gap | F02, DM | Public fifths and octaves coordinate round trip. |
| N04 | Root | interval tokenizeInterval distance | Partial | F02 | Interval::between handles pitches. Check signed compound literals and registered endpoints. |
| N05 | Root | transpose tonicIntervalsTransposer | Partial | F03 | Contextual pitch movement exists. Test a registered line and its reverse. |
| N06 | Root | midi | Sample | F01 | C4 gives 60. Compare object inputs separately. |
| N07 | Note | get name names pitchClass chroma accidentals octave | Partial | F01 | Read B♯3 without changing the written octave. Check enumeration and normalisation. |
| N08 | Note | midi | Sample | F01 | C4 gives 60. A bare C has no registered MIDI value. |
| N09 | Note | fromMidi fromMidiSharps | Partial | F01 | 61 renders C♯4. Flat output and fractional input need separate policies. |
| N10 | Note | freq fromFreq fromFreqSharps | Partial | F01 | Harmonic comparison projects notes and frequencies. Check tuning, rounding and spelling choices. |
| N11 | Note | simplify enharmonic | Partial | F01 | Enharmonic equality exists. Ask for a destination spelling across an octave boundary. |
| N12 | Note | ascending descending sortedNames sortedUniqNames | Partial | F01 | Sound and spelling keys exist. Check bare pitches, repeated names and enharmonic ties. |
| N13 | Note | distance | Partial | F02 | Compare descending registered motion with the ascending pitch-class interval. |
| N14 | Note | transpose transposeBy transposeFrom transposeOctaves transposeFifths tr trBy trFrom trFifths | Partial | F03 | Pitch and interval APIs support movement. Preserve E𝄫4 and reuse an operation across a line. |
| N15 | Note | nearest fold | Gap | F03 | Choose a register relative to a note or fit a whole line to bounds, retaining spelling. |
| N16 | Midi | isMidi toMidi chroma midiToNoteName | Partial | F01 | Signed sound and checked MIDI exist. Check numeric validation, names, spelling and decimals. |
| N17 | Midi | freqToMidi midiToFreq | Partial | F01 | Compare continuous MIDI and a rounded projection at a supplied A4. |
| N18 | Midi | pcset pcsetDegrees pcsetSteps | Partial | F04 | Compare integer pitch classes and RegisteredScale with the public tonic and indexing rules. |
| N19 | Midi | pcsetNearest | Gap | F04 | Snap an out-of-scale MIDI pitch, including an exact tie. |
| N20 | Interval | get name names num quality semitones fromSemitones distance simplify pitchClass | Partial | F02 | Quality, number, simple form and distance exist. Check signed input, compounds and octave preservation. |
| N21 | Interval | invert | Diff | F02 | B–F returns another diminished fifth. Written inversion needs an augmented fourth. |
| N22 | Interval | abs negate add addTo subtract multiply | Gap | F02 | Preserve written number, alteration and direction when operating on intervals. |
| N23 | Interval | consonance isConsonant | Partial | F02 | First species has an internal classification. Check the fourth above the bass against an upper-voice fourth. |
| N24 | Interval | transposeFifths | Gap | F03 | Move an interval by directed fifths with spelling. |
| N25 | Range | chromatic numeric | Partial | F03 | Registered movement exists. Connect C2, E2 and D2 without repeating the turn. |
| N26 | AbcNotation | abcToScientificNotation scientificToAbcNotation tokenize distance transpose | Gap | Open | Parse and respell an ABC note, move it and return to ABC. |

## Scales, sets and keys

| ID | Namespace | Functions | Finding | Route | Musical check or limit |
|---|---|---|---|---|---|
| S01 | Scale | get names tokenize modeNames scaleNotes detect | Partial | F04 | Scale::new and identify have different domains. Check octatonic, aliases and repeated tonic. |
| S02 | Scale | degrees steps rangeOf transposeBySteps | Partial | F03, F04 | Test unbounded signed steps, one-based degrees and notes outside a scale. |
| S03 | Scale | nearest approaches | Gap | F04, C | Distinguish snapping a tone from approaching it chromatically or diatonically. |
| S04 | Scale | extended reduced outside scaleChords | Partial | F04, A | Set membership and compatible_scales help. Check the inverse lookup and ordered exceptions. |
| S05 | Scale | rank | Gap | F04, F | Score incomplete observations across tonic and collection candidates. |
| S06 | Scale | chords | Sample | F04, A | D Dorian seventh chord tones agree. Vary stack interval, size and collection. |
| S07 | ScaleType | all get keys names | Partial | F04 | Compare named recipes and aliases individually, including families and degrees. |
| S08 | ScaleType | add addAlias removeAll | Gap | Open | Register and remove a caller’s collection and alias without corrupting defaults. |
| S09 | Mode | all get names notes | Partial | F04 | Enumerated modes and rendered notes exist. Compare order, fields and accepted names. |
| S10 | Mode | distance relativeTonic | Gap | F05 | Find the relative tonic and measure the directed interval between modal tonics. |
| S11 | Mode | triads seventhChords | Sample | F04, A | D Dorian sevenths agree by note. Check triads, symbols and remaining modes. |
| S12 | Pcset | get isEqual isNoteIncludedIn filter notes intervals | Partial | F04 | PitchClassSet supports membership and equality. Check canonical intervals and filtering in input order. |
| S13 | Pcset | chroma chromas isChroma num modes isSubsetOf isSupersetOf | Gap | F04, DM | Check bit order, modal rotations and strict containment including equality. |
| S14 | Key | majorKey minorKey majorKeyChords minorKeyChords majorTonicFromKeySignature | Partial | F05, B | KeySignature and diatonic generators lack a combined inventory across three minor forms. |
| S15 | Key | pivotChords | Sample | B, F | Four C/G major triads agree including labels. Our public search is limited to triads. |
| S16 | Key | analyzeChord | Partial | B | Compare applied labels for D7 and Dmaj7 in C. |
| S17 | Key | borrowedChords substitutes | Gap | B, C | Return borrowed and substitute choices with their relationship to the key. |
| S18 | Key | detect | Gap | F | Rank major and minor keys from weighted notes, then withhold the cadence. |

## Harmony and voices

| ID | Namespace | Functions | Finding | Route | Musical check or limit |
|---|---|---|---|---|---|
| H01 | Chord | get chord getChord tokenize notes bass | Diff | A | Compact Dm7 loses quality and seventh. C/D loses bass. The word form works. |
| H02 | Chord | detect | Diff | A | D F A C returns only Dm7. Check F6/D, doublings and extensions. |
| H03 | Chord | transpose spell | Partial | A | Root changes and contextual pitches exist. Preserve the bass and spell the whole sonority. |
| H04 | Chord | degrees steps formula degreeOf noteOf | Partial | A | Recipes and ordered pitches exist. Round-trip a named flat ninth and slash bass independently. |
| H05 | Chord | containing extended reduced | Gap | A, C | Find chords under a melody tone or tension and compare extensions and reductions. |
| H06 | Chord | chordScale chordScales | Partial | C | compatible_scales supplies containment. Compare key-sensitive ranking and selected scale. |
| H07 | Chord | tensions classify degreesByImportance | Gap | C | Distinguish available tension from avoid note and rank omissions. |
| H08 | Chord | fitDegree fitNote | Gap | C | Adapt a line by role, then compare with holding its pitches fixed. |
| H09 | Chord | tritoneSubstitute substitutes | Gap | C | Generate D♭7 for G7 and explain what happens to the melody. |
| H10 | ChordType | all get names keys symbols family complexity | Partial | A | Quality and number enums generate a subset. Compare catalogue, family, complexity and aliases. |
| H11 | ChordType | add addAlias removeAll | Gap | Open | Install a custom type, look up an alias and isolate mutations. |
| H12 | RomanNumeral | get names tokenize | Gap | B | roman_numeral produces labels. Parse a complete supplied numeral and preserve its parts. |
| H13 | Progression | fromRomanNumerals toRomanNumerals | Gap | B | Convert a chain with V7/ii both ways. Compare degree and chord meaning across notation choices. |
| H14 | Progression | find fromPattern patterns | Gap | B, C | Render a named pattern in a new key and locate occurrences. |
| H15 | Progression | keyAreas keys | Gap | F | Distinguish a temporary dominant from a changed local key over a span. |
| H16 | Voicing | get search sequence templates | Partial | C, D | Selected OTH voicings exist. Check arbitrary symbols, range, omission, bass and top constraints. |
| H17 | Voicing | analyze drop invert steps | Partial | C, D | Inversion exists. Analyse register and degree roles and apply drop-2 to supplied voices. |
| H18 | VoiceLeading | distance get | Partial | D | minimal_movement handles equal voice counts. Test unequal parts, metrics and constraints. |
| H19 | VoiceLeading | path pcDistance | Partial | C, D | OTH has specialised path search. Compare arbitrary layers and shortest pitch-class moves separately. |

## Time, form and utilities

| ID | Namespace | Functions | Finding | Route | Musical check or limit |
|---|---|---|---|---|---|
| T01 | DurationValue | fraction get names shorthands value | Gap | F06 | Parse dots and aliases. Distinguish whole-note and quarter-note units. |
| T02 | TimeSignature | get names parse | Gap | F06 | Parse simple, compound and additive groupings. |
| T03 | Time | add compare div equal fraction mul sub toNumber toString | Gap | F06, DM | Represent zero and combine unequal subdivisions exactly through the provider. |
| T04 | Time | duration fromBarBeat meter metricWeight onsets toBarBeat | Gap | F06, F07 | Round-trip an exact position, compare metric accents and accumulate onsets. |
| T05 | Pattern | alternate arpeggio arpeggios repeat sequence | Partial | F07 | A line can follow supplied steps. Generate index patterns for arbitrary chords or scales. |
| T06 | RhythmPattern | binary hex fromDurations fromOnsets toDurations toOnsets rotate complement | Gap | F07, DM | Round-trip an onset cycle with a leading rest and preserve its phase. |
| T07 | RhythmPattern | euclid probability random | Gap | F07, DM | Generate three attacks in eight steps. Check deterministic and probability boundary cases separately. |
| T08 | RhythmPattern | distance evenness hasOddity intervalVector isDeep isMaximallyEven necklace oddity offbeatness | Gap | Open, DM | Compare rhythmic properties and rotations separately from pitched set classes. |
| T09 | Chart | parse fromForm problems toText transpose | Gap | Open | Read and write a chart including sections, bad tokens, alternate endings and slash bass. |
| T10 | Chart | unroll chords barAt chordAt position | Gap | Open | Resolve a played repeat and query the chord on beat three. |
| U01 | Array | sortedNoteNames sortedUniqNoteNames | Partial | F01 | Compare with N12. Check spelling-sensitive duplicate policy. |
| U02 | Array | compact permutations range rotate shuffle | Review | DM | Compare U03 once for musical uses. Check mutation and ordering separately. |
| U03 | Collection | compact permutations range rotate shuffle | Review | DM | Separate JS-specific invalid values from reusable sequence operations. |

## Deprecated names

| ID | Namespace | Functions | Finding | Route | Musical check or limit |
|---|---|---|---|---|---|
| L01 | Root | isNamed | Legacy | F01 | See N02. |
| L02 | ChordType | chordType entries | Legacy | A | See H10. |
| L03 | Mode | entries mode | Legacy | F04 | See S09. |
| L04 | Pcset | includes pcset | Legacy | F04 | See S12. |
| L05 | RhythmPattern | onsets | Legacy | F07 | Gaps and durations have different semantics. |
| L06 | RomanNumeral | romanNumeral | Legacy | B | See H12. |
| L07 | Scale | scale | Legacy | F04 | See S01. |
| L08 | ScaleType | entries scaleType | Legacy | F04 | See S07. |
| L09 | VoiceLeading | topNoteDiff | Legacy | D | Top voice alone is a distinct selection criterion. |
