from review import *
import tarfile,tomllib,re,sys,shutil
for label,tc in [('correction01-package-msrv','1.91.0'),('correction01-package-stable','1.100.1')]:
 base=TARGET/label/'package';entries=[];archivehashes={}; known={str(SOURCE/x['path']) for x in PIN['source_files']}
 for package,cratepath in [('music-comp-mt','crates/mt'),('music-comp-mt-cli','crates/mt-cli')]:
  arc=base/f'{package}-0.7.0.crate';archivehashes[package]=sha(arc.read_bytes()); evidence=HOME/'archives'/label;evidence.mkdir(parents=True,exist_ok=True);shutil.copyfile(arc,evidence/arc.name);dest=TARGET/'extracted'/label;dest.mkdir(parents=True,exist_ok=True)
  with tarfile.open(arc) as tf:
   members=tf.getmembers();assert all(not Path(m.name).is_absolute() and '..' not in Path(m.name).parts and m.isfile() for m in members)
   for m in members:
    parts=Path(m.name).parts;assert parts[0]==f'{package}-0.7.0';rel=Path(*parts[1:]);b=tf.extractfile(m).read();special=str(rel)
    if special=='Cargo.toml.orig':expected=SOURCE/cratepath/'Cargo.toml'
    elif special=='README.md':expected=SOURCE/'README.md'
    elif special in ['Cargo.toml','Cargo.lock','.cargo_vcs_info.json']:expected=None
    else:expected=SOURCE/cratepath/rel
    if expected:assert str(expected) in known and expected.is_file() and b==expected.read_bytes(),(label,m.name)
    entries.append({'package':package,'member':str(rel),'bytes':len(b),'sha256':sha(b),'source_comparison':str(expected) if expected else 'generated Cargo metadata/lock; separately parsed'})
   required={x['path'][len(cratepath)+1:] for x in PIN['source_files'] if x['path'].startswith(cratepath+'/')};names={str(Path(*Path(m.name).parts[1:])) for m in members};assert required<=names,(package,required-names)
   tf.extractall(dest,filter='data')
  root=dest/f'{package}-0.7.0';manifest=tomllib.loads((root/'Cargo.toml').read_text());vcs=json.loads((root/'.cargo_vcs_info.json').read_text())
  assert vcs['git']['sha1']=='f33747e9f96e1a4b25f1e85607b45bf239f3483e' and not vcs['git'].get('dirty',False) and vcs['path_in_vcs']==cratepath,vcs
  assert manifest['package']['version']=='0.7.0' and manifest['package']['rust-version']=='1.91.0' and manifest['package']['license']=='MIT'
  assert manifest['package']['readme']=='README.md' and (root/'LICENSE').read_bytes()==(SOURCE/'LICENSE').read_bytes()
  if package=='music-comp-mt-cli':
   dep=manifest['dependencies']['music-comp-mt'];assert dep['version']=='0.7.0' and dep['features']==['serde'] and 'path' not in dep
   lock=tomllib.loads((root/'Cargo.lock').read_text());lib=[p for p in lock['package'] if p['name']=='music-comp-mt'];assert len(lib)==1
   assert lib[0]['version']=='0.7.0' and lib[0]['checksum']==archivehashes['music-comp-mt'] and lib[0]['source'].startswith('registry+')
  else:
   assert (root/'tests/quintal/centrality_expected.json').read_bytes()==(SOURCE/'crates/mt/tests/quintal/centrality_expected.json').read_bytes()
   assert (root/'tests/set_class/normal_order_expected.json').read_bytes()==(SOURCE/'crates/mt/tests/set_class/normal_order_expected.json').read_bytes()
   assert (root/'examples/support/mod.rs').read_bytes()==(SOURCE/'crates/mt/examples/support/mod.rs').read_bytes()
  (HOME/(label+'-'+package+'-metadata.json')).write_text(json.dumps({'archive':str(arc),'sha256':archivehashes[package],'members':len(members),'normalized_manifest':manifest,'original_manifest':tomllib.loads((root/'Cargo.toml.orig').read_text()),'vcs':vcs,'lock':tomllib.loads((root/'Cargo.lock').read_text())},indent=2)+'\n')
 (HOME/(label+'-all-members.json')).write_text(json.dumps(entries,indent=2)+'\n');print(label,len(entries),archivehashes,flush=True)
