from pathlib import Path
import json,re,hashlib
H=Path(__file__).resolve().parent; P=H.parent/'main-ci-b5fc'; SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def sha(b):return hashlib.sha256(b).hexdigest()
r=json.loads((P/'reconciliation-verified.json').read_text()); run=json.loads((P/'run-api/stdout').read_text());assert (run['id'],run['head_branch'],run['head_sha'],run['event'],run['status'],run['conclusion'])==(48690359811,'main',SHA,'push','completed','success')
rows=[]
for j in r['all6actual_jobs']:
 meta=json.loads((P/'jobs'/str(j['id'])/'metadata/stdout').read_text());assert meta['head_sha']==SHA and meta['status']=='completed' and meta['conclusion']=='success' and meta['run_id']==48690359811
 b=(P/j['log']).read_bytes();assert sha(b)==j['log_sha256']; t=re.sub(r'(?:\x1b|\^\[)\[[0-9;]*m','',b.decode()); assert SHA in t
 bystep={}
 for line in t.splitlines():
  parts=line.split('\t',2)
  if len(parts)==3:bystep.setdefault(parts[1],[]).append(parts[2])
 row=dict(id=j['id'],name=meta['name'],metadata_sha256=sha((P/'jobs'/str(j['id'])/'metadata/stdout').read_bytes()),log_sha256=sha(b),bytes=len(b),steps={k:len(v) for k,v in bystep.items()})
 if 'tests (' in meta['name']:
  expected={'Workspace all-feature tests':1057,'Library default tests':970,'Library midi tests':976,'Library serde tests':991,'Library midi and serde tests':997}
  rowsums={}
  for step,total in expected.items():
   x='\n'.join(bystep[step]);results=[list(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',x)]
   assert sum(z[0] for z in results)==total and all(z[1:]==[0,0,0,0] for z in results),(meta['name'],step,results)
   assert [53,0,0,0,0] in results; assert any('Doc-tests music_comp_mt' in v for v in bystep[step]);rowsums[step]=results
  tools='\n'.join(v for k,lines in bystep.items() if 'toolchain' in k.lower() for v in lines)
  tc='1.91.0' if meta['name'].startswith('MSRV') else '1.100.1';assert 'rustc '+tc in tools and 'cargo '+tc in tools
  if 'macos' in meta['name']:assert 'macOS' in t and ('x86_64' in t or 'Intel' in t)
  row.update(toolchain=tc,populations=rowsums)
 elif meta['name']=='Coverage':
  gate='\n'.join(bystep['Check coverage threshold']); assert 'cargo-llvm-cov 0.9.4' in t or 'cargo-llvm-cov v0.9.4' in t
  total=next(v for v in gate.splitlines() if re.search(r'\bTOTAL\s+8920',v));assert re.search(r'7064\s+252\s+96\.43%',total)
  assert round(100*(7064-252)/7064,2)==96.43
  for step in ['Check coverage threshold','Generate LCOV report']:
   result=[list(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out','\n'.join(bystep[step]))];assert sum(z[0] for z in result)==1004 and all(z[1:]==[0,0,0,0] for z in result)
  cc='\n'.join(bystep['Upload coverage to Codecov']);assert 'Token required' in cc;row.update(coverage_total=total,codecov_actual_remote_failure=[v for v in cc.splitlines() if 'Token required' in v or 'fail_ci_if_error' in v or 'Failed' in v])
 else:
  lint='\n'.join(bystep['Lint (fmt + clippy)']); docs='\n'.join(bystep['Build docs (warnings as errors)']);assert 'make lint' in lint and 'All six Clippy states passed' in lint and 'Format check passed' in lint;assert 'make docs' in docs and 'Generated' in docs
  assert len(re.findall(r'Finished `dev` profile',lint))==6
 rows.append(row)
assert len(rows)==6
(H/'ci.json').write_text(json.dumps(dict(run={k:run[k] for k in ['id','head_branch','head_sha','event','conclusion']},jobs=rows),indent=2)+'\n');print('Independent full six-job metadata/log projection passed; five states/53 docs each/native LINE96.43/actual Codecov token rejection preserved')
