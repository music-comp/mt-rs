"""Small literal arithmetic only; no CLI, graph, harmonizer or SMF engine."""
import json
bpm_values=[0,1,2,3,4,120,60_000_000,60_000_001,2**32-1]
tempos={str(bpm):None if bpm==0 else 60_000_000//bpm for bpm in bpm_values}
assert tempos=={'0':None,'1':60_000_000,'2':30_000_000,'3':20_000_000,'4':15_000_000,'120':500_000,'60000000':1,'60000001':0,'4294967295':0}
assert 2**24-1==16_777_215 and 2**28-1==268_435_455
assert [480*n for n in [4,2,1]]==[1920,960,480]
assert 7*240==1680 and 228*227==51756
assert 12*(7+1)+9==105 and [105+7*n for n in range(4)]==[105,112,119,126]
assert 126+3==129
assert [12*(3+1)+n for n in [0,7,14,21]]==[48,55,62,69]
assert [12*(4+1)+n for n in [0,7,14,21]]==[60,67,74,81]
a=[0,7,14,21];b=[0,6,14,21];c=[0,6,14,20]
assert sum(abs(x-y)for x,y in zip(a,b))+sum(abs(x-y)for x,y in zip(b,c))==2
print(json.dumps({'kind':'static literal arithmetic, no native/runtime/export proof','tempo_microseconds_per_quarter':tempos,'representable_BPM_inclusive':[4,60_000_000],'u24_max':2**24-1,'u28_max':2**28-1,'duration_ticks':{'whole':1920,'half':960,'quarter':480,'fixed_harmonize_eighth':240,'seven_eighth_positions':1680},'distance_csv_data_rows':228*227,'distance_csv_total_lines':228*227+1,'A7_Q777_root':[105,112,119,126],'literal_last_voice_successor':129,'C3_root':[48,55,62,69],'C4_root':[60,67,74,81],'fixed_path_positional_movement':2,'Q777_prime_and_collision_expectations':'attributed to fully read source/tests and unissued packet, not recomputed by a second production engine'},indent=2))
