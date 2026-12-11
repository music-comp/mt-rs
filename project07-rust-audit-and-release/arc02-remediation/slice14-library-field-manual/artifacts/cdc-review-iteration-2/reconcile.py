from pathlib import Path
import json,hashlib,collections,datetime,re,difflib
L=Path.cwd();A=L/'artifacts';O=A/'cdc-review-iteration-2';P=L.parents[2];S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def check(p,r):assert p.is_file() and p.stat().st_size==r['bytes'] and sha(p)==r['sha256'],str(p)
pin=json.loads((A/'root-candidate-iteration-3.json').read_text());freeze=json.loads((A/'reviewer-input-freeze02.json').read_text())
for r in pin['source_files']:check(S/r['path'],r)
# Planning paths in the freeze are relative to the planning root.
planning=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning')
for r in freeze['files']:check(planning/r['path'],r)
rows={}
for rel,expected in freeze['original_first_five'].items():
 found=[]
 for line in (planning/rel).read_text().splitlines():
  if re.match(r'^\|\s*[PAS]\d\d\s*\|',line):found.append([x.strip() for x in line.strip().strip('|').split('|')][:5])
 assert found==expected,(rel,found,expected);rows[rel]=len(found)
F=A/'forward02/results';f=json.loads((F/'FROZEN.json').read_text())
for r in f['files']:check(F/r['path'],r)
assert {p.relative_to(F).as_posix() for p in F.rglob('*') if p.is_file()}=={r['path']for r in f['files']}|{'FROZEN.json'}
parent_records=json.loads((F/'input-preservation.json').read_text())['parent_inputs_unchanged']
forward=[]
for d in sorted((F/'attempts').iterdir()):
 m=json.loads((d/'command.json').read_text());assert int((d/'exit.txt').read_text())==m['exit'];assert m['selected_environment']['RUSTUP_TOOLCHAIN']=='1.100.1';assert m['selected_environment']['CARGO_TARGET_DIR']=='/private/tmp/mt-rs-slice14-forward-02-target';assert m['finished_utc']>=m['started_utc']
 assert (d/'stdout.txt').is_file() and (d/'stderr.txt').is_file()
 for r in pin['source_files']:check(d/'inputs/product'/r['path'],r)
 assert len([p for p in (d/'inputs/product').rglob('*')if p.is_file()])==182
 for r in parent_records:
  rel=Path(r['path']).relative_to('/private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace');assert sha(d/'inputs/parent'/rel)==r['sha256'];assert sha(F/'provided-parent-workspace'/rel)==r['sha256']
 forward.append({'attempt':d.name,'exit':m['exit'],'stdout_sha256':sha(d/'stdout.txt'),'stderr_sha256':sha(d/'stderr.txt')})
assert len(forward)==28
# Exact MIDI bytes and independently readable complete event stream.
b=(F/'orbit-a7.mid').read_bytes();md=json.loads((F/'midi-decoded.json').read_text());assert len(b)==83 and b.hex()==md['hex'] and sha(F/'orbit-a7.mid')==md['sha256'];assert b[:14].hex()=='4d546864000000060001000201e0';assert b.count(bytes.fromhex('00ff2f00'))==2;assert bytes.fromhex('00ff510307a120')in b
ons=[e for e in md['decoded_tracks'][1]['events']if e['type']=='note_on'];offs=[e for e in md['decoded_tracks'][1]['events']if e['type']=='note_off'];assert [e['values']for e in ons]==[[105,80],[112,80],[119,80],[126,80]];assert all(e['tick']==0 for e in ons);assert [e['values']for e in offs]==[[105,0],[112,0],[119,0],[126,0]];assert all(e['tick']==480 for e in offs)
# Full B/D post-run formatting deltas retained for the reasoning record.
for key,rel,final in [('task-b-retry2','src/bin/b.rs',F/'notebook/src/bin/b.rs'),('d-consumer-semantic-wire','src/main.rs',F/'provided-parent-workspace/scratch/feature-consumer/src/main.rs')]:
 d=next(d for d in (F/'attempts').iterdir()if key in d.name);old=d/'inputs/consumer'/rel
 (O/(key+'-format.diff')).write_text(''.join(difflib.unified_diff(old.read_text().splitlines(True),final.read_text().splitlines(True),fromfile=str(old),tofile=str(final))))
# Audit the actual author receipts, including the known first parse failure and overwritten input name.
intake=json.loads((A/'iteration03/root-cc03-intake.json').read_text());author=[]
for r in intake['raw_attempts']:
 d=L/r['path'];m=json.loads((d/'command.json').read_text());e=json.loads((d/'exit.json').read_text());assert e.get('observed_exit',e.get('exit'))==r['native_exit'];assert m['environment']['RUSTUP_TOOLCHAIN']=='1.100.1'
 for name in ['stdout','stderr']:check(d/name,{'bytes':e.get(name+'_bytes',(d/name).stat().st_size),'sha256':e[name+'_sha256']})
 author.append({'attempt':r['path'],'exit':e.get('observed_exit',e.get('exit')),'stderr_sha256':sha(d/'stderr')})
ours=[]
for p in sorted((O/'attempts').glob('*/metadata.json')):
 m=json.loads(p.read_text());assert m['status']=='finished';assert m['env']['RUSTUP_TOOLCHAIN']=='1.100.1';t=m['env']['CARGO_TARGET_DIR'];assert t=='/private/tmp/mt-rs-slice14-cdc02-target' or t.startswith('/private/tmp/mt-rs-slice14-cdc02-target/')
 for name in ['stdout','stderr']:check(p.parent/name,m[name])
 for r in m['inputs']:
  if r.get('exists'):check(Path(r['snapshot']),r)
 ours.append({'label':m['label'],'exit':m['exit'],'target':t,'metadata':str(p),'stdout_sha256':sha(p.parent/'stdout'),'stderr_sha256':sha(p.parent/'stderr')})
result={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_files':182,'source_tree':pin['source_tree_sha256'],'frozen_packet_files':len(freeze['files']),'first_five_rows':rows,'forward_payload_files':len(f['files']),'forward_payload_bytes':sum(r['bytes']for r in f['files']),'forward_attempts':forward,'forward_exit_counts':dict(collections.Counter(r['exit']for r in forward)),'all_forward_28_product_182_and_parent3_snapshots_exact':True,'midi83_exact_and_events_checked':True,'author_attempts':author,'author_exit_counts':dict(collections.Counter(r['exit']for r in author)),'current_attempts':ours,'current_exit_counts':dict(collections.Counter(r['exit']for r in ours)),'all_current_raw_hashes_inputs_statuses_env_checked':True}
(O/'reconciliation.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items()if k not in ['forward_attempts','author_attempts','current_attempts']},indent=2))
