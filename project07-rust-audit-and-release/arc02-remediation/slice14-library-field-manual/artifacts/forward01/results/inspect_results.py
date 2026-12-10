#!/usr/bin/env python3
import hashlib,json,pathlib
root=pathlib.Path('/private/tmp/mt-rs-slice14-forward-01/results')
envelope=root.parent; source=envelope/'repo'
manifest=json.loads((envelope/'input-manifest.json').read_text())
mismatches=[]
for item in manifest['source_files']:
    p=source/item['path']
    digest=hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else None
    if digest!=item['sha256']: mismatches.append({'path':item['path'],'expected':item['sha256'],'actual':digest})
invalid=root/'midi/invalid-must-not-exist.mid'
exports=list((root/'attempts').glob('*-cli-json-export/stdout.txt'))
wire=json.loads(exports[0].read_text())
orbits=[o for c in wire['clusters'] for o in c['orbits']]
q777=next(o for o in orbits if o['quintal_label']=='Q777')
summary={'source_files_checked':len(manifest['source_files']),'source_mismatches':mismatches,'git_metadata_present':(source/'.git').exists(),'invalid_midi_destination_exists':invalid.exists(),'export_meta':wire['meta'],'actual_orbit_count':len(orbits),'actual_mode_count':sum(len(o['modes']) for o in orbits),'q777':{'representative_pcs':q777['representative_pcs'],'prime_form':q777['prime_form'],'first_mode':q777['modes'][0]},'source_scope':'all manifest-listed file bytes compared; no Git or publication evidence'}
(root/'inspection.json').write_text(json.dumps(summary,indent=2)+'\n')
(root/'midi/decoded.json').write_bytes(next((root/'attempts').glob('*-midi-decode/stdout.txt')).read_bytes())
(root/'oth-export.json').write_bytes(exports[0].read_bytes())
print(json.dumps(summary,indent=2))
assert not mismatches
assert not invalid.exists()
assert len(orbits)==14 and sum(len(o['modes']) for o in orbits)==52
