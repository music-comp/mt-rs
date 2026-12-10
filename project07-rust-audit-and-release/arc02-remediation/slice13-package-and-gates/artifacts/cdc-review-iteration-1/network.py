from review import *
import sys
assert (HOME/'public-phase-complete.json').exists()
op=sys.argv[1]
if op=='audit':
 rec,d=run('audit-current',['cargo','audit','--file','Cargo.lock']);print('RECEIPT',d,flush=True);sys.exit(rec['exit'])
elif op in ['package-msrv','package-stable']:
 tc='1.91.0' if op=='package-msrv' else '1.100.1'
 rec,d=run(op,['cargo','+'+tc,'package','--workspace','--all-features','--locked'],toolchain=tc,target=TARGET/op);print('RECEIPT',d,flush=True);sys.exit(rec['exit'])
else:raise ValueError(op)
