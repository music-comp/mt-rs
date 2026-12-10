from review import *
import re,tomllib,collections,difflib
BASE=Path('/tmp/mt-rs-root12-candidate3')
modified={'.github/workflows/ci.yml','.gitignore','CLAUDE.md','Makefile','README.md','crates/mt/Cargo.toml','crates/mt-cli/Cargo.toml'}
added={'Cargo.lock','crates/mt/LICENSE','crates/mt-cli/LICENSE'}
removed={'odm.toml'}
sourcepaths={x['path'] for x in PIN['source_files']}; basepin=json.loads((LEAF/'artifacts/initial-assignment.json').read_text());oldpaths={x['path'] for x in basepin['source_files']}
assert sourcepaths-oldpaths==added and oldpaths-sourcepaths==removed
changed=[p for p in sourcepaths&oldpaths if (SOURCE/p).read_bytes()!=(BASE/p).read_bytes()]
assert set(changed)==modified
protected=sorted(sourcepaths&oldpaths-modified);assert len(protected)==159
for p in protected:assert (SOURCE/p).read_bytes()==(BASE/p).read_bytes()
for p in ['crates/mt/LICENSE','crates/mt-cli/LICENSE']:assert (SOURCE/p).read_bytes()==(SOURCE/'LICENSE').read_bytes()
assert (BASE/'odm.toml').read_bytes()==(LEAF/'artifacts/current-baseline/odm.toml').read_bytes()
assert sha((BASE/'odm.toml').read_bytes())=='6de876c6e6134c8e29625a877c2bf247acb946c89b9addca42f7d86370268e84'
lib=tomllib.loads((SOURCE/'crates/mt/Cargo.toml').read_text());cli=tomllib.loads((SOURCE/'crates/mt-cli/Cargo.toml').read_text());workspace=tomllib.loads((SOURCE/'Cargo.toml').read_text())
for m in [lib,cli]:assert m['package']['version']=='0.7.0' and m['package']['rust-version']=='1.91.0' and m['package']['edition']=='2021'
assert lib['features']=={'default':[],'midi':[],'serde':['dep:serde']}
assert workspace['workspace']['resolver']=='2'
assert cli['dependencies']['music-comp-mt']=={'version':'0.7.0','path':'../mt','features':['serde']}
assert lib['dev-dependencies']['serde_json']==cli['dependencies']['serde_json']=='1.0.157'
lock=tomllib.loads((SOURCE/'Cargo.lock').read_text());oldlock=tomllib.loads((BASE/'Cargo.lock').read_text())
identity=lambda p:(p['name'],p['version'])
current={identity(p):p for p in lock['package']};old={identity(p):p for p in oldlock['package']}
removed_ids=sorted(set(old)-set(current));added_ids=sorted(set(current)-set(old))
unchanged=[i for i in old.keys()&current.keys() if old[i]==current[i]]
metadata_changes=[{'identity':i,'old':old[i],'current':current[i]} for i in old.keys()&current.keys() if old[i]!=current[i]]
# Complete fresh lexical projections; row-by-row path/line/text, one row per line.
rsmd=sorted(p for p in sourcepaths if Path(p).suffix in ['.rs','.md'])
qs=[('q1',rsmd,r'cargo|Cargo|music-comp-mt|rust-version|MSRV|--locked|publish|coverage|llvm-cov|serde_json|crossbeam|rayon|midly|odm|LICENSE|README|include_(?:str|bytes)!|env!|CARGO_MANIFEST_DIR'),('q2',rsmd,r'#\[cfg|cfg_attr|feature\s*=|serde|midly|include_(?:str|bytes)!|CARGO_MANIFEST_DIR'),('q3',sorted(['Cargo.toml','crates/mt/Cargo.toml','crates/mt-cli/Cargo.toml','.gitignore','Makefile','.github/workflows/ci.yml','LICENSE','crates/mt/LICENSE','crates/mt-cli/LICENSE','Cargo.lock','rust-toolchain.toml','README.md','CLAUDE.md','assets/ai/CLAUDE-CODE-COVERAGE.md']),r'Cargo|cargo|package|publish|rust-version|resolver|edition|midly|serde|coverage|odm|LICENSE|lock')]
results=[]
for name,paths,pattern in qs:
 rx=re.compile(pattern);rows=[]
 for p in paths:
  for n,line in enumerate((SOURCE/p).read_text().splitlines(),1):
   if rx.search(line):
    role='protected source/test/example/feature evidence'
    if p in modified:role='current package/gate/immediate documentation owner'
    if p in added:role='new tracked lock/license package input'
    if p=='assets/ai/CLAUDE-CODE-COVERAGE.md':role='preserved instruction; project native90 floor/no-ignore resolution governs'
    rows.append({'path':p,'line':n,'text':line,'classification':role})
 (HOME/(name+'.json')).write_text(json.dumps(rows,indent=2)+'\n');(HOME/(name+'.txt')).write_text(''.join(f"{x['path']}:{x['line']}:{x['text']}\n" for x in rows))
 results.append({'query':name,'population':len(paths),'rows':len(rows),'paths':len({x['path'] for x in rows}),'pattern':pattern,'inputs':paths})
odm=[]
for p in sorted(sourcepaths):
 try:lines=(SOURCE/p).read_text().splitlines()
 except UnicodeDecodeError:continue
 for n,line in enumerate(lines,1):
  if re.search(r'\bodm\b|odm\.toml',line,re.I):odm.append({'path':p,'line':n,'text':line})
assert not odm
# Current complete README Rust fences include exact delimiter/body and original mapped indices.
def fences(data):
 out=[];active=None;body=[]
 for n,line in enumerate(data.splitlines(keepends=True),1):
  if active is None:
   m=re.match(r'^```([^\n]*)\n$',line)
   if m:active=(m[1],n);body=[]
  elif line.startswith('```'):
   if active[0] in ['rust','compile_fail']:out.append({'tag':active[0],'start':active[1],'end':n,'body':''.join(body),'sha256':sha(''.join(body).encode())})
   active=None
  else:body.append(line)
 assert active is None
 return out
f=fences((SOURCE/'README.md').read_text());bf=fences((BASE/'README.md').read_text());assert [(x['tag'],x['body']) for x in f]==[(x['tag'],x['body']) for x in bf]
assert len(f)==18
(HOME/'current-readme-fences.json').write_text(json.dumps(f,indent=2)+'\n')
# CLAUDE only immediate Build/Test region changed.
def without_build(text):return text.split('## Build & Test Commands')[0]+text.split('## Architecture',1)[1]
assert without_build((SOURCE/'CLAUDE.md').read_text())==without_build((BASE/'CLAUDE.md').read_text())
report={'utc':now(),'source':guard(),'changed':sorted(changed),'added':sorted(added),'removed':sorted(removed),'protected_exact':len(protected),'queries':results,'active_odm_rows':odm,'lock_package_records':len(current),'lock_removed':removed_ids,'lock_added':added_ids,'lock_unchanged_records':len(unchanged),'lock_same_identity_changed_metadata':metadata_changes,'readme_runnable':sum(x['tag']=='rust' for x in f),'readme_compile_fail':sum(x['tag']=='compile_fail' for x in f),'all_readme_bodies_preserved':True,'CLAUDE_outside_BuildTest_exact':True}
(HOME/'source-assessment.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items() if k not in ['source','queries']},indent=2));print([(q['query'],q['population'],q['rows'],q['paths']) for q in results])
