from pathlib import Path
import hashlib,json,datetime,re,ast,itertools,shutil,collections
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');leaf=base/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual';root=Path('/private/tmp/mt-rs-slice14-forward-02');out=root/'results';manifest=json.loads((root/'input-manifest.json').read_text());freeze=json.loads((out/'FROZEN.json').read_text());h=lambda b:hashlib.sha256(b).hexdigest()
assert h((root/'tasks.md').read_bytes())==manifest['tasks_sha256'];expected={x['path']:x for x in manifest['source_files']};assert len(expected)==182
for tree in (root/'repo',base/'.worktrees/release-0.7.x'):
 for name,r in expected.items():
  b=(tree/name).read_bytes();assert len(b)==r['bytes']and h(b)==r['sha256'],str(tree/name)
assert {str(p.relative_to(root/'repo')) for p in (root/'repo').rglob('*')if p.is_file()}==set(expected)
for item in manifest['task_D_existing_parent_inputs']:
 b=Path(item['path']).read_bytes();assert len(b)==item['bytes']and h(b)==item['sha256']
for r in freeze['files']:
 b=(out/r['path']).read_bytes();assert len(b)==r['bytes']and h(b)==r['sha256'],r['path']
assert {str(p.relative_to(out))for p in out.rglob('*')if p.is_file()}=={x['path']for x in freeze['files']}|{'FROZEN.json'}
index=json.loads((out/'command-index.json').read_text());assert len(index)==28
for c in index:
 p=Path(c['directory']);m=json.loads((p/'command.json').read_text());assert all(m[k]==v for k,v in c.items()if k!='directory');assert int((p/'exit.txt').read_text())==c['exit'];assert m['selected_environment']['RUSTUP_TOOLCHAIN']=='1.100.1'and m['selected_environment']['CARGO_TARGET_DIR']=='/private/tmp/mt-rs-slice14-forward-02-target';assert m['finished_utc']>=m['started_utc']
 copied=p/'inputs/product';assert {str(q.relative_to(copied))for q in copied.rglob('*')if q.is_file()}==set(expected)
 for name,r in expected.items():assert h((copied/name).read_bytes())==r['sha256']
 for item in manifest['task_D_existing_parent_inputs']:
  rel=Path(item['path']).relative_to(out/'provided-parent-workspace');assert h((p/'inputs/parent'/rel).read_bytes())==item['sha256']
 if c['argv'][0]=='cargo' and '--version' not in c['argv']:
  assert '--manifest-path'in c['argv'];mf=Path(c['argv'][c['argv'].index('--manifest-path')+1]);assert mf.is_absolute()and mf.parent==Path(c['cwd'])
# Literal top pitches, legal PC-family membership and actual exact edge cache arithmetic.
text=(out/'C-output.txt').read_text();paths=[]
for line in text.splitlines():
 m=re.match(r'default rank (\d+): chords=(.*); edges=(.*); total=(\d+); trajectory=(\w+)',line)
 if not m:continue
 chords=ast.literal_eval(m[2]);edges=ast.literal_eval(m[3]);total=int(m[4]);assert [x[-1]for x in chords]==[60,64,67]
 for chord in chords:
  assert all(0<=x<=127 for x in chord)and all(a<b for a,b in zip(chord,chord[1:]));pcs=[x%12 for x in chord];assert len(set(pcs))==4
  assert any(all(6<=(b-a)%12<=8 for a,b in zip(p,p[1:]))for p in itertools.permutations(pcs))
 actual=[sum(abs(a-b)for a,b in zip(x,y))for x,y in zip(chords,chords[1:])];assert actual==edges and sum(edges)==total;paths.append((chords,edges,total))
assert len(paths)==10 and [x[2]for x in paths]==[10]*8+[11]*2
assert h((out/'orbit-a7.mid').read_bytes())=='5a21c82640c8d45a7959c5af5c2fbe64901ca31fb98acb6c712481cc12ecd461'
assert (out/'existing-destination.mid').read_bytes()==b'preserve-this-existing-destination\n'
data=json.loads((out/'cli-export.json').read_text());orbits=[o for c in data['clusters']for o in c['orbits']];assert len(orbits)==14 and sum(len(o['modes'])for o in orbits)==52
q=next(o for o in orbits if o['representative_pcs']==[0,2,7,9]);assert q['prime_form']==[0,2,5,7]
# Bind rendered output copies to actual successful child streams.
for name,label in [('A-output.txt','task-a-final'),('B-output.txt','task-b-retry2'),('C-output.txt','task-c-final'),('D-consumer-output.txt','d-consumer-semantic-wire')]:
 c=next(c for c in index if '-'+label+'-'in Path(c['directory']).name);assert c['exit']==0;assert (out/name).read_bytes()==(Path(c['directory'])/'stdout.txt').read_bytes()
# Final B/D source changed only through formatting since their successful run; compare body with Rustfmt trailing commas normalized, imports and exact string literals.
for current,label,relative in [(out/'notebook/src/bin/b.rs','task-b-retry2','src/bin/b.rs'),(out/'provided-parent-workspace/scratch/feature-consumer/src/main.rs','d-consumer-semantic-wire','src/main.rs')]:
 c=next(c for c in index if '-'+label+'-'in Path(c['directory']).name);prior=(Path(c['directory'])/'inputs/consumer'/relative).read_text();now=current.read_text();imports=lambda s:re.findall(r'^use [\s\S]*?;',s,re.M)
 assert collections.Counter(re.findall(r'[A-Za-z_][A-Za-z_0-9]*',''.join(imports(prior))))==collections.Counter(re.findall(r'[A-Za-z_][A-Za-z_0-9]*',''.join(imports(now))))
 body=lambda s:re.sub(r',([)}\]])',r'\1',re.sub(r'\s+','',re.sub(r'^use [\s\S]*?;','',s,flags=re.M)))
 assert body(prior)==body(now)
 strings=lambda s:re.findall(r'"(?:[^"\\]|\\.)*"',s);assert strings(prior)==strings(now)
record={'root_observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actor':'Root; artifact intake and proposed finite task assessment, not formal Slice14 acceptance','source_tree_sha256':manifest['source_tree_sha256'],'tasks_sha256':manifest['tasks_sha256'],'fresh_actor':'/root/manual_forward14_02; OpenAI gpt-6.1-sol/high; fork none','actor_freeze_utc':freeze['frozen_utc'],'freeze_sha256':h((out/'FROZEN.json').read_bytes()),'frozen_payload_files':len(freeze['files']),'frozen_payload_bytes':sum(r['bytes']for r in freeze['files']),'all_frozen_payload_bytes_and_census_exact':True,'native_invocations':28,'native_exit_counts':dict(collections.Counter(c['exit']for c in index)),'all_28_command_metadata_exit_files_match':True,'all_28_exact182_product_input_snapshots_and3_parent_copies_match':True,'all_current182_source_and_raw_inputs_and3_parent_files_unchanged':True,'actual_cargo_consumer_cwd_absolute_manifests_checked':True,'top10_physical_legal_pc_membership_cache_arithmetic_checked':True,'actual_export_json_14_orbits_52_modes_and_q777_prime_checked':True,'actual_83_byte_smf_sha256_checked':True,'failed_midi_destination_exact':True,'four_delivered_stdout_copies_equal_actual_successful_streams':True,'B_and_D_postrun_Rustfmt_only_body_imports_and_string_literals_checked':True,'proposed_scores':{'A':3,'B':3,'C':3,'D':3},'limits':['Finite one fresh context/four tasks with raw source access and natural order; no causal comparison with forward01 or universal-use claim.','Default and combined midi+serde consumer states actually run; isolated full product matrices/MSRV/native coverage/packages/remote CI/registry/publication are separate gates, not fresh claims of this actor.','Online DNS failure plus owned consumer A wrong-octave expectation/B inaccessible-helper imports/C Clippy warning were captured and corrected in owned consumer only; no demonstrated documentation defect inferred from those mistakes.','Native compiler/programs were not rerun by Root in this intake; actual child artifacts and pure-Python mathematical/hash checks are the observations.','B and D current programs received formatting after their last successful execution; Rustfmt-only body, import and exact string-literal comparison matches executed snapshots, final Clippy compiles them; no false final-byte execution label.']}
home=leaf/'artifacts/forward02';assert not home.exists();home.mkdir();shutil.copytree(out,home/'results');shutil.copy2(root/'tasks.md',home/'tasks.md');shutil.copy2(root/'input-manifest.json',home/'input-manifest.json');(home/'root-intake.json').write_text(json.dumps(record,indent=2)+'\n');shutil.copy2(__file__,home/'root-intake-method.py')
for r in freeze['files']:assert (home/'results'/r['path']).read_bytes()==(out/r['path']).read_bytes()
print(json.dumps({k:v for k,v in record.items()if k not in ('limits',)},indent=2))
