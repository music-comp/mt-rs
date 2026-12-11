from pathlib import Path
import json,urllib.request,urllib.error,hashlib,datetime,io,tarfile
H=Path(__file__).resolve().parent;A=H.parent.parent;SHA='b5fc62a80ecf242abe8596e52b31655f44e3589a';D=H/'remote';D.mkdir(exist_ok=True)
def fetch(name,url):
 req=urllib.request.Request(url,headers={'User-Agent':'music-comp-mt-independent-release-verification (https://github.com/music-comp/mt-rs)'})
 try:
  with urllib.request.urlopen(req,timeout=45)as r:b=r.read();status=r.status;final=r.url
 except urllib.error.HTTPError as e:b=e.read();status=e.code;final=e.url
 (D/(name+'.body')).write_bytes(b);(D/(name+'.json')).write_text(json.dumps(dict(requested_url=url,final_url=final,status=status,bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),utc=datetime.datetime.now(datetime.timezone.utc).isoformat()),indent=2)+'\n');assert status==200,(name,status);return b
for pkg in ['music-comp-mt','music-comp-mt-cli']:
 v=json.loads(fetch(pkg+'-version','https://crates.io/api/v1/crates/'+pkg+'/0.7.0'))['version'];b=fetch(pkg+'-archive','https://static.crates.io/crates/'+pkg+'/'+pkg+'-0.7.0.crate');expected=(A/'root-readback/candidate-archives/stable'/(pkg+'-0.7.0.crate')).read_bytes();assert b==expected and v['checksum']==hashlib.sha256(b).hexdigest() and not v['yanked'] and v['crate']==pkg and v['num']=='0.7.0'
gh=json.loads(fetch('github-release','https://api.github.com/repos/music-comp/mt-rs/releases/tags/0.7.0'));latest=json.loads(fetch('github-latest','https://api.github.com/repos/music-comp/mt-rs/releases/latest'));assert gh['id']==latest['id'] and gh['tag_name']=='0.7.0' and gh['target_commitish']==SHA and not gh['draft'] and not gh['prerelease'] and gh['body'].encode()==(A/'release-notes.md').read_bytes()
for name,ref in [('main','heads/main'),('release','heads/release/0.7.x'),('tag','tags/0.7.0')]:
 x=json.loads(fetch('github-ref-'+name,'https://api.github.com/repos/music-comp/mt-rs/git/ref/'+ref));assert x['object']['sha']==('f41ede79269dfa377fd8fcfc9035388704ddd1c0' if name=='tag' else SHA)
t=json.loads(fetch('github-tag-object','https://api.github.com/repos/music-comp/mt-rs/git/tags/f41ede79269dfa377fd8fcfc9035388704ddd1c0'));assert t['object']['type']=='commit' and t['object']['sha']==SHA
print('Fresh official BOTH version/archive + GitHub normal/latest/body/main/release/annotated tag peel all reconcile')
