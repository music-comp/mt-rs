import json,os,re,hashlib,shutil
from pathlib import Path
from run_native import OUT,SOURCE,TARGET,run
# Repair our own getter-control construction, retaining failed attempt source.
for n in [1,2]:
 d=OUT/'privacy'/str(n);p=d/'src/main.rs';shutil.copyfile(p,d/'first-positive-construction.rs')
 code=p.read_text()
 if n==1:code=code.replace('chord.root;','chord.root();')
 else:code=code.replace('scale.intervals[0] = scale.intervals[1];','assert_eq!(scale.intervals()[0], 2);')
 p.write_text(code)
 run(f'privacy-{n}-positive-corrected',['cargo','run','--offline','--locked','--manifest-path',str(d/'Cargo.toml')],d)
# Exact native workspace commands, no source mutations. Make's incidental read-only
# identity expansion is overridden to respect narrow Git-read authority.
for label,args in [('stable-make-test',['make','GIT_COMMIT=review-pin','GIT_BRANCH=release/0.7.x','test'])]:run(label,args,extra={'CARGO_NET_OFFLINE':'true'})
for features in ['', 'midi','serde','midi,serde']:
 args=['cargo','test','-p','music-comp-mt','--no-default-features','--locked','--manifest-path',str(SOURCE/'Cargo.toml')]
 if features:args+=['--features',features]
 run('stable-library-'+(features.replace(',','-') or 'empty'),args,extra={'CARGO_NET_OFFLINE':'true'})
for label,target in [('stable-lint','lint'),('stable-docs','docs'),('stable-coverage','coverage-check')]:
 env={'CARGO_NET_OFFLINE':'true'}
 if target=='coverage-check':env['PATH']='/private/tmp/mt-rs-cargo-llvm-cov-0.9.4/bin:'+os.environ['PATH']
 run(label,['make','GIT_COMMIT=review-pin','GIT_BRANCH=release/0.7.x',target],extra=env)
for features in ['', 'midi','serde','midi,serde']:
 args=['cargo','test','-p','music-comp-mt','--doc','--no-default-features','--locked','--manifest-path',str(SOURCE/'Cargo.toml')]
 if features:args+=['--features',features]
 run('msrv-doc-'+(features.replace(',','-') or 'empty'),args,toolchain='1.91.0',extra={'RUSTDOCFLAGS':'-D warnings','CARGO_NET_OFFLINE':'true'})
run('g12-focused',['cargo','test','-p','music-comp-mt','--all-features','--locked','--manifest-path',str(SOURCE/'Cargo.toml'),'--test','tests','harmonization_contract'],extra={'CARGO_NET_OFFLINE':'true'})
print('GATES FINISHED',flush=True)
