from pathlib import Path
import re,sys,json
from native import HERE,OWN,run
remote=HERE/'remote-online'
readme=(remote/'doc-readme').read_text()
program=re.search(r'```rust\n(.*?)```',readme,re.S).group(1)
d=OWN/'readme-default';(d/'src').mkdir(parents=True)
(d/'Cargo.toml').write_text('''[package]
name="mt-rs-higher-readme-default"
version="0.0.0"
edition="2021"
publish=false
[workspace]
[dependencies]
music-comp-mt={version="=0.7.0",default-features=false}
''');(d/'src/main.rs').write_text(program)
run('readme-lock',['cargo','generate-lockfile','--manifest-path',str(d/'Cargo.toml')],d)
run('readme-default',['cargo','run','--locked','--manifest-path',str(d/'Cargo.toml')],d)
run('both-metadata',['cargo','metadata','--format-version','1','--locked','--manifest-path',str(OWN/'consumer/Cargo.toml')],OWN/'consumer')
run('default-metadata',['cargo','metadata','--format-version','1','--locked','--manifest-path',str(d/'Cargo.toml')],d)
orientation=(remote/'doc-orientation').read_text()
recipe=re.search(r'```sh\n(cargo install music-comp-mt-cli.*?\n)```',orientation,re.S).group(1)
assert len(recipe.encode())==119
(OWN/'g01.sh').write_text(recipe)
run('full-public-g01',['bash','-e',str(OWN/'g01.sh')],OWN)
run('client-audit',['cargo-audit','audit','--file',str(OWN/'consumer/Cargo.lock')],OWN/'consumer')
