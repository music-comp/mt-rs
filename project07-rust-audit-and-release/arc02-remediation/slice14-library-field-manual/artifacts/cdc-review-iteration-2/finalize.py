from pathlib import Path
import json,hashlib,datetime,collections
L=Path.cwd();A=L/'artifacts';O=A/'cdc-review-iteration-2';planning=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning');S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def check(p,r):assert p.stat().st_size==r['bytes']and sha(p)==r['sha256'],str(p)
f=json.loads((A/'reviewer-input-freeze02.json').read_text());pin=json.loads((A/'root-candidate-iteration-3.json').read_text());special={str((L/n).relative_to(planning)):n for n in f['canonical_records_to_preserve_as_prefix']}
for r in f['files']:
 p=planning/r['path']
 if r['path']in special:
  n=special[r['path']];pref=f['canonical_records_to_preserve_as_prefix'][n];b=p.read_bytes();assert hashlib.sha256(b[:pref['bytes']]).hexdigest()==pref['sha256'];supp='current-verdict.md'if n=='cdc-verification.md'else'current-retrospective.md';assert b[pref['bytes']:] == (O/supp).read_bytes()
 else:check(p,r)
for r in pin['source_files']:check(S/r['path'],r)
g=json.loads((O/'g12-preservation.json').read_text())
for p,h in g['parent_source_before'].items():assert sha(Path(p))==h
rec=json.loads((O/'reconciliation.json').read_text());assert len(rec['current_attempts'])==48
for p in (O/'attempts').glob('*/metadata.json'):
 m=json.loads(p.read_text());assert m['status']=='finished'
 for stream in ['stdout','stderr']:check(p.parent/stream,m[stream])
# First-five rows were checked by reconciliation; entire ledger bytes remain in frozen packet above.
record={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'status':'FULL STOP; LOCAL ACCEPTABLE; published route/full14/A12 OPEN','source182_final_exact':True,'source_tree':pin['source_tree_sha256'],'packet10008_unchanged_except_exact_authorized_canonical_suffixes':True,'all32_original_first_five_exact':True,'canonical':{n:{'bytes':(L/n).stat().st_size,'sha256':sha(L/n),'prior_prefix_bytes':v['bytes'],'prior_prefix_sha256':v['sha256']}for n,v in f['canonical_records_to_preserve_as_prefix'].items()},'recorded_invocations':48,'exit_counts':rec['current_exit_counts'],'all_recorded_children_finished':True,'no_background_native_started':True,'native_custody':'returned to Root at final handoff','assigned_target':'/private/tmp/mt-rs-slice14-cdc02-target','shipped_run_target':g['actual_shipped_run_target'],'parent3_source_lock_final_unchanged':True,'source_mutations':False,'git_commands_or_mutations':False,'frozen_forward01_forward02_author_review1_untouched':True}
(O/'final-preservation.json').write_text(json.dumps(record,indent=2)+'\n')
files=[]
for p in sorted(O.rglob('*')):
 if p.is_file()and p.name!='FROZEN.json':files.append({'path':str(p.relative_to(O)),'bytes':p.stat().st_size,'sha256':sha(p)})
freeze={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'status':'FULL STOP; outputs immutable','scope':'Independent whole original-scope Slice14 correction review2; current LOCAL ACCEPTABLE, public route/full14/A12 OPEN','files':files,'inventory_excludes':['FROZEN.json'],'canonical_records':record['canonical'],'all_recorded_children_finished':True,'recorded_invocations':48,'native_custody':'returned to Root','assigned_target':'/private/tmp/mt-rs-slice14-cdc02-target'}
(O/'FROZEN.json').write_text(json.dumps(freeze,indent=2)+'\n');print(json.dumps({'files':len(files),'bytes':sum(r['bytes']for r in files),'manifest_sha256':sha(O/'FROZEN.json'),'canonical':record['canonical'],'status':'FULL STOP'},indent=2))
