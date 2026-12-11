from pathlib import Path
import json,tarfile,collections,tomllib,re
from native import HERE,PROJECT,SOURCE,OWN,sha,source
A=HERE/'attempts';proof={}
# Every actually used non-root dependency is official registry sourced; distinct locks remain explicit.
for name in ['both','default']:
 d=json.loads((A/(name+'-metadata')/'stdout').read_text());root=d['resolve']['root'];others=[x for x in d['packages'] if x['id']!=root]
 assert all(x['source']=='registry+https://github.com/rust-lang/crates.io-index' for x in others)
 lib=next(x for x in others if x['name']=='music-comp-mt');assert lib['version']=='0.7.0'
 node=next(x for x in d['resolve']['nodes'] if x['id']==lib['id']);assert set(node['features'])==({'midi','serde'} if name=='both' else set())
 proof[name+'_graph']={'packages_including_owned_root':len(d['packages']),'registry_dependencies':len(others),'library_features':node['features'],'all_registry_sourced':True,'memchr':next(x['version'] for x in others if x['name']=='memchr')}
cache=OWN/'cargo-home/registry/cache';src=OWN/'cargo-home/registry/src';members=[]
for kind,package in [('lib','music-comp-mt'),('cli','music-comp-mt-cli')]:
 archive=next(cache.glob('*/'+package+'-0.7.0.crate'));actual=(HERE/'remote-online'/(kind+'-archive')).read_bytes();assert archive.read_bytes()==actual
 folder=next(src.glob('*/'+package+'-0.7.0'));count=0
 with tarfile.open(archive) as t:
  for m in t.getmembers():
   rel='/'.join(m.name.split('/')[1:]);b=t.extractfile(m).read();assert (folder/rel).read_bytes()==b;count+=1
 members.append({'package':package,'all_cached_members_equal_official':count,'archive_sha256':sha(actual)})
proof['cached_official_members']=members
# Compare entire consumed results, not selected columns, to accepted independent A10 literal/mathematical reconciliation inputs.
old=PROJECT/'arc02-remediation/artifacts/cdc-final-composition/attempts'
for newname,oldword in [('installed-export','cli-complete-export'),('installed-geodesic','cli-geodesic-json')]:
 now=(A/newname/'stdout').read_bytes();matches=list(old.glob('*'+oldword+'/stdout'));assert matches
 for match in matches:assert json.loads(now)==json.loads(match.read_bytes())
 proof[newname]={'bytes':len(now),'sha256':sha(now),'entire_JSON_equal_all_prior_independent_payloads':[str(x.relative_to(PROJECT)) for x in matches]}
export=json.loads((A/'installed-export/stdout').read_text());orbits=[o for c in export['clusters'] for o in c['orbits']];assert len(orbits)==14 and sum(len(o['modes']) for o in orbits)==52
q=next(o for o in orbits if o['quintal_label']=='Q777');assert q['prime_form']==[0,2,5,7] and q['representative_pcs']==[0,2,7,9] and q['forte']=='4-23'
geo=json.loads((A/'installed-geodesic/stdout').read_text());assert len(geo['per_chord'])==227 and len(geo['buckets'])==7
api=json.loads((A/'registry-composition/stdout').read_text());assert q['prime_form']==api['prime'] and q['representative_pcs']==api['pc_set'] and q['forte']==api['forte']
for name,status in [('installed-application-negative',1),('installed-usage-negative',2)]:assert (A/name/'stdout').stat().st_size==0 and (A/name/'stderr').stat().st_size>0 and json.loads((A/name/'command.json').read_text())['returncode']==status
assert (A/'installed-closed-pipe/stderr').stat().st_size==0 and (A/'installed-version/stdout').read_text().strip()=='mt 0.7.0'
install=json.loads((OWN/'install/.crates2.json').read_text());assert any(k.startswith('music-comp-mt-cli 0.7.0 (registry+') for k in install['installs'])
proof['installed']={'all14_orbits':14,'all_modes':52,'all_geodesic_rows':227,'buckets':7,'API_to_CLI_Q777_prime_and_representative':True,'binary_sha256':sha((OWN/'install/bin/mt').read_bytes()),'install_metadata':install,'g01_recipe_bytes':(OWN/'g01-work/g01.sh').stat().st_size}
# Verify all direct relative routes in consequential public docs, using current source pin received remotely.
links=[]
for name,path in [('router','docs/skills/library/SKILL.md'),('orientation','docs/skills/library/guides/01-orientation.md'),('representations','docs/skills/library/guides/02-representations.md'),('stacks','docs/skills/library/guides/05-oth-sets-and-stacks.md'),('maintenance','docs/skills/library/guides/12-maintenance-and-release.md')]:
 b=(HERE/'remote-online'/('doc-'+name)).read_text()
 for target in re.findall(r'\]\(([^)]+)\)',b):
  if target.startswith(('https://','http://','#')):continue
  f=(SOURCE/path).parent/target.split('#')[0];assert f.exists(),str(f);links.append({'document':path,'target':target})
proof['consequential_public_doc_relative_links']=links
release=json.loads((HERE/'remote-online/release').read_text());lines=release['body'].splitlines();first=next(x for x in lines if x.startswith('- '));assert 'scientific' in first and 'b − 1' in first;proof['actual_first_release_bullet']=first
# Every own command returned, preserving both unexpected first attempts as failures.
cmds=list(A.glob('*/command.json'));counts=collections.Counter();unexpected=[]
for path in cmds:
 d=json.loads(path.read_text());assert d['source_before']==d['source_after'];counts[str(d['returncode'])]+=1
 if d['returncode']!=d['expected']:unexpected.append(path.parent.name)
assert set(unexpected)=={'lock','readme-default'}
proof['own_captured_native_groups']={'count':len(cmds),'statuses':dict(counts),'unexpected_preserved':unexpected,'all_finished':all(json.loads(f.read_text())['finished'] for f in cmds)}
assert source()==json.loads((HERE/'source-before.json').read_text());(HERE/'source-after.json').write_text(json.dumps(source(),indent=2)+'\n')
(HERE/'result.json').write_text(json.dumps(proof,indent=2)+'\n');print(json.dumps({k:v for k,v in proof.items() if k in ['both_graph','default_graph','own_captured_native_groups','actual_first_release_bullet']},indent=2));print('all167 cache members/all14orbits52modes/227geo/full prior math equality/document routes/API-CLI composition passed')
