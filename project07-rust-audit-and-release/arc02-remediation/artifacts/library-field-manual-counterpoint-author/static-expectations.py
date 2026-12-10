"""Literal documentation arithmetic only; no realization/checker implementation."""
import json
letters='CDEFGAB';natural=[0,2,4,5,7,9,11]
def coordinates(note):
    letter,accidental,octave=note
    i=letters.index(letter)
    return {'note':note,'staff':7*octave+i,'sound':12*(octave+1)+natural[i]+accidental}
notes=[('G',0,3),('C',-1,4),('E',1,4),('F',1,4),('F',2,4),('F',0,4),('A',0,4),('E',12,4),('G',0,4),('E',0,5),('E',0,36),('C',0,4),('D',0,4),('E',0,4),('C',0,5),('D',0,5),('B',0,4)]
frame=[(('C',0,4),('G',0,4)),(('D',0,4),('A',0,4)),(('E',0,4),('D',0,4))]
spans=[]
for cf,cp in frame:
    a=coordinates(cf);b=coordinates(cp)
    # For these natural literal dyads, canonical written order is directly known.
    ordered=sorted([a,b],key=lambda x:(x['staff'],x['sound']))
    spans.append({'cf':a,'cp':b,'written_D':ordered[1]['staff']-ordered[0]['staff'],'signed_C':ordered[1]['sound']-ordered[0]['sound'],'cp_minus_cf_sound':b['sound']-a['sound']})
assert [coordinates(n)['sound'] for n in [('C',-1,4),('E',1,4)]] == [59,65]
assert [coordinates(('F',a,4))['sound'] for a in [1,2,0]] == [66,67,65]
assert [coordinates(n)['sound'] for n in [('E',12,4),('G',0,4)]] == [76,67]
assert [coordinates(n)['sound'] for n in [('E',12,4),('E',0,5)]] == [76,76]
assert divmod(255-1,7) == (36,2) and coordinates(('E',0,36))['sound'] == 448
assert coordinates(('B',1,3))['sound'] == coordinates(('C',0,4))['sound'] == 60
assert coordinates(('E',-128,4))['sound'] == -64
assert divmod(7*255+2+(2-1),7) == (255,3) and 1+127 == 128
# Root adopted B255, rather than E255, for simultaneous range failures.
assert divmod(7*255+6+(2-1),7) == (256,0) and 1+127 == 128
assert divmod(7*255+6+(2-1),7) == (256,0)
assert [(r['written_D'],r['signed_C'],r['cp_minus_cf_sound']) for r in spans] == [(4,7,7),(4,7,7),(1,2,-2)]
assert coordinates(('D',0,4))['sound']-coordinates(('C',0,4))['sound'] == 2
assert coordinates(('A',0,4))['sound']-coordinates(('G',0,4))['sound'] == 2
print(json.dumps({'evidence':'independent literal arithmetic; no Rust execution and no second realization/counterpoint engine','note_coordinates':[coordinates(n)for n in notes],'category_order_example_spans':spans,'category_order_expected_from_adopted_packet':[[2,'dissonance'],[2,'voice_crossing'],[2,'closing'],[1,'parallel_perfect']],'altered_6_4_expected_sounds':[59,65],'D_ionian_third_delta_0_plus1_minus1_expected':[66,67,65],'numeric_order_reversed_sounds':[76,67],'numeric_order_equal_sounds':[76,76],'compound_255_C0_expected':['E',0,36,448],'superseding_range_witness':{'root_adopted':True,'E255_second':['F',255,128],'B255_second':['C',256,128],'planned_error':{'bass_index':0,'interval':2,'accidental':128},'prior_failure_preserved':'intake.md'}},indent=2))
