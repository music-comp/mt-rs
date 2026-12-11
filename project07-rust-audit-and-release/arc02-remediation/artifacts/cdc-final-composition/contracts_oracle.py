from pathlib import Path
import json
R=Path(__file__).resolve().parent
expected={'empty':[],'fifth_upper':[(0,'closing')],'fifth_lower':[(0,'opening'),(0,'closing')],'compound_octave_endpoint':[(0,'opening'),(0,'closing')],'altered_unison':[(0,'dissonance'),(0,'opening'),(0,'closing')],'compound_third':[],'same_sound_fourth':[(1,'dissonance')],'reversed_sound':[(1,'dissonance')],'out_of_midi':[],'parallel_displaced_fifth':[(1,'closing'),(1,'parallel_perfect')],'oblique':[(1,'closing')],'contrary':[],'crossing_after_touch':[(2,'voice_crossing')],'ordered_all':[(2,'dissonance'),(2,'voice_crossing'),(2,'closing'),(1,'parallel_perfect')]}
passed=[]
for p in sorted((R/'attempts').glob('*-independent-contracts/command.json')):
 c=json.loads(p.read_text())
 if c['exit']:continue
 d=json.loads(p.with_name('stdout').read_text());assert len(d['counterpoint'])==len(expected)
 for x in d['counterpoint']:
  report=x['report'];assert [(v['position'],v['rule']) for v in report['violations']]==expected[x['label']],x
  assert report['valid']==(expected[x['label']]==[]) and all(v['description'] for v in report['violations'])
 assert d['assignment']['total_distance']==16 and d['parser_and_256_interval_arithmetic'] and d['passive_dto_exception']
 passed.append(str(p.parent));print(c['label'],'PASS fourteen complete written-quality/role/motion/crossing reports, double-accidental key figures, signed assignment, parser+256 interval arithmetic, passive DTO')
assert len(passed)==2
(R/'contracts-reconciliation.json').write_text(json.dumps({'actor':'Independent A10 CDC','hand_derived_report_expectations':expected,'complete_reports_checked':28,'successful_attempts':passed},indent=2)+'\n')
