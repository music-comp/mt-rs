import re, subprocess
from pathlib import Path
ROOT=Path('/private/tmp/mt-rs-slice14-cc-target/final-product-copy-20261210Tfinal02')
T=Path('/private/tmp/mt-rs-slice14-cc-target')
RUNNER=T/'run-native.py'; CARGO_TARGET=T/'cargo-target/g11-final-product-copy-20261210Tfinal02'; BINDIR=CARGO_TARGET/'debug'; TMP=T/'tmp/g11-final-product-copy-20261210Tfinal02'
TMP.mkdir(parents=True,exist_ok=True)
p=ROOT/'docs/skills/library/guides/11-cli-and-midi-examples.md'; lines=p.read_text().splitlines(); found=[]; i=0
while i<len(lines):
 if lines[i].startswith('```sh'):
  j=i+1
  while j<len(lines) and not lines[j].startswith('```'): j+=1
  body='\n'.join(lines[i+1:j])
  m=re.search(r'G11-(\d)',body)
  if m: found.append((int(m.group(1)),i+1,body))
  i=j
 i+=1
print('G11 shell exercises',len(found),[n for n,_,_ in found])
fail=[]
for n,line,body in found:
 cmd=['python3',str(RUNNER),'--name',f'g11-{n}-shell','--cwd',str(ROOT),'--target',str(CARGO_TARGET),'--extra-path',str(BINDIR),'--tmpdir',str(TMP),'--','/bin/bash','-euo','pipefail','-c',body]
 r=subprocess.run(cmd)
 print(f'G11-{n}: exit={r.returncode} from line {line}')
 if r.returncode: fail.append((n,line,r.returncode))
print('failures',fail)
raise SystemExit(1 if fail else 0)
