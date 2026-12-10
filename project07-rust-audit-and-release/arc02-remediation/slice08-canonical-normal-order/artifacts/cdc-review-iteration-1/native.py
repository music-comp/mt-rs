import pathlib,json,hashlib,subprocess,datetime,os
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T='/private/tmp/mt-rs-cdc08-target'
def sha(b):return hashlib.sha256(b).hexdigest()
def guard():
 d=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-2.json').read_text())
 for x in d['source_files']:
  b=(S/x['path']).read_bytes();assert sha(b)==x['sha256'] and len(b)==x['bytes'],x['path']
 assert sha((S/'Cargo.lock').read_bytes())==d['cargo_lock_sha256']
 for a,expected in [(['rev-parse','HEAD'],d['baseline_commit']),(['branch','--show-current'],d['branch']),(['diff','--cached','--name-only'],'')]:assert subprocess.check_output(['git',*a],cwd=S).decode().strip()==expected
 assert subprocess.check_output(['git','ls-files','--others','--exclude-standard'],cwd=S).decode().splitlines()==['crates/mt/tests/set_class/normal_order_expected.json']
 return {'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'all166_exact':True,'tree':d['source_tree_sha256'],'patch':d['overlay_patch_sha256'],'lock':d['cargo_lock_sha256'],'index_empty':True,'extra_inputs':False}
(E/'source-before.json').write_text(json.dumps(guard(),indent=2)+'\n')
cmds=[['cargo','test','--workspace','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','midi','--locked'],['cargo','test','-p','music-comp-mt','--no-default-features','--features','serde','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','normal_order_contract'],['cargo','test','-p','music-comp-mt','--all-features','--locked','--test','tests','--release','normal_order_contract'],['make','lint'],['make','docs'],['cargo','llvm-cov','--workspace','--all-features','--locked','--summary-only','--fail-under-lines','90']]
env=dict(os.environ,CARGO_TARGET_DIR=T);res=[]
for i,a in enumerate(cmds,1):
 t=datetime.datetime.now(datetime.timezone.utc).isoformat();o=E/f'gate-{i:02}.stdout';e=E/f'gate-{i:02}.stderr'
 with o.open('wb') as out,e.open('wb') as err:r=subprocess.run(a,cwd=S,env=env,stdout=out,stderr=err)
 rec={'index':i,'argv':a,'cwd':str(S),'CARGO_TARGET_DIR':T,'started_utc':t,'ended_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':r.returncode,'stdout_sha256':sha(o.read_bytes()),'stderr_sha256':sha(e.read_bytes())};res.append(rec);(E/'native-results.json').write_text(json.dumps(res,indent=2)+'\n');print(json.dumps(rec),flush=True)
 if r.returncode:break
(E/'source-after-native.json').write_text(json.dumps(guard(),indent=2)+'\n')
