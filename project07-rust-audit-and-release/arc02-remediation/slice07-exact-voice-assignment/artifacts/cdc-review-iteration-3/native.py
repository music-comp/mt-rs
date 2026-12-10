import pathlib,subprocess,json,hashlib,datetime,os
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T='/private/tmp/mt-rs-cdc07-import-target'
def sha(b):return hashlib.sha256(b).hexdigest()
def guard():
 d=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-4.json').read_text())
 for x in d['source_files']:
  b=(S/x['path']).read_bytes();assert len(b)==x['bytes'] and sha(b)==x['sha256'],x['path']
  if x['path']!=d['changed_paths'][0]:assert b==subprocess.check_output(['git','show',d['baseline_commit']+':'+x['path']],cwd=S)
 p=d['changed_paths'][0];old=subprocess.check_output(['git','show',d['baseline_commit']+':'+p],cwd=S);new=(S/p).read_bytes();expected=old.replace(b'use theory::voice_leading::{self, VoiceLeading, VoiceLeadingError, VoiceMovement};',b'#[cfg(feature = "serde")]\nuse theory::voice_leading::VoiceMovement;\nuse theory::voice_leading::{self, VoiceLeading, VoiceLeadingError};');assert expected==new;assert old[old.index(b'#[cfg(test)]'):]==new[new.index(b'#[cfg(test)]'):]
 assert sha((S/'Cargo.lock').read_bytes())==d['cargo_lock_sha256'];assert subprocess.check_output(['git','diff','--cached','--name-only'],cwd=S)==b'';assert subprocess.check_output(['git','ls-files','--others','--exclude-standard'],cwd=S)==b'';assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=S).decode().strip()==d['baseline_commit']
 return {'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'all166_exact':True,'all165_other_inputs_equal_accepted08_HEAD':True,'exact_literal_import_transformation':True,'complete_test_module_suffix_exact':True,'tree':d['source_tree_sha256'],'patch':d['overlay_patch_sha256'],'lock':d['cargo_lock_sha256'],'head':d['baseline_commit'],'index_empty_no_extra_inputs':True}
(E/'source-before.json').write_text(json.dumps(guard(),indent=2)+'\n')
cmds=[['cargo','fmt','--all','--','--check'],['cargo','clippy','-p','music-comp-mt','--no-default-features','--all-targets','--locked','--','-D','warnings'],['cargo','clippy','-p','music-comp-mt','--no-default-features','--features','midi','--all-targets','--locked','--','-D','warnings'],['cargo','clippy','-p','music-comp-mt','--no-default-features','--features','serde','--all-targets','--locked','--','-D','warnings'],['cargo','clippy','-p','music-comp-mt','--all-features','--all-targets','--locked','--','-D','warnings']]
r=[];env=dict(os.environ,CARGO_TARGET_DIR=T)
for i,a in enumerate(cmds,1):
 t=datetime.datetime.now(datetime.timezone.utc).isoformat();o=E/f'gate-{i:02}.stdout';e=E/f'gate-{i:02}.stderr'
 with o.open('wb') as out,e.open('wb') as err:p=subprocess.run(a,cwd=S,env=env,stdout=out,stderr=err)
 x={'index':i,'argv':a,'cwd':str(S),'CARGO_TARGET_DIR':T,'started_utc':t,'ended_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':p.returncode,'stdout_sha256':sha(o.read_bytes()),'stderr_sha256':sha(e.read_bytes())};r.append(x);(E/'native-results.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(x),flush=True)
 if p.returncode:break
(E/'source-after-native.json').write_text(json.dumps(guard(),indent=2)+'\n')
