from pathlib import Path
import re, subprocess

root = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
repo = root
pin = 'ecc80f04ce99d32e7ec824848234ee6aff620756'
out = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice13-package-and-gates/artifacts/current-intake')
out.mkdir(parents=True, exist_ok=True)
paths = subprocess.run(['git','-C',str(repo),'ls-tree','-r','--name-only',pin],check=True,stdout=subprocess.PIPE).stdout.decode().splitlines()
(out/'tracked-paths.txt').write_text('\n'.join(paths)+'\n')
q1 = re.compile(r'cargo|Cargo|music-comp-mt|rust-version|MSRV|--locked|publish|coverage|llvm-cov|serde_json|crossbeam|rayon|midly|odm|LICENSE|README|include_(?:str|bytes)!|env!|CARGO_MANIFEST_DIR')
q2 = re.compile(r'#\[cfg|cfg_attr|feature\s*=|serde|midly|include_(?:str|bytes)!|CARGO_MANIFEST_DIR')
q3 = re.compile(r'Cargo|cargo|package|publish|rust-version|resolver|edition|midly|serde|coverage|odm|LICENSE|lock')
rows = {'q1': [], 'q2': [], 'q3': []}
for path in paths:
    body = subprocess.run(['git','-C',str(repo),'show',f'{pin}:{path}'],check=True,stdout=subprocess.PIPE).stdout
    if path.endswith(('.rs','.md')):
        for n, line in enumerate(body.decode(errors='replace').splitlines(),1):
            for key, pattern in (('q1',q1),('q2',q2)):
                if pattern.search(line): rows[key].append((path,n,line))
    q3_surface = (path in {'Cargo.toml','crates/mt/Cargo.toml','crates/mt-cli/Cargo.toml','.gitignore','Makefile','LICENSE','odm.toml','rust-toolchain.toml','README.md','CLAUDE.md','assets/ai/CLAUDE-CODE-COVERAGE.md'} or path.startswith('.github/workflows/'))
    if q3_surface:
        for n,line in enumerate(body.decode(errors='replace').splitlines(),1):
            if q3.search(line): rows['q3'].append((path,n,line))
for key, items in rows.items():
    (out/f'{key}.txt').write_text(''.join(f'{p}:{n}:{s}\n' for p,n,s in items))
    (out/f'{key}.json').write_text(__import__('json').dumps([{'path':p,'line':n,'text':s} for p,n,s in items],ensure_ascii=False,indent=2)+'\n')
    print(f'{key}: {len(items)} rows / {len(set(p for p,_,_ in items))} paths')
print(f'tree paths: {len(paths)}; rust+markdown: {sum(p.endswith((".rs",".md")) for p in paths)}')
print(f'Q3 surfaces: {sum((p in {"Cargo.toml","crates/mt/Cargo.toml","crates/mt-cli/Cargo.toml",".gitignore","Makefile","LICENSE","odm.toml","rust-toolchain.toml","README.md","CLAUDE.md","assets/ai/CLAUDE-CODE-COVERAGE.md"} or p.startswith(".github/workflows/")) for p in paths)}')
