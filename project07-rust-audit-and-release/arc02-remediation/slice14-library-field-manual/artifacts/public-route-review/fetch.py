from pathlib import Path
import urllib.request,urllib.error,json,datetime,uuid,hashlib,sys,concurrent.futures
O=Path(__file__).resolve().parent;A=O.parent;COMMIT='b5fc62a80ecf242abe8596e52b31655f44e3589a'
def fetch(label,url):
 d=O/'attempts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+label+'-'+str(uuid.uuid4()));d.mkdir(parents=True)
 meta={'label':label,'argv':[sys.executable,str(Path(__file__).resolve()),label,url],'cwd':str(Path.cwd()),'url':url,'method':'GET','request_headers':{'User-Agent':'mt-rs-independent-public-route-review','Accept-Encoding':'identity'},'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'redirects':[]}
 (d/'request.json').write_text(json.dumps(meta,indent=2)+'\n')
 class Redirect(urllib.request.HTTPRedirectHandler):
  def redirect_request(self,req,fp,code,msg,headers,newurl):
   meta['redirects'].append({'from':req.full_url,'status':code,'to':newurl,'headers':list(headers.items())});return super().redirect_request(req,fp,code,msg,headers,newurl)
 op=urllib.request.build_opener(Redirect())
 try:
  with op.open(urllib.request.Request(url,headers=meta['request_headers']),timeout=30)as r:
   body=r.read();meta.update(status=r.status,final_url=r.url,response_headers=list(r.headers.items()),exit=0)
 except urllib.error.HTTPError as e:
  body=e.read();meta.update(status=e.code,final_url=e.url,response_headers=list(e.headers.items()),error=repr(e),exit=1)
 except Exception as e:body=b'';meta.update(error=repr(e),exit=1)
 (d/'body').write_bytes(body);meta.update(finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),bytes=len(body),sha256=hashlib.sha256(body).hexdigest());(d/'response.json').write_text(json.dumps(meta,indent=2)+'\n');print(json.dumps({'directory':str(d),'label':label,'status':meta.get('status'),'exit':meta['exit'],'bytes':len(body),'error':meta.get('error')}),flush=True);return meta
if __name__=='__main__':
 if len(sys.argv)==3:fetch(sys.argv[1],sys.argv[2])
 else:
  pin=json.loads((A/'root-candidate-iteration-3.json').read_text());paths=[r['path']for r in pin['source_files']if r['path']=='README.md'or r['path'].startswith('docs/skills/library/')];assert len(paths)==14
  calls=[('raw-'+str(i).zfill(2),'https://raw.githubusercontent.com/music-comp/mt-rs/release/0.7.x/'+p)for i,p in enumerate(paths)]+[('github-packaged-link','https://github.com/music-comp/mt-rs/blob/release/0.7.x/docs/skills/library/SKILL.md'),('github-ref','https://api.github.com/repos/music-comp/mt-rs/git/ref/heads/release/0.7.x'),('github-commit','https://api.github.com/repos/music-comp/mt-rs/commits/'+COMMIT)]
  (O/'requested-routes.json').write_text(json.dumps({'paths':paths,'requests':calls},indent=2)+'\n')
  with concurrent.futures.ThreadPoolExecutor(max_workers=4)as ex:list(ex.map(lambda a:fetch(*a),calls))
