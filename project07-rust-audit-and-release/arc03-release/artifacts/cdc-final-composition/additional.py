from pathlib import Path
import re
from native import HERE,OWN,run
# The public overview is an illustrative program, with intentionally unused tutorial values.
# It promises execution, not a warning-free README fence. Preserve the denied-warning attempt.
d=OWN/'readme-default'
run('readme-default-normal-warnings',['cargo','run','--locked','--manifest-path',str(d/'Cargo.toml')],d,extra={'RUSTFLAGS':''})
run('both-metadata',['cargo','metadata','--format-version','1','--locked','--manifest-path',str(OWN/'consumer/Cargo.toml')],OWN/'consumer')
run('default-metadata',['cargo','metadata','--format-version','1','--locked','--manifest-path',str(d/'Cargo.toml')],d)
g01=OWN/'g01-work';g01.mkdir()
orientation=(HERE/'remote-online/doc-orientation').read_text()
recipe=re.search(r'```sh\n(cargo install music-comp-mt-cli.*?\n)```',orientation,re.S).group(1);assert len(recipe.encode())==119
(g01/'g01.sh').write_text(recipe)
run('full-public-g01',['bash','-e',str(g01/'g01.sh')],g01)
run('client-audit',['cargo-audit','audit','--file',str(OWN/'consumer/Cargo.lock')],OWN/'consumer')
