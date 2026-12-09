"""Literal coordinate oracles for RUST-015 readiness, not product execution."""
from pathlib import Path
import hashlib
import json
import subprocess

REPO = Path('/Users/oubiwann/lab/music-comp/mt-rs')
PIN = 'c5b8af857c3bfff3639cb44eff716b249dd5ce48'
OUT = Path(__file__).resolve().parent
NATURAL = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)

def note(letter, accidental, octave):
    raw = NATURAL[letter] + accidental
    absolute = 12 * (octave + 1) + raw
    return dict(letter=letter, accidental=accidental, octave=octave,
                pitch_class=raw % 12, octave_carry=raw // 12,
                absolute=absolute, is_midi=0 <= absolute <= 127)

literal = {
    'Cb4': note('C',-1,4), 'B3': note('B',0,3), 'B4': note('B',0,4),
    'Bs3': note('B',1,3), 'C4': note('C',0,4),
    'Bs4': note('B',1,4), 'C5': note('C',0,5),
    'Cbb4': note('C',-2,4), 'Bss4': note('B',2,4),
    'Cb_minus1': note('C',-1,-1), 'Bs9': note('B',1,9),
    'C_min_accidental_oct0': note('C',-128,0),
    'B_max_accidental_oct255': note('B',127,255),
}
pairs = []
for a,b in [('Cb4','B3'),('Bs3','C4'),('Bs4','C5'),('Cb4','B4'),('Bs4','C4')]:
    pairs.append(dict(from_label=a, to_label=b,
                      same_pitch_class=literal[a]['pitch_class']==literal[b]['pitch_class'],
                      signed_movement=literal[b]['absolute']-literal[a]['absolute']))
assert [p['signed_movement'] for p in pairs] == [0,0,0,12,-12]

scales = [
    dict(name='C# major ascending',
         notes=[note('C',1,4),note('D',1,4),note('E',1,4),note('F',1,4),
                note('G',1,4),note('A',1,4),note('B',1,4),note('C',1,5)]),
    dict(name='Gb major ascending',
         notes=[note('G',-1,4),note('A',-1,4),note('B',-1,4),note('C',-1,5),
                note('D',-1,5),note('E',-1,5),note('F',0,5),note('G',-1,5)])]
for s,root in zip(scales,[61,66]):
    s['absolute_sequence']=[n['absolute'] for n in s['notes']]
    assert s['absolute_sequence']==[root+x for x in [0,2,4,5,7,9,11,12]]
chords=[dict(name='C# major seventh, root position', notes=[note('C',1,4),note('E',1,4),note('G',1,4),note('B',1,4)]),
        dict(name='Cb major triad, root position', notes=[note('C',-1,4),note('E',-1,4),note('G',-1,4)])]
for c,expected in zip(chords,[[61,65,68,72],[59,63,66]]):
    c['absolute_sequence']=[n['absolute'] for n in c['notes']]; assert c['absolute_sequence']==expected

intervals=[dict(input_label=label,semitones=delta,expected_absolute=literal[label]['absolute']+delta)
           for label,delta in [('Cb4',0),('Cb4',1),('Cb4',12),('Cb4',-12),('Cb4',-24),('Bs4',0),('Bs4',-12),('Bs4',-24),('Bs3',-1)]]
paths=['crates/mt/src/note/mod.rs','crates/mt/src/note/pitch.rs','crates/mt/src/interval/mod.rs',
       'crates/mt/src/chord/mod.rs','crates/mt/src/scale/mod.rs','crates/mt/src/note/key_signature.rs',
       'crates/mt/src/voice_leading/mod.rs','crates/mt/src/counterpoint/mod.rs','crates/mt/src/figured_bass/mod.rs']
source=[]
for path in paths:
    raw=subprocess.check_output(['git','show',f'{PIN}:{path}'],cwd=REPO)
    baseline_blob=subprocess.check_output(['git','rev-parse',f'12dc43f2648333edff2a89a9b57052ee8cd56202:{path}'],cwd=REPO,text=True).strip()
    pinned_blob=subprocess.check_output(['git','rev-parse',f'{PIN}:{path}'],cwd=REPO,text=True).strip()
    source.append(dict(path=path,sha256=hashlib.sha256(raw).hexdigest(),lines=len(raw.splitlines()),baseline_blob=baseline_blob,pinned_blob=pinned_blob,unchanged_from_root_runtime_baseline=baseline_blob==pinned_blob))
result=dict(
    provenance=dict(author='CDC, OpenAI GPT 6.1 Sol High',date='2026-12-08',source_commit=PIN,
                    method='Hand-selected literal cases evaluated by signed integer natural-letter formula. No Rust library, parser, formatter or MIDI conversion was called.',
                    limit='Expected coordinates do not select public signatures, general spelling policy, invalid-length policy or future note-storage domain.'),
    natural_offsets=NATURAL, literal_notes=literal, movement_pairs=pairs,
    interval_cases=intervals, preferred_spelling_controls=scales, root_position_chord_controls=chords,
    counterpoint_control=dict(cantus_absolute=[60,60],counterpoint_absolute=[60,67],
                              spelled_counterpoint=['B#3','G4'],natural_control=['C4','G4'],
                              expected_property='Same physical rule outcomes; no voice crossing is introduced by spelling the first note B#3.'),
    figured_bass_controls=[dict(bass='Cb4',key='Gb Ionian',figures='implied 5/3',bass_absolute=59,upper_absolute=[63,66]),
                          dict(bass='B#3',key='C# Ionian',figures='implied 5/3',bass_absolute=60,upper_absolute=[63,66])],
    textual_octave_note='Cb_minus1 is a parser-only negative-octave mathematical case, not a Note::new input; current Note.octave is u8.',
    current_storage_coordinate_bounds=dict(minimum=-116,maximum=3210,max_pair_distance=3326,
        note='Conditional on retaining current Note octave u8 and accidental i8 storage; not a selected MIDI or public arithmetic policy.'),
    source_inputs=source)
(OUT/'literal-cases.json').write_text(json.dumps(result,indent=2)+'\n')
print('Literal coordinate pairs:',[(p['from_label'],p['to_label'],p['signed_movement']) for p in pairs])
print('Scale sequences:',[s['absolute_sequence'] for s in scales])
print('Chord sequences:',[c['absolute_sequence'] for c in chords])
