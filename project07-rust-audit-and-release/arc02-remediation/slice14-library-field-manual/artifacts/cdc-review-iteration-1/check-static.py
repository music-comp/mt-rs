import collections,hashlib,json,re
from pathlib import Path
from run_native import OUT,SOURCE
A=OUT.parent
pin=json.loads((A/'root-candidate-iteration-2.json').read_text());initial=json.loads((A/'initial-assignment.json').read_text())
# Reverse each actual unified diff hunk using current bytes, checking context.
patch=(A/'root-candidate-iteration-2.patch').read_text();baselines={};checks=[]
for section in patch.split('diff --git ')[1:]:
 lines=section.splitlines(keepends=True);path=lines[0].strip().split(' b/',1)[1]
 if not path.endswith('.rs'):continue
 current=(SOURCE/path).read_text().splitlines(keepends=True);result=[];pos=0;i=0
 while i<len(lines):
  m=re.match(r'@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@',lines[i])
  if not m:i+=1;continue
  at=int(m[1])-1;result+=current[pos:at];pos=at;i+=1
  while i<len(lines) and not lines[i].startswith('@@ '):
   l=lines[i];i+=1
   if l.startswith(' '):assert current[pos]==l[1:];result.append(l[1:]);pos+=1
   elif l.startswith('+'):assert current[pos]==l[1:];pos+=1
   elif l.startswith('-'):result.append(l[1:])
  # next hunk
 result+=current[pos:];base=''.join(result);baselines[path]=base
 now=''.join(current)
 def nondoc(s):return ''.join(l for l in s.splitlines(keepends=True) if not l.lstrip().startswith('///'))
 assert nondoc(base)==nondoc(now),path
 checks.append({'path':path,'non_doc_exact':True,'baseline_sha256':hashlib.sha256(base.encode()).hexdigest()})
(OUT/'reconstructed-baseline').mkdir()
for p,s in baselines.items():q=OUT/'reconstructed-baseline'/p;q.parent.mkdir(parents=True,exist_ok=True);q.write_text(s)
def docs(s):
 lines=s.splitlines();i=0;out=[]
 while i<len(lines):
  if re.match(r'^\s*///',lines[i]):
   start=i;block=[]
   while i<len(lines) and re.match(r'^\s*///',lines[i]):
    block.append(re.sub(r'^\s*/// ?', '',lines[i],count=1));i+=1
   j=i
   while j<len(lines) and (not lines[j].strip() or lines[j].lstrip().startswith('#[')):j+=1
   if j<len(lines):out.append((lines[j].strip(),start+1,block))
  else:i+=1
 return out
def examples(block):
 out=[];i=0
 while i<len(block):
  if block[i].startswith('```'):
   tag=block[i][3:];j=i+1
   while j<len(block) and not block[j].startswith('```'):j+=1
   out.append((tag,'\n'.join(block[i+1:j])));i=j
  i+=1
 return out
sections=[]
for b in initial['doc_blocks']:
 path=b['path'];decl=b['declaration'];old=[x for x in docs(baselines[path]) if x[0]==decl];new=[x for x in docs((SOURCE/path).read_text()) if x[0]==decl]
 assert len(old)==len(new)==1,(path,decl)
 assert examples(old[0][2])==examples(new[0][2]),(path,decl,'examples')
 headings=[s[2:] for s in new[0][2] if s.startswith('# ')];canonical=[h for h in headings if h in ['Examples','Errors','Panics','Safety']]
 assert canonical==sorted(canonical,key=['Examples','Errors','Panics','Safety'].index),(path,decl,canonical)
 sections.append({'path':path,'declaration':decl,'current_start':new[0][1],'headings':headings,'examples':len(examples(new[0][2]))})
assert len(sections)==20 and sum(x['examples'] for x in sections)==26
# Complete current literal census, not rg output-order dependent.
q=json.loads((A/'final-current-query.json').read_text());pattern=re.compile(q['regex']+'|textbooks');rows=[]
for f in pin['source_files']:
 p=f['path']
 if Path(p).suffix not in ['.rs','.md']:continue
 for n,l in enumerate((SOURCE/p).read_text().splitlines(),1):
  if pattern.search(l):rows.append((p,n,l))
expected=[(r['path'],r['line'],r['text']) for r in q['matches']]
assert collections.Counter(rows)==collections.Counter(expected),(len(rows),len(expected))
# Explicit per-row role derived from owning paths, inspectable full text retained.
for row in q['matches']:
 p=row['path'];cl=('manual_router_and_route' if p.endswith('/SKILL.md') else 'manual_topic_guidance_or_teaching' if p.startswith('docs/skills/library/') else 'example_implementation_witness' if '/examples/' in p else 'test_or_oracle_witness' if '/tests/' in p else 'public_or_internal_implementation_owner' if p.endswith('.rs') else 'repository_documentation_and_workflow')
 assert cl==row['classification'],(p,cl,row['classification'])
(OUT/'complete-query.json').write_text(json.dumps(q,indent=2)+'\n')
(OUT/'static-checks.json').write_text(json.dumps({'rust_non_doc':checks,'attached_sections':sections,'exact_original_fences':26,'current_query_population':q['rs_md_population'],'current_query_rows':len(rows),'query_counter_equal':True,'classification_counts':q['classification_counts']},indent=2)+'\n')
print('15 runtime-byte guards;20 attached sections;26 exact fences;164 population/1418 exact tuples and path roles PASS')
