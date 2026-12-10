import pathlib,subprocess,datetime,json,hashlib,os,re,tempfile,shutil
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T='/private/tmp/mt-rs-cdc08-target';env=dict(os.environ,CARGO_TARGET_DIR=T)
def sha(b):return hashlib.sha256(b).hexdigest()
b=(S/'README.md').read_bytes();assert sha(b)=='bc9367e2bef273201be0591f6d32b09863e31d8e4a83cb24bd1d35184ee8cca3'
fences=[]
for m in re.finditer(rb'^```([^\n]*)\n(.*?)^```[^\n]*\n?',b,re.M|re.S):
 tag=m.group(1).decode();
 if tag=='rust' or 'compile_fail' in tag:fences.append({'tag':tag,'line':b[:m.start()].count(b'\n')+1,'end_line':b[:m.end()].count(b'\n'),'body':m.group(2).decode(),'body_sha256':sha(m.group(2)),'raw_sha256':sha(m.group(0))})
assert len(fences)==16 and sum('compile_fail' in f['tag'] for f in fences)==2
X=pathlib.Path(tempfile.mkdtemp(prefix='mt-rs-cdc08-public-',dir='/private/tmp'));(X/'src/bin').mkdir(parents=True)
(X/'README.md').write_bytes(b);(X/'Cargo.toml').write_text('[package]\nname="mt-cdc08-public"\nversion="0.0.0"\nedition="2021"\n[workspace]\n[dependencies]\nmusic-comp-mt={path="'+str(S/'crates/mt')+'",features=["midi","serde"]}\n');(X/'src/lib.rs').write_text('#![doc = include_str!("../README.md")]\n')
neg=[f for f in fences if 'compile_fail' in f['tag']]
for i,f in enumerate(neg,1):
 body=f['body'];(X/f'src/bin/privacy_{i}.rs').write_text('fn main(){\n'+body+'\n}\n')
 positive=body.replace('chord.root;','chord.root();') if i==1 else body.replace('scale.intervals[0] = scale.intervals[1];','let _intervals = scale.intervals();').replace('let mut scale =','let scale =')
 assert positive!=body;(X/f'src/bin/getter_{i}.rs').write_text('fn main(){\n'+positive+'\n}\n')
(E/'readme-inputs.json').write_text(json.dumps({'source_sha256':sha(b),'bytes':len(b),'fences':fences,'external_workspace':str(X),'features':['midi','serde'],'method':'actual full Source README byte snapshot as external crate docs; every full fence; direct complete privacy bodies plus positive getter controls'},indent=2)+'\n')
res=[]
def run(label,a,cwd,expected=0,source=None):
 before=sha(source.read_bytes()) if source else None; t=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run(a,cwd=cwd,env=env,capture_output=True);(E/(label+'.stdout')).write_bytes(r.stdout);(E/(label+'.stderr')).write_bytes(r.stderr)
 z={'label':label,'argv':a,'cwd':str(cwd),'CARGO_TARGET_DIR':T,'started_utc':t,'ended_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':r.returncode,'expected_exit':expected,'stdout_sha256':sha(r.stdout),'stderr_sha256':sha(r.stderr)}
 if source:
  z['actual_fixture_sha256_before_invocation']=before;assert sha(source.read_bytes())==before
 res.append(z);(E/'public-results.json').write_text(json.dumps(res,indent=2)+'\n');print(json.dumps(z),flush=True);assert r.returncode==expected,(label,r.stderr.decode());return r
run('consumer-lock',['cargo','generate-lockfile','--offline'],X)
run('readme-whole',['cargo','test','--doc','--manifest-path',str(X/'Cargo.toml'),'--locked','--offline','--','--test-threads=1'],X)
for i in [1,2]:
 r=run(f'privacy-{i}',['cargo','check','--manifest-path',str(X/'Cargo.toml'),'--locked','--offline','--bin',f'privacy_{i}'],X,101,X/f'src/bin/privacy_{i}.rs');assert b'E0616' in r.stderr and (b'root' if i==1 else b'intervals') in r.stderr
 run(f'getter-{i}',['cargo','run','--manifest-path',str(X/'Cargo.toml'),'--locked','--offline','--bin',f'getter_{i}'],X,0,X/f'src/bin/getter_{i}.rs')
expected={'Q777':'4-23','Q767':'4-8','Q787':'4-26','Q676':'4-9','Q686':'4-25','Q878':'4-17','Q868':'4-21','Q776':'4-16','Q877':'4-22','Q867':'4-z15','Q876':'4-18','Q788':'4-19','Q786':'4-27','Q688':'4-24'};exports={}
for profile in ['debug','release']:
 for name,args in [('orbits',['oth','orbits']),('modes',['oth','modes','--orbit','Q777']),('export',['oth','export'])]:
  a=['cargo','run','--locked','-p','music-comp-mt-cli']+(['--release'] if profile=='release' else [])+['--',*args];r=run('cli-'+profile+'-'+name,a,S)
  if name=='orbits':
   pairs=re.findall(r'Q\(\s*(\d)\s*,\s*(\d)\s*,\s*(\d)\s*\).*?\((4-[z\d]+)\)',r.stdout.decode());actual={'Q'+a+b+c:v for a,b,c,v in pairs};assert len(pairs)==14 and actual==expected,(pairs,actual)
  elif name=='modes':assert b'4 distinct modes' in r.stdout and b'Forte: 4-23' in r.stdout and len(re.findall(rb'^  M\d',r.stdout,re.M))==4
  else:
   data=json.loads(r.stdout);orbits=[o for c in data['clusters'] for o in c['orbits']];assert len(orbits)==14 and {o['quintal_label']:o['forte'] for o in orbits}==expected;assert data['meta']['total_orbits']==14 and data['meta']['total_modes']==52 and sum(len(o['modes']) for o in orbits)==52
   q=next(o for o in orbits if o['quintal_label']=='Q777');assert q['prime_form']==[0,2,7,9];exports[profile]={'full_payload_sha256':sha(r.stdout),'orbits':len(orbits),'modes':sum(len(o['modes']) for o in orbits),'all14_labels':True,'version':data['meta']['version'],'known_RUST011_representative_prime_field':q['prime_form']}
assert exports['debug']['full_payload_sha256']==exports['release']['full_payload_sha256']
(E/'public-readback.json').write_text(json.dumps({'external_workspace':str(X),'readme_fences':16,'runnable':14,'expected_privacy':2,'exports':exports,'source_lock_after':sha((S/'Cargo.lock').read_bytes())},indent=2)+'\n')
shutil.copytree(X,E/'readme-consumer',ignore=shutil.ignore_patterns('target'))
