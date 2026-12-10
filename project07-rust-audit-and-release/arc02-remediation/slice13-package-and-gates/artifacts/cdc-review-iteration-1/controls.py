from review import *
import re, shutil
assert (HOME/'native-phase-complete.json').exists()
make=(SOURCE/'Makefile').read_bytes()
choose='pub fn choose(x: u8) -> u8 {\n    match x {\n'+''.join(f'        {n} => {n},\n' for n in range(20))+'        _ => 255,\n    }\n}\n'
variants=[('compile-error', 'compile_error!("intentional native gate compile control");\n'+choose),('misleading-failure',choose+'\n#[cfg(test)] mod tests { #[test] fn misleading_summary_control() { println!("TOTAL 1 0 100.00% 1 0 100.00% 1 0 100.00%"); panic!("intentional native gate test failure control"); } }\n'),('low',choose+'\n#[cfg(test)] mod tests { use super::choose; #[test] fn low_control() { assert_eq!(choose(0), 0); } }\n'),('high',choose+'\n#[cfg(test)] mod tests { use super::choose; #[test] fn high_control() { for n in 0..=21 { assert_eq!(choose(n), if n < 20 { n } else { 255 }); } } }\n')]
results=[]
for label,code in variants:
 root=HOME/'controls'/label;(root/'probe/src').mkdir(parents=True)
 (root/'Cargo.toml').write_text('[workspace]\nmembers = ["probe"]\nresolver = "2"\n');(root/'probe/Cargo.toml').write_text('[package]\nname = "probe"\nversion = "0.0.0"\nedition = "2021"\n');(root/'probe/src/lib.rs').write_text(code);(root/'Makefile').write_bytes(make)
 rec,d=run('control-'+label+'-lock',['cargo','generate-lockfile','--offline'],cwd=root,target=TARGET/'native-controls');assert rec['exit']==0
 rec,d=run('control-'+label,['make','coverage-check'],cwd=root,extra={'CARGO_INCREMENTAL':'0'},target=TARGET/'native-controls')
 out=(d/'stdout.log').read_text();err=(d/'stderr.log').read_text();text=out+err
 if label=='compile-error':assert rec['exit']!=0 and 'intentional native gate compile control' in err and not re.search(r'^TOTAL\s+\d',out,re.M)
 if label=='misleading-failure':assert rec['exit']!=0 and 'TOTAL 1 0 100.00%' in text and 'intentional native gate test failure control' in text and 'FAILED' in text
 metrics=None
 if label in ['low','high']:
  row=re.search(r'^TOTAL\s+(.*)$',out,re.M);assert row,out;fields=row[1].split();assert len(fields)>=9,fields
  total,missed,printed=int(fields[6]),int(fields[7]),float(fields[8].rstrip('%'));actual=100*(total-missed)/total;assert abs(actual-printed)<=0.0051
  assert 'test result: ok.' in text
  assert (actual<90 and rec['exit']!=0) if label=='low' else (actual>=90 and rec['exit']==0)
  metrics={'lines_total':total,'missed':missed,'covered':total-missed,'printed':printed,'calculated':actual}
 results.append({'control':label,'receipt':str(d/'receipt.json'),'Make_sha256':sha(make),'choose_sha256':sha(choose.encode()),'fixture_lock_sha256':sha((root/'Cargo.lock').read_bytes()),'metrics':metrics,'actual_discriminator_passed':True})
assert len({r['fixture_lock_sha256'] for r in results})==1
(HOME/'control-results.json').write_text(json.dumps(results,indent=2)+'\n')
for name in ['check','check-all','package-check','check-deps']:
 rec,d=run('make-dry-'+name,['make','-n',name]);assert rec['exit']==0
print('FOUR REAL CONTROLS PASSED',flush=True)
