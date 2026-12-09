import os,subprocess,json,hashlib,datetime,time
from pathlib import Path
H=Path(__file__).resolve().parent
S=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
T='/tmp/mt-rs-cdc-review-target'
P=json.loads((H.parent/'root-candidate/root-candidate-iteration-1.json').read_text())
def state():
    bad=[]
    for r in P['source_files']:
        b=(S/r['path']).read_bytes()
        if len(b)!=r['bytes'] or hashlib.sha256(b).hexdigest()!=r['sha256']:bad.append(r['path'])
    lock=hashlib.sha256((S/'Cargo.lock').read_bytes()).hexdigest()
    index=subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S,text=True)
    head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=S,text=True).strip()
    assert not bad and lock==P['cargo_lock_sha256'] and not index and head==P['baseline_commit'],(bad,lock,index,head)
    return {'root_tree':P['source_tree_sha256'],'inputs':165,'mismatches':bad,'lock':lock,'index':index,'head':head}
def stamp():return datetime.datetime.now(datetime.timezone.utc).isoformat()
commands=[
 ['cargo','test','--workspace','--all-features','--locked'],
 ['cargo','test','-p','music-comp-mt','--no-default-features','--locked'],
 ['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked'],
 ['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked'],
 ['cargo','test','-p','music-comp-mt','--all-features','--locked'],
 ['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','parser_contract'],
 ['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','--release','parser_contract'],
 ['cargo','test','-p','music-comp-mt-cli','--locked','--test','cli_tests','--release'],
 ['make','lint'],['make','docs'],
 ['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']]
env=dict(os.environ,CARGO_TARGET_DIR=T)
for v in [['cargo','--version'],['rustc','--version']]:
 r=subprocess.run(v,cwd=S,env=env,capture_output=True,text=True);print(r.stdout.strip(),flush=True)
results=[]
for n,cmd in enumerate(commands,1):
 stem=f'native-{n:02d}';before=state();start=stamp();print('START',n,cmd,flush=True)
 with (H/(stem+'.stdout')).open('wb') as out,(H/(stem+'.stderr')).open('wb') as err:
  r=subprocess.run(cmd,cwd=S,env=env,stdout=out,stderr=err)
 end=stamp();after=state();receipt={'argv':cmd,'cwd':str(S),'target':T,'start_utc':start,'end_utc':end,'exit':r.returncode,'before':before,'after':after,'stdout_sha256':hashlib.sha256((H/(stem+'.stdout')).read_bytes()).hexdigest(),'stderr_sha256':hashlib.sha256((H/(stem+'.stderr')).read_bytes()).hexdigest()}
 (H/(stem+'.json')).write_text(json.dumps(receipt,indent=2)+'\n');results.append(receipt);(H/'native-summary.json').write_text(json.dumps(results,indent=2)+'\n')
 print('END',n,'exit',r.returncode,flush=True)
print('ALL_NATIVE_PROCESSES_COMPLETE',flush=True)
