from pathlib import Path
import datetime,hashlib,json,subprocess,uuid,concurrent.futures
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');out=base/'.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release/artifacts/main-ci-b5fc';out.mkdir(exist_ok=True);runid='48690359811';sha='b5fc62a80ecf242abe8596e52b31655f44e3589a';h=lambda b:hashlib.sha256(b).hexdigest()
def capture(label,argv,folder=None):
 d=folder or out/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+uuid.uuid4().hex+'-'+label);d.mkdir(parents=True);m={'label':label,'argv':argv,'cwd':str(base),'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()};(d/'command.json').write_text(json.dumps(m,indent=2)+'\n')
 with(d/'stdout').open('xb')as so,(d/'stderr').open('xb')as se:r=subprocess.run(argv,cwd=base,stdout=so,stderr=se)
 m.update(exit=r.returncode,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
 for s in ('stdout','stderr'):
  b=(d/s).read_bytes();m[s]={'bytes':len(b),'sha256':h(b)}
 (d/'command.json').write_text(json.dumps(m,indent=2)+'\n');assert r.returncode==0,(label,(d/'stderr').read_text());return d
view=capture('run-view',['gh','run','view',runid,'--repo','music-comp/mt-rs','--json','headSha,status,conclusion,url,jobs']);data=json.loads((view/'stdout').read_text());assert data['headSha']==sha
summary={'observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'run_id':int(runid),'headSha':sha,'status':data['status'],'conclusion':data['conclusion'],'url':data['url'],'actual_view_attempt':str(view.relative_to(out)),'jobs':[{'id':j['databaseId'],'name':j['name'],'status':j['status'],'conclusion':j['conclusion'],'url':j['url']}for j in data['jobs']]}
path=out/('observation-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%f')+'.json');path.write_text(json.dumps(summary,indent=2)+'\n')
def job(j):
 folder=out/'jobs'/str(j['databaseId']);folder.mkdir(parents=True,exist_ok=True)
 mf=folder/'metadata'
 if not mf.exists():capture('job-metadata',['gh','api','repos/music-comp/mt-rs/actions/jobs/'+str(j['databaseId'])],mf)
 logs=sorted(folder.glob('log*/command.json'))
 if any(json.loads(f.read_text()).get('exit')==0 for f in logs):return
 target=folder/('log-retry-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%f'))
 capture('job-log',['gh','run','view',runid,'--repo','music-comp/mt-rs','--job',str(j['databaseId']),'--log'],target)
if data['status']=='completed':
 with concurrent.futures.ThreadPoolExecutor(max_workers=3)as pool:list(pool.map(job,[j for j in data['jobs']if j['status']=='completed']))
else:summary['log_capture']='Deferred until complete run; gh refused completed-job logs while overall run in progress. Earlier failed attempts retained.'
print(json.dumps(summary,indent=2))
