import pathlib,json,hashlib,subprocess,datetime,re,ast,collections
E=pathlib.Path(__file__).resolve().parent;L=E.parents[1];A=L.parent;S=pathlib.Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x');P=A.parents[1]
def sha(b):return hashlib.sha256(b).hexdigest()
def old(p):return subprocess.check_output(['git','show','4871c6b139049f1cfab44511aa5a909f176bfcb1:'+p],cwd=S)
root=json.loads((L/'artifacts/root-candidate/root-candidate-iteration-2.json').read_text());protected=[]
for x in root['source_files']:
 b=(S/x['path']).read_bytes();assert len(b)==x['bytes'] and sha(b)==x['sha256']
 if x['path'] not in root['changed_paths']:assert old(x['path'])==b;protected.append(x['path'])
assert len(protected)==162
frozen=json.loads((L/'artifacts/root-correction-freeze.json').read_text())
for x in frozen['files']:
 b=(L/x['path']).read_bytes();assert sha(b)==x['sha256'] and len(b)==x['bytes'],x['path']
assert len(frozen['files'])==50
f='crates/mt/src/set_class/mod.rs';o=old(f);n=(S/f).read_bytes();os=o.index(b'    /// Most compact');ns=n.index(b'    /// Return the canonical');oe=o.index(b'    /// Lexicographically');ne=n.index(b'    /// Lexicographically');assert o[:os]==n[:ns] and o[oe:]==n[ne:]
for f in ['README.md','crates/mt/tests/set_class/test_set_class.rs']:
 diff=subprocess.check_output(['git','diff','--numstat','--',f],cwd=S).decode().split();assert diff[1]=='0'
fixture=S/'crates/mt/tests/set_class/normal_order_expected.json';b=fixture.read_bytes();assert len(b)==376425 and sha(b)=='e299d9ee2725337bcc557ebed19c9745a7e2d9109a5608f99186c71df3eac26b';assert b==(A/'artifacts/root-set-normal-order/proposed-4096-oracle.json').read_bytes()
d=json.loads(b);assert set(d)=={'definition','cases'} and len(d['cases'])==4096
# Independent unwrapped-cycle mathematical expectation; no production invocation.
def rotations(pcs):
 if not pcs:return [(0,(),0,())]
 s=sorted(pcs);u=s+[p+12 for p in s];r=[]
 for i in range(len(s)):
  seq=u[i:i+len(s)];off=tuple(x-seq[0] for x in seq);r.append((off[-1],off,seq[0]%12,tuple(x%12 for x in seq)))
 return r
def prime(pcs):
 r=[]
 for orient in [pcs,sorted((-p)%12 for p in pcs)]:
  a=rotations(orient);span=min(x[0] for x in a);r.extend(x[1] for x in a if x[0]==span)
 return list(min(r))
forte={tuple(map(int,pcs.split(','))):name for pcs,name in re.findall(r'\(&\[([\d, ]+)\], "([^"]+)"\)',(S/'crates/mt/src/set_class/forte.rs').read_text())};assert len(forte)==41
native=(A/'artifacts/root-set-normal-order/actual-4096.log').read_text().splitlines();assert len(native)==4096
cards=[set() for _ in range(13)];labels=collections.Counter();changes=0
for mask,(row,prev) in enumerate(zip(d['cases'],native)):
 assert set(row)=={'mask','normal','prime','interval_vector'} and type(row['mask']) is int and row['mask']==mask
 pcs=[i for i in range(12) if mask>>i&1];N=list(min(rotations(pcs))[3]);PF=prime(pcs);V=[0]*6
 for i,x in enumerate(pcs):
  for y in pcs[i+1:]:V[min(y-x,12-y+x)-1]+=1
 assert (N,PF,V)==(row['normal'],row['prime'],row['interval_vector'])
 assert sum(V)==len(pcs)*(len(pcs)-1)//2
 m,nf,pf,iv,label=prev.split('|');assert int(m)==mask and ast.literal_eval(pf)==PF and ast.literal_eval(iv)==V;changes+=ast.literal_eval(nf)!=N
 expected_label=forte.get(tuple(PF));assert label==('None' if expected_label is None else 'Some('+json.dumps(expected_label)+')')
 cards[len(pcs)].add(tuple(PF));labels['Some' if expected_label else 'None']+=1
assert changes==639 and [len(c) for c in cards]==[1,1,6,12,29,38,50,38,29,12,6,1,1]
paths=sorted(x['path'] for x in root['source_files'] if x['path'].endswith(('.rs','.md')));assert len(paths)==150
pat=r'\b(?:normal_form|prime_form|interval_vector|forte_number|PitchClassSet)\b';argv=['rg','--no-ignore','--hidden','-n','--with-filename','--no-heading','--color','never','--',pat,*paths];start=datetime.datetime.now(datetime.timezone.utc).isoformat();r=subprocess.run(argv,cwd=S,capture_output=True);assert r.returncode==0 and r.stderr==b''
(E/'query.stdout').write_bytes(r.stdout);(E/'query.stderr').write_bytes(r.stderr)
assert sorted(r.stdout.splitlines())==sorted((L/'artifacts/cc08-query-final.stdout').read_bytes().splitlines())
rows=[s.split(':',2) for s in r.stdout.decode().splitlines()];assert len(rows)==128 and len(set(x[0] for x in rows))==7
classes={p:[] for p in sorted(set(x[0] for x in rows))}
for p,line,text in rows:classes[p].append({'line':int(line),'text':text})
for f in ['closing-report.md','artifacts/execution.log']:
 v=subprocess.check_output(['git','show','c842d5c0ed5d06249d4d95705b6b618b78f7ce15:'+str((L/f).relative_to(P))],cwd=P);assert (L/f).read_bytes().startswith(v)
def fields(txt):return ['|'.join(x.split('|')[:6]) for x in txt.splitlines() if re.match(r'^\| S\d+ \|',x)]
assert fields((L/'ledger.md').read_text())==fields(subprocess.check_output(['git','show','18c063741d961810f4c71770112c82c8a77a61af:'+str((L/'ledger.md').relative_to(P))],cwd=P).decode())
out={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'all166_tuples_exact':True,'all162_protected_inputs_equal_HEAD':True,'normal_form_doc_body_only_production_change':True,'public_test_and_README_diffs_purely_additive':True,'all50_Root_frozen_record_hashes_exact':True,'original_CC_close_log_full_prefixes_preserved':True,'all9_original_first5_exact':True,'fixture':{'bytes':len(b),'sha256':sha(b),'all4096_independent_normals_primes_vectors_exact':True,'independent_method':'unwrapped contiguous circular rotations; minimum-span offsets in two orientations; unordered pair distances, no production outputs used as expectations','historical_Root_native_authorship':'all4096 at89 remains Root execution, compared mathematically here, not rerun/relabeled','normal_changes_vs_historical':changes,'prime_vector_label_mismatches_vs_historical':0,'prime_cardinality_counts':[len(c) for c in cards],'lookup_entries':len(forte),'optional_labels':dict(labels),'scope':'complete trichord/tetrachord table compatibility, not external catalog certification or a universal normal convention'},'query':{'argv':argv,'cwd':str(S),'started_utc':start,'exit':r.returncode,'stderr_sha256':sha(r.stderr),'stdout_sha256':sha(r.stdout),'rows':len(rows),'paths':len(classes),'full_row_equality_to_doer':True,'all_matching_lines_by_path':classes,'classification':{'README.md':'set teaching/current public example only','crates/mt-cli/src/cli.rs':'modes/orbits/export Forte consumers; prime_form DTO is unchanged representative-valued RUST011','crates/mt/src/quintal/modes.rs':'protected Forte helper and existing positive test','crates/mt/src/set_class/forte.rs':'protected lookup input/entry loop','crates/mt/src/set_class/mod.rs':'set/normal/prime/vector/serde/private controls','crates/mt/tests/quintal/test_modes.rs':'protected Q777 Forte assertion','crates/mt/tests/set_class/test_set_class.rs':'preserved raw/serde/musical and added literals/finite/41/14 typed controls'}}}
(E/'static-checks.json').write_text(json.dumps(out,indent=2)+'\n');print('all166/162/50/prefix/first5 checks pass; all4096 independent mathematical rows pass; query128/7 exact')
