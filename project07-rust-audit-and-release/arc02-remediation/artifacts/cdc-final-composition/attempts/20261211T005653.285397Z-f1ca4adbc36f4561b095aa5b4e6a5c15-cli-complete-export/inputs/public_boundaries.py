from pathlib import Path
import sys,json,subprocess,os,re,struct
R=Path(__file__).resolve().parent
sys.path.insert(0,str(R));from native import run,SOURCE,TARGET
cli=Path(TARGET)/'debug/mt';example=Path(TARGET)/'debug/examples/harmonize_melody'
results=[]
def execute(label,args,expected=0):
 d,e=run(label,list(map(str,args)),R,expected=expected);assert e==expected,(label,e,(d/'stderr').read_text());results.append({'label':label,'attempt':str(d),'exit':e});return d,(d/'stdout').read_bytes(),(d/'stderr').read_bytes()
d,raw,err=execute('cli-complete-export',[cli,'oth','export']);assert not err;data=json.loads(raw);assert data['meta']=={'total_modes':52,'total_orbits':14,'generated_by':'mt-cli oth export','version':'0.7.0'}
finite=json.loads(next(p for p in sorted((R/'attempts').glob('*-independent-finite/command.json')) if json.loads(p.read_text())['exit']==0).with_name('stdout').read_text());sets={tuple(x['pcs']):x for x in finite['sets']}
orbits=[o for c in data['clusters'] for o in c['orbits']];assert len(orbits)==14 and sum(len(o['modes']) for o in orbits)==52
recipes=['777','767','787','676','686','878','868','776','877','867','876','788','786','688']
assert {x['quintal_label'] for x in orbits}=={'Q'+x for x in recipes}
for o in orbits:
 pc=o['representative_pcs'];recipe=[0]
 for step in map(int,o['quintal_label'][1:]):recipe.append((recipe[-1]+step)%12)
 assert pc==sorted(recipe)
 assert pc==sorted(set(pc)) and len(pc)==4
 ref=sets[tuple(pc)];assert o['prime_form']==ref['prime'] and o['forte']==ref['forte']
 gaps=[(pc[(i+1)%4]-pc[i])%12 for i in range(4)];assert o['step_size_multiset']==sorted(gaps)
 for m in o['modes']:
  rotation=m['rotation'];steps=gaps[rotation:]+gaps[:rotation];assert m['steps']==steps and m['opening_interval']==steps[0]
  expected=[0]
  for v in steps[:3]:expected.append(expected[-1]+v)
  assert m['pcs_from_c']==expected
  names=['C','C#','D','Eb','E','F','F#','G','Ab','A','Bb','B'];assert m['spelled_from_c']==[names[x] for x in expected]
 for p in o['parent_scales']:
  assert len(p['pcs'])==len(set(p['pcs'])) and p['pcs']==sorted(p['pcs']) and set(pc)<=set(p['pcs']) and p['coverage_ratio']==[4,len(p['pcs'])]
execute('cli-geodesic-json',[cli,'oth','geodesic-distribution','--from-pcs','0,2,7,9','--format','json'])
execute('cli-informational-verify',[cli,'oth','verify'])
for label,args,status in [('bad-orbit',['oth','modes','--orbit','Q777suffix','--opening','1'],1),('bad-parent-orbit',['oth','parent-scales','--orbit','Q(7,7,7)'],1),('malformed-set',['oth','geodesic-distribution','--from-pcs','0,0,7,9'],1),('bad-clap',['oth','modes','--opening','300'],2)]:
 _,out,err=execute(label,[cli,*args],status);assert out==b'' and err
for name,args in [('cb-chord',['chord','Cb','Major']),('unicode-parser',['chord',' C♯ minor major seventh ']),('key-double',['scale','G#','Harmonic Minor'])]:execute(name,[cli,*args])
# Actual closed receiving pipe, rather than a mock writer.
bp=R/'broken-pipe.py';bp.write_text('import subprocess,sys\np=subprocess.Popen([sys.argv[1],"oth","export"],stdout=subprocess.PIPE,stderr=subprocess.PIPE)\np.stdout.close()\ne=p.stderr.read();c=p.wait()\nprint("child_exit",c,"stderr_hex",e.hex())\nassert c==0 and e==b""\n')
execute('actual-cli-broken-pipe',[sys.executable,bp,cli])
mid=R/'harmonized-functional.mid';d,text,err=execute('actual-functional-example-smf',[example,'--sort=functional','--export-midi',mid]);assert not err
# Parse SMF bytes independently, retaining exact delta-time events and payloads.
b=mid.read_bytes();assert b[:4]==b'MThd';length,fmt,ntracks,division=struct.unpack('>IHHH',b[4:14]);assert (length,fmt,ntracks,division)==(6,1,3,480);offset=14;tracks=[]
def vlq(buf,pos):
 val=0
 for _ in range(4):
  byte=buf[pos];pos+=1;val=(val<<7)|(byte&127)
  if byte<128:return val,pos
 raise AssertionError('overlong MIDI VLQ')
for ti in range(ntracks):
 assert b[offset:offset+4]==b'MTrk';size=struct.unpack('>I',b[offset+4:offset+8])[0];buf=b[offset+8:offset+8+size];offset+=8+size;p=0;tick=0;events=[];running=None
 while p<len(buf):
  delta,p=vlq(buf,p);tick+=delta;status=buf[p]
  if status>=128:p+=1;running=status if status<240 else None
  else:assert running is not None;status=running
  if status==255:
   kind=buf[p];p+=1;l,p=vlq(buf,p);payload=buf[p:p+l];p+=l;events.append({'tick':tick,'meta':kind,'hex':payload.hex()})
  else:
   assert 128<=status<240
   count=1 if status>>4 in [12,13] else 2;payload=list(buf[p:p+count]);p+=count;assert all(x<128 for x in payload);events.append({'tick':tick,'status':status,'data':payload})
 assert events[-1].get('meta')==47;tracks.append(events)
assert offset==len(b) and tracks[0][0]=={'tick':0,'meta':88,'hex':'07031808'} and tracks[0][1]=={'tick':0,'meta':81,'hex':'07a120'}
melody=[60,62,64,62,67,69,72];ons=lambda events:[x for x in events if x.get('status',0)>>4==9 and x['data'][1]>0];offs=lambda events:[x for x in events if x.get('status',0)>>4==8]
assert [x['data'][0] for x in ons(tracks[1])]==melody*11;assert [x['tick'] for x in ons(tracks[1])]==[i*240 for i in range(77)];assert [x['tick'] for x in offs(tracks[1])]==[(i+1)*240 for i in range(77)]
# Derive expected fixed-example ordering from public harmonization output already captured by the independent consumer.
progressions=[]
for scope in finite['fixed_scopes']:
 rows=scope['results'];rows=sorted(rows,key=lambda x:(-len(x['pathways']),x['harmonization']['total_movement']))
 progressions.extend(rows)
expected=[p for h in progressions for c in h['harmonization']['chords'] for p in c['pitches']]
assert [x['data'][0] for x in ons(tracks[2])]==expected
assert len(offs(tracks[2]))==308 and [x['tick'] for x in ons(tracks[2])]==[i*240 for i in range(77) for _ in range(4)]
assert [x['tick'] for x in offs(tracks[2])]==[(i+1)*240 for i in range(77) for _ in range(4)]
s=text.decode();costs=list(map(int,re.findall(r'total movement: (\d+) semitones',s)));assert costs==[x['harmonization']['total_movement'] for x in progressions];assert s.count('Position ')==77 and s.count('Step costs:')==11
(R/'decoded-smf.json').write_text(json.dumps({'header':[fmt,ntracks,division],'tracks':tracks,'matches_public_functional_harmonizations':True},indent=2)+'\n')
# Validate failure before opening an existing export path.
sentinel=R/'existing-export-sentinel.mid';sentinel.write_bytes(b'KEEP EXISTING MIDI');_,out,err=execute('example-invalid-before-export',[example,'--sort=wrong','--export-midi',sentinel],1);assert out==b'' and err and sentinel.read_bytes()==b'KEEP EXISTING MIDI'
_,out,err=execute('example-missing-sort',[example,'--sort='],1);assert out==b'' and b'missing' in err.lower()
_,out,err=execute('example-file-io',[example,'--export-midi',R/'absent-parent'/'file.mid'],1);assert out==b'' and err
(R/'public-boundary-reconciliation.json').write_text(json.dumps({'actor':'Independent A10 CDC','actual_cli_export_orbits':14,'actual_modes':52,'full_json_decoded':True,'all_orbit_normal_prime_forte_and_mode_fields_checked':True,'actual_smf_bytes':len(b),'smf_note_ons':385,'melody_events':77,'bass_events':308,'every_note_and_tick_matches_public_functional_output':True,'process_attempts':results},indent=2)+'\n')
print('PASS complete CLI JSON: 14 orbits / 52 modes; actual SMF 385 note pairs exact public functional result and timing; process failures/sentinel/broken pipe',flush=True)
