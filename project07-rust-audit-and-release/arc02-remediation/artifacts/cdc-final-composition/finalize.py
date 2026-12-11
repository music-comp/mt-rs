from pathlib import Path
import hashlib,json,subprocess,datetime,re
R=Path(__file__).resolve().parent;A=R.parent.parent;P=A.parent.parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
def h(b):return hashlib.sha256(b).hexdigest()
pin=json.loads((R.parent/'root-final-composition/accepted-source-pin.json').read_text());source=[]
for x in pin['source_files']:
 b=(S/x['path']).read_bytes();assert len(b)==x['bytes'] and h(b)==x['sha256'];source.append(x)
status=subprocess.check_output(['git','-C',str(S),'status','--porcelain'],text=True);head=subprocess.check_output(['git','-C',str(S),'rev-parse','HEAD'],text=True).strip();branch=subprocess.check_output(['git','-C',str(S),'rev-parse','--abbrev-ref','HEAD'],text=True).strip();assert not status and head=='b5fc62a80ecf242abe8596e52b31655f44e3589a' and branch=='release/0.7.x'
prefix=(R/'initial-retrospective-prefix.md').read_bytes();retro=(A/'cdc-retrospective.md').read_bytes();assert len(prefix)==9369 and retro.startswith(prefix)
f=json.loads((A/'artifacts/root-a10-input-freeze.json').read_text());exceptions=[]
for x in f['files']:
 b=(P/x['path']).read_bytes()
 if len(b)!=x['bytes'] or h(b)!=x['sha256']:
  assert x['path'].endswith('/arc02-remediation/cdc-retrospective.md') and b.startswith(prefix) and h(prefix)==x['sha256'];exceptions.append({'path':x['path'],'authorized_append_only':True,'original_bytes':len(prefix),'original_sha256':h(prefix),'current_bytes':len(b),'current_sha256':h(b)})
assert len(exceptions)==1
actual=[]
for p in sorted((R/'attempts').glob('*/command.json')):
 d=json.loads(p.read_text());assert 'exit' in d and 'finished_utc' in d and d['before']==d['after'];actual.append(d)
 for n in ['stdout','stderr']:
  b=p.with_name(n).read_bytes();assert len(b)==d[n]['bytes'] and h(b)==d[n]['sha256']
assert len(actual)==43 and sum(x['exit']!=x['expected_exit'] for x in actual)==5
canonical={}
for name in ['cdc-verification.md','cdc-retrospective.md']:
 b=(A/name).read_bytes();canonical[name]={'bytes':len(b),'sha256':h(b)}
# Completed synchronous children are primary stop proof. Capture any matching live native process as a further guard.
matching=[]
try:
 process_lines=subprocess.check_output(['ps','-axo','pid=,comm=,args='],text=True).splitlines();process_scan={'available':True}
except PermissionError as error:
 process_lines=[];process_scan={'available':False,'observed_error':str(error),'stop_basis':'All43 direct synchronous subprocess.run children have completed statuses and finished UTC; no background child was started. Supplemental OS census unavailable, no permission escalation sought.'}
for line in process_lines:
 m=re.match(r'\s*(\d+)\s+(\S+)\s+(.*)',line)
 if m and Path(m[2]).name in ['cargo','rustc','rustdoc','cross-owner','model-boundaries','finite','contracts','harmonization','mt','harmonize_melody'] and ('mt-rs-a10-independent-target' in m[3] or str(R) in m[3]):matching.append(line)
assert not matching,matching
planning_status=subprocess.check_output(['git','-C',str(P),'status','--porcelain'],text=True)
proof={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actual_reviewer':'/root/a10_verifier independent CDC','Source_HEAD':head,'Source_branch':branch,'Source_status_porcelain':status,'all182_source_hashes_match':True,'source_tree_sha256':pin['source_tree_sha256'],'source_lock_sha256':h((S/'Cargo.lock').read_bytes()),'all221_original_operative_inputs_preserved_except_authorized_append':True,'authorized_append':exceptions,'retrospective_prefix':{'bytes':len(prefix),'sha256':h(prefix)},'all43_captured_executions_complete':True,'unexpected_review_apparatus_executions_retained':5,'supplemental_process_scan':process_scan,'matching_processes_if_scan_available':matching,'planning_status_observed':planning_status,'unrelated_untracked_bin_qualification':'Observed historical readme-smoke/bin directories outside this review home remain untouched; no cleanup or ownership/creation claim is made. All current commands only write this review home/absolute target/authorized canonical records.','canonical':canonical,'custody':'FULL STOP. Source/native/absolute target returned to Root; no further action without new assignment.'}
(R/'final-preservation.json').write_text(json.dumps(proof,indent=2)+'\n')
files=[]
for p in sorted(R.rglob('*')):
 if p.is_file() and p.name!='FROZEN.json':
  b=p.read_bytes();files.append({'path':str(p.relative_to(R)),'bytes':len(b),'sha256':h(b)})
out={'utc':proof['utc'],'status':'FULL STOP; all owned outputs frozen','verdict':'ACCEPTED original A10 and whole Arc02 repaired-source composition on exact b5fc62a; Arc03/release/Operator project gates remain separate','actual_reviewer':'/root/a10_verifier; selected OpenAI gpt-6.1-sol/high CDC role','source_commit':head,'source_tree_sha256':pin['source_tree_sha256'],'source_lock_sha256':proof['source_lock_sha256'],'owned_files':len(files),'owned_bytes':sum(x['bytes'] for x in files),'files':files,'inventory_excludes':['FROZEN.json itself'],'canonical':canonical,'retrospective_prefix':proof['retrospective_prefix'],'all_work_finished':True,'exclusive_custody_returned_to':'Root','target':'/private/tmp/mt-rs-a10-independent-target'}
(R/'FROZEN.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({'status':out['status'],'files':out['owned_files'],'bytes':out['owned_bytes'],'canonical':canonical,'FROZEN_sha256':h((R/'FROZEN.json').read_bytes()),'final_preservation_sha256':h((R/'final-preservation.json').read_bytes())},indent=2))
