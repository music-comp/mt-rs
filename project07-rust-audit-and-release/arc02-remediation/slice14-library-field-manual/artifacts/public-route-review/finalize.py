from pathlib import Path
import json,hashlib,re,datetime
O=Path(__file__).resolve().parent;A=O.parent;L=A.parent;planning=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
# Verify the independently frozen prior current review without modifying it.
old=A/'cdc-review-iteration-2';f=json.loads((old/'FROZEN.json').read_text())
for r in f['files']:
 p=old/r['path'];assert p.stat().st_size==r['bytes']and sha(p)==r['sha256']
assert sha(old/'FROZEN.json')=='c48e63240ade5f0a10e7cc3e8c5e7411b96a3f09d44a773c38b10835e64f9499'
original=json.loads((A/'reviewer-input-freeze02.json').read_text())['original_first_five'];rowcounts={}
for rel,expected in original.items():
 rows=[]
 for line in (planning/rel).read_text().splitlines():
  if re.match(r'^\|\s*[PAS]\d\d\s*\|',line):rows.append([x.strip()for x in line.strip().strip('|').split('|')][:5])
 assert rows==expected;rowcounts[rel]=len(rows)
canon={}
for name,size,h,supp in [('cdc-verification.md',44303,'0cf96e652a34aebf01e93618ec62c4796ad695b9177325f102bb99009cebdfa2','public-verdict.md'),('cdc-retrospective.md',12445,'be9c574d99b768662e3c1eb6e3df99a961c9e0d9466734099ad5ed30817cd0c5','public-retrospective.md')]:
 b=(L/name).read_bytes();assert hashlib.sha256(b[:size]).hexdigest()==h;assert b[size:]==(O/supp).read_bytes();assert (O/(name+'.review2-prefix')).read_bytes()==b[:size];canon[name]={'bytes':len(b),'sha256':sha(L/name),'prior_prefix_bytes':size,'prior_prefix_sha256':h}
for p in (O/'attempts').glob('*/response.json'):
 m=json.loads(p.read_text());b=(p.parent/'body').read_bytes();assert len(b)==m['bytes']and hashlib.sha256(b).hexdigest()==m['sha256'];assert m['finished_utc']>=m['started_utc'];assert (p.parent/'request.json').is_file()
record={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'verdict':'ACCEPTED full original nine-row Slice14 scope','source_commit':'b5fc62a80ecf242abe8596e52b31655f44e3589a','source_tree':'09fb627257a73381d3af3ce7321da4b36cd8b0ab4c860c4462fab7edc4e6eabf','canonical':canon,'all32_first_five_exact':rowcounts,'prior_review2_payload434_and_manifest_unchanged':True,'all49_http_attempt_stream_hashes_checked':True,'http_children_finished':True,'no_background_process_started':True,'live_Source_or_native_access':False,'Root_retained_Source_native_custody':True,'public_stage_status':'FULL STOP; remote/artifact custody returned to Root','higher_acceptance':'Not inferred; A10/full16/Arc02/finalCI/BOTHarchives/Arc03/BOTHpub/Main/tag/release/Operator separate'}
(O/'final-preservation.json').write_text(json.dumps(record,indent=2)+'\n')
files=[{'path':str(p.relative_to(O)),'bytes':p.stat().st_size,'sha256':sha(p)}for p in sorted(O.rglob('*'))if p.is_file()and p.name!='FROZEN.json']
freeze={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'status':'FULL STOP; all outputs immutable','verdict':record['verdict'],'source_commit':record['source_commit'],'files':files,'inventory_excludes':['FROZEN.json'],'canonical':canon,'all_http_work_finished':True,'Source_native_custody':'Root retained throughout','remote_artifact_custody':'returned to Root'}
(O/'FROZEN.json').write_text(json.dumps(freeze,indent=2)+'\n');print(json.dumps({'status':'FULL STOP','payload_files':len(files),'payload_bytes':sum(r['bytes']for r in files),'FROZEN_sha256':sha(O/'FROZEN.json'),'canonical':canon},indent=2))
