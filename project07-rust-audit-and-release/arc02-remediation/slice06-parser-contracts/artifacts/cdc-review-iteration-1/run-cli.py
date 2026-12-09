from pathlib import Path
import subprocess,hashlib,json,datetime
H=Path(__file__).resolve().parent
S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
T=Path('/tmp/mt-rs-cdc-review-target')
def notes(xs):return 'Notes:\n'+''.join(f'  {n}: {x}\n' for n,x in enumerate(xs,1))
cases=[
 (['chord','\u2003C♯','minor','major','seventh\u2002'],0,notes(['C#','E','G#','B#']),''),
 (['chord','C','Major','Seventh'],0,notes(['C','E','G','B']),''),
 (['chord','C','major/G','seventh'],0,notes(['G','C','E']),''),
 (['chord','C','major/Gseventh'],0,notes(['C','E','G']),''),
 (['chord','C/G','trailing'],0,notes(['G','C','E']),''),
 (['chord','C','ninth'],0,notes(['C','E','G']),''),
 (['chord','CSminor'],0,notes(['C#','E','G#']),''),
 (['scale','\u2003C♯','dorian\u2002'],0,notes(['C#','D#','E','F#','G#','A#','B','C#']),''),
 (['scale','--descending','\u2003C♯','dorian\u2002'],0,notes(['C#','B','A#','G#','F#','E','D#','C#']),''),
 (['chord','Q','minor'],1,'','error: invalid regex\n'),
 (['chord','C♯b','minor'],1,'','error: invalid regex\n'),
 (['scale','C','nonsense','dorian'],1,'','error: cannot determine mode\n'),
 (['scale','Q♯','major'],1,'','error: invalid scale regex\n')]
records=[]
for profile in ['debug','release']:
 b=T/profile/'mt';assert b.is_file();binary_sha=hashlib.sha256(b.read_bytes()).hexdigest()
 for args,code,out,err in cases:
  start=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run([str(b)]+args,cwd=S,capture_output=True);end=datetime.datetime.now(datetime.timezone.utc).isoformat()
  rec={'profile':profile,'argv':[str(b)]+args,'cwd':str(S),'binary_sha256':binary_sha,'start_utc':start,'end_utc':end,'exit':r.returncode,'stdout':r.stdout.decode(),'stderr':r.stderr.decode(),'expected_exit':code,'expected_stdout':out,'expected_stderr':err}
  records.append(rec);(H/'cli-processes.json').write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n');assert (r.returncode,r.stdout.decode(),r.stderr.decode())==(code,out,err),rec
print('CLI actual cases passed:',len(records),'across debug/release')
