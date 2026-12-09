import pathlib,subprocess,json,os,time
home=pathlib.Path(__file__).resolve().parent
source=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
env=dict(os.environ,CARGO_TARGET_DIR='/tmp/mt-rs-cdc-review-target')
results=[]
def run(name,args,cwd=source,expected=0):
 start=time.time()
 with (home/(name+'.log')).open('w') as log:
  p=subprocess.run(args,cwd=cwd,env=env,stdout=log,stderr=subprocess.STDOUT)
 row=dict(name=name,command=args,cwd=str(cwd),exit=p.returncode,expected=expected,seconds=round(time.time()-start,2))
 results.append(row);(home/'checks.json').write_text(json.dumps(results,indent=2)+'\n');print(json.dumps(row),flush=True)
 return p.returncode
consumer=home/'public-consumer'
for profile in [[],['--release']]:
 run('boundaries-'+('release' if profile else 'debug'),['cargo','run','--manifest-path',str(consumer/'Cargo.toml'),'--offline','--bin','boundaries']+profile)
run('public-contracts',['cargo','run','--manifest-path',str(consumer/'Cargo.toml'),'--offline','--bin','contracts'])
run('private-fields',['cargo','check','--manifest-path',str(consumer/'Cargo.toml'),'--offline','--bin','privacy'],expected=101)
for flags,label in [(['--no-default-features'],'no-default'),(['--no-default-features','--features','midi'],'midi'),(['--no-default-features','--features','serde'],'serde'),(['--all-features'],'all-features')]:
 run('features-'+label,['cargo','test','-p','music-comp-mt','--offline']+flags)
run('release-contract',['cargo','test','-p','music-comp-mt','--test','tests','--release','--all-features','--offline','quintal::test_stack_contract'])
run('lint',['make','lint']);run('docs',['make','docs'])
for n in range(4,9):run('readme-'+str(n),['cargo','run','--manifest-path',str(consumer/'Cargo.toml'),'--offline','--bin','readme_'+str(n)])
for ex,args in [('farthest',[]),('geodesic',['--start-orbit','Q777','--start-pitch','C3','--end-orbit','Q686','--end-pitch','C3','--allow-inversions']),('harmonize_melody',[]),('oth_ridge_verify',[]),('distance_matrix',[])]:
 run('example-'+ex,['cargo','run','-p','music-comp-mt','--example',ex,'--offline','--']+args)
(home/'one-orbit.txt').write_text('Q777\n')
for label,extra,expected in [('a7-root',[],0),('a7-inversion',['--inversion','1'],1)]:
 out=home/(label+'.mid')
 assert not out.exists(),str(out)
 run(label,['cargo','run','-p','music-comp-mt','--example','orbit_progression','--offline','--','--input',str(home/'one-orbit.txt'),'--root-pitch','A7','--export-midi',str(out)]+extra,expected=expected)
 print(label,'output_exists',out.exists(),flush=True)
(home/'process-files.json').write_text(json.dumps({'root_exists':(home/'a7-root.mid').exists(),'failed_inversion_exists':(home/'a7-inversion.mid').exists()},indent=2)+'\n')
