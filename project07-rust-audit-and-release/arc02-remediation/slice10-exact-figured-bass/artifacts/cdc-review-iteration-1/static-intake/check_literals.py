"""Static independent contract arithmetic; no Rust or production imports/calls."""
from pathlib import Path
import subprocess,json,hashlib,itertools
HOME=Path(__file__).parent
PLANNING='/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning'
REV='09266703ef33ee2dac23696cc920ba9187d4ab4d'
REF='project07-rust-audit-and-release/arc02-remediation/artifacts/figured-bass-design-prerequisites/literal-oracles.json'
raw=subprocess.check_output(['git','show',REV+':'+REF],cwd=PLANNING)
fixture=json.loads(raw)
LETTERS='CDEFGAB';N=(0,2,4,5,7,9,11)
PREFIX={
'Ionian':(0,2,4,5,7,9,11),'Dorian':(0,2,3,5,7,9,10),'Phrygian':(0,1,3,5,7,8,10),
'Lydian':(0,2,4,6,7,9,11),'Mixolydian':(0,2,4,5,7,9,10),'Aeolian':(0,2,3,5,7,8,10),
'Locrian':(0,1,3,5,6,8,10),'HarmonicMinor':(0,2,3,5,7,8,11),'MelodicMinor':(0,2,3,5,7,9,11)}
EXPAND={():[3,5],(3,):[3,5],(5,):[3,5],(3,5):[3,5],(6,):[3,6],(3,6):[3,6],(4,6):[4,6],(7,):[3,5,7],(3,5,7):[3,5,7],(5,6):[3,5,6],(3,5,6):[3,5,6],(3,4):[3,4,6],(3,4,6):[3,4,6],(2,):[2,4,6],(2,4):[2,4,6],(2,4,6):[2,4,6]}
def note(l,a,o):return {'letter':l,'accidental':a,'octave':o}
def sound(n):return 12*(n['octave']+1)+N[LETTERS.index(n['letter'])]+n['accidental']
def defaults(tonic,mode):
 i=LETTERS.index(tonic['letter']);anchor=N[i]+tonic['accidental'];result={}
 for j,p in enumerate(PREFIX[mode]):
  q,r=divmod(i+j,7);result[LETTERS[r]]=anchor+p-(12*q+N[r])
 return result
def tone(bass,k,delta,keymap):
 octave,letter=divmod(7*bass['octave']+LETTERS.index(bass['letter'])+k-1,7)
 l=LETTERS[letter];a=keymap[l]+delta
 if not -128<=a<=127:return ('AccidentalOutOfRange',k,a)
 if not 0<=octave<=255:return ('OctaveOutOfRange',k,octave)
 result=note(l,a,octave)
 if sound(result)<=sound(bass):return ('NotAboveBass',k,sound(bass),sound(result))
 return result
def expansion(figures):
 explicit={x['interval']:x['accidental'] for x in figures};numbers=tuple(sorted(explicit))
 return [(k,explicit.get(k,0)) for k in EXPAND.get(numbers,list(numbers))]
def preflight(basses,figures,mode):
 if len(basses)!=len(figures):return ('LengthMismatch',len(basses),len(figures))
 if mode not in PREFIX:return ('UnsupportedKeyMode',mode)
 for i,fs in enumerate(figures):
  for j,f in enumerate(fs):
   if f['interval']==0:return ('InvalidInterval',i,j,0)
  seen=set()
  for j,f in enumerate(fs):
   if f['interval'] in seen:return ('DuplicateInterval',i,j,f['interval'])
   seen.add(f['interval'])
 return None
def f(k,a=0):return {'interval':k,'accidental':a}
actual=[]
for case in fixture['positive_literals']:
 assert sound(case['bass'])==case['bass_sound']
 keymap=defaults(case['key']['tonic'],case['key']['mode'])
 upper=[tone(case['bass'],k,d,keymap) for k,d in expansion(case['figures'])]
 assert upper==case['expected_upper'],(case['label'],upper)
 assert [sound(n) for n in upper]==case['upper_sounds']
 actual.append({'label':case['label'],'upper':upper,'sounds':[sound(n) for n in upper]})
assert len(actual)==18
permutations=0
for numbers,target in EXPAND.items():
 for order in itertools.permutations(numbers):
  fs=[f(k,k%3-1) for k in order];assert [k for k,d in expansion(fs)]==target
  explicit={x['interval']:x['accidental'] for x in fs}
  assert all(d==explicit.get(k,0) for k,d in expansion(fs));permutations+=1
for numbers in [(4,),(10,),(53,),(255,),(3,10),(3,4,10)]:assert [k for k,d in expansion([f(k) for k in numbers])]==list(numbers)
map_values=[]
for mode in PREFIX:
 for l in LETTERS:
  for a in range(-128,128):map_values.extend(defaults({'letter':l,'accidental':a},mode).values())
assert (len(map_values),min(map_values),max(map_values))==(112896,-129,128)
assert (min(map_values)-128,max(map_values)+127)==(-257,255)
C=defaults({'letter':'C','accidental':0},'Ionian');D=defaults({'letter':'D','accidental':0},'Ionian')
assert tone(note('B',0,255),2,127,D)==('AccidentalOutOfRange',2,128)
assert divmod(7*255+6+1,7)==(256,0)
assert tone(note('E',0,255),2,127,D)==('AccidentalOutOfRange',2,128)
assert divmod(7*255+2+1,7)==(255,3)
assert tone(note('B',0,255),2,0,C)==('OctaveOutOfRange',2,256)
assert tone(note('B',0,255),255,0,C)==('OctaveOutOfRange',255,292)
assert tone(note('B',1,3),2,0,C)==('NotAboveBass',2,60,60)
assert tone(note('C',0,4),1,0,C)==('NotAboveBass',1,60,60)
assert tone(note('C',0,4),1,1,C)==note('C',1,4)
assert tone(note('C',0,4),2,-3,C)==('NotAboveBass',2,60,59)
assert tone(note('C',0,0),53,0,C)==note('F',0,7)
assert sound(tone(note('C',0,0),53,0,C))==101
wide=defaults({'letter':'C','accidental':127},'Lydian');assert wide['F']==128
assert tone(note('C',0,0),8,0,wide)==note('C',127,1)
assert tone(note('C',0,0),4,-1,wide)==note('F',127,0)
# Original raw list order versus global physical phase, with no product execution.
assert preflight([None,None],[[f(3),f(3)],[f(0)]],'Ionian')==('DuplicateInterval',0,1,3)
assert preflight([None],[[f(3),f(3),f(0)]],'Ionian')==('InvalidInterval',0,2,0)
assert preflight([None,None],[[f(1)],[f(0)]],'Ionian')==('InvalidInterval',1,0,0)
assert preflight([None],[], 'WholeTone')==('LengthMismatch',1,0)
assert preflight([],[], 'WholeTone')==('UnsupportedKeyMode','WholeTone')
assert preflight([],[], 'Ionian') is None
# All63 mode values have literal C-anchored natural-letter differences and octave1.
mode_notes={mode:[note(l,p-N[j],1) for j,(l,p) in enumerate(zip(LETTERS,prefix))] for mode,prefix in PREFIX.items()}
for mode,ns in mode_notes.items():assert [sound(n) for n in ns]==[24+p for p in PREFIX[mode]]
result={'method':'Independent Python integer expectations from adopted literal tables, no production imports/realize/Scale/Notes or Rust/native execution.',
 'fixture_sha256':hashlib.sha256(raw).hexdigest(),'fixture_representation':fixture['provenance']['representation'],
 'positive_literals':actual,'count':18,'shorthand_permutation_count':permutations,'mode_notes':mode_notes,
 'key_map_population':len(map_values),'key_map_bounds':[-129,128],'final_accidental_bounds':[-257,255],
 'B255_order':'C256 with accidental128: accidental error wins','E255_qualification':'F255 with accidental128: accidental-only, no invalid octave',
 'limits':'Static contract consistency only; no current candidate/native behavior or row acceptance.'}
(HOME/'literal-checks.json').write_text(json.dumps(result,indent=2)+'\n')
print('18 complete fixtures,63 mode Notes,',permutations,'shorthand permutations;112896 key defaults; mixed phase/register checks pass as static expectations')
