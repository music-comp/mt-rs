"""Fail closed: every pre-upload guard completes before spawning actual CLI publish."""
from pathlib import Path
import json,hashlib,subprocess,urllib.request,datetime,tarfile,tomllib
base=Path('/Users/oubiwann/lab/music-comp/mt-rs');s=base/'.worktrees/planning/project07-rust-audit-and-release/arc03-release/slice01-paired-release';sha='b5fc62a80ecf242abe8596e52b31655f44e3589a';expected=json.loads((s/'artifacts/cc-readiness/archives-stable.json').read_text())['packages'];out=s/'artifacts/root-publication'/('cli-before-real-publish-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ'));out.mkdir(parents=True);h=lambda b:hashlib.sha256(b).hexdigest()
def require(condition,message):
 if not condition:raise RuntimeError(message)
def git(wd,*args):return subprocess.check_output(['git','-C',str(wd),*args],text=True).strip()
for wd in [base,base/'.worktrees/release-0.7.x']:require(git(wd,'rev-parse','HEAD')==sha and git(wd,'status','--porcelain')=='','Current Main/Source identity or status differs')
refs=git(base,'ls-remote','github','refs/heads/main','refs/heads/release/0.7.x');require(len(refs.splitlines())==2 and all(x.split()[0]==sha for x in refs.splitlines()),'Remote Main/release differ')
archive=Path('/private/tmp/mt-rs-release07-root-publish-target/package/tmp-crate/music-comp-mt-cli-0.7.0.crate');body=archive.read_bytes();require(len(body)==expected['music-comp-mt-cli']['bytes'] and h(body)==expected['music-comp-mt-cli']['sha256'],'CLI dry-run archive differs from independent acceptance')
with tarfile.open(archive)as tf:
 prefix='music-comp-mt-cli-0.7.0/';vcs=json.loads(tf.extractfile(prefix+'.cargo_vcs_info.json').read());require(vcs['git']['sha1']==sha and not vcs['git'].get('dirty',False),'CLI VCS differs')
 lock=tomllib.loads(tf.extractfile(prefix+'Cargo.lock').read().decode());lib=next(x for x in lock['package']if x['name']=='music-comp-mt');require(lib['version']=='0.7.0' and lib['checksum']==expected['music-comp-mt']['sha256'],'Embedded library differs')
def fetch(name):
 url='https://crates.io/api/v1/crates/'+name;req=urllib.request.Request(url,headers={'User-Agent':'music-comp-mt-release (https://github.com/music-comp/mt-rs)'})
 with urllib.request.urlopen(req,timeout=45)as r:body=r.read();status=r.status
 require(status==200,'Registry HTTP failure');(out/(name+'.json')).write_bytes(body);return json.loads(body)
lib=next(x for x in fetch('music-comp-mt')['versions']if x['num']=='0.7.0');require(lib['checksum']==expected['music-comp-mt']['sha256'] and not lib['yanked'],'Published library differs or yanked');cli=fetch('music-comp-mt-cli');require(all(x['num']!='0.7.0'for x in cli['versions']),'CLI0.7.0 already exists; inspect actual identity before any further action')
require(h((s/'artifacts/release-notes.md').read_bytes())=='de90299adf84de8abf6e453c1c6ca169f10633ab9d0b695d17f33a97b77bace5','Reviewed notes differ')
usage=json.loads((s/'artifacts/root-publication/library-registry-consumption.json').read_text());require(usage['actual_library_sha256']==expected['music-comp-mt']['sha256'] and all(x['exit']==0 for x in usage['commands']),'Actual library consumption not verified')
(out/'guard.json').write_text(json.dumps({'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'actual_cli_dryrun_archive':str(archive),'actual_cli_sha256':h(body),'matches_independently_accepted_stable_archive':True,'embedded_library_checksum':lib['checksum'],'actual_library_visible_and_exact':True,'fresh_cli_version_absent':True,'source_main_release':sha,'github_remote_refs':refs,'notes_unchanged':True,'ordering':'All assertions complete BEFORE subprocess.run(actual publish). Any error raises without launching publish.'},indent=2)+'\n')
# This line cannot be reached after a failed guard. No second unconditional tool call.
subprocess.run(['python3','/tmp/mt-rs-root-release-exec.py','/tmp/mt-rs-release07-root-operation-specs/cli-actual-publish.json'],check=True)
