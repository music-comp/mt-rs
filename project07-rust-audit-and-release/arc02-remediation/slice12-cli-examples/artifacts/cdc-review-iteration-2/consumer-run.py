from pathlib import Path
import subprocess,os,json,datetime
R=Path(__file__).parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T='/private/tmp/mt-rs-cdc12-target';records=[]
commands=[('cli-build-debug',['cargo','build','-p','music-comp-mt-cli','--locked']),('cli-build-release',['cargo','build','-p','music-comp-mt-cli','--release','--locked']),('process-debug',['python3',str(R/'process-debug/process_proof.py'),'debug']),('process-release',['python3',str(R/'process-release/process_proof.py'),'release']),('readme',['python3',str(R/'readme/readme_programs.py')])]
for label,a in commands:
 started=datetime.datetime.now(datetime.timezone.utc).isoformat();out=R/(label+'.stdout');err=R/(label+'.stderr')
 with out.open('wb') as o,err.open('wb') as e:p=subprocess.run(a,cwd=S,env={**os.environ,'CARGO_TARGET_DIR':T},stdout=o,stderr=e)
 records.append(dict(label=label,argv=a,cwd=str(S),CARGO_TARGET_DIR=T,start_utc=started,end_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),exit=p.returncode,stdout=out.name,stderr=err.name));(R/'consumers.json').write_text(json.dumps(records,indent=2)+'\n');print(label,p.returncode,flush=True)
 if p.returncode:raise SystemExit(p.returncode)
