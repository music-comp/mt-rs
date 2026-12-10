import collections,csv,hashlib,itertools,json,math,re,struct
from pathlib import Path
from run_native import OUT
COPY=OUT/'faithful-source-copy';D=OUT/'decoded';D.mkdir()
def smf(path):
 data=path.read_bytes();assert data[:8]==b'MThd\0\0\0\6';fmt,count,division=struct.unpack('>HHH',data[8:14]);pos=14;tracks=[]
 def vlq(b,i):
  v=0
  for _ in range(4):
   c=b[i];i+=1;v=(v<<7)|(c&127)
   if c<128:return v,i
  raise ValueError('wide VLQ')
 for index in range(count):
  assert data[pos:pos+4]==b'MTrk';size=int.from_bytes(data[pos+4:pos+8],'big');b=data[pos+8:pos+8+size];pos+=8+size;i=0;tick=0;running=None;events=[]
  while i<len(b):
   delta,i=vlq(b,i);tick+=delta;status=b[i]
   if status>=128:i+=1
   else:assert running is not None;status=running
   e={'delta':delta,'tick':tick,'status':status}
   if status==255:
    kind=b[i];i+=1;n,i=vlq(b,i);payload=b[i:i+n];i+=n;e.update(kind='meta',type=kind,data=list(payload));running=None
   elif status in [240,247]:n,i=vlq(b,i);e.update(kind='sysex',data=list(b[i:i+n]));i+=n;running=None
   else:
    assert status<240;running=status;kind=status>>4;n=1 if kind in [12,13] else 2;e.update(kind={8:'note_off',9:'note_on',12:'program_change'}.get(kind,'other'),channel=status&15,data=list(b[i:i+n]));i+=n
   events.append(e)
  tracks.append({'index':index,'ending_tick':tick,'events':events})
 assert pos==len(data)
 return {'path':str(path),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),'format':fmt,'track_count':count,'ticks_per_quarter':division,'tracks':tracks}
def attempt(label):
 found=[]
 for p in (OUT/'attempts').glob('*/metadata.json'):
  m=json.loads(p.read_text())
  if m['label']==label:found.append(p.parent)
 assert len(found)==1
 return found[0]
# Independent finite graph from all combinations, exhaustive ordered-walk legality.
chords=[c for c in itertools.combinations(range(12),4) if any(all(6<=(b-a)%12<=8 for a,b in zip(w,w[1:])) for w in itertools.permutations(c))];assert len(chords)==228
adj={c:[d for d in chords if len(set(c)&set(d))==3 and (next(iter(set(c)-set(d)))-next(iter(set(d)-set(c))))%12 in [1,11]] for c in chords}
def bfs(c):
 dist={c:0};sigma={c:1};q=collections.deque([c])
 while q:
  v=q.popleft()
  for w in adj[v]:
   if w not in dist:dist[w]=dist[v]+1;sigma[w]=0;q.append(w)
   if dist[w]==dist[v]+1:sigma[w]+=sigma[v]
 return dist,sigma
csv_rows=list(csv.DictReader((COPY/'chord-distances.csv').open()));assert len(csv_rows)==51756;index=0
for c in chords:
 ds,_=bfs(c)
 for d in chords:
  if c==d:continue
  r=csv_rows[index];assert tuple(map(int,r['source_pcs'].split('-')))==c and tuple(map(int,r['target_pcs'].split('-')))==d and int(r['distance'])==ds[d];index+=1
profile=json.loads((COPY/'cgda-profile.json').read_text());assert profile['source']['pcs']==[0,2,7,9] and profile['reachable_chords']==227 and profile['eccentricity']==7
# Inspect actual profile shape and all per-chord BFS facts.
ds,sigma=bfs((0,2,7,9));entries=profile['per_chord'];assert len(entries)==227
for e in entries:c=tuple(e['chord']['pcs']);assert c!=(0,2,7,9) and e['distance']==ds[c] and e['geodesic_count']==sigma[c]
assert entries==sorted(entries,key=lambda e:(e['distance'],-e['geodesic_count'],e['chord']['pcs']))
for b in profile['buckets']:
 members=[c for c in chords if ds[c]==b['distance']];assert b['chords_at_d']==len(members);assert b['max_geodesics']==max(sigma[c] for c in members);assert math.isclose(b['avg_geodesics'],sum(sigma[c] for c in members)/len(members));assert [x[0]['pcs'] for x in b['max_chords']]==[list(c) for c in members if sigma[c]==b['max_geodesics']]
export=json.loads((COPY/'oth-modes.json').read_text());orbits=[o for cluster in export['clusters'] for o in cluster['orbits']];assert len(orbits)==14 and export['meta']['total_modes']==52
patterns=[('PentatonicMajor',[0,2,4,7,9]),('PentatonicMinor',[0,3,5,7,10]),('Diatonic',[0,2,4,5,7,9,11]),('MelodicMinor',[0,2,3,5,7,9,11]),('HarmonicMinor',[0,2,3,5,7,8,11]),('WholeTone',[0,2,4,6,8,10]),('Blues',[0,3,5,6,7,10]),('Octatonic',[0,1,3,4,6,7,9,10]),('Octatonic',[0,2,3,5,6,8,9,11])];types=['Diatonic','MelodicMinor','HarmonicMinor','PentatonicMajor','PentatonicMinor','Blues','Chromatic','WholeTone','Octatonic']
def normal(values):
 s=sorted(values);poss=[s[i:]+s[:i] for i in range(len(s))]
 return min(poss,key=lambda v:((v[-1]-v[0])%12,[(x-v[0])%12 for x in v],v[0]))
def prime(values):
 answers=[]
 for sign in [1,-1]:
  for n in range(12):
   v=normal({(sign*x+n)%12 for x in values});answers.append([(x-v[0])%12 for x in v])
 return min(answers)
for o in orbits:
 label=o['quintal_label'];steps=list(map(int,label[1:]));walk=[0]
 for step in steps:walk.append((walk[-1]+step)%12)
 pcs=sorted(walk);assert o['representative_pcs']==pcs and o['prime_form']==prime(pcs)
 gaps=[(pcs[(i+1)%4]-pcs[i])%12 for i in range(4)];seen=[];expected=[]
 for rot in range(4):
  g=gaps[rot:]+gaps[:rot]
  if g in seen:continue
  seen.append(g);v=[0,g[0],g[0]+g[1],sum(g[:3])];expected.append((rot,g,v))
 assert [(m['rotation'],m['steps'],m['pcs_from_c']) for m in o['modes']]==expected
 for m in o['modes']:assert m['opening_interval']==m['steps'][0]
 parents=[]
 for typ,template in patterns:
  for root in range(12):
   p=sorted((x+root)%12 for x in template)
   if set(pcs)<=set(p):parents.append({'scale_type':typ,'root':root,'pcs':p,'coverage_ratio':[4,len(p)]})
 parents.sort(key=lambda p:(len(p['pcs']),types.index(p['scale_type']),p['root']))
 assert o['parent_scales']==parents
assert sum(len(o['parent_scales']) for o in orbits)==132
# Every decoded SMF event, with exact printed harmony tuples as an independent transport check.
midis=[*sorted((OUT/'g11-tmp').rglob('orbit-a7.mid')),COPY/'harmonizations.mid'];assert len(midis)==2
for path in midis:
 r=smf(path);assert r['format']==1 and r['ticks_per_quarter']==480
 (D/(path.stem+'.json')).write_text(json.dumps(r,indent=2)+'\n')
 if path.name=='orbit-a7.mid':
  assert r['track_count']==2 and r['bytes']==83
  ev=r['tracks'][1]['events'];on=[e for e in ev if e['kind']=='note_on'];off=[e for e in ev if e['kind']=='note_off'];assert [e['data'] for e in on]==[[105,80],[112,80],[119,80],[126,80]] and [e['tick'] for e in on]==[0]*4;assert [e['data'] for e in off]==[[105,0],[112,0],[119,0],[126,0]] and [e['tick'] for e in off]==[480]*4
  assert r['tracks'][1]['ending_tick']==480
 else:
  assert r['track_count']==3
  text=(attempt('g11-7')/'stdout').read_text();paths=[];totals=[];costs=[]
  for line in text.splitlines():
   if line.startswith('Progression '):totals.append(int(re.search(r'total movement: (\d+)',line)[1]));paths.append([])
   m=re.match(r'  Position \d+: ([^ ]+)',line)
   if m:
    notes=[]
    for name in m[1].split('–'):
     a=re.fullmatch(r'([A-G])(#?)(-?\d+)',name);assert a;notes.append(12*(int(a[3])+1)+{'C':0,'D':2,'E':4,'F':5,'G':7,'A':9,'B':11}[a[1]]+bool(a[2]))
    paths[-1].append(notes)
   if 'Step costs:' in line:costs.append(json.loads(line.split('Step costs: ',1)[1]))
  assert len(paths)==11 and all(len(p)==7 for p in paths)
  for p,total,cost in zip(paths,totals,costs):
   assert cost==[sum(abs(x-y) for x,y in zip(a,b)) for a,b in zip(p,p[1:])] and sum(cost)==total
   for c in p:assert tuple(sorted(x%12 for x in c)) in chords
  melody=[60,62,64,62,67,69,72]*11;expected_chords=[c for p in paths for c in p]
  for track,channel,vel,expected in [(1,0,80,[[n] for n in melody]),(2,1,70,expected_chords)]:
   ev=r['tracks'][track]['events'];on=[e for e in ev if e['kind']=='note_on'];off=[e for e in ev if e['kind']=='note_off'];width=1 if track==1 else 4
   assert len(on)==77*width and len(off)==77*width
   for i,group in enumerate(expected):
    assert [e['data'] for e in on[i*width:(i+1)*width]]==[[n,vel] for n in group]
    assert [e['data'] for e in off[i*width:(i+1)*width]]==[[n,0] for n in group]
    assert all(e['channel']==channel and e['tick']==i*240 for e in on[i*width:(i+1)*width])
    assert all(e['channel']==channel and e['tick']==(i+1)*240 for e in off[i*width:(i+1)*width])
   assert r['tracks'][track]['ending_tick']==18480
 for track in r['tracks'][1:]:assert any(e['kind']=='program_change' and e['data']==[0] for e in track['events'])
 conductor=r['tracks'][0]['events'];assert any(e.get('type')==81 and e['data']==[7,161,32] for e in conductor)
 assert any(e.get('type')==88 and e['data']==([4,2,24,8] if path.name=='orbit-a7.mid' else [7,3,24,8]) for e in conductor)
(D/'validation.json').write_text(json.dumps({'all_csv_rows':len(csv_rows),'independent_legal_sets':len(chords),'profile_entries':len(entries),'json_orbits':len(orbits),'json_modes':sum(len(o['modes']) for o in orbits),'json_parent_rows':132,'smf_paths':[str(p) for p in midis],'all_events_checked':True},indent=2)+'\n')
print('JSON14/52/132; independent graph/all51756CSV/227sigma profile; both complete SMFs/header/events/77+308noteoffs+ons PASS')
