from pathlib import Path
import urllib.request,json,hashlib,tarfile,io,datetime
from native import HERE,SOURCE,sha
out=HERE/'remote-online';out.mkdir(exist_ok=False)
base='https://api.github.com/repos/music-comp/mt-rs'
urls={
'lib-metadata':'https://crates.io/api/v1/crates/music-comp-mt/0.7.0',
'lib-archive':'https://static.crates.io/crates/music-comp-mt/music-comp-mt-0.7.0.crate',
'cli-metadata':'https://crates.io/api/v1/crates/music-comp-mt-cli/0.7.0',
'cli-archive':'https://static.crates.io/crates/music-comp-mt-cli/music-comp-mt-cli-0.7.0.crate',
'release':base+'/releases/tags/0.7.0','latest':base+'/releases/latest',
'main-ref':base+'/git/ref/heads/main','release-ref':base+'/git/ref/heads/release/0.7.x','tag-ref':base+'/git/ref/tags/0.7.0',
'annotated-tag':base+'/git/tags/f41ede79269dfa377fd8fcfc9035388704ddd1c0'}
for name,path in [('readme','README.md'),('router','docs/skills/library/SKILL.md'),('orientation','docs/skills/library/guides/01-orientation.md'),('representations','docs/skills/library/guides/02-representations.md'),('stacks','docs/skills/library/guides/05-oth-sets-and-stacks.md'),('maintenance','docs/skills/library/guides/12-maintenance-and-release.md')]:urls['doc-'+name]='https://raw.githubusercontent.com/music-comp/mt-rs/b5fc62a80ecf242abe8596e52b31655f44e3589a/'+path
records=[]
for name,url in urls.items():
 req=urllib.request.Request(url,headers={'User-Agent':'mt-rs-independent-higher-review/0.7','Accept':'application/vnd.github+json' if 'api.github' in url else '*/*'})
 with urllib.request.urlopen(req,timeout=45) as response:
  b=response.read();rec={'name':name,'requested_url':url,'final_url':response.url,'status':response.status,'headers':dict(response.headers),'bytes':len(b),'sha256':sha(b),'received':datetime.datetime.now(datetime.timezone.utc).isoformat()}
 (out/name).write_bytes(b);records.append(rec);(out/'requests.json').write_text(json.dumps(records,indent=2)+'\n');print(name,rec['status'],len(b),flush=True)
sha_source='b5fc62a80ecf242abe8596e52b31655f44e3589a'
for name in ['main-ref','release-ref']:assert json.loads((out/name).read_bytes())['object']['sha']==sha_source
assert json.loads((out/'tag-ref').read_bytes())['object']['sha']=='f41ede79269dfa377fd8fcfc9035388704ddd1c0'
assert json.loads((out/'annotated-tag').read_bytes())['object']['sha']==sha_source
release=json.loads((out/'release').read_bytes());assert release==json.loads((out/'latest').read_bytes())
assert release['target_commitish']==sha_source and release['draft']==False and release['prerelease']==False
assert sha(release['body'].encode())=='de90299adf84de8abf6e453c1c6ca169f10633ab9d0b695d17f33a97b77bace5'
packages=[]
for kind,name,digest,path in [('lib','music-comp-mt','e32a6639c68b104f16926da1e9cbd07db4237e46021d902e7b5dfecfe8b59b66','crates/mt'),('cli','music-comp-mt-cli','0664992f81a0469957ce82ecb705904b587f5c448de465b62c29e42fb21c16f3','crates/mt-cli')]:
 b=(out/(kind+'-archive')).read_bytes();meta=json.loads((out/(kind+'-metadata')).read_bytes())['version'];assert meta['num']=='0.7.0' and not meta['yanked'] and meta['checksum']==digest==sha(b)
 members=[]
 with tarfile.open(fileobj=io.BytesIO(b),mode='r:gz') as t:
  for m in t.getmembers():
   assert m.isfile();rel='/'.join(m.name.split('/')[1:]);body=t.extractfile(m).read();entry={'path':rel,'bytes':len(body),'sha256':sha(body)}
   source=SOURCE/path/rel
   if rel=='Cargo.toml.orig':source=SOURCE/path/'Cargo.toml'
   if source.is_file() and rel not in ['Cargo.toml','Cargo.lock']:assert source.read_bytes()==body;entry['source_equal']=str(source.relative_to(SOURCE))
   if rel=='README.md':assert body==(SOURCE/'README.md').read_bytes();entry['source_equal']='README.md'
   if rel=='.cargo_vcs_info.json':
    vcs=json.loads(body);assert vcs['git']['sha1']==sha_source and not vcs['git'].get('dirty',False) and vcs['path_in_vcs']==path;entry['vcs']=vcs
   members.append(entry)
 assert len(members)==(158 if kind=='lib' else 9)
 packages.append({'package':name,'sha256':digest,'bytes':len(b),'members':members})
for name,path in [('readme','README.md'),('router','docs/skills/library/SKILL.md'),('orientation','docs/skills/library/guides/01-orientation.md'),('representations','docs/skills/library/guides/02-representations.md'),('stacks','docs/skills/library/guides/05-oth-sets-and-stacks.md'),('maintenance','docs/skills/library/guides/12-maintenance-and-release.md')]:assert (out/('doc-'+name)).read_bytes()==(SOURCE/path).read_bytes()
(out/'reconciliation.json').write_text(json.dumps({'all_requests':len(records),'release_url':release['html_url'],'published_at':release['published_at'],'body_sha256':sha(release['body'].encode()),'packages':packages,'six_public_documents_equal':True},indent=2)+'\n')
