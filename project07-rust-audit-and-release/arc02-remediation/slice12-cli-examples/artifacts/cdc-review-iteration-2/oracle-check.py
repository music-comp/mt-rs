from pathlib import Path
import json,hashlib,heapq,itertools
P=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation');L=P/'slice12-cli-examples';R=L/'artifacts/cdc-review-iteration-2';S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');op=L/'artifacts/iteration02/root-fixed-melody-oracle.json';o=json.loads(op.read_text());fp=Path(o['accepted09_candidate_fixture']);f=json.loads(fp.read_text());assert hashlib.sha256(fp.read_bytes()).hexdigest()==o['candidate_fixture_sha256']
for name,h in o['critical_protected_library_hashes'].items():assert hashlib.sha256((S/name).read_bytes()).hexdigest()==h
for target,row in enumerate(f['rows']):
 assert row['target']==target
 for scope in ['both','quintal','quartal']:
  assert len({tuple(c) for c in row[scope]})==len(row[scope])
  for c in row[scope]:assert c==sorted(c) and len(set(c))==4 and c[-1]==target and all(type(x)is int and 0<=x<=127 for x in c)
def edge(a,b):return sum(abs(x-y) for x,y in zip(a,b))
def search(layers,k):
 bound=[[0]*len(layers[0])]
 for j in range(1,len(layers)):
  bound.append([min(bound[j-1][i]+edge(c,v) for i,c in enumerate(layers[j-1])) for v in layers[j]])
 queue=[(cost,(i,),0) for i,cost in enumerate(bound[-1])];heapq.heapify(queue);out=[]
 while queue and len(out)<k:
  score,rev,known=heapq.heappop(queue);j=len(layers)-len(rev)
  if not j:
   indices=list(reversed(rev));chords=[layer[i] for layer,i in zip(layers,indices)];edges=[edge(a,b) for a,b in zip(chords,chords[1:])];assert sum(edges)==known==score
   out.append(dict(indices=indices,chords=chords,per_step=edges,total=score));continue
  for i,prev in enumerate(layers[j-1]):
   value=known+edge(prev,layers[j][rev[-1]]);heapq.heappush(queue,(value+bound[j-1][i],rev+(i,),value))
 return out
q=P/'slice09-finite-harmonization/artifacts/cc09-execution/oracle';small=json.loads((q/'small-colex-literal-oracle.json').read_text());got=search(small['layers'],len(small['all_paths']));assert [{k:x[k] for k in ['indices','per_step','total']} for x in got]==small['all_paths']
for scope in ['quintal','quartal']:
 expected=json.loads((q/f'path-oracle-{scope}-60-64-67.json').read_text());assert search([f['rows'][t][scope] for t in [60,64,67]],50)==expected['top_paths']
for section in o['sections']:
 got=search([f['rows'][t][section['scope']] for t in section['targets']],section['k']);assert got==[{k:x[k] for k in ['indices','chords','per_step','total']} for x in section['paths']]
# Independently reconstruct all metadata expectations from the literal recipe/template policy.
m=json.loads((P/'artifacts/cli-package-design-prerequisites/initial12-reviewer-static-intake/static-math.json').read_text());recipes=['777','767','787','676','686','878','868','776','877','867','876','788','786','688'];type_order=['Diatonic','MelodicMinor','HarmonicMinor','PentatonicMajor','PentatonicMinor','Blues','Chromatic','WholeTone','Octatonic'];templates=[('PentatonicMajor',[0,2,4,7,9]),('PentatonicMinor',[0,3,5,7,10]),('Diatonic',[0,2,4,5,7,9,11]),('MelodicMinor',[0,2,3,5,7,9,11]),('HarmonicMinor',[0,2,3,5,7,8,11]),('WholeTone',[0,2,4,6,8,10]),('Blues',[0,3,5,6,7,10]),('Octatonic',[0,1,3,4,6,7,9,10]),('Octatonic',[0,2,3,5,6,8,9,11])]
def normalzero(pcs):
 p=sorted(pcs);n=len(p);rots=[p[i:]+p[:i] for i in range(n)];offsets=[[(v-r[0])%12 for v in r] for r in rots];return min(offsets,key=lambda z:(z[-1],z))
for digits,row in zip(recipes,m['rows']):
 raw=[0]
 for d in digits:raw.append(raw[-1]+int(d))
 pcs=sorted(x%12 for x in raw);steps=[(pcs[(i+1)%4]-pcs[i])%12 for i in range(4)];assert row['representative_pcs']==pcs and row['steps']==steps
 prime=min(normalzero({(sign*x+t)%12 for x in pcs}) for sign in [-1,1] for t in range(12));assert prime==row['prime_form']
 modes=[];seen=set()
 for i in range(4):
  rot=steps[i:]+steps[:i]
  if tuple(rot) in seen:continue
  seen.add(tuple(rot));modes.append(dict(rotation=i,steps=rot,pcs_from_c=[0,rot[0],rot[0]+rot[1],sum(rot[:3])],opening=rot[0]))
 assert modes==row['modes'];parents=[]
 for ty,template in templates:
  for root in range(12):
   vals=sorted((x+root)%12 for x in template)
   if set(pcs)<=set(vals):parents.append(dict(scale_type=ty,root=root,pcs=vals,coverage_ratio=[4,len(vals)]))
 parents.sort(key=lambda x:(len(x['pcs']),type_order.index(x['scale_type']),x['root']));assert parents==row['parents']
summary={'method':'CDC pure-Python full-data replay of independent source-free best-first scalar-bound/colex oracle; all expected paths compared. Metadata rederived independently from14literal digits/allTI/rotations/nine templates, actual enum order. No Rust/native output used as expectations. Root method/oracle authorship retained.','oracle_sha256':hashlib.sha256(op.read_bytes()).hexdigest(),'critical_actual_library_hashes_equal':len(o['critical_protected_library_hashes']),'candidate_cases':384,'small_paths':len(small['all_paths']),'two_exhaustive_438976_controls':'all50 each exact','fixed_paths':11,'tuples':77,'edges':66,'metadata_orbits':14,'metadata_modes':sum(len(r['modes']) for r in m['rows']),'metadata_parents':sum(len(r['parents']) for r in m['rows']),'functional_limit':'All eleven fixed paths zero canonical pathways; no nontrivial reorder claim.'}
(R/'oracle-check.json').write_text(json.dumps(summary,indent=2)+'\n');print(summary)
