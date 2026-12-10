import hashlib,json,os,re,shutil
from pathlib import Path
from run_native import OUT,SOURCE,TARGET,run
pin=json.loads((OUT.parent/'root-candidate-iteration-2.json').read_text())
copy=OUT/'faithful-source-copy';copy.mkdir()
for f in pin['source_files']:
 b=(SOURCE/f['path']).read_bytes();assert len(b)==f['bytes'] and hashlib.sha256(b).hexdigest()==f['sha256']
 p=copy/f['path'];p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b)
assert len(list(x for x in copy.rglob('*') if x.is_file()))==182
(OUT/'copy-before-generated.json').write_text(json.dumps({'files':pin['source_files'],'all_182_exact':True,'no_git_metadata':not (copy/'.git').exists()},indent=2))
run('copy-cli-build',['cargo','build','--offline','--locked','-p','music-comp-mt-cli','--manifest-path',str(copy/'Cargo.toml')],copy)
# Getter control: the first correction compared an Interval to integer 2.
d=OUT/'privacy/2';p=d/'src/main.rs';shutil.copyfile(p,d/'second-positive-construction.rs');p.write_text(p.read_text().replace('scale.intervals()[0], 2','scale.intervals()[0].semitone_count, 2'))
run('privacy-2-positive-final',['cargo','run','--offline','--locked','--manifest-path',str(d/'Cargo.toml')],d)
lines=(copy/'docs/skills/library/guides/11-cli-and-midi-examples.md').read_text().splitlines();i=0;blocks=[]
while i<len(lines):
 if lines[i]=='```sh':
  j=i+1
  while lines[j]!='```':j+=1
  body='\n'.join(lines[i+1:j])+'\n';m=re.search(r'G11-(\d)',body)
  if m:blocks.append((int(m[1]),i+1,body))
  i=j
 i+=1
assert len(blocks)==8
shells=OUT/'shells';shells.mkdir();tmp=OUT/'g11-tmp';tmp.mkdir()
env={'PATH':TARGET+'/debug:'+os.environ['PATH'],'TMPDIR':str(tmp),'CARGO_NET_OFFLINE':'true'}
for n,line,body in blocks:
 p=shells/f'g11-{n}.sh';p.write_text(body);run(f'g11-{n}',['/bin/bash','-euo','pipefail',str(p)],copy,extra=env)
for name,args in [('g01-scale',['scale','C','Ionian']),('g01-orbits',['oth','orbits'])]:run(name,['cargo','run','-p','music-comp-mt-cli','--locked','--',*args],copy,extra={'CARGO_NET_OFFLINE':'true'})
# Permitted read-only discovery only, no status/diff/rev-parse/fetch.
for name,args in [('refs',['for-each-ref','--format=%(refname)','refs/heads','refs/remotes']),('worktrees',['worktree','list']),('history',['log','--oneline','--all','--','docs/skills/library','README.md'])]:run('g12-'+name,['git',*args])
c,a=run('g12-planning-tree',['git','ls-tree','--name-only','refs/heads/planning']);assert c==0
assert 'project07-rust-audit-and-release' in (a/'stdout').read_text()
for name,p in [('agents','AGENTS.md'),('project','project07-rust-audit-and-release/project-plan.md')]:run('g12-planning-'+name,['git','show','refs/heads/planning:'+p])
print('SHELLS FINISHED',flush=True)
run('tool-rustc-stable',['rustc','--version','--verbose'])
run('tool-cargo-stable',['cargo','--version','--verbose'])
run('tool-rustc-msrv',['rustc','--version','--verbose'],toolchain='1.91.0')
run('tool-cargo-msrv',['cargo','--version','--verbose'],toolchain='1.91.0')
run('tool-llvm-cov',['/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin/cargo-llvm-cov','--version'])
run('creator-validator',['/Users/oubiwann/lab/billosys/ai-engineering/.venv/bin/python','/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/.system/skill-creator/scripts/quick_validate.py',str(SOURCE/'docs/skills/library')])
