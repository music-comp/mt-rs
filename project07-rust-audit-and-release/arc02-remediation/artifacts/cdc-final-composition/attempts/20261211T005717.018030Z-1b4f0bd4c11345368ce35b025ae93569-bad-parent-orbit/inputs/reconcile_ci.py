from pathlib import Path
import json,re,hashlib
ROOT=Path(__file__).resolve().parent
b=ROOT.parent/'final-ci-b5fc'
rows=[]
expected={'Workspace all-feature tests':[106,86,752,46,14,53],'Library default tests':[98,86,733,53],'Library midi tests':[103,86,734,53],'Library serde tests':[101,86,751,53],'Library midi and serde tests':[106,86,752,53]}
for p in sorted(b.glob('jobs/*/metadata/stdout')):
 m=json.loads(p.read_text());assert m['head_sha']=='b5fc62a80ecf242abe8596e52b31655f44e3589a' and m['conclusion']=='success'
 log=next(p.parent.parent.glob('log-retry-*/stdout')); raw=log.read_text();lines=raw.splitlines();states={};commands=[];versions=[];errors=[]
 for line in lines:
  parts=line.split('\t',2)
  if len(parts)!=3:continue
  _,step,body=parts
  if '##[group]Run ' in body:commands.append({'step':step,'command':body.split('##[group]Run ',1)[1]})
  if re.search(r'\b(rustc|cargo|cargo-llvm-cov) \d',body):versions.append(body)
  match=re.search(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',body)
  if match:
   assert match[1]=='ok' and list(map(int,match.groups()[2:]))==[0,0,0,0],line
   states.setdefault(step,[]).append(int(match[2]))
  if '##[error]' in body:errors.append(body)
 assert not errors,errors
 if m['id'] not in [149629569238,149629929997]:
  assert states==expected,(m['name'],states)
  assert 'RUSTFLAGS: -D warnings' in raw
  for step in expected:assert any(x['step']==step and '--locked' in x['command'] for x in commands)
 if m['id']==149629929997:
  assert states=={'Check coverage threshold':[106,86,752,46,14],'Generate LCOV report':[106,86,752,46,14]}
  assert 'cargo-llvm-cov 0.9.4' in raw
  total=next(x for x in lines if 'TOTAL ' in x);assert re.search(r'7064\s+252\s+96.43%',total)
  assert round(100*(7064-252)/7064,2)==96.43
 else:total=None
 assert m['head_sha'] in raw
 rows.append({'id':m['id'],'name':m['name'],'status':m['status'],'conclusion':m['conclusion'],'labels':m['labels'],'head_sha':m['head_sha'],'steps':m['steps'],'metadata_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'log':str(log),'log_sha256':hashlib.sha256(log.read_bytes()).hexdigest(),'full_log_bytes':log.stat().st_size,'commands':commands,'tool_version_lines':versions,'actual_test_groups':states,'state_totals':{k:sum(v) for k,v in states.items()},'coverage_total':total})
views=[]
for p in b.glob('attempts/*-run-view/stdout'):
 d=json.loads(p.read_text());views.append({'path':str(p),'status':d['status'],'conclusion':d['conclusion'],'headSha':d['headSha'],'url':d['url'],'jobs':len(d['jobs'])})
assert any(x['conclusion']=='success' and x['jobs']==6 for x in views)
out={'actor':'Independent A10 CDC; own parser, full primary logs read as structured input; bounded result/tool/command excerpts inspected semantically','provider_run':'48680440235','provider_not_local_execution':True,'run_views':views,'jobs':rows,'recipe_binding':'Current exact-source Makefile/workflow read: make lint performs fmt --check and six warnings-denied locked Clippy states; make docs sets RUSTDOCFLAGS=-D warnings; make coverage-check delegates fail-under-lines 90 directly, preserving failure. No long local replay inferred.','oversized_display':'Initial all-job display was truncated and not counted as semantic reading; recovered with bounded per-job selected raw lines plus complete structured parse.'}
(ROOT/'ci-reconciliation.json').write_text(json.dumps(out,indent=2)+'\n')
for r in rows:print(r['id'],r['name'],r['state_totals'],r['coverage_total'] or '')
