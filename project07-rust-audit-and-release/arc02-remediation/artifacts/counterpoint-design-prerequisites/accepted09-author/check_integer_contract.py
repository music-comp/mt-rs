"""Independent static contract check; no Rust/product imports or execution.
Expected case literals are attributed to the existing Root-adopted author oracle.
This implementation collects predicates separately, then concatenates prescribed categories.
"""
from pathlib import Path
import re, json, hashlib
HOME=Path(__file__).parent
fixture=Path('/tmp/mt-rs-slice11-fresh-oracles.json')
data=json.loads(fixture.read_text())
letters='CDEFGAB'
naturals=(0,2,4,5,7,9,11)
def decode(token):
 m=re.fullmatch(r'([A-G])(?:(b|#)|([+-]\d+)@)?(\d+)',token)
 assert m,token
 l,glyph,delta,octave=m.groups(); index=letters.index(l)
 alteration=int(delta) if delta else {'b':-1,'#':1,None:0}[glyph]
 return (7*int(octave)+index,12*(int(octave)+1)+naturals[index]+alteration)
def span(left,right):
 low,high=min(left,right),max(left,right)
 return high[0]-low[0],high[1]-low[1]
def quality(pair):
 staff,chromatic=pair
 # Compare whole spans against six literal consonant templates, before any family reduction.
 for simple,base,label in ((0,0,'UnisonOctave'),(4,7,'Fifth'),(2,3,'Third'),(2,4,'Third'),(5,8,'Sixth'),(5,9,'Sixth')):
  residual=staff-simple
  if residual>=0 and residual%7==0 and chromatic==base+12*(residual//7): return label
 return 'Dissonant'
def sign(n):return 0 if n==0 else (1 if n>0 else -1)
def report(cf,cp):
 if len(cf)!=len(cp):return {'LengthMismatch':{'cantus_firmus':len(cf),'counterpoint':len(cp)}}
 if not cf:return []
 intervals=[span(a,b) for a,b in zip(cf,cp)]
 families=[quality(x) for x in intervals]
 separations=[sign(b[1]-a[1]) for a,b in zip(cf,cp)]
 first_side=next((v for v in separations if v!=0),0)
 vertical=[]
 for i,(family,side) in enumerate(zip(families,separations)):
  if family=='Dissonant':vertical.append([i,'dissonance'])
  if side*first_side<0:vertical.append([i,'voice_crossing'])
 opening=[] if intervals[0] in ((0,0),(7,12)) or (intervals[0]==(4,7) and separations[0]>0) else [[0,'opening']]
 closing=[] if intervals[-1] in ((0,0),(7,12)) else [[len(cf)-1,'closing']]
 parallel=[]
 for i in range(1,len(cf)):
  cf_motion=cf[i][1]-cf[i-1][1]; cp_motion=cp[i][1]-cp[i-1][1]
  if cf_motion*cp_motion>0 and families[i-1]==families[i] and families[i] in ('Fifth','UnisonOctave'):
   parallel.append([i,'parallel_perfect'])
 return vertical+opening+closing+parallel
reports=[]
for case in data['reports']:
 cf=[decode(s) for s in case['cf'].split(',')] if case['cf'] else []
 cp=[decode(s) for s in case['cp'].split(',')] if case['cp'] else []
 actual=report(cf,cp)
 assert actual==case['expected'],(case['label'],actual,case['expected'])
 reports.append({'label':case['label'],'actual':actual})
assert len(reports)==44
for a,b,expected,family in data['dyads']:
 for x,y in ((a,b),(b,a)):
  assert span(decode(x),decode(y))==tuple(expected)
  assert quality(span(decode(x),decode(y)))==family
assert len(data['dyads'])==11
assert span(decode('C0'),decode('C22'))==(154,264)
assert quality((154,264))=='UnisonOctave'
assert [decode(s)[1] for s in ('Cb4','B3','B#3','C4','B#4','C5')]==[59,59,60,60,72,72]
for a,b in ((0,1),(1,0),(300,299),(299,300),(0,300),(300,0)):
 assert report([decode('C4')]*a,[decode('E4')]*b)=={'LengthMismatch':{'cantus_firmus':a,'counterpoint':b}}
# Complete finite coordinate domain, checking both literal formula and independent octave recurrence.
count=0; sound_min=99999; sound_max=-99999; staff_max=-1
for letter,natural in enumerate(naturals):
 for accidental in range(-128,128):
  recurrence=12+natural+accidental
  for octave in range(256):
   direct=12*(octave+1)+natural+accidental
   assert direct==recurrence
   written=7*octave+letter
   assert divmod(written,7)==(octave,letter)
   assert -32768<=direct<=32767
   sound_min=min(sound_min,direct);sound_max=max(sound_max,direct);staff_max=max(staff_max,written)
   recurrence+=12;count+=1
assert (count,sound_min,sound_max,staff_max)==(458752,-116,3210,1791)
result={'method':'Pure Python static literal and finite arithmetic verification; no Rust/product execution, no behavior acceptance.',
 'expected_input':str(fixture),'expected_sha256':hashlib.sha256(fixture.read_bytes()).hexdigest(),
 'expected_authorship':'Existing Root-adopted author oracle; unchanged. This checker independently recomputes all expected reports.',
 'reports':reports,'report_count':44,'dyads_both_orders':22,'shape_cases':6,
 'coordinate_count':count,'sound_min':sound_min,'sound_max':sound_max,'max_sound_difference':sound_max-sound_min,'max_staff':staff_max,
 'limits':'Independent mathematical expectations, not candidate tests or a claim all note-pair combinations were enumerated.'}
(HOME/'integer-checks.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='reports'},indent=2))
