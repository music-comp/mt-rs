from pathlib import Path
import json,hashlib,subprocess,tarfile,tomllib,os,difflib
HOME=Path(__file__).resolve().parent; A=HOME.parent; CC=A/'cc-readiness'; S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x'); T=Path('/private/tmp/mt-rs-release07-cdc-target'); SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def sha(b):return hashlib.sha256(b).hexdigest()
def git(*args):return subprocess.check_output(['git',*args],cwd=S,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
def dump(n,x):(HOME/n).write_text(json.dumps(x,indent=2)+'\n')
assert git('rev-parse','HEAD').decode().strip()==SHA
assert not git('status','--porcelain=v1','--untracked-files=all')
paths=git('ls-files','-z').decode().strip('\0').split('\0'); assert len(paths)==182
source=[]
for p in paths:
 b=(S/p).read_bytes();assert b==git('show',f'{SHA}:{p}'),p;source.append(dict(path=p,bytes=len(b),sha256=sha(b)))
assert source==json.loads((CC/'source-before.json').read_text())['source_files'];dump('source-before.json',source)
root=json.loads((A/'root-readback/readback.json').read_text()); payloads=[]
for r in root['all_CC_payloads']:
 b=(CC/r['path']).read_bytes(); assert len(b)==r['bytes'] and sha(b)==r['sha256'],r['path'];payloads.append(r)
commands=[];guards=inputs=0
for r in root['commands']:
 p=CC/r['path']; x=json.loads(p.read_text());assert x['exit']==0 and x['argv']==r['argv'] and x['started_utc']<x['finished_utc']
 for stream in ['stdout','stderr']:
  b=(p.parent/stream).read_bytes();assert sha(b)==x[stream+'_sha256'] and len(b)==x[stream+'_bytes']
 if 'source_before' in x:
  assert x['source_before']==source==x['source_after'];guards+=1
 for inp in x.get('inputs_before',[]):
  b=(p.parent/'inputs'/inp['path']).read_bytes();assert len(b)==inp['bytes'] and sha(b)==inp['sha256']; inputs+=1
 commands.append(dict(path=str(p.relative_to(A)),argv=x['argv'],cwd=x['cwd'],env=x['env'],exit=x['exit'],source_guarded='source_before' in x))
assert len(commands)==37 and guards==17 and inputs==96
records=[]
for label in ['stable','msrv']:
 cc=json.loads((CC/f'archives-{label}.json').read_text())['packages']; hashes={}
 for pkg,cp in [('music-comp-mt','crates/mt'),('music-comp-mt-cli','crates/mt-cli')]:
  arc=A/'root-readback/candidate-archives'/label/(pkg+'-0.7.0.crate'); hashes[pkg]=sha(arc.read_bytes());assert hashes[pkg]==cc[pkg]['sha256']
  dest=T/'extracted'/label;dest.mkdir(parents=True,exist_ok=True); rows=[];contents={}
  with tarfile.open(arc) as tf:
   members=tf.getmembers();names=[m.name for m in members];assert len(names)==len(set(names))
   for m in members:
    pp=Path(m.name);assert not pp.is_absolute() and '..' not in pp.parts and pp.parts[0]==pkg+'-0.7.0' and m.isfile()
    rel=str(Path(*pp.parts[1:]));b=tf.extractfile(m).read();contents[rel]=b
    sp= cp+'/Cargo.toml' if rel=='Cargo.toml.orig' else 'README.md' if rel=='README.md' else None if rel in ['Cargo.toml','Cargo.lock','.cargo_vcs_info.json'] else cp+'/'+rel
    if sp:assert b==git('show',f'{SHA}:{sp}')==(S/sp).read_bytes(),(label,pkg,rel)
    rows.append(dict(member=m.name,bytes=len(b),sha256=sha(b),source=sp,type='file',mode=oct(m.mode)))
   required={p[len(cp)+1:] for p in paths if p.startswith(cp+'/')}; assert required<=contents.keys(); assert 'README.md' in contents
   tf.extractall(dest,filter='data')
  for m,r in zip(cc[pkg]['members'],rows):assert (m['member'],m['bytes'],m['sha256'],m['mode'])==(r['member'],r['bytes'],r['sha256'],r['mode'])
  orig=tomllib.loads(contents['Cargo.toml.orig'].decode());norm=tomllib.loads(contents['Cargo.toml'].decode());lock=tomllib.loads(contents['Cargo.lock'].decode());vcs=json.loads(contents['.cargo_vcs_info.json'])
  assert orig==tomllib.loads((S/cp/'Cargo.toml').read_text());assert norm==cc[pkg]['normalized_manifest'] and lock==cc[pkg]['generated_lock'] and vcs==cc[pkg]['vcs']
  assert vcs=={'git':{'sha1':SHA},'path_in_vcs':cp}
  assert norm['package']['version']=='0.7.0' and norm['package']['rust-version']=='1.91.0' and norm['package']['license']=='MIT' and norm['package']['readme']=='README.md'
  assert contents['LICENSE']==(S/'LICENSE').read_bytes() and contents['README.md']==(S/'README.md').read_bytes()
  if pkg.endswith('-cli'):
   dep=norm['dependencies']['music-comp-mt'];assert dep=={'version':'0.7.0','features':['serde']},dep
   lib=next(p for p in lock['package'] if p['name']=='music-comp-mt');assert lib['version']=='0.7.0' and lib['checksum']==hashes['music-comp-mt'] and lib['source']=='registry+https://github.com/rust-lang/crates.io-index'
  else:assert norm['features']=={'default':[],'midi':[],'serde':['dep:serde']}
  records.append(dict(label=label,package=pkg,archive=str(arc),sha256=hashes[pkg],members=rows,required_source_population=sorted(required),original_manifest=orig,normalized_manifest=norm,lock=lock,vcs=vcs))
dump('archives.json',records)
# Complete lock/metadata population query; retain precise versions/checksums/edges, not a count alone.
lock=tomllib.loads((S/'Cargo.lock').read_text()); meta=json.loads((CC/'cargo-metadata.json').read_text());summary=json.loads((CC/'dependency-graph-summary.json').read_text())
assert len(lock['package'])==46
assert [{k:p.get(k, [] if k=='dependencies' else None) for k in ['name','version','source','checksum','dependencies']} for p in lock['package']]==summary['workspace_lock_packages']
assert len(meta['packages'])==46 and len(meta['resolve']['nodes'])==46
for p in meta['packages']:
 lp=next(q for q in lock['package'] if q['name']==p['name'] and q['version']==p['version']);assert lp.get('source')==p['source']
 workspace=[p for p in meta['packages'] if p['id'] in meta['workspace_members']]
for p in workspace:assert p['version']=='0.7.0' and p['rust_version']=='1.91.0'
cli=next(p for p in workspace if p['name'].endswith('-cli'));lib=next(p for p in workspace if not p['name'].endswith('-cli')); dep=next(d for d in cli['dependencies'] if d['name']=='music-comp-mt');assert dep['features']==['serde'] and dep['req']=='^0.7.0'
assert lib['features']=={'default':[],'midi':[],'serde':['dep:serde']}
dump('graph.json',dict(lock=lock,metadata_packages=meta['packages'],resolved_graph=meta['resolve'],workspace_members=meta['workspace_members']))
dump('readback.json',dict(payload_count=len(payloads),command_count=len(commands),source_guards=guards,prechild_inputs=inputs,commands=commands,archives=[dict(label=r['label'],package=r['package'],sha256=r['sha256'],members=len(r['members'])) for r in records],lock_packages=len(lock['package'])))
print(json.dumps(dict(payloads=len(payloads),commands=len(commands),guards=guards,inputs=inputs,source=len(source),members=sum(len(r['members']) for r in records),lock_packages=len(lock['package']))))
