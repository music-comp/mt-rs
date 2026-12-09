"""CDC independent review of preserved root evidence; no Rust or product writes."""
from pathlib import Path
from collections import Counter
import ast, hashlib, json, re, subprocess
ARC=Path(__file__).resolve().parent.parent
ROOT=ARC/'artifacts/root-set-normal-order'
PIN='89a727e7455292b350a92fdb9b397129194b61ee'
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
# Different construction from root's modular-start sort: unwrap each cyclic rotation.
def rotations(pcs):
    if not pcs:return [(0,(),0,())]
    s=sorted(pcs); extended=s+[p+12 for p in s]
    rows=[]
    for i in range(len(s)):
        u=extended[i:i+len(s)]; offsets=tuple(x-u[0] for x in u)
        rows.append((offsets[-1],offsets,u[0]%12,tuple(x%12 for x in u)))
    return rows

def normal(pcs):return list(min(rotations(pcs))[3])
def prime(pcs):
    # T changes origin but not cyclic gap/offset patterns; only two orientations needed.
    candidates=[]
    for oriented in [pcs,sorted((-p)%12 for p in pcs)]:
        rs=rotations(oriented);span=min(r[0] for r in rs)
        candidates.extend(r[1] for r in rs if r[0]==span)
    return list(min(candidates))
def vector(pcs):
    c=Counter(min(abs(b-a),12-abs(b-a)) for i,a in enumerate(pcs) for b in pcs[i+1:])
    return [c[k] for k in range(1,7)]

repo=Path.cwd()
source={name:subprocess.check_output(['git','show',PIN+':crates/mt/src/set_class/'+name],cwd=repo) for name in ['mod.rs','forte.rs']}
assert all((ROOT/'set_class'/name).read_bytes()==blob for name,blob in source.items())
observation=json.loads((ROOT/'all-sets-observation.json').read_text())
for f in observation['files']:
    p=ROOT/f['path'];assert p.stat().st_size==f['bytes'] and sha(p)==f['sha256']
earlier=json.loads((ROOT/'root-observation.json').read_text())
for f in earlier['artifacts']:
    p=ROOT/f['path'];assert p.stat().st_size==f['bytes'] and sha(p)==f['sha256']
assert (ROOT/'all-sets-debug.log').read_bytes()==(ROOT/'all-sets-release.log').read_bytes()==(ROOT/'actual-4096.log').read_bytes()
expected=json.loads((ROOT/'proposed-4096-oracle.json').read_text()); assert len(expected['cases'])==4096
native=(ROOT/'actual-4096.log').read_text().splitlines();assert len(native)==4096
forte={tuple(map(int,pcs.split(','))):name for pcs,name in re.findall(r'\(&\[([\d, ]+)\], "([^"]+)"\)',source['forte.rs'].decode())}
assert len(forte)==41
changed=0;by_card={n:set() for n in range(13)};labels=Counter();witness=[]
for mask,(line,e) in enumerate(zip(native,expected['cases'])):
    m,n,pf,iv,label=line.split('|');assert int(m)==mask==e['mask'];pcs=[i for i in range(12) if mask&(1<<i)]
    N,P,V=normal(pcs),prime(pcs),vector(pcs)
    assert (N,P,V)==(e['normal'],e['prime'],e['interval_vector'])
    assert ast.literal_eval(pf)==P and ast.literal_eval(iv)==V
    changed+=ast.literal_eval(n)!=N;by_card[len(pcs)].add(tuple(P))
    f=forte.get(tuple(P));assert label==('None' if f is None else 'Some('+json.dumps(f)+')');labels['Some' if f else 'None']+=1
    assert sum(V)==len(pcs)*(len(pcs)-1)//2
assert changed==639
for pcs in [[1,4,8,9],[0,5,7],[0,1,5,6,8],[0,3,6,9],[],[7],list(range(12))]:witness.append({'pcs':pcs,'normal':normal(pcs),'prime':prime(pcs)})
# Complete original caller query, preserving exact arguments and reproducible output hash.
argv=['git','grep','-n','-E','normal_form|prime_form|forte_number|PitchClassSet',PIN,'--','*.rs','*.md']
query=subprocess.check_output(argv,cwd=repo,text=True)
result={'reviewer':'CDC /root/cdc OpenAI GPT6.1 Sol High','source_pin':PIN,'root_authorship':'Root owns native runs, original oracle/derivation/history; CDC rechecks existing complete data with independent Python, not new native execution. No full oracle copied.','root_files_all_declared_hashes_bytes_verified':True,'exact_module_hashes':{name:hashlib.sha256(b).hexdigest() for name,b in source.items()},'native_profiles_byte_identical':True,'all_native_rows_and_oracle_rows_checked':4096,'normal_changes':changed,'prime_mismatches':0,'vector_mismatches':0,'forte_output_mismatches':0,'distinct_TI_prime_forms':sum(map(len,by_card.values())),'prime_counts_by_cardinality':[len(by_card[i]) for i in range(13)],'lookup_entries':41,'actual_optional_lookup_results':dict(labels),'oracle_sha256':sha(ROOT/'proposed-4096-oracle.json'),'native_sha256':sha(ROOT/'actual-4096.log'),'witnesses':witness,'query':{'argv':argv,'matches':len(query.splitlines()),'paths':len({l.split(':')[1] for l in query.splitlines()}),'sha256':hashlib.sha256(query.encode()).hexdigest()},'limits':'Readiness at89 only; no Rust/live source/build/index mutation, no actual accepted07 revalidation/source repair/new finding/catalog certification. Python expectations use unwrap/offset and two orientations, not production outputs as expected or root derivation import.'}
(ARC/'artifacts/set-normal-order-readback.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
