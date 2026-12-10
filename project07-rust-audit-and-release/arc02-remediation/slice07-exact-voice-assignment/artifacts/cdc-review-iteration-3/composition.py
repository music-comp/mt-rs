import pathlib,subprocess,json,hashlib,datetime,os,tempfile,shutil
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];A=L.parent;S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');T='/private/tmp/mt-rs-cdc07-import-target'
def sha(b):return hashlib.sha256(b).hexdigest()
X=pathlib.Path(tempfile.mkdtemp(prefix='mt-rs-cdc07-composition-',dir='/private/tmp'));(X/'src').mkdir()
inputs={}
for rel,expected in [('src/main.rs','984bb62a89501580c71f2260fade43637fd87b5a1a94c9c0f0cdc169a521e8b5'),('Cargo.toml','c056cd93f24749f68d570aa5c5954f1694340dcf21bd18608c1c2ae9650c18fd')]:
 b=(A/'artifacts/core-composition-consumer'/rel).read_bytes();assert sha(b)==expected;(X/rel).write_bytes(b);inputs[rel]={'bytes':len(b),'sha256':sha(b)}
assert str(S/'crates/mt') in (X/'Cargo.toml').read_text()
env=dict(os.environ,CARGO_TARGET_DIR=T,RUSTFLAGS='-D warnings');results=[]
def run(label,argv,marker=None):
 t=datetime.datetime.now(datetime.timezone.utc).isoformat();before={n:sha((X/n).read_bytes()) for n in inputs};r=subprocess.run(argv,cwd=X,env=env,capture_output=True);(E/(label+'.stdout')).write_bytes(r.stdout);(E/(label+'.stderr')).write_bytes(r.stderr)
 z={'label':label,'argv':argv,'cwd':str(X),'environment_overrides':{'CARGO_TARGET_DIR':T,'RUSTFLAGS':'-D warnings'},'started_utc':t,'ended_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':r.returncode,'stdout_sha256':sha(r.stdout),'stderr_sha256':sha(r.stderr),'input_hashes_before_invocation':before}
 results.append(z);(E/'composition-results.json').write_text(json.dumps(results,indent=2)+'\n');print(json.dumps(z),flush=True);assert r.returncode==0,(label,r.stderr.decode());assert before=={n:sha((X/n).read_bytes()) for n in inputs}
 if marker is not None:assert r.stdout.decode()==marker+'\n'
run('rustc-identity',['rustc','-Vv']);run('cargo-identity',['cargo','-V']);run('composition-lock',['cargo','generate-lockfile','--offline'])
for label,features,release,marker in [('default',None,False,'false serde=false'),('midi','midi',False,'true serde=false'),('serde','serde',False,'false serde=true'),('both','midi,serde',False,'true serde=true'),('both-release','midi,serde',True,'true serde=true')]:
 argv=['cargo','run','--locked','--offline','--no-default-features']+(['--features',features] if features else [])+(['--release'] if release else []);run('composition-'+label,argv,'core composition: midi='+marker)
shutil.copytree(X,E/'composition-consumer',ignore=shutil.ignore_patterns('target'))
(E/'composition-readback.json').write_text(json.dumps({'external_workspace':str(X),'input_files':inputs,'all105_literal_assertion_lines_retained':True,'all_five_actual_feature_profile_markers_exact':True,'own_lock_sha256':sha((X/'Cargo.lock').read_bytes()),'source_lock_after':sha((S/'Cargo.lock').read_bytes()),'strength':'Fresh parser/chord/spelling/absolute/descending/atomic/source/error/unique-rank/width/optional MIDI+serde interactions. Equal-sound ties remain separately retained original07 literal evidence; template does not newly assert them. Root author QA not counted.'},indent=2)+'\n')
