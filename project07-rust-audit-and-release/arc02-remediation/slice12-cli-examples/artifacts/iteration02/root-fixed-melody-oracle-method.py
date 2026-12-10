"""Prospective independent finite expectations. NO product/native invocation or old-file writes."""
from pathlib import Path
import hashlib,heapq,itertools,json
arc=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation')
old=arc/'slice09-finite-harmonization/artifacts'; oracle=old/'cc09-execution/oracle'
fixture_path=oracle/'candidate-tuples-384.json';fixture=json.loads(fixture_path.read_text())
rows=fixture['rows'];assert [r['target'] for r in rows]==list(range(128))
for row in rows:
 for scope in ['both','quintal','quartal']:
  for c in row[scope]:assert len(c)==4 and c==sorted(c) and len(set(c))==4 and c[-1]==row['target'] and all(type(x)is int and 0<=x<=127 for x in c)
  assert len({tuple(c) for c in row[scope]})==len(row[scope])
p9=json.loads((old/'root-candidate-iteration-2.json').read_text());p12=json.loads((arc/'slice12-cli-examples/artifacts/root-candidate-iteration-2.json').read_text())
a={r['path']:r['sha256'] for r in p9['source_files']};b={r['path']:r['sha256'] for r in p12['source_files']}
critical=[p for p in a if p.startswith(('crates/mt/src/harmonize/','crates/mt/src/quintal/','crates/mt/src/quartal/'))]
assert all(a[p]==b[p] for p in critical),'Candidate/library policy changed since accepted09'
def edge(a,b):return sum(abs(x-y) for x,y in zip(a,b))
def k_paths(layers,k):
 # Independent global best-first enumeration in reversed index order. Exact
 # min-cost prefix bounds come from a scalar shortest-path pass, NOT top-K DP.
 prefix=[[0]*len(layers[0])]
 for j in range(1,len(layers)):
  prefix.append([min(prefix[j-1][i]+edge(c,v) for i,c in enumerate(layers[j-1])) for v in layers[j]])
 heap=[];expanded=0;answer=[]
 for i,cost in enumerate(prefix[-1]):heapq.heappush(heap,(cost,(i,),0))
 while heap and len(answer)<k:
  bound,rev,backcost=heapq.heappop(heap);expanded+=1;j=len(layers)-len(rev)
  if j==0:
   indices=tuple(reversed(rev));chords=[layers[n][i] for n,i in enumerate(indices)];edges=[edge(x,y) for x,y in zip(chords,chords[1:])]
   assert sum(edges)==bound==backcost
   answer.append({'indices':list(indices),'chords':chords,'per_step':edges,'total':bound});continue
  boundary=layers[j][rev[-1]]
  for i,previous in enumerate(layers[j-1]):
   cost=backcost+edge(previous,boundary);heapq.heappush(heap,(cost+prefix[j-1][i],rev+(i,),cost))
 assert [(x['total'],tuple(reversed(x['indices']))) for x in answer]==sorted((x['total'],tuple(reversed(x['indices']))) for x in answer)
 return answer,expanded
small=json.loads((oracle/'small-colex-literal-oracle.json').read_text());got,_=k_paths(small['layers'],len(small['all_paths']))
assert [{k:r[k] for k in ['indices','per_step','total']} for r in got]==small['all_paths']
controls=[]
for scope in ['quintal','quartal']:
 expected=json.loads((oracle/f'path-oracle-{scope}-60-64-67.json').read_text());got,n=k_paths([rows[t][scope] for t in [60,64,67]],50)
 assert got==expected['top_paths'],scope
 controls.append({'scope':scope,'whole_exhaustive_oracle_paths_compared':50,'exhaustive_population':438976,'best_first_pops':n})
melody=[60,62,64,62,67,69,72];targets=[x-12 for x in melody];sections=[]
for scope,k in [('both',5),('quintal',3),('quartal',3)]:
 layers=[rows[t][scope] for t in targets];paths,n=k_paths(layers,k)
 for r in paths:
  for c,t,layer in zip(r['chords'],targets,layers):assert c[-1]==t and c in layer
 sections.append({'scope':scope,'k':k,'targets':targets,'layer_counts':[len(v) for v in layers],'best_first_pops':n,'paths':paths})
out={'status':'PROSPECTIVE INDEPENDENT EXPECTATIONS ONLY; no current Rust/process/SMF acceptance or product invocation','source12_C2_tree':p12['source_tree_sha256'],'accepted09_candidate_fixture':str(fixture_path),'candidate_fixture_sha256':hashlib.sha256(fixture_path.read_bytes()).hexdigest(),'critical_protected_library_hashes':{p:a[p] for p in critical},'method':'Global best-first reversed-index path enumeration using exact scalar prefix minimum-cost bounds, sorted by total and colex indices; independent selected-layer tuples from accepted09 full 384-case mathematical fixture. No production top-K code used.','method_controls':controls,'small_complete_literal_paths_compared':len(got) if False else len(small['all_paths']),'melody':melody,'top_voice_offset':-12,'sections':sections}
p=Path('/tmp/mt-rs-root12-fixed-melody-oracle.json');assert not p.exists();p.write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({'output':str(p),'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'critical_unchanged_library_files':len(critical),'controls':controls,'sections':[{'scope':s['scope'],'layer_counts':s['layer_counts'],'totals':[r['total'] for r in s['paths']],'best_first_pops':s['best_first_pops']} for s in sections]},indent=2))
