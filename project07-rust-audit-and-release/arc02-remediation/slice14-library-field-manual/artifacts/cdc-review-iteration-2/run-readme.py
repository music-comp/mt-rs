import json,re
from run_native import OUT,SOURCE,CARGO,run
lines=(SOURCE/'README.md').read_text().splitlines();blocks=[];i=0
while i<len(lines):
 if lines[i].startswith('```'):
  tag=lines[i][3:];j=i+1
  while j<len(lines) and not lines[j].startswith('```'):j+=1
  if tag=='rust' or tag.startswith('compile_fail'):blocks.append((i+1,tag,'\n'.join(lines[i+1:j])+'\n'))
  i=j
 i+=1
assert len(blocks)==18 and sum(tag=='rust' for _,tag,_ in blocks)==16
results=[]
for n,(line,tag,body) in enumerate(blocks,1):
 d=OUT/'readme-consumers'/f'{n:02}-{line}';(d/'src').mkdir(parents=True);code=body
 if not re.search(r'\bfn\s+main\s*\(',code):code='fn main() -> Result<(), Box<dyn std::error::Error>> {\n'+code+'\nOk(())\n}\n'
 p=d/'src/main.rs';p.write_text(code);features=['midi'] if 'midi_pitch(' in body else []
 m=d/'Cargo.toml';m.write_text(f'[workspace]\n[package]\nname="review02-readme-{n}"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nmusic-comp-mt={{path="{SOURCE}/crates/mt",default-features=false,features={json.dumps(features)}}}\n')
 inputs=[m,d/'Cargo.lock',p];c,a=run(f'readme-{n:02}-lock',[str(CARGO),'generate-lockfile','--offline','--manifest-path',str(m)],d,inputs)
 assert c==0
 action='run' if tag=='rust' else 'check';c,a=run(f'readme-{n:02}-{action}',[str(CARGO),action,'--offline','--locked','--manifest-path',str(m)],d,inputs)
 r={'ordinal':n,'line':line,'tag':tag,'body':body,'features':features,'exit':c,'attempt':str(a)};results.append(r);(OUT/'readme-results.json').write_text(json.dumps(results,indent=2)+'\n')
 if tag=='rust':assert c==0
 else:
  assert c==101 and 'E0616' in (a/'stderr').read_text()
  # Preserve exact failing wrapped program; controls use the public getter.
  (d/'negative.rs').write_text(code)
  if 'chord.root;' in code:positive=code.replace('chord.root;','chord.root();')
  else:positive=code.replace('scale.intervals[0] = scale.intervals[1];','assert_eq!(scale.intervals()[0].semitone_count, 2);')
  assert positive!=code;p.write_text(positive)
  c,a=run(f'readme-{n:02}-positive',[str(CARGO),'run','--offline','--locked','--manifest-path',str(m)],d,inputs);assert c==0
run('rustc-identity',['rustc','--version','--verbose'],SOURCE)
run('cargo-identity',[str(CARGO),'--version','--verbose'],SOURCE)
print('README COMPLETE16 runnable/2 E0616/2 getter controls')
