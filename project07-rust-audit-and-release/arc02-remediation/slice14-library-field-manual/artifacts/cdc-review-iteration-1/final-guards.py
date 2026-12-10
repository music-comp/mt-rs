from pathlib import Path
import collections,datetime,hashlib,json
from run_native import OUT,SOURCE,TARGET
A=OUT.parent;P=A.parents[3]
pin=json.loads((A/'root-candidate-iteration-2.json').read_text());bad=[]
for f in pin['source_files']:
 b=(SOURCE/f['path']).read_bytes()
 if len(b)!=f['bytes'] or hashlib.sha256(b).hexdigest()!=f['sha256']:bad.append(f['path'])
assert not bad
F=json.loads((A/'reviewer-input-freeze.json').read_text());planning=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning');packet_bad=[]
for f in F['files']:
 b=(planning/f['path']).read_bytes()
 if len(b)!=f['bytes'] or hashlib.sha256(b).hexdigest()!=f['sha256']:packet_bad.append(f['path'])
assert not packet_bad
forward=A/'forward01/results';f=json.loads((forward/'freeze-inventory.json').read_text());forward_bad=[]
for entry in f['files']:
 b=(forward/entry['path']).read_bytes()
 if len(b)!=entry['bytes'] or hashlib.sha256(b).hexdigest()!=entry['sha256']:forward_bad.append(entry['path'])
assert not forward_bad
native=[]
for p in (OUT/'attempts').glob('*/metadata.json'):
 o=json.loads(p.read_text());assert o['status']=='finished';native.append(o)
record={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_inputs':len(pin['source_files']),'source_tree_sha256':pin['source_tree_sha256'],'source_bad':bad,'frozen_packet_inputs':len(F['files']),'packet_bad':packet_bad,'forward_frozen_files':len(f['files']),'forward_bad':forward_bad,'native_attempts':len(native),'native_exits':dict(collections.Counter(x['exit'] for x in native)),'all_native_returned':True,'target':TARGET,'source_unchanged':True,'direct_git_commands':[x['argv'] for x in native if x['argv'][0]=='git']}
(OUT/'final-guards.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record,indent=2))
