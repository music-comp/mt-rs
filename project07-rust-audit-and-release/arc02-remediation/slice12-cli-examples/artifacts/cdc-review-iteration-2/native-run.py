from pathlib import Path
import subprocess,os,json,datetime
S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
R=Path(__file__).parent
T='/private/tmp/mt-rs-cdc12-target'
commands=[['rustc','--version'],['cargo','--version'],['cargo','test','--workspace','--all-features','--locked']]
for features in [None,'midi','serde','midi serde']:
 a=['cargo','test','-p','music-comp-mt','--no-default-features']
 if features:a+=['--features',features]
 commands.append(a+['--locked'])
commands += [['cargo','test','-p','music-comp-mt-cli','--locked'],['cargo','test','-p','music-comp-mt-cli','--release','--locked'],['cargo','test','-p','music-comp-mt','--examples','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--examples','--all-features','--release','--locked'],['cargo','build','-p','music-comp-mt','--examples','--all-features','--locked'],['cargo','build','-p','music-comp-mt','--examples','--all-features','--release','--locked'],['cargo','fmt','--all','--','--check'],['make','lint'],['make','docs'],['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']]
records=[]
for n,a in enumerate(commands):
 label=('tool'+str(n+1)) if n<2 else 'gate'+str(n-1).zfill(2)
 out=R/(label+'.stdout');err=R/(label+'.stderr');start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with out.open('wb') as o,err.open('wb') as e:p=subprocess.run(a,cwd=S,env={**os.environ,'CARGO_TARGET_DIR':T},stdout=o,stderr=e)
 record=dict(label=label,argv=a,cwd=str(S),CARGO_TARGET_DIR=T,start_utc=start,end_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),exit=p.returncode,stdout=out.name,stderr=err.name)
 records.append(record);(R/'native.json').write_text(json.dumps(records,indent=2)+'\n');print(label,p.returncode,flush=True)
 if p.returncode:raise SystemExit(p.returncode)
