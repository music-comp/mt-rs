from pathlib import Path
import hashlib
import json
import re

home = Path(__file__).resolve().parent
source = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
manifest = json.loads((home.parent/'root-candidate-iteration-2.json').read_text())
checks = json.loads((home/'checks.json').read_text())
assert len(checks) == 23 and all(x['exit'] == x['expected'] for x in checks)
assert all(hashlib.sha256((source/r['path']).read_bytes()).hexdigest() == r['sha256']
           and (source/r['path']).stat().st_size == r['bytes']
           for r in manifest['source_files'])
assert hashlib.sha256((source/'Cargo.lock').read_bytes()).hexdigest() == manifest['cargo_lock_sha256']
assert not (home/'a7-inversion.mid').exists()
assert 'voice 3: 129' in (home/'a7-inversion.log').read_text()
privacy = (home/'private-fields.log').read_text()
assert len(re.findall(r'^error\[E0616\]', privacy, re.M)) == 4

# Inspect actual SMF bytes, including variable-length deltas/meta lengths and
# MIDI running status, rather than infer pitches from an example's text.
data = (home/'a7-root.mid').read_bytes()
assert data[:4] == b'MThd'
cursor = 8 + int.from_bytes(data[4:8], 'big')
notes = []
while cursor < len(data):
    assert data[cursor:cursor+4] == b'MTrk'
    size = int.from_bytes(data[cursor+4:cursor+8], 'big')
    track = data[cursor+8:cursor+8+size]
    cursor += 8+size
    i = 0
    running = None
    def read_vlq(at):
        value = 0
        while True:
            byte = track[at]
            at += 1
            value = (value << 7) | (byte & 127)
            if byte < 128:
                return value, at
    while i < len(track):
        _, i = read_vlq(i)
        status = track[i]
        if status >= 128:
            i += 1
        else:
            assert running is not None
            status = running
        if status == 255:
            i += 1
            size, i = read_vlq(i)
            i += size
        elif status in (240, 247):
            size, i = read_vlq(i)
            i += size
        else:
            assert 128 <= status < 240
            running = status
            width = 1 if status >> 4 in (12, 13) else 2
            payload = track[i:i+width]
            assert len(payload) == width and all(x < 128 for x in payload)
            if status >> 4 == 9 and payload[1] > 0:
                notes.append(payload[0])
            i += width
assert notes == [105, 112, 119, 126], notes

matrix = (home/'example-distance_matrix.log').read_text().splitlines()
start = matrix.index('source_pcs,source_orbit,target_pcs,target_orbit,distance')
rows = matrix[start+1:]
assert len(rows) == 228*227 and all(len(r.split(',')) == 5 for r in rows)
ridge = (home/'example-oth_ridge_verify.log').read_text()
assert ridge.count('[FAIL]') == 1 and 'unique' in ridge
assert '[Q676, Q686, Q688]' in ridge
geodesic = (home/'example-geodesic.log').read_text()
assert 'Chord-graph distance: 2 edges' in geodesic
assert 'Geodesics found: 2' in geodesic
summary = {'commands': len(checks), 'expected_exits_match': True,
           'all_164_source_hashes_and_sizes_unchanged': True,
           'source_lock_unchanged': True, 'private_field_E0616_count': 4,
           'parsed_midi_note_on_pitches': notes,
           'failed_inversion_output_absent': True,
           'matrix_data_rows': len(rows), 'matrix_columns': 5,
           'ridge_exploratory_failed_hypotheses': 1,
           'ridge_actual_tie': ['Q676', 'Q686', 'Q688'],
           'checker_correction': 'First checker run stopped at a mistaken output-text assertion (Distance: 2 / 2 geodesic). Actual output is Chord-graph distance: 2 edges / Geodesics found: 2; corrected the parser assertion only. No product rerun, source change or changed theory expectation.'}
(home/'result-checks.json').write_text(json.dumps(summary, indent=2)+'\n')
print(json.dumps(summary, indent=2))
