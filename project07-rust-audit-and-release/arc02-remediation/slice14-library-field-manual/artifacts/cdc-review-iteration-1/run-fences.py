import importlib.util,json,re,shutil
from pathlib import Path
from run_native import run,OUT,SOURCE,TARGET

def fences(doc):
 lines=doc.read_text().splitlines();i=0
 while i<len(lines):
  m=re.match(r'^(`{3,})(.*)$',lines[i])
  if m:
   tag=m[2];j=i+1
   while j<len(lines) and not re.match(r'^`{'+str(len(m[1]))+r',}\s*$',lines[j]):j+=1
   assert j<len(lines)
   yield i+1,tag,'\n'.join(lines[i+1:j])+'\n'
   i=j
  i+=1
rows=[]
for doc in [SOURCE/'README.md',*sorted((SOURCE/'docs/skills/library').rglob('*.md'))]:
 for line,tag,body in fences(doc):
  if tag.strip()=='rust':rows.append((doc,line,body))
assert len(rows)==52
records=[]
for n,(doc,line,body) in enumerate(rows,1):
 d=OUT/'consumers'/f'{n:02}-{doc.stem}-{line}';(d/'src').mkdir(parents=True)
 code=body
 if not re.search(r'\bfn\s+main\s*\(',body):
  code='fn main() -> Result<(), Box<dyn std::error::Error>> {\n'+body+'\nOk(())\n}\n'
 (d/'src/main.rs').write_text(code)
 features=[]
 if 'serde_json' in body:features.append('serde')
 if 'midi_pitch(' in body:features.append('midi')
 deps=f'music-comp-mt = {{ path = "{SOURCE}/crates/mt", default-features = false, features = {json.dumps(features)} }}\n'
 if 'serde_json' in body:deps+='serde_json = "1"\n'
 if 'midly::' in body:deps+='midly = "0.5"\n'
 manifest=d/'Cargo.toml';manifest.write_text(f'[workspace]\n\n[package]\nname = "review-example-{n}"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n'+deps)
 record={'n':n,'doc':str(doc),'line':line,'features':features,'manifest':str(manifest)}
 # One genuine online attempt; offline retries retain separate original streams.
 args=['cargo','generate-lockfile','--manifest-path',str(manifest)]
 if n>1:args.append('--offline')
 c,a=run(f'fence-{n:02}-lock',args,d,extra={'CARGO_HTTP_TIMEOUT':'5','CARGO_NET_RETRY':'0'})
 record['lock_attempt']=str(a)
 if c and n==1:c,a=run('fence-01-lock-offline',['cargo','generate-lockfile','--offline','--manifest-path',str(manifest)],d);record['offline_attempt']=str(a)
 if c:record['exit']=c
 else:c,a=run(f'fence-{n:02}-run',['cargo','run','--offline','--locked','--manifest-path',str(manifest)],d);record.update(exit=c,attempt=str(a))
 records.append(record);(OUT/'fence-results.json').write_text(json.dumps(records,indent=2)+'\n')
# Exact privacy snippets and positive controls.
for n,(line,tag,body) in enumerate([f for f in fences(SOURCE/'README.md') if f[1].startswith('compile_fail')],1):
 d=OUT/'privacy'/str(n);(d/'src').mkdir(parents=True)
 m=d/'Cargo.toml';m.write_text(f'[workspace]\n[package]\nname="review-privacy-{n}"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nmusic-comp-mt={{path="{SOURCE}/crates/mt",default-features=false}}\n')
 (d/'src/main.rs').write_text('fn main() {\n'+body+'\n}\n')
 run(f'privacy-{n}-lock',['cargo','generate-lockfile','--offline','--manifest-path',str(m)],d)
 c,a=run(f'privacy-{n}-negative',['cargo','check','--offline','--locked','--manifest-path',str(m)],d)
 assert c!=0 and 'E0616' in (a/'stderr').read_text()
 positive=body.replace('stack.intervals', 'stack.intervals()').replace('chord.voices','chord.voices()')
 # Review source after deterministic replacement; do not mask unrelated errors.
 (d/'negative.rs').write_text(body);(d/'src/main.rs').write_text('fn main() {\n'+positive+'\n}\n')
 c,a=run(f'privacy-{n}-positive',['cargo','run','--offline','--locked','--manifest-path',str(m)],d)
 if c:print('POSITIVE FAILED',n,flush=True)
print('FENCES FINISHED',len(records),sum(x['exit']!=0 for x in records),flush=True)
