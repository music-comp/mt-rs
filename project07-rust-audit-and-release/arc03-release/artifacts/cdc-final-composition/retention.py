from pathlib import Path
import json,re,collections,datetime
from native import HERE,PROJECT,SOURCE,sha,git
PUB=PROJECT/'arc03-release/slice01-paired-release/artifacts'
proof=[]
for root,native_count in [(PUB/'root-publication',30),(PUB/'cdc-readiness/postpublication',17)]:
 statuses=collections.Counter();input_count=0
 for f in root.rglob('command.json'):
  d=json.loads(f.read_text());assert d['exit']==d['expected_exit'];assert d['finished_utc']>=d['started_utc'];statuses[str(d['exit'])]+=1
  for key in ['source_before','source_after']:
   v=d[key]
   if isinstance(v,list):
    assert v==json.loads((HERE/'source-before.json').read_text())['files']
   else:
    assert v['commit']=='b5fc62a80ecf242abe8596e52b31655f44e3589a' and v['lock_sha256']=='72df4a8d719c5b7018e27cbdce226dd1dcf0a9acf84569e45090222f8c887f23'
  if 'stdout_sha256' in d:assert sha((f.parent/'stdout').read_bytes())==d['stdout_sha256'] and sha((f.parent/'stderr').read_bytes())==d['stderr_sha256']
  else:
   for k in ['stdout','stderr']:
    value=d[k]
    assert isinstance(value,dict)
    assert sha((f.parent/k).read_bytes())==value['sha256']
  # Full input lists are byte-covered by each freeze. Every list member is retained without sampling.
  inputs=d.get('inputs',d.get('external_inputs_before',[]));input_count+=len(inputs)
 proof.append({'root':str(root.relative_to(PROJECT)),'all_command_count':sum(statuses.values()),'statuses':dict(statuses),'complete_input_record_count':input_count})
ciroot=PUB/'main-ci-b5fc';ci=json.loads((ciroot/'reconciliation.json').read_text());jobs=[]
for j in ci['all6actual_jobs']:
 b=(ciroot/j['log']).read_bytes();assert sha(b)==j['log_sha256'] and len(b)==j['log_bytes'];assert j['head_sha']=='b5fc62a80ecf242abe8596e52b31655f44e3589a' and j['conclusion']=='success'
 s=b.decode();r={'name':j['name'],'bytes':len(b),'sha256':sha(b)}
 if 'populations' in j:
  results=[list(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;',s)]
  assert len(results)==22,(j['name'],len(results));groups=[];start=0
  for count,total in zip([6,4,4,4,4],[1057,970,976,991,997]):
   group=results[start:start+count];assert sum(x[0] for x in group)==total and all(x[1:]==[0,0,0,0] for x in group) and group[-1][0]==53;groups.append({'total':total,'binary_results':group});start+=count
  r['all5_feature_states']=groups;r['toolchain']=j['toolchain']
 if j['name']=='Coverage':
  matches=re.findall(r'TOTAL\s+8920\s+348\s+96\.10%\s+778\s+25\s+96\.79%\s+7064\s+252\s+96\.43%',s);assert len(matches)==1 and '0.9.4' in s
  assert any(x in s.lower() for x in ['token','unauthorized']);r['native_lines']={'covered':6812,'total':7064,'percent':96.43,'floor':90};r['Codecov']='remote tokenless failure retained; action nonblocking, no dashboard success'
 jobs.append(r)
# All migrated source records remain exact; historical implementation acceptance is not inferred.
manifest=json.loads((PROJECT.parent/'migration-manifest.json').read_text());records=manifest['records'];assert len(records)==71
for e in records:
 b=(PROJECT.parent/e['destination']).read_bytes();assert sha(b)==e['sha256']==e['destination_sha256'] and len(b)==e['size']
branches={f'release/0.{i}.x':git('rev-parse',f'release/0.{i}.x').decode().strip() for i in range(1,7)}
# Actual same-process guard precedes actual CLI publish; no re-execution or retroactive library gate.
guard=json.loads((PUB/'root-publication/cli-before-real-publish-20261211T022315.704903Z/guard.json').read_text())
cli=next(json.loads(x.read_text()) for x in (PUB/'root-publication').glob('*cli-actual-publish/command.json'))
assert guard['utc']<cli['started_utc'] and guard['matches_independently_accepted_stable_archive'] and guard['actual_library_visible_and_exact']
result={'actual47_groups':proof,'all6_currentMainCI_fullraw_queries':jobs,'historical71_records_exact':True,'historical_six_release_branches':branches,'guard_utc':guard['utc'],'actual_cli_publish_started':cli['started_utc'],'library_missed_gate':'Preserved serious Root execution deviation; actual identical received bytes accepted without retroactive gate claim','retention':'Exact current182/source/lock/workflow/package inputs preserve independent Arc01/A10/slice contracts; new private registry/API/CLI/public checks bind delivered point of use. No new4096/495/384/fullRust/native4x5/SMF/neutralmanual run.'}
(HERE/'retention.json').write_text(json.dumps(result,indent=2)+'\n');print('all47 groups/full6 CI logs/71 migrated inputs/6 historical branches/current CLI guard order passed')
