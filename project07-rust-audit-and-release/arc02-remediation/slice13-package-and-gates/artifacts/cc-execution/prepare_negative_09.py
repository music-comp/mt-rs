#!/usr/bin/env python3
"""Prepare one preserved input variant for the real Make/Cargo gate specimens."""
import hashlib,json,shutil,sys,uuid
from pathlib import Path
BASE=Path('/private/tmp/mt-rs-slice13-cc-target/negative-control-0.9.4')
PROBE=BASE/'probe'; ART=Path(__file__).parent/'negative-control-0.9.4'
prod='pub fn choose(x: u8) -> u8 {\n    match x {\n'+''.join(f'        {n} => {n},\n' for n in range(20))+'        _ => 255,\n    }\n}\n'
name=sys.argv[1]
unit=name.endswith('-unit')
base_name=name[:-5] if unit else name
if base_name=='compile-error':
 lib=prod+'\ncompile_error!("intentional native gate compile control");\n'
 test='#[test]\nfn unreachable_after_compile_error() {}\n'
elif base_name=='misleading-summary':
 lib=prod
 test='''#[test]
fn real_test_prints_misleading_summary_then_fails() {
    println!("TOTAL 1 0 100.00% 1 0 100.00% 1 0 100.00%");
    panic!("intentional real native gate failing-test control");
}
'''
elif base_name=='low-lines':
 lib=prod
 test='''#[test]
fn real_low_coverage_control() {
    assert_eq!(probe::choose(0), 0);
}
'''
elif base_name=='passing-lines':
 lib=prod
 test='''#[test]
fn real_passing_coverage_control() {
    for n in 0..=21 {
        assert_eq!(probe::choose(n), if n < 20 { n } else { 255 });
    }
}
'''
else: raise SystemExit('unknown case '+name)
if unit:
    test=test.replace('probe::choose','choose')
    lib=prod+'\n#[cfg(test)]\nmod gate_control {\n    use super::choose;\n'+''.join('    '+line for line in test.splitlines(keepends=True))+'}\n'
    test='unit-test-module embedded in src/lib.rs; see probe_src_lib.rs'
case=ART/(name+'-'+uuid.uuid4().hex[:8]); case.mkdir(parents=True,exist_ok=False)
(case/'probe').mkdir(); (case/'probe_src_lib.rs').write_text(lib); (case/'probe_test.rs').write_text(test)
for rel,dst in [('Cargo.toml','root-Cargo.toml'),('probe/Cargo.toml','probe-Cargo.toml'),('Cargo.lock','Cargo.lock'),('Makefile','Makefile')]: shutil.copyfile(BASE/rel,case/dst)
(PROBE/'src/lib.rs').write_text(lib)
(PROBE/'tests').mkdir(exist_ok=True)
if unit:
    old=PROBE/'tests/gate.rs'
    if old.exists(): old.unlink()
else:
    (PROBE/'tests/gate.rs').write_text(test)
meta={'case':name,'production_choose_sha256':hashlib.sha256(prod.encode()).hexdigest(),'lib_sha256':hashlib.sha256(lib.encode()).hexdigest(),'test_sha256':hashlib.sha256(test.encode()).hexdigest(),'make_sha256':hashlib.sha256((BASE/'Makefile').read_bytes()).hexdigest(),'lock_sha256':hashlib.sha256((BASE/'Cargo.lock').read_bytes()).hexdigest(),'target':'/private/tmp/mt-rs-slice13-cc-target/coverage-llvm-cov-0.9.4/native-gate','toolchain':'1.100.1','argv':['make','coverage-check'],'cwd':str(BASE)}
(case/'input.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps(meta,sort_keys=True))
