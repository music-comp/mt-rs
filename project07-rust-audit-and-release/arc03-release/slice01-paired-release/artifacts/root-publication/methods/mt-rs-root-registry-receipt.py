"""Fetch actual public 0.7.0 metadata/archive. Does not publish or retry publication."""
from pathlib import Path
import json,sys,datetime,urllib.request,urllib.error,hashlib,tarfile,io
s=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release');name=sys.argv[1];assert name in ['music-comp-mt','music-comp-mt-cli'];expected=json.loads((s/'artifacts/cc-readiness/archives-stable.json').read_text())['packages'][name];out=s/'artifacts/root-publication/registry-receipts'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')+'-'+name);out.mkdir(parents=True);h=lambda b:hashlib.sha256(b).hexdigest()
def fetch(label,url):
 req=urllib.request.Request(url,headers={'User-Agent':'music-comp-mt-release-verification (https://github.com/music-comp/mt-rs)'})
 try:
  with urllib.request.urlopen(req,timeout=45)as r:body=r.read();status=r.status;final=r.url
 except urllib.error.HTTPError as e:body=e.read();status=e.code;final=e.url
 (out/(label+'.body')).write_bytes(body);(out/(label+'.json')).write_text(json.dumps({'requested_url':url,'final_url':final,'http_status':status,'bytes':len(body),'sha256':h(body),'utc':datetime.datetime.now(datetime.timezone.utc).isoformat()},indent=2)+'\n');assert status==200,(status,str(out));return body
meta=json.loads(fetch('version','https://crates.io/api/v1/crates/'+name+'/0.7.0'));v=meta['version'];assert v['num']=='0.7.0' and v['crate']==name and v['checksum']==expected['sha256'] and not v['yanked'];archive=fetch('archive','https://crates.io'+v['dl_path']);assert h(archive)==expected['sha256'] and len(archive)==expected['bytes']
with tarfile.open(fileobj=io.BytesIO(archive),mode='r:gz')as tf:
 vcs=json.loads(tf.extractfile(name+'-0.7.0/.cargo_vcs_info.json').read());assert vcs['git']['sha1']=='b5fc62a80ecf242abe8596e52b31655f44e3589a' and not vcs['git'].get('dirty',False)
receipt={'package':name,'version':'0.7.0','sha256':h(archive),'bytes':len(archive),'actual_registry_visible':True,'actual_download_equals_independently_reviewed_stable_archive':True,'vcs':vcs,'crate_url':'https://crates.io/crates/'+name+'/0.7.0','actual_receipt_directory':str(out)};(out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))
