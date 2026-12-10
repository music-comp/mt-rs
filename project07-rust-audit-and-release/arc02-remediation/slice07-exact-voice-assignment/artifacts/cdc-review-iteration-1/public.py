from pathlib import Path
import subprocess,tempfile,hashlib,json,datetime,os,re,shutil
R=Path(__file__).resolve().parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');A=R.parent/'readme-consumers-final';T=Path(tempfile.mkdtemp(prefix='mt-rs-cdc07-readme-',dir='/tmp'));(T/'src/bin').mkdir(parents=True);env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target')
for f in ['Cargo.toml','Cargo.lock']:shutil.copyfile(A/f,T/f)
shutil.copyfile(S/'README.md',T/'README.md');(T/'src/lib.rs').write_text('#![doc = include_str!("../README.md")]\n');text=(T/'README.md').read_text();pat=r'^```((?:rust|compile_fail)[^\n]*)\n(.*?)^```[ \t]*$';fs=list(re.finditer(pat,text,re.M|re.S));old=subprocess.check_output(['git','show','7b265370c4e8c96c7800fb174867cfd4812b486e:README.md'],cwd=S).decode();oldblocks=[m.group(0) for m in re.finditer(pat,old,re.M|re.S)];n=0;rows=[]
for i,m in enumerate(fs,1):
 rows.append(dict(index=i,line=text[:m.start()].count('\n')+1,flags=m.group(1),body_sha256=hashlib.sha256(m.group(2).encode()).hexdigest(),baseline_unchanged=m.group(0) in oldblocks))
 if m.group(1).startswith('compile_fail'):
  n+=1;b=m.group(2);(T/f'src/bin/privacy{n}.rs').write_text('fn main(){\n'+b+'\n}\n')
  good=b.replace('let _root = chord.root;','let _root = chord.root();').replace('scale.intervals[0] = scale.intervals[1];','assert!(!scale.intervals().is_empty());');assert good!=b;(T/f'src/bin/getter{n}.rs').write_text('fn main(){\n'+good+'\n}\n')
assert len(fs)==16 and n==2
inputs=[];D=R/'readme-consumer';(D/'src/bin').mkdir(parents=True)
for p in sorted(T.rglob('*')):
 if p.is_file():
  dst=D/p.relative_to(T);dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,dst);inputs.append(dict(path=str(p.relative_to(T)),sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
(R/'readme-inputs.json').write_text(json.dumps(dict(temp_root=str(T),readme_sha256=hashlib.sha256((T/'README.md').read_bytes()).hexdigest(),fences=rows,unchanged_predecessor_fences=sum(r['baseline_unchanged'] for r in rows),inputs=inputs),indent=2)+'\n')
results=[]
for name,argv,want in [('readme',['cargo','test','--offline','--locked','--doc','--manifest-path',str(T/'Cargo.toml')],0)]+[(f'privacy{n}',['cargo','check','--offline','--locked','--manifest-path',str(T/'Cargo.toml'),'--bin',f'privacy{n}'],101) for n in [1,2]]+[(f'getter{n}',['cargo','run','--offline','--locked','--manifest-path',str(T/'Cargo.toml'),'--bin',f'getter{n}'],0) for n in [1,2]]:
 start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (R/(name+'.stdout')).open('wb') as o,(R/(name+'.stderr')).open('wb') as e:c=subprocess.run(argv,cwd=T,env=env,stdout=o,stderr=e)
 q=dict(argv=argv,cwd=str(T),target=env['CARGO_TARGET_DIR'],started_utc=start,ended_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),exit=c.returncode,expected_exit=want,stdout=name+'.stdout',stderr=name+'.stderr')
 for k in ['stdout','stderr']:q[k+'_sha256']=hashlib.sha256((R/q[k]).read_bytes()).hexdigest()
 results.append(q);(R/'public-results.json').write_text(json.dumps(results,indent=2)+'\n');print(name,c.returncode,flush=True);assert c.returncode==want
 if name.startswith('privacy'):assert 'E0616' in (R/q['stderr']).read_text()
 if name=='readme':assert '16 passed' in (R/q['stdout']).read_text()
print('PUBLIC FINISHED',flush=True)
