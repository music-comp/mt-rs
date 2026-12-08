"""Actual executable boundary probes; no source changes or publication.
Build source CLI/examples first. Run: python3 process-probes.py SOURCE_WORKTREE
Writes only temporary MIDI/fixture files and JSON stdout. Inspection, not exit0 alone,
is the oracle: several baseline outputs intentionally demonstrate defects.
"""
from pathlib import Path
import subprocess,json,sys,tempfile
root=Path(sys.argv[1]).resolve();examples=root/'target/debug/examples';cli=root/'target/debug/mt'
def run(name,argv):
 r=subprocess.run([str(x) for x in argv],cwd=root,text=True,capture_output=True,timeout=60)
 return {'name':name,'argv':[str(x) for x in argv],'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr}
def midi_keys(path):
 b=path.read_bytes();i=14;keys=[];tempos=[]
 def vlq(p):
  v=0
  while True:
   x=b[p];p+=1;v=(v<<7)|(x&127)
   if x<128:return v,p
 while i<len(b):
  assert b[i:i+4]==b'MTrk';end=i+8+int.from_bytes(b[i+4:i+8],'big');i+=8;status=0
  while i<end:
   _,i=vlq(i)
   if b[i]>=128:status=b[i];i+=1
   if status==255:
    typ=b[i];i+=1;n,i=vlq(i);data=b[i:i+n];i+=n
    if typ==81:tempos.append(int.from_bytes(data,'big'))
   elif status in (240,247):n,i=vlq(i);i+=n
   else:
    n=1 if status&240 in (192,208) else 2;data=b[i:i+n];i+=n
    if status&240==144 and data[1]>0:keys.append(data[0])
 return {'note_on_keys':keys,'tempo_microseconds':tempos}
out=[]
for name,args in [('partial_orbit',['oth','modes','--orbit','Q']),('empty_orbit',['oth','modes','--orbit','']),('lowercase_orbit',['oth','modes','--orbit','q777']),('unicode_chord',['chord','C♭♭','minor']),('minor_major',['chord','C','minor','major','seventh'])]:out.append(run(name,[cli,*args]))
r=run('export',[cli,'oth','export']);doc=json.loads(r.pop('stdout'));r['q777']=next(o for c in doc['clusters'] for o in c['orbits'] if o['quintal_label']=='Q777');out.append(r)
p=subprocess.Popen([str(cli),'oth','export'],cwd=root,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True);p.stdout.close();err=p.stderr.read();out.append({'name':'closed_stdout','exit':p.wait(timeout=60),'stderr':err})
with tempfile.TemporaryDirectory(prefix='mt-process-probes-') as tmp:
 tmp=Path(tmp);fixture=tmp/'single.txt';fixture.write_text('Q777\n');midi=tmp/'high.mid'
 cases=[('geodesic_missing_value',[examples/'geodesic','--start-orbit']),('orbit_missing_value',[examples/'orbit_progression','--input']),('harmonize_missing_value',[examples/'harmonize_melody','--export-midi']),('same_pc_distinct_register',[examples/'geodesic','--start-orbit','Q777','--start-pitch','C3','--end-orbit','Q777','--end-pitch','C4']),('zero_bpm',[examples/'orbit_progression','--input',fixture,'--bpm','0','--export-midi',tmp/'zero.mid']),('high_inversion',[examples/'orbit_progression','--input',fixture,'--root-pitch','C#7','--inversion','3','--export-midi',midi])]
 for name,argv in cases:
  r=run(name,argv)
  if name=='high_inversion' and midi.exists():r['decoded_smf']=midi_keys(midi);r['intended_keys']=[106,111,121,128]
  out.append(r)
print(json.dumps(out,indent=2))
