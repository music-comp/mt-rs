from pathlib import Path
import re,os,json,subprocess,datetime,hashlib
R=Path(__file__).resolve().parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');d=json.loads((R/'public-environment.json').read_text());P=Path(d['temp_root']);env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target');receipts=[]
def utc():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def run(name,a,cwd):
 start=utc()
 with (R/(name+'.stdout')).open('wb') as out,(R/(name+'.stderr')).open('wb') as err:c=subprocess.run(a,cwd=cwd,env=env,stdout=out,stderr=err)
 q=dict(name=name,argv=a,cwd=str(cwd),target=env['CARGO_TARGET_DIR'],started_utc=start,ended_utc=utc(),exit=c.returncode,stdout=name+'.stdout',stderr=name+'.stderr')
 for k in ['stdout','stderr']:q[k+'_sha256']=hashlib.sha256((R/q[k]).read_bytes()).hexdigest()
 receipts.append(q);(R/(name+'.json')).write_text(json.dumps(q,indent=2)+'\n');(R/'public-results.json').write_text(json.dumps(receipts,indent=2)+'\n');print(name,c.returncode,flush=True);return c.returncode,(R/q['stdout']).read_text(),(R/q['stderr']).read_text()
readme=(S/'README.md').read_text();pat=r'^```((?:rust|compile_fail)[^\n]*)\n(.*?)^```[ \t]*$';fs=list(re.finditer(pat,readme,re.M|re.S));old=subprocess.check_output(['git','show','cf6d5dd554926b692d4f4f22f234d4321f616f54:README.md'],cwd=S).decode();oldfs=[m.group(0) for m in re.finditer(pat,old,re.M|re.S)];rows=[];n=0
for i,m in enumerate(fs,1):
 rows.append(dict(number=i,line=readme[:m.start()].count('\n')+1,flags=m.group(1),sha256=hashlib.sha256(m.group(0).encode()).hexdigest(),unchanged_from_baseline=m.group(0) in oldfs))
 if 'compile_fail' in m.group(1):
  n+=1;(P/f'readme/src/bin/privacy{n}.rs').write_text('fn main() {\n'+m.group(2)+'\n}\n')
d['initial_rust_only_enumeration']=dict(fences=d['fences'],reason='Initial metadata selector matched rust tags only and omitted the two bare compile_fail fences; no native consumer had run. Corrected full rust-or-compile_fail scan and exact README doc input follow.');d['fences']=rows;d['baseline_fences_retained']=sum(x['unchanged_from_baseline'] for x in rows);(R/'public-environment.json').write_text(json.dumps(d,indent=2)+'\n');assert len(fs)==15 and n==2
rc,out,err=run('readme',['cargo','test','--offline','--locked','--doc','--manifest-path',str(P/'readme/Cargo.toml')],P/'readme');assert rc==0 and '15 passed' in out
for n in [1,2]:
 rc,out,err=run(f'privacy-{n}',['cargo','check','--offline','--locked','--manifest-path',str(P/'readme/Cargo.toml'),'--bin',f'privacy{n}'],P/'readme');assert rc==101 and 'E0616' in err
Q=R/'specimens';Q.mkdir(exist_ok=True);(Q/'one-q777.txt').write_bytes(b'Q777\n');(Q/'two-q777.txt').write_bytes(b'Q777\nQ777\n')
def example(n,args,release=False):return ['cargo','run','--locked']+(['--release'] if release else [])+['-p','music-comp-mt','--example',n]+(['--']+args if args else [])
cases=[('orbit-c4',example('orbit_progression',['--input',str(Q/'one-q777.txt'),'--root-pitch','C4','--export-midi',str(Q/'c4.mid')]),0,['C4–G4–D5–A5']),('orbit-low',example('orbit_progression',['--input',str(Q/'two-q777.txt'),'--root-pitch','C-1']),0,['C-1–G-1–D0–A0','Total voice-leading cost: 0 semitones']),('orbit-high',example('orbit_progression',['--input',str(Q/'one-q777.txt'),'--root-pitch','G9','--export-midi',str(Q/'g9.mid')]),1,['127','unplayable']),('geo-c3',example('geodesic',['--start-orbit','Q777','--start-pitch','C3','--end-orbit','Q686','--end-pitch','C3']),0,['C3–G3–D4–A4','C3–F#3–D4–G#4','total voice movement: 2 semitones']),('geo-low',example('geodesic',['--start-orbit','Q777','--start-pitch','C-1','--end-orbit','Q686','--end-pitch','C-1']),0,['C-1–G-1–D0–A0','C-1–F#-1–D0–G#0','total voice movement: 2 semitones']),('harmonize',example('harmonize_melody',[]),0,['quintal inv']),('ridge',example('oth_ridge_verify',[],True),0,['[FAIL] Q686 is the *unique* max-inversion-stability orbit'])]
for name,a,want,strings in cases:
 rc,out,err=run(name,a,S);assert rc==want,(name,rc);text=out+err
 for x in strings:assert x in text,(name,x)
assert not (Q/'g9.mid').exists();midi=(Q/'c4.mid').read_bytes();print('MIDI',len(midi),hashlib.sha256(midi).hexdigest(),flush=True)
rc,out,err=run('smf',['cargo','run','--offline','--locked','--manifest-path',str(P/'smf/Cargo.toml'),'--',str(Q/'c4.mid')],P/'smf');assert rc==0 and 'NoteOn keys: [60, 67, 74, 81]' in out and 'NoteOff keys: [60, 67, 74, 81]' in out
(R/'public-claims.json').write_text(json.dumps(dict(fences=len(fs),runnable=13,privacy_errors=['E0616','E0616'],processes=7,expected_high_exit=1,no_g9_file=not (Q/'g9.mid').exists(),smf_bytes=len(midi),smf_sha256=hashlib.sha256(midi).hexdigest(),midi_on=[60,67,74,81],midi_off=[60,67,74,81]),indent=2)+'\n')
print('PUBLIC FINISHED',flush=True)
