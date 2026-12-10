import json, subprocess
from pathlib import Path
ROOT=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
T=Path('/private/tmp/mt-rs-slice14-cc-target'); RUNNER=T/'run-native.py'; C=T/'consumers-final-privacy-20261210T213000Z'
lines=(ROOT/'README.md').read_text().splitlines(); blocks=[]; i=0
while i<len(lines):
 if lines[i].startswith('```compile_fail'):
  start=i+1; j=start
  while j<len(lines) and not lines[j].startswith('```'): j+=1
  blocks.append((i+1,'\n'.join(lines[start:j])))
  i=j
 i+=1
print('privacy fixtures',len(blocks))
results=[]
for n,(line,body) in enumerate(blocks,1):
 name=f'privacy-e0616-{n}-readme-line-{line}'; d=C/name; (d/'src').mkdir(parents=True,exist_ok=True)
 (d/'src/main.rs').write_text('fn main() {\n'+body+'\n}\n')
 m=d/'Cargo.toml'; m.write_text(f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\nmusic-comp-mt = {{ path = "{ROOT / "crates/mt"}" }}\n')
 for tag,argv in [('lock',['cargo','+1.100.1','generate-lockfile','--offline','--manifest-path',str(m)]),('check',['cargo','+1.100.1','check','--offline','--manifest-path',str(m),'--locked'])]:
  args=['python3',str(RUNNER),'--name',f'{name}-{tag}','--cwd',str(d),'--target',str(T/'cargo-target/final-privacy-20261210T213000Z'),'--',*argv]
  result=subprocess.run(args)
  if tag=='lock' and result.returncode: raise SystemExit(f'lockgen failed: {name}')
  if tag=='check': results.append((name,line,result.returncode))
print(json.dumps([{'name':n,'line':l,'cargo_check_exit':code} for n,l,code in results],indent=2))
