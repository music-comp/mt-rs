import datetime, hashlib, json, pathlib, re, subprocess
L=pathlib.Path(__file__).resolve().parents[2]
E=pathlib.Path(__file__).resolve().parent
S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
P=L.parents[2]
def sha(b):return hashlib.sha256(b).hexdigest()
def run(a,cwd):return subprocess.run(a,cwd=cwd,capture_output=True,check=True).stdout
def rows(b):return [tuple(c.strip() for c in x.split('|')[1:6]) for x in b.decode().splitlines() if re.match(r'^\| [SA]\d+ \|',x)]
root=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-2.json').read_text())
c1=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-1.json').read_text())
assert root['source_files']==c1['source_files']
files=run(['git','ls-files','-z'],S).decode().strip('\0').split('\0')
assert sorted(files)==sorted(x['path'] for x in root['source_files'])
for x in root['source_files']:
 b=(S/x['path']).read_bytes();assert len(b)==x['bytes'] and sha(b)==x['sha256'],x['path']
assert sha((S/'Cargo.lock').read_bytes())==root['cargo_lock_sha256']
assert run(['git','rev-parse','HEAD'],S).decode().strip()==root['baseline_commit']
assert run(['git','branch','--show-current'],S).decode().strip()==root['branch']
assert run(['git','diff','--cached','--name-only'],S)==b''
assert run(['git','ls-files','--others','--exclude-standard','-z'],S)==b''
assert sorted(run(['git','diff','--name-only'],S).decode().splitlines())==sorted(root['changed_paths'])
assert sha((L/'artifacts/root-candidate/root-candidate-iteration-2.patch').read_bytes())==root['overlay_patch_sha256']
assert (L/'artifacts/root-candidate/root-candidate-iteration-2.patch').read_bytes()==(L/'artifacts/root-candidate/root-candidate-iteration-1.patch').read_bytes()
freeze=json.loads((L/'artifacts/cdc-review-iteration-1/review-freeze.json').read_text())
for x in freeze['evidence']:
 b=(L/x['path']).read_bytes();assert sha(b)==x['sha256'] and len(b)==x['bytes'],x['path']
for x in freeze['records'][:2]:assert sha((L/x['path']).read_bytes())==x['sha256']
rel=str(L.relative_to(P))
old='68de2f239ce54c5b8f5fd26b7c78030d37098057'
for x in freeze['records']:
 b=run(['git','show',old+':'+rel+'/'+x['path']],P)
 assert sha(b)==x['sha256'] and len(b)==x['bytes'],x['path']
for name,n,expected in [('closing-report.md',49,'2e3de0281b7cc530642287b42d7b928bc0c9ebe8a80db62d71590b654bbd2126'),('artifacts/execution.log',123,'6565f2c1aa966d20ce34db095aa5f03347dd56198cb0523207e4be267c988a48')]:
 b=run(['git','show',old+':'+rel+'/'+name],P);assert sha(b)==expected;assert (L/name).read_bytes().startswith(b)
for name,h in [('cc-prompt.md','ef75119e6f444b2a7b04124c38a6fbdf5ecccfee6e63f00fbc9e94ae8ba6809e'),('cc-prompt-iteration01.md','28536930389f88ecbd6f6f56ad68b7969c1087ed957b88182ce38b0767e646b1')]:assert sha((L/name).read_bytes())==h
assert rows((L/'ledger.md').read_bytes())==rows(run(['git','show','317dc5ec6eb41d221eae054e6fa5957840e466d0:'+rel+'/ledger.md'],P))
D=json.loads((L/'artifacts/iteration01/query-evidence.json').read_text())
paths=sorted(x for x in files if x.endswith(('.rs','.md')))
assert len(paths)==150 and D['input_paths']==paths
patterns=[r'minimal_movement|VoiceLeading|VoiceMovement|min_voiced_chord_l1',r'total_distance|\.semitones|voice_leading|positional|PERMS']
cl=(L/'artifacts/iteration01/query-classification.md').read_text()
sections=cl.split('## Query')[1:]
results=[]
for i,(q,pat,section) in enumerate(zip(D['queries'],patterns,sections),1):
 a=['rg','--no-ignore','--hidden','-n','--with-filename','--no-heading','--color','never','--',pat,*paths]
 assert q['pattern']==pat and q['argv']==a and q['cwd']==str(S)
 t=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run(a,cwd=S,capture_output=True)
 for stream,b in [('stdout',r.stdout),('stderr',r.stderr)]:(E/f'query-{i}.{stream}').write_bytes(b)
 saved=(L/f'artifacts/iteration01/query-{i}.stdout').read_bytes()
 assert sorted(r.stdout.splitlines())==sorted(saved.splitlines()) and r.returncode==0 and r.stderr==b''
 for stream in ['stdout','stderr']:
  b=(L/f'artifacts/iteration01/query-{i}.{stream}').read_bytes();assert len(b)==q[stream+'_bytes'] and sha(b)==q[stream+'_sha256']
 got={(a,int(b)) for a,b,_ in (x.decode().split(':',2) for x in saved.splitlines())}
 classified=[]
 for line in section.splitlines():
  if not line.startswith('| `'):continue
  left=line.split('|')[1]
  for path,nums in re.findall(r'`([^`:]+):(\d+(?:,\d+)*)`',left):classified.extend((path,int(n)) for n in nums.split(','))
 assert len(classified)==len(set(classified))==len(got) and set(classified)==got,(i,len(classified),len(got),got-set(classified))
 assert q['matched_lines']==len(got) and q['matched_paths']==len({x[0] for x in got})
 results.append({'argv':a,'cwd':str(S),'started_utc':t,'exit':r.returncode,'rows':len(got),'paths':len({x[0] for x in got}),'stdout_sha256':sha(r.stdout),'stderr_sha256':sha(r.stderr),'doer_complete_rows_equal':True,'all_classification_row_keys_exact_once':True,'order_note':'rg may schedule file traversal differently; full sorted path/line/text rows compared, not counts or forced raw order.'})
for x in root['source_files']:assert sha((S/x['path']).read_bytes())==x['sha256']
out={'reviewer':'/root/cdc, selected OpenAI gpt-6.1-sol/high','utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_tree':root['source_tree_sha256'],'patch':root['overlay_patch_sha256'],'lock':root['cargo_lock_sha256'],'head':root['baseline_commit'],'all165_current_tuples_equal_C1_C2':True,'tracked_population':165,'markdown_rust_population':150,'all55_C1_evidence_hashes_bytes_exact':True,'C1_independent_records_unchanged_before_append':True,'four_C1_frozen_record_versions_verified_in_68de2f2':True,'original_close_log_full_prefixes_exact':True,'both_issued_prompt_hashes_exact':True,'all9_original_first5_exact':True,'all16_readme_and_external_public_inputs':'README is one of165 exact files; all preserved C1 public sources/manifest/lock/results/inputs are included in55 exact evidence entries. No rebuild or live environment probe performed.','queries':results,'native_commands_run':0,'target_access':'none; target remains Root-owned/stopped','limits':'Historical C1 execution conditions are those actually recorded in C1; this records-only correction changes none of the relevant inputs and reveals no undermining finding. No claim of fresh runtime, tool version or target-state inspection.'}
(E/'checks.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({k:v for k,v in out.items() if k!='queries'},indent=2));print('queries',[(q['rows'],q['paths']) for q in results])
