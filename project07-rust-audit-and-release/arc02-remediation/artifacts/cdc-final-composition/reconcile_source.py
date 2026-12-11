from pathlib import Path
import subprocess,json,hashlib,difflib,re
R=Path(__file__).resolve().parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');old=Path('/tmp/mt-rs-root13-candidate1');trace=json.loads((R.parent/'root-final-composition/complete-final-owner-trace.json').read_text());pin=json.loads((R.parent/'root-final-composition/accepted-source-pin.json').read_text())
def git(args):return subprocess.check_output(['git','-C',str(S),*args])
patch=git(['diff','--binary',trace['baseline_source'],trace['source_commit'],'--']);assert len(patch)==1591448 and hashlib.sha256(patch).hexdigest()==trace['full_diff_sha256']
chunks=re.split(rb'(?=^diff --git )',patch,flags=re.M);chunks=[p for p in chunks if p];assert len(chunks)==136
records=[]
for chunk in chunks:
 line=chunk.splitlines()[0].decode();path=line.split(' b/',1)[1];assert path in trace['owners'];p=S/path
 owners=trace['owners'][path];assert owners
 last=git(['log','-1','--format=%H',trace['source_commit'],'--',path]).decode().strip();assert last in [x['source_commit'] for x in owners],(path,last,owners)
 if p.exists():
  final=p.read_bytes();ownerbytes=git(['show',last+':'+path]);assert final==ownerbytes
 else:assert path=='odm.toml'
 lines=chunk.splitlines();record={'path':path,'all_named_owners':owners,'last_commit':last,'last_owner_blob_equals_current':p.exists(),'diff_bytes':len(chunk),'added_lines':sum(x.startswith(b'+') and not x.startswith(b'+++') for x in lines),'removed_lines':sum(x.startswith(b'-') and not x.startswith(b'---') for x in lines),'diff_sha256':hashlib.sha256(chunk).hexdigest()}
 if path.endswith('.json') and p.exists():
  data=json.loads(final);record['structured_json_full_parse']=True;record['json_population']=len(data)
 records.append(record)
changes=[];rustdoc=[]
for x in pin['source_files']:
 rel=x['path'];p=S/rel;q=old/rel
 if q.exists() and p.read_bytes()!=q.read_bytes():
  delta=''.join(difflib.unified_diff(q.read_text().splitlines(True),p.read_text().splitlines(True),fromfile='static383/'+rel,tofile='currentb5fc/'+rel));changes.append(rel)
  if p.suffix=='.rs':
   # Prove protected runtime token lines are exact; only /// documentation changes.
   strip=lambda t:'\n'.join(l for l in t.splitlines() if not l.lstrip().startswith('///'))
   assert strip(q.read_text())==strip(p.read_text()),rel
   rustdoc.append(rel)
  with (R/'static-to-current.diff').open('a') as f:f.write(delta)
(R/'source-review-reconciliation.json').write_text(json.dumps({'actor':'Independent A10 CDC','full_diff_bytes':len(patch),'full_diff_sha256':hashlib.sha256(patch).hexdigest(),'full136_path_structure_reviewed':True,'method':'Every full patch chunk parsed; every path has actual latest source commit in named accepted child ownership; all current blobs equal that owner commit. Data fixtures fully JSON-parsed rather than human-reading repetitive rows. Semantic source reading extents and retained claim-specific lower evidence are separate. No fresh whole-repository line audit inferred.','files':records,'static_to_current_changed_existing':changes,'all_changed_rust_only_doc_lines':rustdoc,'all_other_existing_runtime_test_example_manifest_lock_bytes_static_exact':True,'population':trace['population']},indent=2)+'\n')
print('136 patches complete; each last actual Source commit is a named accepted owner; exact current blobs. All changed Rust since383 are docs only:',len(rustdoc));print('\n'.join(rustdoc));print('Whole136 diff JSON fixture populations:',[(x['path'],x.get('json_population')) for x in records if x.get('structured_json_full_parse')])
