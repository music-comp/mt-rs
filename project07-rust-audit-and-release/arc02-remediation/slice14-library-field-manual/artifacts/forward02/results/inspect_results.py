from pathlib import Path
import json,hashlib
root=Path('/private/tmp/mt-rs-slice14-forward-02');out=root/'results'; manifest=json.loads((root/'input-manifest.json').read_text())
checked=[]
for item in manifest['source_files']:
    f=root/'repo'/item['path']; raw=f.read_bytes(); digest=hashlib.sha256(raw).hexdigest()
    assert digest==item['sha256'] and len(raw)==item['bytes'],str(f)
    checked.append({'path':item['path'],'bytes':len(raw),'sha256':digest})
expected={x['path'] for x in manifest['source_files']};actual={str(p.relative_to(root/'repo')) for p in (root/'repo').rglob('*') if p.is_file()}
assert actual==expected,(actual-expected,expected-actual)
parent=[]
for item in manifest['task_D_existing_parent_inputs']:
    raw=Path(item['path']).read_bytes();digest=hashlib.sha256(raw).hexdigest();assert digest==item['sha256'] and len(raw)==item['bytes'];parent.append({'path':item['path'],'sha256':digest})
assert (out/'existing-destination.mid').read_bytes()==b'preserve-this-existing-destination\n'
export=next((out/'attempts').glob('*-cli-json-*'));d=json.loads((export/'stdout.txt').read_text());orbits=[o for c in d['clusters'] for o in c['orbits']]
assert len(orbits)==14;assert sum(len(o['modes']) for o in orbits)==52
q=next(o for o in orbits if o['representative_pcs']==[0,2,7,9]);assert q['prime_form']==[0,2,5,7];assert q['modes'][0]['steps']==[2,5,2,3]
summary={'product_files_unchanged':len(checked),'no_extra_or_missing_product_files':True,'git_metadata_available':(root/'repo'/'.git').exists(),'parent_inputs_unchanged':parent,'failed_midi_destination_unchanged':True,'cli_JSON':{'orbit_count':len(orbits),'mode_count':sum(len(o['modes']) for o in orbits),'q777':q},'source_hashes':checked}
print(json.dumps(summary,indent=2))
