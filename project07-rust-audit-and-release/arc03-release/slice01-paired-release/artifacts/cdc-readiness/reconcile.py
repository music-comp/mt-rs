from pathlib import Path
import json,subprocess,os,hashlib,tomllib
H=Path(__file__).resolve().parent;A=H.parent;P=A.parent.parent.parent;S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a';ROOT=P/'arc02-remediation/artifacts/root-final-composition'
def sha(b):return hashlib.sha256(b).hexdigest()
def git(*a):return subprocess.check_output(['git',*a],cwd=S,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
s=json.loads((H/'source-before.json').read_text());pin=json.loads((ROOT/'accepted-source-pin.json').read_text());assert pin['source_files']==s
trace=json.loads((ROOT/'complete-final-owner-trace.json').read_text());names=git('diff','--name-status',trace['baseline_source'],SHA);assert names==(ROOT/'complete-final-name-status.txt').read_bytes();actual=git('diff',trace['baseline_source'],SHA);assert sha(actual)==trace['full_diff_sha256']
changed={v.split('\t')[-1] for v in names.decode().splitlines()};assert len(changed)==136 and changed==trace['owners'].keys()
for p in changed:
 if p=='odm.toml':continue
 assert git('show',f'{SHA}:{p}')==git('show',f'{trace["owners"][p][-1]["source_commit"]}:{p}'),p
children=json.loads((ROOT/'all15-child-dispositions.json').read_text());assert len(children)==15 and sum(c['rows'] for c in children)==134
for c in children:
 cp=P/'arc02-remediation'/c['slice'];assert c['all_done']
 for name,key in [('ledger.md','ledger_sha256'),('cdc-verification.md','verification_sha256'),('cdc-retrospective.md','retrospective_sha256')]:assert sha((cp/name).read_bytes())==c[key],str(cp/name)
notes=A/'release-notes.md';assert sha(notes.read_bytes())=='de90299adf84de8abf6e453c1c6ca169f10633ab9d0b695d17f33a97b77bace5'
notes_text=notes.read_text();assert 'FINAL_PAIRED' not in notes_text and 'widening before subtraction' in notes_text and 'Absolute MIDI inputs retain' in notes_text
# Derive concrete current dependency reachability from actual resolved metadata, respecting edge kind.
g=json.loads((H/'graph.json').read_text());nodes={n['id']:n for n in g['resolved_graph']['nodes']};packages={p['id']:p for p in g['metadata_packages']}
def reachable(root,dev):
 seen=set();todo=[root]
 while todo:
  p=todo.pop()
  if p in seen:continue
  seen.add(p)
  for dep in nodes[p]['deps']:
   if (dev and p==root) or any(k['kind']!='dev' for k in dep['dep_kinds']):todo.append(dep['pkg'])
 return sorted(packages[p]['name']+'@'+packages[p]['version'] for p in seen)
reach={}
for root in g['workspace_members']:reach[packages[root]['name']]={k:reachable(root,k=='including_development') for k in ['normal_and_build','including_development']}
# All current-package advisory records were read semantically. These are the explicit patched comparators for their actual ranges.
vs={p['name']:p['version'] for p in g['lock']['package']};ad=json.loads((H/'relevant-advisories.json').read_text());ar=[]
for r in ad['current_package_records']:
 a=r['data']['advisory'];v=vs[a['package']];threshold={'RUSTSEC-2021-0093':'0.8.1'}.get(a['id'],r['data']['versions']['patched'][0].removeprefix('>= '));assert tuple(map(int,v.split('.')))>=tuple(map(int,threshold.split('.')))
 ar.append(dict(id=a['id'],package=a['package'],locked_version=v,patched_lower_bound=threshold,ranges=r['data']['versions'],path=r['path']))
DB=Path('/Users/oubiwann/.cargo/advisory-db');head=subprocess.check_output(['git','-C',str(DB),'rev-parse','HEAD']).decode().strip();assert head=='b6bd079d7ce4e1ea314929f0f34728f9a4bef488'
audit=H/'attempts/retry02-fresh-audit';rec=json.loads((audit/'command.json').read_text());stream=(audit/'stderr').read_text();assert rec['exit']==0 and 'Loaded 1640 security advisories' in stream and '46 crate dependencies' in stream;assert (audit/'stdout').read_bytes()==b''
# Fresh Main filesystem comparison supports the existing Root-owned integration receipt; no Main Git/index mutation.
main=Path('/Users/oubiwann/lab/music-comp/mt-rs');assert all((main/r['path']).read_bytes()==(S/r['path']).read_bytes() for r in s)
(H/'reconciliation.json').write_text(json.dumps(dict(current_source_paths=len(s),accepted_A10_source_map_equal=True,current_main_files_equal=len(s),changed_paths=sorted(changed),reviewed_delta_sha256=sha(actual),all15_child_boundaries_unchanged=children,notes_sha256=sha(notes.read_bytes()),reachability=reach,current_package_advisories=ar,audit_database=head,fresh_audit_exit=rec['exit']),indent=2)+'\n')
print('A10/source/136-owner delta/15child134rows/notes/Main182/current46graph/eight relevant advisory patched records reconcile')
