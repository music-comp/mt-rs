from pathlib import Path
import json,subprocess,os,re,collections
from native import HERE,PROJECT,SOURCE,sha,source,git
PLANNING=PROJECT.parent
PUB=PROJECT/'arc03-release/slice01-paired-release/artifacts'
def pg(*a):return subprocess.check_output(['git','-C',str(PLANNING),*a],env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
def rows(body):
 out={}
 for line in body.splitlines():
  if re.match(r'^\| [APS]\d\d \|',line):
   cols=[x.strip() for x in line.split('|')[1:-1]];out[cols[0]]=cols
 return out
s=source();pin=json.loads((PROJECT/'arc02-remediation/artifacts/root-final-composition/accepted-source-pin.json').read_text())
assert s['files']==pin['source_files'] and s['status']=='' and len(s['files'])==182
main=SOURCE.parents[1]
assert all((main/r['path']).read_bytes()==(SOURCE/r['path']).read_bytes() for r in s['files'])
refs={r:git('rev-parse',r).decode().strip() for r in ['main','release/0.7.x','0.7.0^{}','0.7.0']}
assert len(set(refs[r] for r in ['main','release/0.7.x','0.7.0^{}']))==1
trace=json.loads((PROJECT/'arc02-remediation/artifacts/root-final-composition/complete-final-owner-trace.json').read_text())
changed=git('diff','--name-only','30e9aaf14a8663bb00b085672ca579e27daad944','HEAD').decode().splitlines();assert len(changed)==136 and set(changed)==set(trace['owners'])
ownerproof=[]
for path in changed:
 last=git('log','-1','--format=%H','HEAD','--',path).decode().strip();owners=trace['owners'][path];assert last in [x['source_commit'] for x in owners]
 if (SOURCE/path).exists():assert git('show',last+':'+path)==(SOURCE/path).read_bytes()
 ownerproof.append({'path':path,'last_commit':last,'owner':next(x for x in owners if x['source_commit']==last)})
immut=[]
for rel,required in [('ledger.md',9),('arc03-release/ledger.md',3)]:
 path=PROJECT/rel;current=rows(path.read_text());assert len(current)==required
 relgit=str(path.relative_to(PLANNING));commits=pg('rev-list','--reverse','HEAD','--',relgit).decode().splitlines();first={}
 for commit in commits:
  try:r=rows(pg('show',commit+':'+relgit).decode())
  except subprocess.CalledProcessError:continue
  for k,v in r.items():first.setdefault(k,{'commit':commit,'firstfive':v[:5]})
 for k,v in current.items():assert v[:5]==first[k]['firstfive'],(rel,k,v[:5],first[k])
 immut.append({'path':rel,'originals':first,'current_rows':current})
children=json.loads((PROJECT/'arc02-remediation/artifacts/root-final-composition/all15-child-dispositions.json').read_text())
childproof=[]
for c in children:
 d=PROJECT/'arc02-remediation'/c['slice'];rs=rows((d/'ledger.md').read_text());assert len(rs)==c['rows'] and all(x[5].startswith('done') for x in rs.values())
 for name,key in [('ledger.md','ledger_sha256'),('cdc-verification.md','verification_sha256'),('cdc-retrospective.md','retrospective_sha256')]:assert sha((d/name).read_bytes())==c[key]
 childproof.append({'slice':c['slice'],'rows':len(rs),'statuses':{k:v[5] for k,v in rs.items()},'all_three_hashes_match':True})
assert len(children)==15 and sum(x['rows'] for x in childproof)==134
scales=[]
for rel,num in [('arc01-diagnosis',7),('arc02-remediation',14),('arc03-release/slice01-paired-release',9)]:
 d=PROJECT/rel;rs=rows((d/'ledger.md').read_text());assert len(rs)==num and all(x[5].startswith('done') for x in rs.values());scales.append({'path':rel,'rows':len(rs),'statuses':{k:v[5] for k,v in rs.items()}})
freezes=[]
for f in [PUB/'root-publication/delivery-freeze.json',PUB/'cdc-readiness/postpublication/FROZEN.json']:
 d=json.loads(f.read_text())
 for e in d['payloads']:
  data=(f.parent/e['path']).read_bytes();assert len(data)==e['bytes'] and sha(data)==e['sha256'],str(f.parent/e['path'])
 freezes.append({'path':str(f.relative_to(PROJECT)),'payloads':len(d['payloads']),'sha256':sha(f.read_bytes())})
# Directly inspect every current captured command, inputs and all raw statuses at both delivery boundaries.
executions=[]
for root,count in [(PUB/'root-publication',30),(PUB/'cdc-readiness/postpublication',17)]:
 commands=list(root.rglob('command.json'));assert len(commands)==count,(root,len(commands))
 for f in commands:
  d=json.loads(f.read_text());executions.append({'path':str(f.relative_to(PROJECT)),'record_keys':list(d),'record':d})
# Preservation paths and real immutable stash objects; Root owns their creation.
integration=json.loads((PUB/'main-integration.json').read_text());backup=Path(integration['backup'])
assert sha(Path(integration['ignored_lock_moved']).read_bytes())==integration['old_ignored_lock_sha256']
for ref in [integration['targeted_document_stash'],integration['old_quartal_stash_preserved'],'release/0.6.x']:git('cat-file','-e',ref)
result={'source':s,'refs':refs,'all136_current_owner_blobs':ownerproof,'original_parent_firstfive':immut,'all15_children134_rows':childproof,'complete_other_scale_rows':scales,'delivery_freezes':freezes,'actual47_captured_commands':executions,'main182_equal':True,'preserved_ignored_lock':True,'preserved_stash_objects':[integration['targeted_document_stash'],integration['old_quartal_stash_preserved']],'prior_release06':git('rev-parse','release/0.6.x').decode().strip()}
(HERE/'inspection.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items() if k in ['refs','delivery_freezes','main182_equal','preserved_ignored_lock','prior_release06']},indent=2));print('all182/136owners/original12parentcriteria/15children134rows/30+17groups passed')
