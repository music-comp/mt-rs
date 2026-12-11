from pathlib import Path
import json,hashlib,re,html,urllib.parse,datetime,collections
O=Path(__file__).resolve().parent;A=O.parent;pin=json.loads((A/'root-candidate-iteration-3.json').read_text());expected={r['path']:r for r in pin['source_files']};paths=json.loads((O/'requested-routes.json').read_text())['paths'];COMMIT='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def sha(b):return hashlib.sha256(b).hexdigest()
good={};attempts=[]
for p in sorted((O/'attempts').glob('*/response.json')):
 m=json.loads(p.read_text());b=(p.parent/'body').read_bytes();assert len(b)==m['bytes']and sha(b)==m['sha256'];attempts.append(m)
 if m.get('status')==200 and m['exit']==0:assert m['label']not in good;good[m['label']]=(m,b)
raw=[]
for i,path in enumerate(paths):
 m,b=good['raw-'+str(i).zfill(2)];r=expected[path];assert len(b)==r['bytes'] and sha(b)==r['sha256'];assert not b.lstrip().lower().startswith(b'<!doctype html');raw.append({'path':path,'url':m['url'],'final_url':m['final_url'],'status':m['status'],'redirects':m['redirects'],'bytes':len(b),'sha256':sha(b)})
ref=json.loads(good['github-ref'][1]);assert ref['ref']=='refs/heads/release/0.7.x'and ref['object']['sha']==COMMIT
commit=json.loads(good['github-commit'][1]);assert commit['sha']==COMMIT;assert [p['sha']for p in commit['parents']]==['f33747e9f96e1a4b25f1e85607b45bf239f3483e'];assert sorted(r['filename']for r in commit['files'])==sorted(pin['changed_paths']);assert len(commit['files'])==31
T=json.loads(good['github-tree'][1]);assert not T['truncated'] and T['sha']==commit['commit']['tree']['sha'];blobs={r['path']:r for r in T['tree']if r['type']=='blob'};assert set(blobs)==set(expected)and len(blobs)==182
copy=next((A/'forward02/results/attempts').glob('*/inputs/product'))
for path,r in expected.items():
 b=(copy/path).read_bytes();assert sha(b)==r['sha256']and len(b)==r['bytes'];git=hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest();assert git==blobs[path]['sha'] and len(b)==blobs[path]['size']
def payload(b):
 for t in re.findall(r'<script[^>]*type="application/json"[^>]*>(.*?)</script>',b.decode(),re.S):
  try:d=json.loads(t)
  except ValueError:continue
  if isinstance(d,dict)and isinstance(d.get('payload'),dict)and 'codeViewBlobRoute'in d['payload']:return d['payload']
 raise AssertionError('Missing actual file content payload')
render=[]
for i,path in enumerate(paths):
 label='github-packaged-link'if path=='docs/skills/library/SKILL.md'else'github-navigation-'+str(i).zfill(2)
 m,b=good[label];d=payload(b);layout=d['codeViewBlobLayoutRoute'];assert layout['path']==path and layout['refInfo']['currentOid']==COMMIT and layout['refInfo']['name']=='release/0.7.x';lines=d['codeViewBlobLayoutRoute.StyledBlob']['rawLines'];recovered=('\n'.join(lines)+'\n').encode();assert sha(recovered)==expected[path]['sha256'];rich=d['codeViewBlobRoute']['richText'];text=html.unescape(re.sub('<[^>]+>',' ',rich));assert len(text)>500 and '<article'in rich
 render.append({'path':path,'status':m['status'],'url':m['url'],'final_url':m['final_url'],'redirects':m['redirects'],'embedded_raw_lines_exact':True,'oid':layout['refInfo']['currentOid'],'meaningful_rendered_text_chars':len(text)})
 if path=='docs/skills/library/SKILL.md':
  links=re.findall(r'href="([^"]+)"',rich);required=['/music-comp/mt-rs/blob/release/0.7.x/'+p for p in paths if p.startswith('docs/skills/library/guides/')];assert all(x in links for x in required);(O/'public-router-rendered-text.txt').write_text(text+'\n')
readme=good['raw-00'][1].decode();pack='https://github.com/music-comp/mt-rs/blob/release/0.7.x/docs/skills/library/SKILL.md';assert pack in readme;rm,rb=good['github-linked-raw'];assert sha(rb)==expected['docs/skills/library/SKILL.md']['sha256'];assert rm['redirects'] and rm['final_url'].startswith('https://raw.githubusercontent.com/music-comp/mt-rs/')
report={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'verdict':'ACCEPTED full original nine-row Slice14 scope; remaining S07 public stage satisfied','source_commit':COMMIT,'source_tree_sha256':pin['source_tree_sha256'],'remote_git_tree_sha1':T['sha'],'all182_remote_git_blobs_exact_reviewed_pin':True,'all31_remote_changed_paths_exact':True,'remote_parent':commit['parents'][0]['sha'],'raw_documents':raw,'raw_total_bytes':sum(x['bytes']for x in raw),'rendered_documents':render,'all12_router_guide_links_and_actual_rendered_content_verified':True,'packaged_readme_link':pack,'linked_raw_redirect':rm,'http_attempts':len(attempts),'http_status_counts':dict(collections.Counter(str(m.get('status','transport_failure'))for m in attempts)),'initial_sandbox_failures_preserved':17,'web_tool_inaccessible_results_preserved':2,'source_native_custody':'Root throughout; no live Source or native operation performed','limits':'Point-in-time branch observation, not a new package extraction, CI pass, registry/publication/Main/tag/release/Operator or higher-scope acceptance.'}
(O/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items()if k not in ['raw_documents','rendered_documents','linked_raw_redirect']},indent=2));print('redirects',rm['redirects'])
