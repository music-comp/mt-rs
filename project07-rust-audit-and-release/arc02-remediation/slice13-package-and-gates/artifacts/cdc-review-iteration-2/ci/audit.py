from pathlib import Path
import re,json,hashlib,datetime
EVIDENCE=Path(__file__).resolve().parent
HEAD='f33747e9f96e1a4b25f1e85607b45bf239f3483e'
def plain(s):return re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',s)
def latest(pattern):return sorted(EVIDENCE.glob(pattern))[-1]
run=json.loads(latest('*-run/stdout.bin').read_bytes());jobs=json.loads(latest('*-jobs/stdout.bin').read_bytes())
assert run['head_sha']==HEAD and run['head_branch']=='release/0.7.x' and run['event']=='push'
expected={'Check & Lint','Coverage','Stable tests (ubuntu-latest)','Stable tests (windows-latest)','Stable tests (macos-26-intel)','MSRV 1.91.0 tests (ubuntu-latest)'}
assert {j['name'] for j in jobs['jobs']}==expected
history=jobs['jobs'];selected=[max([j for j in history if j['name']==name],key=lambda j:j.get('run_attempt',1)) for name in sorted(expected)]
assert len(selected)==6
assert len(history)==6 and run['run_attempt']==1
assert all(j['run_id']==48633754064 for j in history)
results=[]
for job in selected:
 if job['status']!='completed':results.append({'id':job['id'],'name':job['name'],'status':job['status'],'pending':True});continue
 if job['conclusion']!='success':
  results.append({'id':job['id'],'name':job['name'],'status':job['status'],'conclusion':job['conclusion'],'pending':True,'failed_actual_attempt':True});continue
 origins=[j for j in history if j['name']==job['name'] and j['conclusion']=='success' and all(j.get(k)==job.get(k) for k in ['started_at','completed_at','runner_id','runner_name']) and list(EVIDENCE.glob('*-job-'+str(j['id'])+'-logs/stdout.bin'))]
 assert origins,(job['name'],'actual execution log not fetched')
 origin=min(origins,key=lambda j:j.get('run_attempt',1));path=latest('*-job-'+str(origin['id'])+'-logs/stdout.bin');raw=path.read_bytes();text=plain(raw.decode('utf-8-sig'));lines=text.splitlines();stripped=[re.sub(r'^\d{4}-\d\d-\d\dT\S+Z\s?','',l) for l in lines]
 assert any(l.strip()==HEAD for l in stripped),(job['name'],'actual checkout SHA absent')
 groups=[]
 for i,line in enumerate(stripped):
  if line.startswith('##[group]'):groups.append((i,line.removeprefix('##[group]')))
 blocks=[{'title':title,'lines':stripped[i:(groups[n+1][0] if n+1<len(groups) else len(stripped))]} for n,(i,title) in enumerate(groups)]
 info={'id':job['id'],'actual_execution_job_id':origin['id'],'carried_forward_original_execution':origin['id']!=job['id'],'name':job['name'],'status':job['status'],'conclusion':job['conclusion'],'html_url':job['html_url'],'raw_log':str(path),'raw_sha256':hashlib.sha256(raw).hexdigest(),'actual_checkout_sha':HEAD}
 if 'tests (' in job['name'] or job['name'].startswith('MSRV'):
  tc='1.91.0' if job['name'].startswith('MSRV') else '1.100.1';cargo='cargo +1.91.0' if tc=='1.91.0' else 'cargo'
  cmds=[cargo+' test --workspace --all-features --locked',cargo+' test -p music-comp-mt --locked',cargo+' test -p music-comp-mt --no-default-features --features midi --locked',cargo+' test -p music-comp-mt --no-default-features --features serde --locked',cargo+' test -p music-comp-mt --no-default-features --features midi,serde --locked']
  tests=[b for b in blocks if b['title'].startswith('Run cargo') and re.search(r'\btest\b',b['title'])]
  assert [b['title'].removeprefix('Run ') for b in tests]==cmds
  assert any(l.startswith('rustc '+tc+' ') for l in stripped) and any(l.startswith('cargo '+tc+' ') for l in stripped)
  info['toolchain']=tc;info['commands']=[]
  if 'macos-26-intel' in job['name']:
   assert job['runner_id']>0 and job['runner_name'] and 'macOS' in text
   assert re.search(r'(x86_64-apple-darwin|X64|Intel)',text), 'Intel architecture identity absent'
   info['actual_Mac_runner']={k:job.get(k) for k in ['runner_id','runner_name','runner_group_name','labels']}
   info['architecture_identity_observed']=True
  for b,cmd in zip(tests,cmds):
   body='\n'.join(b['lines']);assert 'RUSTFLAGS: -D warnings' in body and 'Doc-tests music_comp_mt' in body
   counts=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',body);assert len(counts)>=4
   assert all(x[0]=='ok' and all(int(v)==0 for v in x[2:]) for x in counts)
   assert sum(int(x[1]) for x in counts)>0
   info['commands'].append({'argv_text':cmd,'RUSTFLAGS':'-D warnings','normal_doctests_observed':True,'families':counts,'total_passed':sum(int(x[1]) for x in counts)})
 elif job['name']=='Check & Lint':
  lint=next(b for b in blocks if b['title']=='Run make lint');doc=next(b for b in blocks if b['title']=='Run make docs')
  lb='\n'.join(lint['lines']);db='\n'.join(doc['lines']);assert 'Format check passed' in lb and 'All six Clippy states passed' in lb
  assert lb.count('Finished `dev` profile')==6 and 'Documenting music-comp-mt v0.7.0' in db and 'Documenting music-comp-mt-cli v0.7.0' in db
  info['fmt_and_six_Clippy_actual_completions']=6;info['actual_make_docs']=True;info['warning_policy']='Actual make lint/docs on checked-outf337; exact immutable Make has -D warnings in all six Clippy recipes and RUSTDOCFLAGS=-D warnings for docs.'
 elif job['name']=='Coverage':
  cov=next(b for b in blocks if b['title']=='Run make coverage-check');lcov=next(b for b in blocks if b['title']=='Run cargo llvm-cov --workspace --all-features --locked --lcov --output-path lcov.info');body='\n'.join(cov['lines'])
  assert 'cargo-llvm-cov 0.9.4' in text
  total=re.search(r'^TOTAL\s+(.*)$',body,re.M);assert total;f=total[1].split();metrics={}
  for name,at in [('regions',0),('functions',3),('lines',6)]:
   n,m,p=int(f[at]),int(f[at+1]),float(f[at+2].rstrip('%'));v=100*(n-m)/n;assert abs(v-p)<=0.0051;metrics[name]={'total':n,'missed':m,'covered':n-m,'printed_percent':p,'calculated_percent':v}
  assert metrics['lines']['calculated_percent']>=90
  for b in [cov,lcov]:
   counts=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out','\n'.join(b['lines']));assert len(counts)==5 and all(x[0]=='ok' and all(int(v)==0 for v in x[2:]) for x in counts)
  upload=next(s for s in job['steps'] if s['name']=='Upload coverage to Codecov');assert upload['conclusion']=='skipped'
  info.update({'llvm_cov_version':'0.9.4','coverage':metrics,'locked_LCOV_command_observed':True,'actual_Codecov_step_conclusion':'skipped'})
 results.append(info)
complete=run['status']=='completed' and run['conclusion']=='success' and all(not x.get('pending',False) for x in results)
out={'observed_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'run_id':run['id'],'head_sha':HEAD,'url':run['html_url'],'run_status':run['status'],'run_conclusion':run['conclusion'],'run_attempt':run.get('run_attempt'),'history_record_count':len(history),'complete':complete,'jobs':results,'scope':'Actual current CI only. No local Source/native/target access; local acceptance atf337 combines explicitly retained383 and freshly executed package evidence. No rerun/dispatch/cancel/publication.'}
name='final-audit.json' if complete else 'partial-audit-'+datetime.datetime.now(datetime.timezone.utc).strftime('%H%M%S')+'.json';(EVIDENCE/name).write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({'complete':complete,'run_status':run['status'],'jobs':[{'name':x['name'],'status':x['status'],'test_totals':[c['total_passed'] for c in x.get('commands',[])]} for x in results]},indent=2))
