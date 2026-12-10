from pathlib import Path
import json,re,hashlib,tomllib,collections
home=Path('/tmp/mt-rs-cdc13-static-intake'); src=Path('/tmp/mt-rs-root12-candidate3'); pub=home/'published/project07-rust-audit-and-release'; art=pub/'arc02-remediation/slice13-package-and-gates/artifacts'
assignment=json.loads((art/'initial-assignment.json').read_text()); summary=json.loads((art/'current-baseline/summary.json').read_text())
sha=lambda b:hashlib.sha256(b).hexdigest()
for x in assignment['source_files']:
 b=(src/x['path']).read_bytes();assert (len(b),sha(b))==(x['bytes'],x['sha256'])
assert sha((src/'Cargo.lock').read_bytes())==assignment['cargo_lock_sha256']
queries=[]
for q in summary['queries']:
 argv=q['argv']; pattern=argv[argv.index('-e')+1]; paths=argv[argv.index('--')+1:]; rx=re.compile(pattern)
 rows=[{'path':p,'line':i,'text':s} for p in paths for i,s in enumerate((src/p).read_text().splitlines(),1) if rx.search(s)]
 expected=json.loads((art/f"current-baseline/q{q['query']}.json").read_text()); key=lambda x:(x['path'],x['line'],x['text'])
 assert collections.Counter(map(key,rows))==collections.Counter(map(key,expected))
 (home/f"query-{q['query']}.json").write_text(json.dumps(rows,indent=2)+'\n');(home/f"query-{q['query']}.txt").write_text(''.join(f"{r['path']}:{r['line']}:{r['text']}\n" for r in rows))
 queries.append({'query':q['query'],'population':len(paths),'rows':len(rows),'paths':len({r['path'] for r in rows}),'exact_whole_row_counter':True,'method':'Independent Python regex scan, one whole row per matching line; not regex occurrence counts or a compiler callgraph.'})
resources=[];odm=[]
for x in assignment['source_files']:
 try:lines=(src/x['path']).read_text().splitlines()
 except UnicodeDecodeError:continue
 for i,s in enumerate(lines,1):
  if re.search(r'include_(?:str|bytes)!|CARGO_MANIFEST_DIR|env!\(',s):resources.append({'path':x['path'],'line':i,'text':s})
  if re.search(r'\bodm\b|odm\.toml',s,re.I) and x['path']!='odm.toml':odm.append({'path':x['path'],'line':i,'text':s})
locks=[]
for label,path in [('baseline',src/'Cargo.lock'),('original-audit',pub/'arc01-diagnosis/slice01-oth-representation/artifacts/baseline-Cargo.lock'),('original-main',pub/'arc02-remediation/artifacts/root-main-worktree-observation/original-main-Cargo.lock')]:
 b=path.read_bytes();d=tomllib.loads(b.decode()); pk={p['name']:p for p in d['package']}
 def route(a,b,seen=()):
  if a==b:return [a]
  if a in seen:return None
  for dep in pk.get(a,{}).get('dependencies',[]):
   sub=route(dep.split()[0],b,seen+(a,))
   if sub:return [a]+sub
 locks.append({'label':label,'sha256':sha(b),'packages':len(d['package']),'unique_package_names':len(pk),'versions':{k:pk[k]['version'] for k in ['music-comp-mt','music-comp-mt-cli','serde_json','crossbeam-epoch','rayon','midly']},'library_all_lock_edges_epoch_route':route('music-comp-mt','crossbeam-epoch'),'qualification':'Lock includes dev dependencies; classification of runtime versus dev comes from the manifests, not reachability alone.'})
out={'mode':'STATIC ONLY; no native or current Source access','source_inputs_verified':len(assignment['source_files']),'baseline_tree':assignment['source_tree_sha256'],'lock':assignment['cargo_lock_sha256'],'queries':queries,'resource_rows':resources,'odm_outside_legacy_file':odm,'lock_readback':locks}
(home/'static-check.json').write_text(json.dumps(out,indent=2)+'\n');print(json.dumps(out,indent=2))
