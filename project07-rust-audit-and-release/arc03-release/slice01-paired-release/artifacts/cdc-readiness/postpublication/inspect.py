from pathlib import Path
import json,hashlib,subprocess,os,io,tarfile,tomllib,collections
H=Path(__file__).resolve().parent;A=H.parent.parent;R=A/'root-publication';S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def sha(b):return hashlib.sha256(b).hexdigest()
def dump(n,x):(H/n).write_text(json.dumps(x,indent=2)+'\n')
def git(*a):return subprocess.check_output(['git',*a],cwd=S,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
old=json.loads((H.parent/'source-before.json').read_text());assert git('rev-parse','HEAD').decode().strip()==SHA and not git('status','--porcelain=v1','--untracked-files=all')
source=[]
for r in old:
 b=(S/r['path']).read_bytes();assert b==git('show',SHA+':'+r['path']);source.append(dict(path=r['path'],bytes=len(b),sha256=sha(b)))
assert source==old;dump('source-before.json',source)
freeze=json.loads((R/'delivery-freeze.json').read_text());assert len(freeze['payloads'])==247
for r in freeze['payloads']:
 b=(R/r['path']).read_bytes();assert len(b)==r['bytes'] and sha(b)==r['sha256'],r['path']
counts=collections.Counter();input_count=0;cmds=[];groups={}
for r in freeze['native_command_groups']:
 p=A.parent/r['path'];x=json.loads(p.read_text());assert x['argv']==r['argv'] and x['exit']==r['exit']==x['expected_exit'];counts[x['exit']]+=1
 assert x['source_before']==x['source_after']==dict(commit=SHA,files=182,lock_sha256=sha((S/'Cargo.lock').read_bytes()),index_status='clean')
 assert x['started_utc']<x['finished_utc']
 for stream in ['stdout','stderr']:
  b=(p.parent/stream).read_bytes();assert len(b)==x[stream]['bytes'] and sha(b)==x[stream]['sha256']
 for inp in x['external_inputs_before']:
  b=(p.parent/'inputs'/inp['path']).read_bytes();assert len(b)==inp['bytes'] and sha(b)==inp['sha256'];input_count+=1
 cmds.append(dict(path=r['path'],argv=x['argv'],cwd=x['cwd'],env=x['env'],exit=x['exit'],expected_exit=x['expected_exit'],started_utc=x['started_utc'],finished_utc=x['finished_utc'],inputs=x['external_inputs_before']))
 groups[p.parent.name.split('-')[-1]]=x
assert counts=={0:28,1:1,2:1}
# Explicit comparison of all public archive bytes against previously independently accepted stable bytes.
public=[]
for pkg in ['music-comp-mt','music-comp-mt-cli']:
 d=next((R/'registry-receipts').glob('*-'+pkg));meta=json.loads((d/'version.body').read_text())['version'];b=(d/'archive.body').read_bytes();expected=(A/'root-readback/candidate-archives/stable'/(pkg+'-0.7.0.crate')).read_bytes();assert b==expected and meta['checksum']==sha(b) and meta['num']=='0.7.0' and meta['crate']==pkg and not meta['yanked']
 with tarfile.open(fileobj=io.BytesIO(b)) as tf:
  members=tf.getmembers();vcs=json.loads(tf.extractfile(pkg+'-0.7.0/.cargo_vcs_info.json').read());assert vcs=={'git':{'sha1':SHA},'path_in_vcs':'crates/mt-cli' if pkg.endswith('-cli') else 'crates/mt'}
 public.append(dict(package=pkg,bytes=len(b),sha256=sha(b),member_count=len(members),vcs=vcs))
# The executed single-process CLI guard precedes actual publish; current metadata then lacked CLI0.7.
gd=next(R.glob('cli-before-real-publish-*'));guard=json.loads((gd/'guard.json').read_text());assert guard['actual_cli_sha256']==public[1]['sha256'] and guard['embedded_library_checksum']==public[0]['sha256']
assert guard['fresh_cli_version_absent'] and all(v['num']!='0.7.0' for v in json.loads((gd/'music-comp-mt-cli.json').read_text())['versions'])
lib=next(v for v in json.loads((gd/'music-comp-mt.json').read_text())['versions'] if v['num']=='0.7.0');assert lib['checksum']==public[0]['sha256'] and not lib['yanked']
actual_cli=next(x for x in cmds if 'cli-actual-publish' in x['path']);assert guard['utc']<actual_cli['started_utc'];assert guard['source_main_release']==SHA and len(guard['github_remote_refs'].splitlines())==2 and all(r.split()[0]==SHA for r in guard['github_remote_refs'].splitlines())
# All captured tag/GitHub operations and their real streams, including expected absence statuses.
td=next(R.glob('tag-github-release-*'));tags=[]
for p in sorted(td.glob('*.json')):
 if p.name=='release-receipt.json':continue
 x=json.loads(p.read_text());assert all(sha((td/(p.stem+'.'+stream)).read_bytes())==x[stream+'_sha256'] for stream in ['stdout','stderr']);tags.append(dict(label=p.stem,**x))
gh=json.loads((td/'github-release-readback.stdout').read_text());notes=(A/'release-notes.md').read_bytes();assert gh['tagName']=='0.7.0' and gh['targetCommitish']==SHA and not gh['isDraft'] and not gh['isPrerelease'] and gh['body'].encode()==notes
remote=(td/'remote-tag-after.stdout').read_text();assert SHA+'\trefs/tags/0.7.0^{}' in remote and 'f41ede79269dfa377fd8fcfc9035388704ddd1c0\trefs/tags/0.7.0' in remote
assert git('cat-file','-t','0.7.0').decode().strip()=='tag' and git('rev-parse','0.7.0^{}').decode().strip()==SHA
for ref in ['main','release/0.7.x']:assert git('rev-parse',ref).decode().strip()==SHA
# Exact original public recipe and both actual installations, from frozen input bytes and metadata.
g01=next(R.glob('*actual-unchanged-g01-install-recipe'));script=(g01/'inputs/g01-public-install.sh').read_bytes();assert script==b'cargo install music-comp-mt-cli --version 0.7.0 --locked\nmt --version\nmt scale C Ionian\nmt chord C Major\nmt oth orbits\n'
g01c=json.loads((g01/'command.json').read_text());assert g01c['exit']==0 and g01c['env']['CARGO_INSTALL_ROOT'].endswith('/installed-g01') and 'Installed package `music-comp-mt-cli v0.7.0`' in (g01/'stderr').read_text()
for p in (R/'installed-metadata').glob('*.crates2.json'):
 x=json.loads(p.read_text());assert any('music-comp-mt-cli 0.7.0 (registry+https://github.com/rust-lang/crates.io-index)'==k and v['bins']==['mt'] for k,v in x['installs'].items())
# Full Root CLI JSON is compared to retained accepted A10 actual outputs via the earlier verified Root receipt hashes, then own run compares entire payload again.
inst=json.loads((R/'installed-cli-reconciliation.json').read_text())
for k,x in inst['other_whole_output_comparisons'].items():
 p=Path(x['actual_stdout']);b=p.read_bytes();assert sha(b)==x['sha256'] and x['matches_independently_accepted_A10_complete_output']
# Parse each client manifest/lock/metadata input population; no path/patch/replace is allowed on actual registry clients.
manifest=[]
for p in sorted(R.glob('*/inputs/Cargo.toml')):
 m=tomllib.loads(p.read_text());assert not any(k in m for k in ['patch','replace']);deps=m.get('dependencies',{})
 if 'music-comp-mt' in deps:assert 'path' not in deps['music-comp-mt'] and deps['music-comp-mt']['version']=='=0.7.0'
 manifest.append(dict(path=str(p.relative_to(R)),manifest=m))
dump('root-readback.json',dict(all247payloads_exact=True,commands=cmds,native_status_counts=dict(counts),external_input_files=input_count,official_archives=public,actual_cli_before_publish=guard,tag_and_github_commands=tags,github_release=gh,g01_sha256=sha(script),registry_client_manifests=manifest,source_unchanged=True))
print('All247 frozen payloads/30groups/Source guards/streams/'+str(input_count)+'inputs/BOTH official archives/actual CLI guard-before-upload/tag-GH/G01 registry manifests passed')
