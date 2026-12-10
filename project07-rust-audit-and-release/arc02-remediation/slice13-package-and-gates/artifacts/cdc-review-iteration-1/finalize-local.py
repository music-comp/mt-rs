from review import *
import re
PLANNING=SOURCE.parent/'planning'
fr=json.loads((LEAF/'artifacts/reviewer-input-freeze.json').read_text())
changed=[]
for x in fr['input_files']:
 p=PLANNING/x['path'];b=p.read_bytes()
 if (len(b),sha(b))!=(x['bytes'],x['sha256']):changed.append(x['path'])
allowed=[str(LEAF.relative_to(PLANNING)/p) for p in ['ledger.md','slice-plan.md']]
assert sorted(changed)==sorted(allowed),changed
criterion_count=0
for item in fr['first_five']:
 rows=[]
 for line in (PLANNING/item['path']).read_text().splitlines():
  if re.match(r'^\| [PAS]\d+\s*\|',line):rows.append([v.strip() for v in line.strip().strip('|').split('|')][:5])
 assert rows==item['first_five'],item['path'];criterion_count+=len(rows)
assert criterion_count==32
src=guard();(HOME/'source-after-local.json').write_text(json.dumps(src,indent=2)+'\n')
(HOME/'final-local-guards.json').write_text(json.dumps({'utc':now(),'frozen_planning_inputs':len(fr['input_files']),'exact_unchanged':len(fr['input_files'])-len(changed),'authorized_evolving':changed,'original_first_five_exact':criterion_count,'source_tuples_exact':len(src['source_files']),'source_lock':src['lock'],'Root_Git_identity':'383296ead8aba1260c23f68dc2bfe9bfc11681da; direct review Git prohibited/not run. Current archive VCS matches.','full_close':'S08/S09/full13/A09 OPEN; retro/datedparents deferred to actualCI.'},indent=2)+'\n')
# Inventory includes every own durable evidence input/output plus actual evolving leaf records;
# Python bytecode caches are incidental generated outputs, not evidence or source changes.
paths=[p for p in HOME.rglob('*') if p.is_file() and '__pycache__' not in p.parts and p.name not in ['inventory.json','local-handback.json']]
paths += [LEAF/'cdc-verification.md',LEAF/'ledger.md',LEAF/'slice-plan.md']
entries=[{'path':str(p.relative_to(PLANNING)),'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())} for p in sorted(paths)]
inv={'utc':now(),'qualification':'Own independent local review evidence plus canonical verification and two authorized evolving leaf records. Excludes self and final handback to avoid hash cycle; excludes incidental own __pycache__. No target binary cache included. Actual four .crate archives are intentional evidence.','files':entries,'file_count':len(entries),'bytes':sum(x['bytes'] for x in entries)}
(HOME/'inventory.json').write_text(json.dumps(inv,indent=2)+'\n')
hand={'utc':now(),'verdict':'WHOLE ORIGINAL-SCOPE LOCAL SOURCE/NATIVE/CLEAN-PACKAGE ACCEPTED','candidate_commit':'383296ead8aba1260c23f68dc2bfe9bfc11681da','source_tree':PIN['source_tree_sha256'],'source_files':169,'lock':src['lock'],'Make':sha((SOURCE/'Makefile').read_bytes()),'source_ownership':'Read-only Source/native custody returned to Root; no Source edits/direct Git/MAIN/publication','target_returned':str(TARGET),'pending':'S08 actual exact pushed-head CI, S09/full13/A09 close/mandatoryretrospective/datedparents; later14/A10/Arc03/bothpub/install/main/tag/release/Operator separately open.','local_native_complete':True,'process_stop':'Every recorded native/public subprocess waited to completion; interrupted sandbox package group confirmed stopped before retries. Final process snapshot is separately recorded. No further Source/native/target work after this handback.','inventory':{'path':str(HOME/'inventory.json'),'sha256':sha((HOME/'inventory.json').read_bytes()),'files':len(entries),'bytes':inv['bytes']},'canonical_records':[{'path':str(p),'bytes':p.stat().st_size,'sha256':sha(p.read_bytes())} for p in [LEAF/'cdc-verification.md',LEAF/'ledger.md',LEAF/'slice-plan.md']]}
(HOME/'local-handback.json').write_text(json.dumps(hand,indent=2)+'\n');print(json.dumps(hand,indent=2))
