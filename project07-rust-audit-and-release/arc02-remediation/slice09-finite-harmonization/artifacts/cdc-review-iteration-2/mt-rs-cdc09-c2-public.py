from pathlib import Path
import subprocess,os,json,datetime,hashlib
leaf=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization');ev=leaf/'artifacts/cdc-review-iteration-2/public';ev.mkdir(exist_ok=True);src=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');c=Path('/private/tmp/mt-rs-cdc09-c2-consumer');r=Path('/private/tmp/mt-rs-cdc09-c2-readme');env=dict(os.environ,CARGO_TARGET_DIR='/private/tmp/mt-rs-cdc09-target');records=[]
def run(name,cwd,argv,expected=0,code=None,extra=None):
 e=env|dict(extra or {});start=datetime.datetime.now(datetime.timezone.utc).isoformat()
 with (ev/(name+'.stdout')).open('wb')as out,(ev/(name+'.stderr')).open('wb')as err:p=subprocess.run(argv,cwd=cwd,env=e,stdout=out,stderr=err)
 d={'name':name,'argv':argv,'cwd':str(cwd),'target':e['CARGO_TARGET_DIR'],'extra_env':extra or {},'start_utc':start,'end_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':p.returncode,'expected_exit':expected,'expected_diagnostic':code}
 for stream in ['stdout','stderr']:
  b=(ev/(name+'.'+stream)).read_bytes();d[stream]={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 records.append(d);(ev/'run-manifest.json').write_text(json.dumps(records,indent=2)+'\n');print(name,p.returncode,flush=True)
 assert p.returncode==expected,(name,p.returncode)
 assert not code or code in (ev/(name+'.stderr')).read_text(),name
run('01-consumer-lock',c,['cargo','generate-lockfile','--offline'])
for profile,flag in [('debug',[]),('release',['--release'])]:
 report_env={f'CC09_{which}_REPORT_PATH':str(ev/(profile+'-'+which.lower()+'.json'))for which in ['TUPLE','PATH','LOW']}
 run('02-consumer-tests-'+profile,c,['cargo','test','--lib','--locked','--offline']+flag,extra=report_env)
 run('03-consumer-emit-'+profile,c,['cargo','run','--locked','--offline','--bin','oracle_emit']+flag)
run('04-readme-lock',r,['cargo','generate-lockfile','--offline'])
run('05-readme-doc',r,['cargo','test','--doc','--locked','--offline'])
run('06-positive',c,['cargo','run','--locked','--offline','--example','positive'])
for n,code in [(1,'E0451'),(2,'E0616'),(3,'E0594'),(4,'E0004'),(5,'E0004')]:run('07-privacy-mod-'+str(n),c,['cargo','check','--locked','--offline','--example','privacy_mod_'+str(n)],101,code)
for n in [1,2]:run('08-privacy-readme-'+str(n),c,['cargo','check','--locked','--offline','--example','privacy_readme_'+str(n)],101,'E0616')
for sort in ['movement','functional']:
 midi=ev/(sort+'.mid');run('09-example-'+sort,src,['cargo','run','-p','music-comp-mt','--locked','--release','--example','harmonize_melody','--','--sort='+sort,'--export-midi',str(midi)])
 run('10-smf-'+sort,c,['cargo','run','--locked','--offline','--release','--bin','decode_smf','--',str(midi),sort])
