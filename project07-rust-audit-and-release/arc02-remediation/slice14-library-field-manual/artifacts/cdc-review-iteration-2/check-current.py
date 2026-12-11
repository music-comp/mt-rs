import collections,hashlib,json,re,shutil
from pathlib import Path
from run_native import OUT,SOURCE
A=OUT.parent;pin=json.loads((A/'root-candidate-iteration-3.json').read_text());initial=json.loads((A/'initial-assignment.json').read_text());oldcopy=A/'cdc-review-iteration-1/faithful-source-copy'
def rusts(p):
 ls=p.read_text().splitlines();i=0;out=[]
 while i<len(ls):
  if ls[i]=='```rust':
   j=i+1
   while ls[j]!='```':j+=1
   out.append('\n'.join(ls[i+1:j])+'\n');i=j
  i+=1
 return out
nowguides=[]
for p in sorted((SOURCE/'docs/skills/library').rglob('*.md')):
 rel=p.relative_to(SOURCE);assert rusts(p)==rusts(oldcopy/rel);nowguides+=rusts(p)
assert len(nowguides)==36
base={f['path']:f for f in initial['source_files']};current={f['path']:f for f in pin['source_files']};changed=[p for p in base if current[p]['sha256']!=base[p]['sha256']];new=sorted(set(current)-set(base));assert len(changed)==18 and len(new)==13 and len(base)-len(changed)==151;assert sorted(changed+new)==sorted(pin['changed_paths'])
q= re.compile(r'PcChord|PcStack|VoicedChord|QuartalVoicedChord|interval_structure|quintal_stack|quartal_stack|quintal_root|quartal_root|absolute_semitones|midi_pitch|prime_form|normal_order|Harmonization|coverage-check|publish-dry-run|package-check|rust-version|MSRV|docs/skills|assets/ai/(?:rust|ai-rust)|4315|4,315|textbooks');rows=[];population=[]
for p in current:
 if Path(p).suffix not in ['.rs','.md']:continue
 population.append(p)
 for n,l in enumerate((SOURCE/p).read_text().splitlines(),1):
  if not q.search(l):continue
  cl='manual_router_and_route' if p.endswith('/SKILL.md') else 'manual_topic_guidance_or_teaching' if p.startswith('docs/skills/library/') else 'example_implementation_witness' if '/examples/' in p else 'test_or_oracle_witness' if '/tests/' in p else 'public_or_internal_implementation_owner' if p.endswith('.rs') else 'repository_documentation_and_workflow'
  rows.append({'path':p,'line':n,'text':l,'classification':cl})
assert len(population)==164 and len(rows)==1417
# Author schema does not govern the independently generated tuple population.
author=json.loads((A/'iteration03/cc-execution/final-complete-query.json').read_text());print('authorquerykeys',list(author));ar=author.get('matches',author.get('rows'));assert isinstance(ar,list)
assert collections.Counter((r['path'],r['line'],r['text']) for r in rows)==collections.Counter((r['path'],r['line'],r['text']) for r in ar)
(OUT/'complete-current-query.json').write_text(json.dumps({'population':population,'matches':rows,'classification_counts':dict(collections.Counter(r['classification'] for r in rows))},indent=2)+'\n')
def assertions(text):
 out=[]
 for m in re.finditer(r'\bassert(?:_eq|_ne)?!\(',text):
  start=m.start();i=m.end();depth=1;quoted=False;escaped=False
  while depth:
   c=text[i]
   if quoted:
    if escaped:escaped=False
    elif c=='\\':escaped=True
    elif c=='"':quoted=False
   else:
    if c=='"':quoted=True
    elif c=='(':depth+=1
    elif c==')':depth-=1
   i+=1
  out.append(text[start:i])
 return out
def norm(s):
 s=s.replace('.unwrap()','?');tokens=re.findall(r'"(?:\\.|[^"\\])*"|\w+|[^\s]',s);return ''.join(tokens)
old=assertions((oldcopy/'README.md').read_text());newa=assertions((SOURCE/'README.md').read_text());oldc=collections.Counter(map(norm,old));newc=collections.Counter(map(norm,newa));missing=[a for a in old if norm(a) in (oldc-newc)];added=[a for a in newa if norm(a) in (newc-oldc)]
(OUT/'assertion-comparison.json').write_text(json.dumps({'old_count':len(old),'new_count':len(newa),'old_not_exactly_normalized':missing,'new_not_exactly_normalized':added},indent=2)+'\n');print('assertions',len(old),len(newa));print('unmatchedOLD',json.dumps(missing,indent=2));print('unmatchedNEW',json.dumps(added,indent=2));print('guides36exact; fullscope31/151; query164/1417')
(OUT/'current-scope.json').write_text(json.dumps({'changed_existing':changed,'new':new,'protected':151,'guide_rust_bodies_exact':36,'query_population':164,'query_rows':1417,'rustdoc26_retained_by_all15_file_equality':True},indent=2)+'\n')
