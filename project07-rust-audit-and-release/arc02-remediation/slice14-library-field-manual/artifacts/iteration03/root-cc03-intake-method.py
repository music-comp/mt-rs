from pathlib import Path
import ast,datetime,hashlib,json,collections,re
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');src=base/'.worktrees/release-0.7.x';leaf=base/'.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice14-library-field-manual';art=leaf/'artifacts';cc=art/'iteration03/cc-execution'
h=lambda b:hashlib.sha256(b).hexdigest()
old=json.loads((art/'root-candidate-iteration-2.json').read_text());new=json.loads((art/'root-candidate-iteration-3.json').read_text())
om={v['path']:v for v in old['source_files']};nm={v['path']:v for v in new['source_files']};assert om.keys()==nm.keys() and len(nm)==182
changed=[n for n in sorted(nm) if nm[n]!=om[n]]
assert changed==['README.md','docs/skills/library/guides/03-core-and-parsing.md','docs/skills/library/guides/12-maintenance-and-release.md']
for n,r in nm.items():assert h((src/n).read_bytes())==r['sha256']
closing=(leaf/'closing-report.md').read_bytes();assert len(closing)==23551 and h(closing[:16531])=='f0fcbf9839f99c03ac27398ed8a0457b02e7d12b401768a57e0be4a397a89b63'
attempts=[]
for pattern in ('readme-programs-attempts/*/exit.json','readme-privacy-attempts/*/exit.json','g12-procedure/attempts/*/exit.json'):
 for f in sorted(cc.glob(pattern)):
  d=json.loads(f.read_text());c=json.loads((f.parent/'command.json').read_text())
  for s in ('stdout','stderr'):
   b=(f.parent/s).read_bytes() if (f.parent/s).exists() else (f.parent/(s+'.txt')).read_bytes()
   assert h(b)==d[s+'_sha256']
   if s+'_bytes' in d:assert len(b)==d[s+'_bytes']
  status=d.get('observed_exit',d.get('exit'));assert isinstance(status,int)
  assert c['environment']['RUSTUP_TOOLCHAIN']=='1.100.1'
  attempts.append({'path':str(f.parent.relative_to(leaf)),'native_exit':status,'expected_exit':d.get('expected_exit'),'expected_diagnostic_present':d.get('expected_diagnostic_present')})
orig=(cc/'g12-procedure/procedure-fence-original.sh').read_text();exe=(cc/'g12-procedure/procedure-executed.sh').read_text();assert orig.rstrip() in (src/'docs/skills/library/guides/12-maintenance-and-release.md').read_text()
changes=[(a,b)for a,b in zip(orig.splitlines(),exe.splitlines())if a!=b];assert len(orig.splitlines())==len(exe.splitlines()) and len(changes)==2 and changes[0][0].startswith('source_root=') and changes[1][0].startswith('consumer=')
node=ast.parse((cc/'run-g12-consumer-controls.py').read_text());literal=next(n.value for n in ast.walk(node) if isinstance(n,ast.Constant)and isinstance(n.value,str)and 'intentional negative fixture'in n.value and 'fn main()'in n.value)
neg=next((cc/'g12-procedure/attempts').glob('*-intentional-E0308'));meta=json.loads((neg/'command.json').read_text());main=next(v for k,v in meta['inputs'].items()if k.endswith('/src/main.rs'));assert len(literal.encode())==main['bytes'] and h(literal.encode())==main['sha256']
meta=json.loads(next((cc/'g12-procedure/attempts').glob('*-dependency-midi-with-consumer-no-defaults/stdout')).read_text());pkg=next(p for p in meta['packages']if p['name']=='music-comp-mt');features=next(n['features']for n in meta['resolve']['nodes']if n['id']==pkg['id']);assert features==['midi']
record={'observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actor':'Root; intake and proposed applicability, not independent acceptance','source_head':new['baseline_commit'],'current_source_tree_sha256':new['source_tree_sha256'],'all_182_current_hashes_match_stopped_pin':True,'changed_from_old_unaccepted_182_tree':changed,'other_179_exact':True,'canonical_author_close_old_16531_byte_prefix_exact':True,'raw_attempt_count':len(attempts),'raw_attempts':attempts,'complete_shipped_g12_procedure_only_two_path_substitutions':changes,'negative_g12_literal_recoverable_from_retained_helper':{'bytes':main['bytes'],'sha256':main['sha256']},'actual_dependency_feature_node_with_consumer_no_defaults':features,'qualifications':[
'Old author canonical close/execution still conflate G10 static D-major C-sharp/key-default plus 128/Octave256-precedence concern with distinct S05/refinement01 FiberClass three-doc-line amendment. The G10 fixture was not a reproduced failure; it remained unchanged and passed. FiberClass amendment was a separate documentation duty. Preserve author attribution and old text; independent current review must state the actual distinction.',
'G12 control helper snapshots MAIN under source-Cargo.lock and then overwrites it with actual Source Cargo.lock. Per-attempt main byte/hash metadata survives; exact 63-byte negative is recoverable from retained literal and matches metadata; positive406-byte program is in executed complete script. This is not a preserved original per-attempt main snapshot. All raw streams/statuses exist. Fresh independent reproduction may provide stronger evidence.',
'Initial README privacy08 failed101 with expected-item/found-let before intended E0616. It is preserved; corrected separately recorded attempts08 and09 fail101/E0616. Recorder success and native exit are distinguished.',
'Final three-file diff label accepted13 is misleading: its preimage is prior unaccepted Slice14 stopped182 tree96e271ba, not169-file accepted13 commitf337. Actual179 protected input hashes match that preimage; current composite31/151 bound separately.',
'Root earlier raw checker KeyErrors were verifier schema assumptions (exit versus observed_exit and setup lacking byte fields), not native/product failures; corrected checker covers both schemas. Previous oversized/lost output was not relied upon.',
'G12 first-attempt capture is taught in prose following complete shell procedure. Reviewer must judge actual contract adequacy; no Root acceptance follows native success alone.'
]}
out=art/'iteration03/root-cc03-intake.json';assert not out.exists();out.write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({'file':str(out),'bytes':out.stat().st_size,'sha256':h(out.read_bytes()),'attempts':len(attempts),'all_current182_exact':True},indent=2))
