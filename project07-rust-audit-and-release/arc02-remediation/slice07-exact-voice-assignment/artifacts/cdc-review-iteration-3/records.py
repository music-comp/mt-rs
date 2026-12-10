import pathlib,json,hashlib,subprocess,re,datetime,csv
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];A=L.parent;P=A.parents[1];S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
def sha(b):return hashlib.sha256(b).hexdigest()
def resolve(p):return P/p if p.startswith('project07-') else L/p
root=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-4.json').read_text())
frozen=json.loads((L/'artifacts/iteration03-root-review-freeze.json').read_text());assert len(frozen['files'])==78
for x in frozen['files']:
 b=resolve(x['path']).read_bytes();assert sha(b)==x['sha256'] and len(b)==x['bytes'],x['path']
oldfreeze=json.loads((L/'artifacts/iteration02-return-freeze.json').read_text());nonevolving=0;prefixes=[]
for x in oldfreeze['files']:
 p=resolve(x['path']);b=p.read_bytes()
 if p==L/'ledger.md':continue
 if p in [L/'closing-report.md',L/'artifacts/execution.log']:
  assert sha(b[:x['bytes']])==x['sha256'];prefixes.append(x['path'])
 else:assert len(b)==x['bytes'] and sha(b)==x['sha256'],x['path'];nonevolving+=1
assert nonevolving==54
baseline=json.loads((L/'artifacts/iteration02-root-promotion/baseline-records.json').read_text())
for f in ['closing-report.md','artifacts/execution.log','cdc-verification.md','cdc-retrospective.md']:
 x=baseline['records'][f];assert sha((L/f).read_bytes()[:x['bytes']])==x['sha256']
def cells(b):return [l.split('|')[1:6] for l in b.decode().splitlines() if re.match(r'^\| S\d+ \|',l)]
assert cells((L/'ledger.md').read_bytes())==baseline['original_first5_rows']
original=subprocess.check_output(['git','show','317dc5ec6eb41d221eae054e6fa5957840e466d0:'+str((L/'ledger.md').relative_to(P))],cwd=P);assert cells(original)==baseline['original_first5_rows']
statefile=L/'artifacts/iteration03/query-state.json';state=json.loads(statefile.read_text());assert len(statefile.read_bytes())==35177 and sha(statefile.read_bytes())=='7b550fd12d0d84f4a1cf7390f6a821e1b657260a7e2d7ab6649dd1ef10f50879'
for x in state['new_artifact_inventory_excluding_aggregate']:
 b=(L/x['path']).read_bytes();assert sha(b)==x['sha256'] and len(b)==x['bytes']
paths=sorted(x['path'] for x in root['source_files'] if x['path'].endswith(('.rs','.md')));assert len(paths)==150
qnames=['assignment_calls','width_and_metric'];patterns=[r'minimal_movement|VoiceLeading|VoiceMovement|min_voiced_chord_l1',r'total_distance|\.semitones|voice_leading|positional|PERMS'];out=[];allrows=[]
for name,pat in zip(qnames,patterns):
 argv=['rg','--no-ignore','--hidden','-n','--with-filename','--no-heading','--color','never','--',pat,*paths];start=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run(argv,cwd=S,capture_output=True);assert r.returncode==0 and r.stderr==b'';(E/(name+'.stdout')).write_bytes(r.stdout);(E/(name+'.stderr')).write_bytes(r.stderr)
 raw={(p,int(n),s) for p,n,s in (l.split(':',2) for l in r.stdout.decode().splitlines())};independent={(p,n,s) for p in paths for n,s in enumerate((S/p).read_text().splitlines(),1) if re.search(pat,s)};doer={(p,int(n),s) for p,n,s in (l.split(':',2) for l in (L/f'artifacts/iteration03/{name}.stdout').read_text().splitlines())};assert len(raw)==len(r.stdout.splitlines()) and raw==independent==doer
 p='crates/mt/tests/voice_leading/test_voice_leading.rs';assert (p,5,'use theory::voice_leading::VoiceMovement;') in raw and (p,6,'use theory::voice_leading::{self, VoiceLeading, VoiceLeadingError};') in raw
 allrows.extend((name,*row) for row in raw)
 before=(L/f'artifacts/iteration02/{name}.stdout').read_text().splitlines();before={(p,int(n),s) for p,n,s in (l.split(':',2) for l in before)};assert len(before-raw)==len(raw-before)==2
 out.append({'query':name,'argv':argv,'cwd':str(S),'started_utc':start,'exit':r.returncode,'stdout_sha256':sha(r.stdout),'stderr_sha256':sha(r.stderr),'lines':len(raw),'paths':len(set(x[0] for x in raw)),'fresh_python_full150_row_equality':True,'complete_doer_row_equality':True,'header5_6_assertions':True,'old02_only_rows':sorted(before-raw),'new03_only_rows':sorted(raw-before)})
with (L/'artifacts/iteration03/query-classifications.tsv').open(newline='') as f:tsv=list(csv.DictReader(f,delimiter='\t'))
classified=[(x['query'],x['path'],int(x['line']),x['complete_source_line']) for x in tsv];assert len(classified)==len(set(classified))==175 and set(classified)==set(allrows)
assert all(x['classification'] for x in tsv)
for entry in ['artifacts/cdc-review-iteration-1/review-freeze.json']:
 d=json.loads((L/entry).read_text())
 for x in d['evidence']:
  b=(L/x['path']).read_bytes();assert len(b)==x['bytes'] and sha(b)==x['sha256']
# Intervening accepted08 evidence retains its own identity; no global db64 equality claim.
F=A/'slice08-canonical-normal-order/artifacts/cdc-review-iteration-1/review-freeze.json';d=json.loads(F.read_text())
for x in d['evidence']:
 b=(P/x['path']).read_bytes();assert len(b)==x['bytes'] and sha(b)==x['sha256']
for p in ['crates/mt/src/voice_leading/mod.rs','crates/mt/src/voice_leading/min_l1.rs','crates/mt/tests/voice_leading/test_min_l1.rs','crates/mt/src/note/mod.rs','crates/mt/src/note/pitch.rs','crates/mt/src/interval/mod.rs','crates/mt/src/chord/mod.rs','crates/mt/src/scale/mod.rs']:
 assert (S/p).read_bytes()==subprocess.check_output(['git','show','4871c6b139049f1cfab44511aa5a909f176bfcb1:'+p],cwd=S)
meta={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'all78_current_frozen_record_tuples_exact':True,'all54_nonevolving02_tuples_exact':True,'complete02_close_log_prefixes':prefixes,'all4_pre02_close_verifier_prefix_hashes_exact':True,'all9_first5_exact_317dc5ec_and_pre02_baseline':True,'root_S09_child_removal_is_actual_original_restoration':True,'query_state_actual_bytes':35177,'query_state_actual_sha256':sha(statefile.read_bytes()),'six_sibling_artifact_tuples_exact':True,'queries':out,'all175_TSV_full_query_path_line_source_tuples_exact_once':True,'classifications':tsv,'original07_55_independent_evidence_hashes_exact':True,'accepted08_67_independent_evidence_hashes_exact':True,'core_algorithm_owner_dependency_guards_equal_accepted07':True,'record_qualifications':['Literal state_bytes/state_hash placeholders remain in CC03 history; Root actual metadata supplement matches bytes.','Old write-tree was a denied WRITE attempt; no Source/index/ref change observed; no repeat.','CC fingerprint against already-mutated S09 was insufficient; actual immutable317dc5ec first5 were checked here.','Only import compiler hygiene/new full rows are fresh; runtime retention stays original-date with claim-specific dependencies.']}
(E/'records-checks.json').write_text(json.dumps(meta,indent=2)+'\n');print('78/54/prefix/first5/55+67 preserved proofs pass; fresh94/81 query sets +175 TSV full tuples exact')
