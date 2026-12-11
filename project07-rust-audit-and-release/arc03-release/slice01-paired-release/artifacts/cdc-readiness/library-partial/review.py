from pathlib import Path
import hashlib,json,io,tarfile,tomllib,urllib.request,urllib.error,datetime
H=Path(__file__).resolve().parent;A=H.parent.parent;R=A/'root-publication';SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a';EXPECTED='e32a6639c68b104f16926da1e9cbd07db4237e46021d902e7b5dfecfe8b59b66'
def sha(b):return hashlib.sha256(b).hexdigest()
def dump(n,x):(H/n).write_text(json.dumps(x,indent=2)+'\n')
# Read only frozen accepted artifacts, never Source or Root's Cargo target.
f=json.loads((H.parent/'FROZEN.json').read_text());v=A.parent/'cdc-verification.md';prefix=v.read_bytes();assert len(prefix)==f['canonical_verification']['bytes'] and sha(prefix)==f['canonical_verification']['sha256']
(H/'prepublication-verdict-prefix.md').write_bytes(prefix)
archive=A/'root-readback/candidate-archives/stable/music-comp-mt-0.7.0.crate';accepted=archive.read_bytes();assert sha(accepted)==EXPECTED
records=[]
for folder in sorted(R.glob('*library*')):
 if not folder.is_dir() or not (folder/'command.json').exists():continue
 x=json.loads((folder/'command.json').read_text());assert x['exit']==0 and x['source_before']==x['source_after']=={'commit':SHA,'files':182,'lock_sha256':'72df4a8d719c5b7018e27cbdce226dd1dcf0a9acf84569e45090222f8c887f23','index_status':'clean'}
 assert x['argv'][:7]==['cargo','+1.100.1','publish','-p','music-comp-mt','--registry','crates-io']
 for stream in ['stdout','stderr']:
  b=(folder/stream).read_bytes();assert len(b)==x[stream]['bytes'] and sha(b)==x[stream]['sha256']
 log=(folder/'stderr').read_text();assert 'Verifying music-comp-mt v0.7.0' in log and 'Packaged 158 files' in log
 if '--dry-run' in x['argv']:assert 'aborting upload due to dry run' in log
 else:assert 'Published music-comp-mt v0.7.0 at registry `crates-io`' in log
 records.append(dict(path=str(folder.relative_to(A)),argv=x['argv'],exit=x['exit'],started_utc=x['started_utc'],finished_utc=x['finished_utc'],guards=x['source_before']))
assert len(records)==2
receipt=R/'registry-receipts/20261211T021129.809932Z-music-comp-mt';rootmeta=json.loads((receipt/'version.body').read_text())['version'];raw=(receipt/'archive.body').read_bytes();assert raw==accepted and len(raw)==283378
for label in ['version','archive']:
 b=(receipt/(label+'.body')).read_bytes();r=json.loads((receipt/(label+'.json')).read_text());assert r['http_status']==200 and len(b)==r['bytes'] and sha(b)==r['sha256']
assert rootmeta['checksum']==EXPECTED and rootmeta['num']=='0.7.0' and rootmeta['crate']=='music-comp-mt' and rootmeta['yanked'] is False
incident=json.loads((R/'library-sequencing-incident/incident.json').read_text());assert 'did not run' in incident['Root_attributed_error'] and incident['actual_publish_exit']==0
remote=[]
for label,url in [('version','https://crates.io/api/v1/crates/music-comp-mt/0.7.0'),('archive','https://static.crates.io/crates/music-comp-mt/music-comp-mt-0.7.0.crate')]:
 req=urllib.request.Request(url,headers={'User-Agent':'music-comp-mt-independent-release-verification (https://github.com/music-comp/mt-rs)'})
 try:
  with urllib.request.urlopen(req,timeout=45) as r:b=r.read();status=r.status;final=r.url
 except urllib.error.HTTPError as e:b=e.read();status=e.code;final=e.url
 row=dict(label=label,requested_url=url,final_url=final,status=status,bytes=len(b),sha256=sha(b),utc=datetime.datetime.now(datetime.timezone.utc).isoformat());(H/(label+'.body')).write_bytes(b);dump(label+'.json',row);remote.append(row);assert status==200
version=json.loads((H/'version.body').read_text())['version'];download=(H/'archive.body').read_bytes();assert version['num']=='0.7.0' and version['crate']=='music-comp-mt' and version['checksum']==EXPECTED and version['yanked'] is False and download==accepted
with tarfile.open(fileobj=io.BytesIO(download),mode='r:gz') as tf:
 members=tf.getmembers();assert len(members)==158 and len({m.name for m in members})==158 and all(m.isfile() and not Path(m.name).is_absolute() and '..' not in Path(m.name).parts for m in members)
 bodies={str(Path(*Path(m.name).parts[1:])):tf.extractfile(m).read() for m in members}
 vcs=json.loads(bodies['.cargo_vcs_info.json']);assert vcs=={'git':{'sha1':SHA},'path_in_vcs':'crates/mt'}
 norm=tomllib.loads(bodies['Cargo.toml'].decode());assert norm['package']['version']=='0.7.0' and norm['package']['rust-version']=='1.91.0' and norm['features']=={'default':[],'midi':[],'serde':['dep:serde']}
 accepted_inventory=next(r for r in json.loads((H.parent/'archives.json').read_text()) if r['label']=='stable' and r['package']=='music-comp-mt');assert all(sha(bodies[str(Path(*Path(r['member']).parts[1:]))])==r['sha256'] for r in accepted_inventory['members'])
dump('review.json',dict(verdict='Actual public library identity ACCEPTED; no product/publication-artifact blocker. Missed pre-upload guard remains a real recorded Root procedural deviation, never retroactively performed.',partial_phase=True,prepublication_verdict_prefix_sha256=sha(prefix),root_commands=records,independent_remote=remote,checksum=EXPECTED,all158_received_members_match_accepted=True,vcs=vcs,registry_version=version,incident=incident,pending=['library registry-only consumers/full README','matching CLI dry-run/fail-closed before-upload checks/real publication/install/G01','tag/GitHub release/complete received-identity composition','all9 final independent acceptance/mandatory closing retrospective/higher gates/OperatorP07'],custody='Root retains exclusive Source/native/Cargo targets; reviewer used artifacts and official HTTP only'))
print('Independent actual official library metadata/download PASS;283378B/e32a6639/fullb5fc/all158members equal acceptedstable. Pre-upload checks were missed; actual outcome identity agrees. Remaining consumers/CLI/tag/finalduties PENDING.')
