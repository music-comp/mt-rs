from pathlib import Path
import json,re,collections,hashlib,datetime,shutil
p=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release/artifacts/main-ci-b5fc');h=lambda b:hashlib.sha256(b).hexdigest();observations=[json.loads(x.read_text())for x in p.glob('observation-*.json')];final=next(x for x in observations if x['status']=='completed');assert final['conclusion']=='success'and len(final['jobs'])==6
expected={'Workspace all-feature tests':1057,'Library default tests':970,'Library midi tests':976,'Library serde tests':991,'Library midi and serde tests':997};jobs=[]
for folder in sorted((p/'jobs').iterdir()):
 meta=json.loads((folder/'metadata/stdout').read_text());assert meta['head_sha']==final['headSha']and meta['conclusion']=='success'and meta['status']=='completed'and meta['runner_id']>0
 logs=[f for f in folder.glob('log*/command.json')if json.loads(f.read_text())['exit']==0];assert len(logs)==1;lf=logs[0];cmd=json.loads(lf.read_text());b=(lf.parent/'stdout').read_bytes();assert len(b)==cmd['stdout']['bytes']and h(b)==cmd['stdout']['sha256'];text=b.decode();results=collections.defaultdict(list)
 for line in text.splitlines():
  m=re.search(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured;',line)
  if m:results[line.split('\t')[1]].append(list(map(int,m.groups())))
 record={'id':meta['id'],'name':meta['name'],'head_sha':meta['head_sha'],'runner_id':meta['runner_id'],'runner_name':meta['runner_name'],'runner_group_name':meta.get('runner_group_name'),'conclusion':meta['conclusion'],'log':str(lf.parent.relative_to(p))+'/stdout','log_bytes':len(b),'log_sha256':h(b),'url':meta['html_url']}
 if 'tests ('in meta['name']:
  assert set(results)==set(expected)
  populations={}
  for key,total in expected.items():
   assert sum(x[0]for x in results[key])==total and all(x[1:]==[0,0,0]for x in results[key]);assert any(x[0]==53 for x in results[key]);populations[key]={'passed':total,'failed':0,'ignored':0,'measured':0,'public_doc_result_53_present':True,'per_binary_results':results[key]}
  record['populations']=populations
  if 'MSRV'in meta['name']:assert 'rustc 1.91.0'in text and 'cargo 1.91.0'in text;record['toolchain']='1.91.0'
  else:assert 'rustc 1.100.1'in text;record['toolchain']='1.100.1'
  if 'macos'in meta['name']:assert 'stable-x86_64-apple-darwin'in text;record['actual_mac_architecture']='x86_64'
 elif meta['name']=='Coverage':
  assert 'cargo-llvm-cov 0.9.4'in text and 'Run make coverage-check'in text
  totals=[l for l in text.splitlines()if re.search(r'\bTOTAL\s+8920\s+348',l)];assert len(totals)==1
  assert re.search(r'7064\s+252\s+96.43%',totals[0]);headers=[l for l in text.splitlines()if 'Filename'in l and 'Regions'in l and 'Lines'in l];assert headers
  assert sum(x[0]for x in results['Check coverage threshold'])==1004 and sum(x[0]for x in results['Generate LCOV report'])==1004
  skipped=next(x for x in meta['steps']if x['name']=='Upload coverage to Codecov');assert skipped['conclusion']=='success';assert 'Token required - not valid tokenless upload' in text
  record['coverage']={'tool':'cargo-llvm-cov0.9.4','header':headers[0],'total':totals[0],'lines_total':7064,'lines_missed':252,'lines_covered':6812,'lines_percent':96.43,'regions_percent':96.10,'functions_percent':96.79,'actual_threshold':90,'gate_tests':1004,'lcov_tests':1004,'codecov':'Action step success under fail_ci_if_error:false; actual remote commit/report/upload rejected Token required - not valid tokenless upload; no dashboard upload success claimed'}
 else:
  assert meta['name']=='Check & Lint'
  plain=re.sub(r'\x1b\[[0-9;]*m','',text)
  assert all(x in plain for x in ('Run make lint','Format check passed','All six Clippy states passed','Run make docs'))
  assert sum('Lint (fmt + clippy)'in line and 'Finished'in line and '`dev` profile'in line for line in plain.splitlines())==6
  make=__import__('subprocess').check_output(['git','-C','/Users/oubiwann/lab/music-comp/mt-rs','show',final['headSha']+':Makefile']);assert h(make)=='1fa81aaacc7a21ac1b769ee33396326f19f5350ae82812f9189ab5a71536cba0'
  record['recipe_identity']='Actual make lint/docs invocations and all6 compiler completions; hidden @ recipe argv derives from exact reviewed Makefile, not falsely claimed echoed in logs.'
  record['lint_docs']='actual fmt/six warning-denied Clippy states and warnings-denied workspace allfeature rustdoc'
 jobs.append(record)
r={'observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actor':'Root parsed actual hosted Main CI/native evidence; independent release review still required','source_commit':final['headSha'],'run_id':final['run_id'],'url':final['url'],'conclusion':'success','all6actual_jobs':jobs,'all4TESTjobs_have_all5fresh_populations_zero_failed_ignored':True,'scope':'Actual Main-push b5fc native feature/test/MSRV/lint/docs/90LINE proof. Root did not reexecute those suites locally. Optional remote Codecov endpoint rejected tokenless upload despite successful action step; native coverage gate and both actual1004-test runs passed. This external dashboard configuration limitation does not alter accepted Source or registry publication identity.','collector_history':'First Main status observation was in progress; logs deliberately deferred until actual whole run completed; all six first actual Main log requests succeeded. Previous release-branch collector failures belong to prior run only.'}
q=p/'reconciliation.json';assert not q.exists();q.write_text(json.dumps(r,indent=2)+'\n');shutil.copy2(__file__,p/'reconcile-current-ci.py');print('Actual six-job current CI reconciled:4×5TEST states/53docs each/zero failed or ignored; real0.9.4/7064−252=6812/96.43LINES; lint/docs; actualIntelMac; noSourcepublicationclaim')
