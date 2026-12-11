from pathlib import Path
import json,hashlib,subprocess,os,tomllib,tarfile,io,collections
H=Path(__file__).resolve().parent;A=H.parent.parent;R=A/'root-publication';T=Path('/private/tmp/mt-rs-release07-cdc-published-target');S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def sha(b):return hashlib.sha256(b).hexdigest()
def git(*a,cwd=S):return subprocess.check_output(['git',*a],cwd=cwd,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
source=json.loads((H/'source-before.json').read_text());rows=[];counts=collections.Counter()
for p in sorted((H/'attempts').glob('*/command.json')):
 x=json.loads(p.read_text());assert x['exit']==x['expected_exit'] and x['source_before']==source==x['source_after'];assert x['started_utc']<x['finished_utc'];counts[x['exit']]+=1
 for stream in ['stdout','stderr']:assert sha((p.parent/stream).read_bytes())==x[stream+'_sha256']
 for inp in x['inputs']:
  b=(p.parent/'inputs'/inp['path']).read_bytes();assert len(b)==inp['bytes'] and sha(b)==inp['sha256']
 assert x['env']['CARGO_HOME']==str(T/'cargo-home') and x['env']['CARGO_TARGET_DIR']==str(T/'target');rows.append(dict(path=str(p.relative_to(H)),argv=x['argv'],cwd=x['cwd'],exit=x['exit'],expected_exit=x['expected_exit'],finished_utc=x['finished_utc']))
assert counts=={0:15,1:1,2:1},counts
client=[]
for name in ['readme','controls']:
 meta=json.loads((H/'attempts'/(name+'-metadata')/'stdout').read_text());lock=tomllib.loads((T/name/'Cargo.lock').read_text());root=meta['resolve']['root'];assert len([p for p in meta['packages'] if p['source'] is None])==1
 for p in meta['packages']:
  if p['id']==root:continue
  assert p['source']=='registry+https://github.com/rust-lang/crates.io-index',(name,p['name'],p['source'])
 m=tomllib.loads((T/name/'Cargo.toml').read_text());assert m['dependencies']['music-comp-mt']['version']=='=0.7.0' and not any(k in m for k in ['patch','replace'])
 lib=next(p for p in lock['package'] if p['name']=='music-comp-mt');assert lib['checksum']=='e32a6639c68b104f16926da1e9cbd07db4237e46021d902e7b5dfecfe8b59b66'
 client.append(dict(name=name,manifest=m,lock=lock,metadata=meta))
# Both independently downloaded caches and every unpacked package member have official accepted bytes.
cached=[]
for pkg in ['music-comp-mt','music-comp-mt-cli']:
 expected=(H/'remote'/(pkg+'-archive.body')).read_bytes();archive=next((T/'cargo-home/registry/cache').glob('*/'+pkg+'-0.7.0.crate'));assert archive.read_bytes()==expected
 root=next((T/'cargo-home/registry/src').glob('*/'+pkg+'-0.7.0'));entries=[]
 with tarfile.open(fileobj=io.BytesIO(expected))as tf:
  for m in tf.getmembers():
   rel=Path(*Path(m.name).parts[1:]);b=tf.extractfile(m).read();assert (root/rel).read_bytes()==b;entries.append(dict(path=str(rel),bytes=len(b),sha256=sha(b)))
 cached.append(dict(package=pkg,archive_sha256=sha(expected),cache=str(archive),all_members_equal=entries))
# Whole JSON and whole geodesic payload comparisons; no field subset stands in for complete consumption.
installed=json.loads((R/'installed-cli-reconciliation.json').read_text());
for own,key in [('export','installed-export'),('geodesic','installed-geodesic'),('cb-chord','installed-cb-chord')]:
 actual=(H/'attempts'/own/'stdout').read_bytes();root=Path(installed['other_whole_output_comparisons'][key]['actual_stdout']).read_bytes();assert actual==root,(own,'complete output mismatch')
export=json.loads((H/'attempts/export/stdout').read_text());orbits=[o for c in export['clusters'] for o in c['orbits']];assert len(orbits)==14 and export['meta']['total_modes']==52
q=next(o for o in orbits if o['quintal_label']=='Q777');assert q['prime_form']==[0,2,5,7] and q['representative_pcs']==[0,2,7,9]
geo=json.loads((H/'attempts/geodesic/stdout').read_text());assert len(geo['per_chord'])==227 and geo['reachable_chords']==227
assert (H/'attempts/version/stdout').read_text()=='mt 0.7.0\n'
for n in ['invalid-orbit','invalid-clap']:assert not (H/'attempts'/n/'stdout').read_bytes() and (H/'attempts'/n/'stderr').read_bytes()
g01=(T/'operations/g01.sh').read_bytes();assert sha(g01)=='ad625b7027a744d9f1a71af9e482ff12087de537bd630daeb2e4aa5c657cfdd2';text=(H/'attempts/whole-g01/stderr').read_text();assert 'Installed package `music-comp-mt-cli v0.7.0`' in text and 'Ignored package' not in text
install=json.loads((T/'installed/.crates2.json').read_text());assert 'music-comp-mt-cli 0.7.0 (registry+https://github.com/rust-lang/crates.io-index)' in install['installs']
audit=(H/'attempts/fresh-client-audit/stderr').read_text();assert '23 crate dependencies' in audit and 'Loaded 1640' in audit and not (H/'attempts/fresh-client-audit/stdout').read_bytes()
db=git('-C',str(T/'cargo-home/advisory-db'),'rev-parse','HEAD').decode().strip();assert db=='b6bd079d7ce4e1ea314929f0f34728f9a4bef488'
# Retain Root's genuine four feature states and exact1.91 at their original actual inputs, not as my fresh four-state/MSRV runs.
feature=[]
for label,expected in [('default','midi=false serde=false'),('midi','midi=true serde=false'),('serde','midi=false serde=true'),('both','midi=true serde=true'),('msrv','midi=true serde=true')]:
 d=next(R.glob('*registry-core-'+label));assert expected in (d/'stdout').read_text();c=json.loads((d/'command.json').read_text());assert c['exit']==0;feature.append(dict(state=label,command=str(d/'command.json'),argv=c['argv'],actual_stdout=(d/'stdout').read_text()))
# Source/Main/source-proof/current CI unchanged; stashed WIP and ignored lock still exactly preserved.
assert not git('status','--porcelain=v1','--untracked-files=all');main=Path('/Users/oubiwann/lab/music-comp/mt-rs');assert not git('status','--porcelain=v1','--untracked-files=all',cwd=main)
for r in source:assert (S/r['path']).read_bytes()==(main/r['path']).read_bytes() and sha((S/r['path']).read_bytes())==r['sha256']
bp=Path('/tmp/mt-rs-main-final-preservation-20261211T005959Z');pres=json.loads((bp/'preservation.json').read_text());st='998655d8648ea1f3aef7cd5297c7a801eae006ed'
for b in pres['backups']:
 raw=Path(b['backup']).read_bytes();assert len(raw)==b['bytes'] and sha(raw)==b['sha256']
 if b['path']!='Cargo.lock':assert git('show',st+':'+b['path'])==raw
assert sha((bp/'Cargo.lock.moved-from-main').read_bytes())=='34d575ac0fc494c0feafe387c42843662f9aab72670e102d1d866274bb5f49d3'
for stash in [st,'41fa04d5046087e9e26ad4c24213d8c42eddc664']:assert git('cat-file','-t',stash).decode().strip()=='commit'
ci=json.loads((H.parent/'ci.json').read_text());cp=A/'main-ci-b5fc';receipt=json.loads((cp/'reconciliation-verified.json').read_text())
for job in receipt['all6actual_jobs']:assert sha((cp/job['log']).read_bytes())==job['log_sha256']
(H/'result.json').write_text(json.dumps(dict(actual_native_command_count=len(rows),status_counts=dict(counts),commands=rows,registry_clients=client,cache_members=cached,whole14orbit52mode_and227geo_equal_Root_A10=True,q777_prime=q['prime_form'],q777_representative=q['representative_pcs'],installed_metadata=install,installed_binary_sha256=sha((T/'installed/bin/mt').read_bytes()),G01_exact_sha256=sha(g01),fresh_23package_client_audit_db=db,retained_Root_four_states_and_MSRV=feature,retained_prepub_MainCI_all6_logs_exact=True,Main_Source182_clean_equal=True,stashes_and_backup_exact=True),indent=2)+'\n')
print('Final independent registry/cache/all167members/17nativegroups/full14orbits52modes227geo/fresh23packageaudit/complete G01/Main182 preservation PASS')
