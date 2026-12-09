"""Independent integer/permutation readiness checks; no product import or execution."""
from itertools import product, permutations
from pathlib import Path
import json, math, hashlib
NATURAL = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)
def note(letter, accidental, octave):
    return dict(letter=letter, accidental=accidental, octave=octave)
def sound(n):
    return 12 * (n['octave'] + 1) + NATURAL[n['letter']] + n['accidental']
def ranks(a,b):
    assert len(a)==len(b)
    mapping=[None]*len(a)
    for (_,i),(_,j) in zip(sorted((x,i) for i,x in enumerate(a)),sorted((x,j) for j,x in enumerate(b))):
        mapping[i]=j
    ds=[b[j]-a[i] for i,j in enumerate(mapping)]
    return dict(destination_indices=mapping, signed_movements=ds,total_distance=sum(map(abs,ds)))
def brute(a,b):
    return min(sum(abs(b[j]-a[i]) for i,j in enumerate(p)) for p in permutations(range(len(a))))
checked=0; assignments=0; by_size={}
for n in range(4):
    vectors=list(product((-116,0,60,3210), repeat=n)); count=0
    for a in vectors:
        for b in vectors:
            assert ranks(a,b)['total_distance']==brute(a,b)
            count+=1;assignments+=math.factorial(n)
    checked+=count;by_size[str(n)]=count
for n in (4,5,6):
    for seed in range(32):
        a=[-116+((seed*173+i*577+i*i*31)%3327) for i in range(n)]
        b=[-116+((seed*379+i*97+i*i*233)%3327) for i in range(n)]
        assert ranks(a,b)['total_distance']==brute(a,b)
        checked+=1;assignments+=math.factorial(n)
    by_size[str(n)]=32
cases=[]
def case(label,a,b):
    A=list(map(sound,a));B=list(map(sound,b));result=ranks(A,B)
    if len(a)<=6:assert result['total_distance']==brute(A,B)
    cases.append(dict(label=label,source_notes=a,target_notes=b,source_sounds=A,target_sounds=B,**result))
for label,a,b in [
 ('Cb4-B3',note('C',-1,4),note('B',0,3)),
 ('B#3-C4',note('B',1,3),note('C',0,4)),
 ('B#4-C5',note('B',1,4),note('C',0,5)),
 ('Cb4-B4 same-PC different-octave',note('C',-1,4),note('B',0,4)),
 ('B#4-C4 same-PC different-octave',note('B',1,4),note('C',0,4)),
 ('symbolic_min_to_max',note('C',-128,0),note('B',127,255)),
 ('symbolic_max_to_min',note('B',127,255),note('C',-128,0))]:case(label,[a],[b])
case('all-valid-MIDI four octave shifts total432',[note(l,a,0) for l,a in [('C',0),('C',1),('D',0),('D',1)]],[note(l,a,9) for l,a in [('C',0),('C',1),('D',0),('D',1)]])
case('C0-C11 wide signed movement132',[note('C',0,0)],[note('C',0,11)])
case('rank-stable nonunique optimum',[note('C',0,4),note('C',1,4)],[note('D',1,4),note('D',0,4)])
case('equal-sound distinct spelling original-index ties',[note('C',1,4),note('D',-1,4)],[note('D',-1,4),note('C',1,4)])
case('unsorted original-source output',[note('E',0,4),note('C',0,4)],[note('C',0,4),note('E',0,4)])
case('both empty',[],[])
pcs=[('C',0),('C',1),('D',0),('D',1),('E',0),('F',0),('F',1),('G',0),('G',1),('A',0),('A',1),('B',0)]
source_order=[11,0,10,1,9,2,8,3,7,4,6,5];target_order=[5,0,8,2,10,4,11,1,7,3,9,6]
case('twelve unsorted voices exact144',[note(*pcs[i],4) for i in source_order],[note(*pcs[i],5) for i in target_order])
assert cases[-1]['total_distance']==144 and cases[-1]['signed_movements']==[12]*12
metric=[]
for a,b,total in [([0,11,70,127],[5,64,65,126],64),([0,1,126,127],[2,3,124,125],8),([48,55,62,69],[50,57,64,69],6)]:
    assert sum(abs(x-y) for x,y in zip(a,b))==brute(a,b)==total
    metric.append(dict(source_midi=a,target_midi=b,positional=total,all24_minimum=total))
result=dict(author='CDC /root/cdc OpenAI GPT6.1 Sol High',source_pin='89a727e7455292b350a92fdb9b397129194b61ee',method='Pure Python natural-letter/signed-octave integer arithmetic; exhaustive endpoint permutations independently check rank-cost model. No Rust/current product execution, no timing benchmark, no new API acceptance.',exhaustive_small_cases=dict(alphabet=[-116,0,60,3210],all_ordered_vector_pairs_through_n3=True,deterministic32_cases_each_n4_n5_n6=True,cases_by_size=by_size,total_cases=checked,total_permutations_evaluated=assignments,mismatches=0),literal_cases=cases,retained_sorted_four_voice_controls=metric,length_errors=[dict(source_length=0,target_length=1,error='LengthMismatch { from: 0, to: 1 }'),dict(source_length=1,target_length=0,error='LengthMismatch { from: 1, to: 0 }'),dict(source_length=2,target_length=1,error='LengthMismatch { from: 2, to: 1 }')],checked_total_private_controls=[dict(total=2**64-2,distance=1,result=2**64-1),dict(total=2**64-1,distance=0,result=2**64-1),dict(total=2**64-1,distance=1,error='DistanceOverflow')],limits='Brute-force costs checked only n<=6. Twelve-voice literal expected by signed-coordinate/rank proof, not factorial enumeration or runtime speed measurement. Future tests must independently check actual Rust helper/callers on accepted predecessors.')
p=Path(__file__).with_name('literal-oracles.json');p.write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'cases':checked,'assignments':assignments,'mismatches':0,'literal_cases':len(cases),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()},indent=2))
