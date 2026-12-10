from pathlib import Path
import subprocess,json,datetime,hashlib,sys
EVIDENCE=Path(__file__).resolve().parent
SCRATCH=Path('/private/tmp/mt-rs-slice13-ci-review/correction01')
RUN='48633754064'
def fetch(endpoint,label):
 stamp=datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ');root=EVIDENCE/(stamp+'-'+label);root.mkdir()
 argv=['gh','api','--method','GET',endpoint]
 if endpoint.endswith('/logs'):argv.append('--allow-escape-sequences')
 started=datetime.datetime.now(datetime.timezone.utc).isoformat();p=subprocess.run(argv,cwd=SCRATCH,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 (root/'stdout.bin').write_bytes(p.stdout);(root/'stderr.bin').write_bytes(p.stderr)
 (root/'receipt.json').write_text(json.dumps({'start_utc':started,'end_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'argv':argv,'cwd':str(SCRATCH),'exit':p.returncode,'stdout_bytes':len(p.stdout),'stdout_sha256':hashlib.sha256(p.stdout).hexdigest(),'stderr_sha256':hashlib.sha256(p.stderr).hexdigest(),'authority':'Read-only current actual GitHub CI, no source/native/target/Git or remote mutation'},indent=2)+'\n')
 assert p.returncode==0,p.stderr.decode(errors='replace')
 return p.stdout,root
if __name__=='__main__':
 mode=sys.argv[1] if len(sys.argv)>1 else 'state'
 if mode=='state':
  raw,r=fetch('repos/music-comp/mt-rs/actions/runs/'+RUN,'run');d=json.loads(raw);assert d['head_sha']=='f33747e9f96e1a4b25f1e85607b45bf239f3483e' and d['event']=='push';print(json.dumps({k:d.get(k) for k in ['id','status','conclusion','head_sha','head_branch','created_at','updated_at','html_url']},indent=2))
  raw,r=fetch('repos/music-comp/mt-rs/actions/runs/'+RUN+'/jobs?per_page=100','jobs');d=json.loads(raw);print(json.dumps([{'id':x['id'],'name':x['name'],'status':x['status'],'conclusion':x['conclusion'],'started_at':x['started_at'],'completed_at':x['completed_at']} for x in d['jobs']],indent=2))
 elif mode=='logs':
  raw,r=fetch('repos/music-comp/mt-rs/actions/runs/'+RUN+'/logs','complete-logs');(SCRATCH/'logs.zip').write_bytes(raw);print(str(r),len(raw))
 elif mode.startswith('job:'):
  ident=mode.split(':')[1];raw,r=fetch('repos/music-comp/mt-rs/actions/jobs/'+ident+'/logs','job-'+ident+'-logs');print(str(r),len(raw))
 else:raise ValueError(mode)
