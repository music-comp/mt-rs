"""Root-only source pin/reconstruction; no source/index mutations."""
from pathlib import Path
import argparse, datetime, hashlib, io, json, subprocess, tarfile, tempfile
from zoneinfo import ZoneInfo
ap=argparse.ArgumentParser();ap.add_argument('--source',required=True);ap.add_argument('--baseline',required=True);ap.add_argument('--artifacts',required=True);ap.add_argument('--attempt',type=int,required=True);ap.add_argument('--exclude-untracked-prefix',action='append',default=[]);args=ap.parse_args()
src=Path(args.source).resolve();out=Path(args.artifacts).resolve();base=args.baseline

def git(*argv,check=True):
 return subprocess.run(['git',*argv],cwd=src,capture_output=True,check=check)
assert git('rev-parse','HEAD').stdout.decode().strip()==base
assert git('branch','--show-current').stdout.decode().strip()=='release/0.7.x'
assert not git('diff','--cached','--name-only').stdout
tracked=git('ls-files','-z').stdout.decode().split('\0');raw_new=git('ls-files','--others','--exclude-standard','-z').stdout.decode().split('\0')
excluded={}
for prefix in args.exclude_untracked_prefix:
 assert prefix and prefix.endswith('/') and not Path(prefix).is_absolute() and '..' not in Path(prefix).parts
 assert not any(n.startswith(prefix) for n in tracked), 'Cannot exclude tracked source'
 excluded[prefix]=sum(n.startswith(prefix) for n in raw_new if n)
new=[n for n in raw_new if not any(n.startswith(prefix) for prefix in args.exclude_untracked_prefix)]
names=sorted({n for n in tracked+new if n and (src/n).is_file()});records=[];digest=hashlib.sha256()
for name in names:
 data=(src/name).read_bytes();digest.update(name.encode()+b'\0'+data+b'\0');records.append({'path':name,'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data)})
patch=git('diff','--binary','HEAD').stdout
for name in sorted(n for n in new if n):
 result=git('diff','--no-index','--binary','--','/dev/null',name,check=False);assert result.returncode==1;(patch:=patch+result.stdout)
changed=sorted({n for n in git('diff','--name-only','HEAD','-z').stdout.decode().split('\0')+new if n})
with tempfile.TemporaryDirectory(prefix='mt-rs-root-reconstruct-') as folder:
 temp=Path(folder)
 with tarfile.open(fileobj=io.BytesIO(git('archive',base).stdout)) as archive:archive.extractall(temp,filter='data')
 subprocess.run(['git','apply','--whitespace=nowarn','-'],cwd=temp,input=patch,check=True,capture_output=True)
 assert sorted(str(p.relative_to(temp)) for p in temp.rglob('*') if p.is_file())==names
 for entry in records:assert hashlib.sha256((temp/entry['path']).read_bytes()).hexdigest()==entry['sha256'],entry['path']
out.mkdir(parents=True,exist_ok=True);stem=f'root-candidate-iteration-{args.attempt}';manifest=out/(stem+'.json');patchfile=out/(stem+'.patch');assert not manifest.exists() and not patchfile.exists(),'Refuse to overwrite earlier candidate evidence'
now=datetime.datetime.now(datetime.timezone.utc);record={'reviewer':'root','date':now.astimezone(ZoneInfo('America/Chicago')).date().isoformat(),'observed_utc':now.isoformat(),'baseline_commit':base,'branch':'release/0.7.x','source_file_count':len(records),'source_tree_sha256':digest.hexdigest(),'cargo_lock_sha256':hashlib.sha256((src/'Cargo.lock').read_bytes()).hexdigest(),'changed_paths':changed,'source_files':records,'overlay_patch_sha256':hashlib.sha256(patch).hexdigest(),'excluded_untracked_generated_prefixes':excluded,'reconstruction':'Exact Git archive plus full tracked/approved-untracked binary patch reconstructed every source input byte-for-byte; explicitly attributed generated prefixes excluded and left untouched; no source/index mutation.'}
patchfile.write_bytes(patch);manifest.write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({k:v for k,v in record.items() if k!='source_files'},indent=2))
