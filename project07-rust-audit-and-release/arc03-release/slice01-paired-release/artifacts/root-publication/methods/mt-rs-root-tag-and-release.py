from pathlib import Path
import subprocess,json,datetime,hashlib
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');source=base/'.worktrees/release-0.7.x';s=base/'.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release';o=s/'artifacts/root-publication'/('tag-github-release-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ'));o.mkdir();sha='b5fc62a80ecf242abe8596e52b31655f44e3589a';notes=s/'artifacts/release-notes.md';h=lambda b:hashlib.sha256(b).hexdigest()
def capture(label,argv,allowed=(0,)):
 r=subprocess.run(argv,cwd=base,capture_output=True);(o/(label+'.stdout')).write_bytes(r.stdout);(o/(label+'.stderr')).write_bytes(r.stderr);(o/(label+'.json')).write_text(json.dumps({'argv':argv,'exit':r.returncode,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'stdout_sha256':h(r.stdout),'stderr_sha256':h(r.stderr)},indent=2)+'\n')
 if r.returncode not in allowed:raise RuntimeError((label,r.returncode,r.stderr.decode(errors='replace')))
 return r
for wd in [base,source]:
 if capture('head-'+wd.name,['git','-C',str(wd),'rev-parse','HEAD']).stdout.decode().strip()!=sha:raise RuntimeError('head changed')
 if capture('status-'+wd.name,['git','-C',str(wd),'status','--porcelain']).stdout:raise RuntimeError('dirty currenttree')
if h(notes.read_bytes())!='de90299adf84de8abf6e453c1c6ca169f10633ab9d0b695d17f33a97b77bace5':raise RuntimeError('notes changed')
for name,expected in [('music-comp-mt','e32a6639c68b104f16926da1e9cbd07db4237e46021d902e7b5dfecfe8b59b66'),('music-comp-mt-cli','0664992f81a0469957ce82ecb705904b587f5c448de465b62c29e42fb21c16f3')]:
 receipt=json.loads(next((s/'artifacts/root-publication/registry-receipts').glob('*'+name+'/receipt.json')).read_text())
 if receipt['sha256']!=expected or receipt['vcs']['git']['sha1']!=sha:raise RuntimeError('registry identity differs')
if not json.loads((s/'artifacts/root-publication/installed-cli-reconciliation.json').read_text())['unchanged_complete_G01_real_install_and_allfivecommands_passed']:raise RuntimeError('installation notverified')
refs=capture('remote-main-release-before',['git','ls-remote','github','refs/heads/main','refs/heads/release/0.7.x']).stdout.decode()
if len(refs.splitlines())!=2 or not all(x.split()[0]==sha for x in refs.splitlines()):raise RuntimeError('remote source differs')
if capture('remote-tag-before',['git','ls-remote','github','refs/tags/0.7.0','refs/tags/0.7.0^{}']).stdout:raise RuntimeError('remote tag exists:inspect')
r=capture('local-tag-before',['git','show-ref','--verify','refs/tags/0.7.0'],allowed=(1,128))
r=capture('github-release-before',['gh','release','view','0.7.0','--repo','music-comp/mt-rs','--json','url,tagName,body'],allowed=(1,))
if 'release not found' not in r.stderr.decode().lower():raise RuntimeError('release lookup not confirmedabsent')
stashes=capture('protected-stashes',['git','stash','list','--format=%H %gs']).stdout.decode()
for value in ['998655d8648ea1f3aef7cd5297c7a801eae006ed','41fa04d5046087e9e26ad4c24213d8c42eddc664']:
 if value not in stashes:raise RuntimeError('protected stash missing')
capture('annotate-tag',['git','tag','-a','0.7.0',sha,'-m','Release 0.7.0'])
capture('push-named-tag',['git','push','github','refs/tags/0.7.0:refs/tags/0.7.0'])
remote=capture('remote-tag-after',['git','ls-remote','github','refs/tags/0.7.0','refs/tags/0.7.0^{}']).stdout.decode()
if not any(x.split()==[sha,'refs/tags/0.7.0^{}']for x in remote.splitlines()):raise RuntimeError('remote peeled tag differs')
capture('create-github-release',['gh','release','create','0.7.0','--repo','music-comp/mt-rs','--verify-tag','--target',sha,'--title','0.7.0','--latest','--notes-file',str(notes)])
r=capture('github-release-readback',['gh','release','view','0.7.0','--repo','music-comp/mt-rs','--json','url,tagName,targetCommitish,isDraft,isPrerelease,body,publishedAt']);j=json.loads(r.stdout)
if j['tagName']!='0.7.0' or j['isDraft'] or j['isPrerelease'] or j['body']!=notes.read_text():raise RuntimeError('actual release differs')
result={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_main_release_commit':sha,'annotated_bare_tag':'0.7.0','remote_tag_readback':remote,'github_release_url':j['url'],'github_target_commitish':j['targetCommitish'],'actual_published_at':j['publishedAt'],'actual_body_sha256':h(j['body'].encode()),'exact_reviewed_body':True,'actual_both_registry_artifacts_and_installedCLI_verified_beforetag':True,'protected_stashes_present':True,'automatic_effects':'Exact unchanged workflow onlymain/releasebranchpushCI, no automatedpublication job; tag/GHrelease not source changes.'};(o/'release-receipt.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2))
