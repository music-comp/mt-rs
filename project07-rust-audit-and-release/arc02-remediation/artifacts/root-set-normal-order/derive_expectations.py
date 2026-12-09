"""Independent finite-set packing/prime expectations; no production module import.
Left-to-right packing is an explicit proposed compatibility policy, not a product change.
"""
from pathlib import Path
import ast, json, hashlib
HOME=Path(__file__).resolve().parent

def zero(row):
    return [(x-row[0]) % 12 for x in row] if row else []

def normal(pcs):
    if not pcs:
        return []
    # Independently enumerate possible starts, using sorted modular offsets.
    starts=[]
    for start in pcs:
        distances=sorted((pc-start) % 12 for pc in pcs)
        order=[(start+d) % 12 for d in distances]
        starts.append((distances[-1],distances,start,order))
    return min(starts)[3]

def prime(pcs):
    if not pcs:
        return []
    # Enumerate all T/I images, independently applying the explicit packing rule.
    images=[[((sign*pc)+shift) % 12 for pc in pcs]
            for sign in [-1,1] for shift in range(12)]
    return min(zero(normal(image)) for image in images)

def vector(pcs):
    pairs=[min((b-a) % 12,(a-b) % 12)
           for i,a in enumerate(pcs) for b in pcs[i+1:]]
    return [pairs.count(ic) for ic in range(1,7)]

observed=(HOME/'actual-4096.log').read_text().splitlines()
assert len(observed)==4096
rows=[]; differences=[]; prime_changes=[]; vector_changes=[]
for index,line in enumerate(observed):
    mask_text,n_text,pf_text,iv_text,forte_text=line.split('|')
    mask=int(mask_text);assert mask==index
    pcs=[pc for pc in range(12) if mask & (1 << pc)]
    expected_n=normal(pcs);expected_pf=prime(pcs);expected_iv=vector(pcs)
    actual_n=ast.literal_eval(n_text);actual_pf=ast.literal_eval(pf_text)
    actual_iv=ast.literal_eval(iv_text)
    if actual_n!=expected_n:
        differences.append({'mask':mask,'pcs':pcs,'old':actual_n,'expected':expected_n})
    if actual_pf!=expected_pf:
        prime_changes.append({'mask':mask,'old':actual_pf,'expected':expected_pf})
    if actual_iv!=expected_iv:
        vector_changes.append(mask)
    rows.append({'mask':mask,'normal':expected_n,'prime':expected_pf,'interval_vector':expected_iv})
fixture={'definition':'Minimum outer span, then lexicographically smallest ascending offsets from the first PC; identical offsets tie by smallest starting PC. PC order is a cyclic ascending rotation, not physical register or chord stack. Prime is the smallest zero-based normal across the complete T/I group.','cases':rows}
encoded=json.dumps(fixture,separators=(',',':'))+'\n'
(HOME/'proposed-4096-oracle.json').write_text(encoded)
summary={'source_pin':'89a727e7455292b350a92fdb9b397129194b61ee','sets':4096,'distinct_prime_forms':len({tuple(r['prime']) for r in rows}),'prime_counts_by_cardinality':{str(n):len({tuple(r['prime']) for r in rows if r['mask'].bit_count()==n}) for n in range(13)},'normal_differences':len(differences),'prime_differences':len(prime_changes),'interval_vector_differences':len(vector_changes),'fixture_bytes':len(encoded.encode()),'fixture_sha256':hashlib.sha256(encoded.encode()).hexdigest(),'actual_log_sha256':hashlib.sha256((HOME/'actual-4096.log').read_bytes()).hexdigest(),'first_normal_differences':differences[:5],'prime_changes':prime_changes,'four_note_witness':normal([1,4,8,9]),'method_discriminator':{'input':[0,1,5,6,8],'normal':normal([0,1,5,6,8]),'prime':prime([0,1,5,6,8])},'limits':['Default-feature exact-module baseline runs, not optional-feature or workspace acceptance.','No product repair was performed; the expected normalization policy is a proposal requiring final source/design review.','The independent math reads masks and its explicit rule, never production normal-form/prime output as expected values.']}
(HOME/'proposed-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
