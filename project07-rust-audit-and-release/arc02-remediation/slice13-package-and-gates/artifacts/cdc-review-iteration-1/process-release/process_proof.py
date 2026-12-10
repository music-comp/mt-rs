#!/usr/bin/env python3
"""POSIX closed-reader and decoded-export evidence for Slice12 actual binaries."""
import hashlib
import json
import os
import platform
import re
import resource
import signal
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
PROFILE = sys.argv[1] if len(sys.argv) > 1 else 'debug'
if PROFILE not in ('debug', 'release'):
    raise SystemExit('profile must be debug or release')
TARGET_ROOT = Path('/private/tmp/mt-rs-slice13-cdc-target')
TARGET = TARGET_ROOT / PROFILE
ROOT = Path(__file__).parent
INPUT = ROOT / 'orbits.txt'
INPUT.write_text('# fixed process fixture\nQ777\nQ686\n')
CENTRALITY_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice04-centrality-normalization/artifacts/centrality_expected.json')
STATIC_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/artifacts/cli-package-design-prerequisites/initial12-reviewer-static-intake/static-math.json')
ORBIT_TIE_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice12-cli-examples/artifacts/iteration01/root-orbit-tie-oracle.json')
Q686_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice12-cli-examples/artifacts/iteration01/root-q686-oracle.json')
FINITE_MELODY_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice12-cli-examples/artifacts/iteration02/root-fixed-melody-oracle.json')
FINITE_CANDIDATES = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json')
SOURCE_FREEZE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice13-package-and-gates/artifacts/cdc-review-iteration-1/source-before.json')
SOURCE_FREEZE_SHA256 = hashlib.sha256(SOURCE_FREEZE.read_bytes()).hexdigest()

BINARIES = {
    'cli': (TARGET / 'mt', ['oth', 'modes', '--opening', '1']),
    'geodesic': (TARGET / 'examples/geodesic', ['--start-orbit', 'Q777', '--start-pitch', 'C3', '--end-orbit', 'Q686', '--end-pitch', 'C3']),
    'orbit_progression': (TARGET / 'examples/orbit_progression', ['--input', str(INPUT)]),
    'harmonize_melody': (TARGET / 'examples/harmonize_melody', []),
    'distance_matrix': (TARGET / 'examples/distance_matrix', []),
    'farthest': (TARGET / 'examples/farthest', []),
    'oth_ridge_verify': (TARGET / 'examples/oth_ridge_verify', []),
}

records = []

def save_partial():
    (ROOT / 'partial-process-records.json').write_text(json.dumps(records, indent=2) + '\n')

def launch_closed_reader(name, executable, args):
    read_fd, write_fd = os.pipe()
    os.close(read_fd)  # Deliberately before child creation.
    started_utc = datetime.now(timezone.utc).isoformat()
    argv = [str(executable), *args]
    try:
        process = subprocess.Popen(argv, cwd=SOURCE, stdout=write_fd,
                                   stderr=subprocess.PIPE, close_fds=True)
    finally:
        os.close(write_fd)
    stderr = process.communicate(timeout=120)[1]
    record = {'case': name, 'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'CARGO_TARGET_DIR': str(TARGET_ROOT), 'argv': argv, 'cwd': str(SOURCE),
              'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
              'target_root': str(TARGET), 'accepted12_source_commit': 'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit': '383296ead8aba1260c23f68dc2bfe9bfc11681da',
              'source_freeze': str(SOURCE_FREEZE), 'source_freeze_sha256': SOURCE_FREEZE_SHA256,
              'stdout_primitive': 'POSIX os.pipe; read fd closed before Popen',
              'exit': process.returncode, 'stdout_bytes_observed': 0,
              'stderr': stderr.decode('utf-8', 'replace')}
    records.append(record)
    save_partial()
    return process.returncode, stderr


def run_captured(name, executable, args):
    started_utc = datetime.now(timezone.utc).isoformat()
    argv = [str(executable), *args]
    completed = subprocess.run(argv, cwd=SOURCE, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, timeout=120)
    records.append({'case': name, 'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'CARGO_TARGET_DIR': str(TARGET_ROOT), 'argv': argv, 'cwd': str(SOURCE),
                    'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
                    'target_root': str(TARGET), 'accepted12_source_commit': 'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit': '383296ead8aba1260c23f68dc2bfe9bfc11681da',
                    'source_freeze': str(SOURCE_FREEZE), 'source_freeze_sha256': SOURCE_FREEZE_SHA256,
                    'exit': completed.returncode,
                    'stdout': completed.stdout.decode('utf-8', 'replace'),
                    'stderr': completed.stderr.decode('utf-8', 'replace')})
    save_partial()
    return completed


def run_to_file(name, executable, args, output_path):
    started_utc = datetime.now(timezone.utc).isoformat()
    argv = [str(executable), *args]
    with output_path.open('wb') as output_file:
        completed = subprocess.run(argv, cwd=SOURCE, stdout=output_file,
                                   stderr=subprocess.PIPE, timeout=120)
    raw = output_path.read_bytes()
    records.append({'case': name, 'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'CARGO_TARGET_DIR': str(TARGET_ROOT), 'argv': argv, 'cwd': str(SOURCE),
                    'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
                    'target_root': str(TARGET), 'accepted12_source_commit': 'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit': '383296ead8aba1260c23f68dc2bfe9bfc11681da',
                    'source_freeze': str(SOURCE_FREEZE), 'source_freeze_sha256': SOURCE_FREEZE_SHA256,
                    'exit': completed.returncode, 'stdout_file': str(output_path),
                    'stdout_bytes': len(raw), 'stdout_sha256': hashlib.sha256(raw).hexdigest(),
                    'stderr': completed.stderr.decode('utf-8', 'replace')})
    save_partial()
    return completed, raw


def run_with_file_size_limit(name, executable, args, output_path):
    def constrain_child():
        signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
        resource.setrlimit(resource.RLIMIT_FSIZE, (0, 0))

    started_utc = datetime.now(timezone.utc).isoformat()
    argv = [str(executable), *args]
    with output_path.open('wb') as output_file:
        completed = subprocess.run(argv, cwd=SOURCE, stdout=output_file,
                                   stderr=subprocess.PIPE, timeout=120,
                                   preexec_fn=constrain_child)
    raw = output_path.read_bytes()
    records.append({'case': name, 'start_utc': started_utc, 'end_utc': datetime.now(timezone.utc).isoformat(), 'CARGO_TARGET_DIR': str(TARGET_ROOT), 'argv': argv, 'cwd': str(SOURCE),
                    'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
                    'target_root': str(TARGET), 'accepted12_source_commit': 'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit': '383296ead8aba1260c23f68dc2bfe9bfc11681da',
                    'source_freeze': str(SOURCE_FREEZE), 'source_freeze_sha256': SOURCE_FREEZE_SHA256,
                    'exit': completed.returncode, 'stdout_file': str(output_path),
                    'stdout_bytes': len(raw), 'stdout_sha256': hashlib.sha256(raw).hexdigest(),
                    'stdout_rlimit_fsize': [0, 0], 'sigxfsz': 'ignored in child only',
                    'stderr': completed.stderr.decode('utf-8', 'replace')})
    save_partial()
    return completed, raw


def read_vlq(data, offset):
    value = 0
    while True:
        byte = data[offset]
        offset += 1
        value = (value << 7) | (byte & 0x7f)
        if not byte & 0x80:
            return value, offset


def parse_smf(path):
    data = path.read_bytes()
    assert data[:4] == b'MThd' and int.from_bytes(data[4:8], 'big') == 6
    fmt = int.from_bytes(data[8:10], 'big')
    track_count = int.from_bytes(data[10:12], 'big')
    division = int.from_bytes(data[12:14], 'big')
    tracks, track_deltas, offset = [], [], 14
    for _ in range(track_count):
        assert data[offset:offset + 4] == b'MTrk'
        length = int.from_bytes(data[offset + 4:offset + 8], 'big')
        track = data[offset + 8:offset + 8 + length]
        offset += 8 + length
        events, deltas, pos, tick, running = [], [], 0, 0, None
        while pos < len(track):
            delta, pos = read_vlq(track, pos)
            deltas.append(delta)
            tick += delta
            first = track[pos]
            if first < 0x80:
                assert running is not None
                status = running
            else:
                status = first
                pos += 1
                if status < 0xf0:
                    running = status
            if status == 0xff:
                kind = track[pos]
                pos += 1
                size, pos = read_vlq(track, pos)
                payload = track[pos:pos + size]
                pos += size
                events.append((tick, 'meta', kind, payload))
            elif status in (0xf0, 0xf7):
                size, pos = read_vlq(track, pos)
                payload = track[pos:pos + size]
                pos += size
                events.append((tick, 'sysex', status, payload))
            else:
                channel_kind = status & 0xf0
                channel = status & 0x0f
                count = 1 if channel_kind in (0xc0, 0xd0) else 2
                values = track[pos:pos + count]
                pos += count
                if channel_kind == 0x90 and values[1] > 0:
                    events.append((tick, 'on', channel, values[0], values[1]))
                elif channel_kind == 0x80 or (channel_kind == 0x90 and values[1] == 0):
                    events.append((tick, 'off', channel, values[0], values[1]))
                elif channel_kind == 0xc0:
                    events.append((tick, 'program', channel, values[0]))
                else:
                    events.append((tick, 'midi', status, list(values)))
        tracks.append(events)
        track_deltas.append(deltas)
    assert offset == len(data), (offset, len(data))
    return {'format': fmt, 'track_count': track_count, 'division': division,
            'tracks': tracks, 'track_deltas': track_deltas, 'bytes': len(data)}


def names_to_midi(output):
    pc = {'C': 0, 'D': 2, 'E': 4, 'F': 5, 'G': 7, 'A': 9, 'B': 11}
    result = []
    for line in output.splitlines():
        match = re.search(r'Position \d+: ([A-G](?:#)?-?\d+(?:–[A-G](?:#)?-?\d+){3})', line)
        if not match:
            continue
        pitches = []
        for name in match.group(1).split('–'):
            note = re.fullmatch(r'([A-G])(#?)(-?\d+)', name)
            assert note, name
            pitch_class = (pc[note.group(1)] + (1 if note.group(2) else 0)) % 12
            octave = int(note.group(3))
            pitches.append(12 * (octave + 1) + pitch_class)
        result.append(pitches)
    return result


def validate_file(path, stdout, expected_channels, duration, time_sig, denominator, tempo):
    parsed = parse_smf(path)
    assert parsed['format'] == 1 and parsed['track_count'] == len(expected_channels) + 1
    assert parsed['division'] == 480
    tracks = parsed['tracks']
    conductor = tracks[0]
    signatures = [event for event in conductor if event[1:3] == ('meta', 0x58)]
    tempos = [event for event in conductor if event[1:3] == ('meta', 0x51)]
    assert signatures == [(0, 'meta', 0x58, bytes([time_sig, denominator, 24, 8]))]
    assert tempos == [(0, 'meta', 0x51, tempo.to_bytes(3, 'big'))]
    assert conductor == [
        (0, 'meta', 0x58, bytes([time_sig, denominator, 24, 8])),
        (0, 'meta', 0x51, tempo.to_bytes(3, 'big')),
        (0, 'meta', 0x2f, b''),
    ]
    assert parsed['track_deltas'][0] == [0, 0, 0]
    expected_groups = names_to_midi(stdout)
    assert expected_groups, stdout[:300]
    for track_index, (track, channel, velocity) in enumerate(
            zip(tracks[1:], expected_channels, [80, 70][:len(expected_channels)]), 1):
        assert track[0] == (0, 'program', channel, 0)
        ons = [event for event in track if event[1] == 'on']
        offs = [event for event in track if event[1] == 'off']
        if len(expected_channels) == 1:
            assert all(len(group) == 4 for group in expected_groups)
            expected_notes = [pitch for group in expected_groups for pitch in group]
        elif channel == 0:
            assert len(expected_groups) == 77
            expected_notes = [pitch for _ in range(11) for pitch in [60, 62, 64, 62, 67, 69, 72]]
        else:
            assert len(expected_groups) == 77
            assert len(expected_groups) * 4 == 308
            assert all(len(group) == 4 for group in expected_groups)
            expected_notes = [pitch for group in expected_groups for pitch in group]
        assert [event[3] for event in ons] == expected_notes
        assert all(event[2] == channel and event[4] == velocity for event in ons)
        assert [event[3] for event in offs] == expected_notes
        assert all(event[2] == channel and event[4] == 0 for event in offs)
        assert all((off[0] - on[0]) == duration for on, off in zip(ons, offs))
        if len(expected_channels) == 1:
            on_times = [event[0] for event in ons]
            for index, group in enumerate(expected_groups):
                group_times = on_times[index * 4:(index + 1) * 4]
                assert group_times == [index * duration] * 4
        elif channel == 0:
            assert [event[0] for event in ons] == [index * duration for index in range(len(ons))]
        else:
            on_times = [event[0] for event in ons]
            for index in range(len(expected_groups)):
                assert on_times[index * 4:(index + 1) * 4] == [index * duration] * 4
        assert track[-1][1:3] == ('meta', 0x2f)
        assert track[-1] == (track[-1][0], 'meta', 0x2f, b'')
        assert parsed['track_deltas'][track_index][-1] == 0
        assert track[-1][0] == (ons[-1][0] + duration if ons else 0)
        event_stream = track[1:-1]
        event_deltas = parsed['track_deltas'][track_index][1:-1]
        if len(expected_channels) == 1 or channel == 1:
            groups = expected_groups
            assert len(event_stream) == len(groups) * 8
            for group_index in range(len(groups)):
                start = group_index * 8
                chunk = event_stream[start:start + 8]
                chunk_deltas = event_deltas[start:start + 8]
                assert [event[1] for event in chunk] == ['on'] * 4 + ['off'] * 4
                assert chunk_deltas[:4] == [0] * 4
                assert chunk_deltas[4:] == [duration] + [0] * 3
                assert [event[3] for event in chunk[:4]] == (groups[group_index] if len(expected_channels) == 1 else expected_groups[group_index])
        elif channel == 0:
            assert len(event_stream) == 77 * 2
            assert [event[1] for event in event_stream] == ['on', 'off'] * 77
            assert event_deltas == [0, duration] * 77
            assert track[-1][0] == 18_480
    return parsed


def validate_full_json_export(text):
    actual = json.loads(text)
    def exact_integer_types(value, path='$'):
        if type(value) is bool or type(value) is float:
            raise AssertionError(f'non-integer JSON number at {path}: {value!r}')
        if type(value) is int:
            return
        if isinstance(value, dict):
            for key, child in value.items():
                exact_integer_types(child, f'{path}.{key}')
        elif isinstance(value, list):
            for index, child in enumerate(value):
                exact_integer_types(child, f'{path}[{index}]')

    exact_integer_types(actual)
    boolean_mutation = json.loads(json.dumps(actual))
    boolean_mutation['clusters'][0]['orbits'][0]['modes'][0]['opening_interval'] = True
    try:
        exact_integer_types(boolean_mutation)
    except AssertionError:
        boolean_mutation_rejected = True
    else:
        raise AssertionError('validator self-check accepted a boolean numeric value')
    expected = json.loads(STATIC_ORACLE.read_text())
    assert set(actual) == {'meta', 'clusters'}
    assert set(actual['meta']) == {'total_modes', 'total_orbits', 'generated_by', 'version'}
    assert actual['meta'] == {'total_modes': 52, 'total_orbits': 14,
                              'generated_by': 'mt-cli oth export', 'version': '0.7.0'}
    assert len(actual['clusters']) == 4
    cluster_ids = ['no_semitone_no_tritone', 'contains_semitone',
                   'even_steps_only', 'contains_tritone_step']
    rows = expected['rows']
    row_by_orbit = {row['orbit']: row for row in rows}
    forte_by_orbit = dict(zip(['Q777','Q767','Q787','Q676','Q686','Q878','Q868','Q776','Q877','Q867','Q876','Q788','Q786','Q688'], ['4-23','4-8','4-26','4-9','4-25','4-17','4-21','4-16','4-22','4-z15','4-18','4-19','4-27','4-24']))
    orbit_order = ['Q777', 'Q767', 'Q787', 'Q676', 'Q686', 'Q878', 'Q868',
                   'Q776', 'Q877', 'Q867', 'Q876', 'Q788', 'Q786', 'Q688']
    assert set(row_by_orbit) == set(orbit_order) and len(orbit_order) == 14
    by_id = {name: [] for name in cluster_ids}
    def cluster_for(steps):
        semitone = 1 in steps
        tritone = 6 in steps
        return ('contains_tritone_step' if tritone else
                'even_steps_only' if all(step % 2 == 0 for step in steps) else
                'contains_semitone' if semitone else 'no_semitone_no_tritone')
    for row in [row_by_orbit[orbit] for orbit in orbit_order]:
        by_id[cluster_for(row['steps'])].append(row)
    cluster_labels = {
        'no_semitone_no_tritone': 'No Semitone, No Tritone',
        'contains_semitone': 'Contains Semitone',
        'even_steps_only': 'Even Steps Only',
        'contains_tritone_step': 'Contains Tritone Step',
    }
    names = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']
    seen_orbits, modes, parent_count = [], 0, 0
    for cluster, expected_id in zip(actual['clusters'], cluster_ids):
        assert set(cluster) == {'id', 'label', 'description', 'provisional_note', 'orbits'}
        assert cluster['id'] == expected_id and cluster['label'] == cluster_labels[expected_id]
        assert isinstance(cluster['description'], str) and cluster['description']
        assert isinstance(cluster['provisional_note'], str) and cluster['provisional_note']
        expected_rows = by_id[expected_id]
        assert len(cluster['orbits']) == len(expected_rows)
        for item, row in zip(cluster['orbits'], expected_rows):
            assert set(item) == {'quintal_label', 'forte', 'prime_form', 'representative_pcs',
                                 'step_size_multiset', 'step_cluster', 'parent_scales', 'modes'}
            assert item['quintal_label'] == row['orbit']
            assert item['forte'] == forte_by_orbit[row['orbit']]
            assert item['representative_pcs'] == row['representative_pcs']
            assert item['prime_form'] == row['prime_form']
            assert item['step_size_multiset'] == sorted(row['steps'])
            assert item['step_cluster'] == expected_id
            assert len(item['modes']) == len(row['modes'])
            for mode, expected_mode in zip(item['modes'], row['modes']):
                assert set(mode) == {'rotation', 'steps', 'pcs_from_c', 'spelled_from_c', 'opening_interval'}
                assert mode['rotation'] == expected_mode['rotation']
                assert mode['steps'] == expected_mode['steps']
                assert mode['pcs_from_c'] == expected_mode['pcs_from_c']
                assert mode['spelled_from_c'] == [names[pc] for pc in expected_mode['pcs_from_c']]
                assert mode['opening_interval'] == expected_mode['opening']
            assert len(item['parent_scales']) == len(row['parents'])
            for parent, expected_parent in zip(item['parent_scales'], row['parents']):
                assert set(parent) == {'scale_type', 'root', 'pcs', 'coverage_ratio'}
                assert parent == {'scale_type': expected_parent['scale_type'],
                                  'root': expected_parent['root'], 'pcs': expected_parent['pcs'],
                                  'coverage_ratio': expected_parent['coverage_ratio']}
                assert item['representative_pcs'] and set(item['representative_pcs']).issubset(parent['pcs'])
                assert parent['coverage_ratio'] == [4, len(parent['pcs'])]
            seen_orbits.append(item['quintal_label'])
            modes += len(item['modes'])
            parent_count += len(item['parent_scales'])
    assert seen_orbits == [row['orbit'] for group in by_id.values() for row in group]
    assert modes == 52 and parent_count == 132
    return {'orbits': len(seen_orbits), 'modes': modes, 'parents': parent_count,
            'exact_numeric_types': True, 'boolean_mutation_rejected': boolean_mutation_rejected,
            'oracle_sha256': hashlib.sha256(STATIC_ORACLE.read_bytes()).hexdigest()}


def note_name_to_midi(token):
    match = re.fullmatch(r'([A-G])(#?)(-?\d+)', token)
    assert match, token
    pc = {'C': 0, 'D': 2, 'E': 4, 'F': 5, 'G': 7, 'A': 9, 'B': 11}[match.group(1)]
    return 12 * (int(match.group(3)) + 1) + pc + (1 if match.group(2) else 0)


def parse_harmonization(text):
    title_to_scope = {
        'Both dualities (quintal + quartal), K=5': 'both',
        'Quintal only, K=3': 'quintal',
        'Quartal only, K=3': 'quartal',
    }
    parsed = {}
    current_scope = None
    current_path = None
    for line in text.splitlines():
        title = re.fullmatch(r'=== (.+) ===', line)
        if title:
            assert title.group(1) in title_to_scope
            current_scope = title_to_scope[title.group(1)]
            parsed[current_scope] = []
            current_path = None
            continue
        progression = re.match(r'Progression (\d+) \(total movement: (\d+) semitones(?: \| (.*))?\)$', line)
        if progression:
            assert current_scope is not None
            current_path = {'number': int(progression.group(1)),
                            'total': int(progression.group(2)),
                            'summary': progression.group(3), 'chords': []}
            parsed[current_scope].append(current_path)
            continue
        position = re.match(r'\s+Position (\d+): ([A-G](?:#)?-?\d+(?:–[A-G](?:#)?-?\d+){3})(?: \[[^]]+\])? \(Orbit:', line)
        if position:
            assert current_path is not None
            assert int(position.group(1)) == len(current_path['chords']) + 1
            current_path['chords'].append([note_name_to_midi(t) for t in position.group(2).split('–')])
            continue
        costs = re.fullmatch(r'  Step costs: (\[.*\])', line)
        if costs:
            assert current_path is not None
            current_path['per_step'] = json.loads(costs.group(1))
    return parsed


def validate_finite_harmonization(stdout_movement, stdout_functional):
    oracle = json.loads(FINITE_MELODY_ORACLE.read_text())
    fixture = json.loads(FINITE_CANDIDATES.read_text())
    fixture_rows = fixture['rows']
    melody = oracle['melody']
    scopes = {section['scope']: section for section in oracle['sections']}
    assert set(scopes) == {'both', 'quintal', 'quartal'}
    targets = scopes['both']['targets']
    assert targets == [pitch + oracle['top_voice_offset'] for pitch in melody]
    expected_notes = []
    expected_groups = []
    for scope in ['both', 'quintal', 'quartal']:
        section = scopes[scope]
        assert section['targets'] == targets
        assert len(section['paths']) == section['k'] == {'both': 5, 'quintal': 3, 'quartal': 3}[scope]
        layers = [fixture_rows[target][scope] for target in targets]
        assert [len(layer) for layer in layers] == section['layer_counts']
        ordered_keys = []
        for expected_index, path in enumerate(section['paths'], 1):
            assert len(path['indices']) == len(path['chords']) == len(melody)
            actual_index_order = []
            independent_edges = []
            for position, (index, chord, target, layer) in enumerate(
                    zip(path['indices'], path['chords'], targets, layers), 1):
                assert type(index) is int and 0 <= index < len(layer)
                assert chord == layer[index], (scope, expected_index, position, chord, layer[index])
                assert len(chord) == 4 and chord == sorted(chord) and len(set(chord)) == 4
                assert all(type(pitch) is int and 0 <= pitch <= 127 for pitch in chord)
                assert chord[-1] == target
                assert tuple(chord) in {tuple(candidate) for candidate in layer}
                actual_index_order.append(index)
                if position > 1:
                    previous = path['chords'][position - 2]
                    independent_edges.append(sum(abs(a - b) for a, b in zip(previous, chord)))
            assert actual_index_order == path['indices']
            assert independent_edges == path['per_step'] and len(independent_edges) == 6
            assert sum(independent_edges) == path['total']
            expected_groups.append(path['chords'])
            expected_notes.extend(pitch for chord in path['chords'] for pitch in chord)
            ordered_keys.append((path['total'], tuple(reversed(path['indices']))))
        assert ordered_keys == sorted(ordered_keys)

    movement = parse_harmonization(stdout_movement)
    functional = parse_harmonization(stdout_functional)
    for parsed in (movement, functional):
        assert list(parsed) == ['both', 'quintal', 'quartal']
        for scope in ['both', 'quintal', 'quartal']:
            section = scopes[scope]
            actual_paths = parsed[scope]
            assert len(actual_paths) == section['k']
            for number, (actual, expected) in enumerate(zip(actual_paths, section['paths']), 1):
                assert actual['number'] == number
                assert actual['chords'] == expected['chords']
                assert actual['per_step'] == expected['per_step']
                assert sum(actual['per_step']) == actual['total'] == expected['total']
                assert len(actual['chords']) == 7
                assert actual['summary'] == ('no pathways, Mixed' if parsed is functional else None)
    return {'profiles_oracles': {'movement': 'matched', 'functional': 'matched'},
            'scope_counts': {'both': 5, 'quintal': 3, 'quartal': 3},
            'progressions': 11, 'chord_tuples': 77, 'edge_values': 66,
            'expected_note_events': 308, 'expected_groups': expected_groups,
            'expected_notes': expected_notes,
            'functional_limit': 'All eleven expected paths have zero canonical pathway matches; this fixture has equal functional keys and does not demonstrate a nontrivial reorder.'}


def validate_finite_oracles():
    q878_bytes = ORBIT_TIE_ORACLE.read_bytes()
    q878_root = json.loads(q878_bytes)
    q878 = q878_root['witness']
    assert q878['previous'] == [52, 60, 66, 73]
    assert q878['next_orbit'] == 'Q878' and len(q878['all_candidates']) == 60
    ties = q878['minimum_cost_ties']
    assert [(row['pcs'], row['voicing'], row['cost'], row['bottom']) for row in ties] == [
        ([0, 3, 4, 7], [52, 60, 67, 75], 3, 52),
        ([2, 3, 6, 11], [51, 59, 66, 74], 3, 51),
    ]
    assert q878['expected_selected'] == ties[1]
    q686_bytes = Q686_ORACLE.read_bytes()
    q686 = json.loads(q686_bytes)
    assert q686['input_previous'] == [48, 55, 62, 69]
    assert q686['next_orbit'] == 'Q686' and len(q686['all_candidates']) == 24
    assert q686['expected_selected']['voicing'] == [48, 54, 62, 68]
    assert q686['expected_selected']['cost'] == 2
    return {'q878_candidate_count': len(q878['all_candidates']),
            'q878_ties': ties, 'q878_sha256': hashlib.sha256(q878_bytes).hexdigest(),
            'q686_candidate_count': len(q686['all_candidates']),
            'q686_expected_selected': q686['expected_selected'],
            'q686_sha256': hashlib.sha256(q686_bytes).hexdigest()}


def assert_closed_success(name, exe, args):
    code, stderr = launch_closed_reader(name, exe, args)
    assert code == 0 and not stderr, (name, code, stderr)


def main():
    assert platform.system() == 'Darwin', platform.platform()
    assert os.environ.get('CARGO_TARGET_DIR') == str(TARGET_ROOT), os.environ.get('CARGO_TARGET_DIR')
    assert os.environ.get('RUSTUP_TOOLCHAIN') == '1.100.1', os.environ.get('RUSTUP_TOOLCHAIN')
    for name, (exe, args) in BINARIES.items():
        assert_closed_success('closed-stdout-' + name, exe, args)

    matrix_path = ROOT / f'distance-matrix-{PROFILE}.csv'
    matrix_result, matrix_bytes = run_to_file('normal-distance-matrix', BINARIES['distance_matrix'][0], [], matrix_path)
    assert matrix_result.returncode == 0 and not matrix_result.stderr
    matrix_lines = matrix_bytes.decode('utf-8').splitlines()
    assert len(matrix_lines) == 51_757 and matrix_lines[0] == 'source_pcs,source_orbit,target_pcs,target_orbit,distance'
    matrix_rows = [line.split(',') for line in matrix_lines[1:]]
    assert all(len(row) == 5 for row in matrix_rows)
    def chord_key(value): return tuple(int(pc) for pc in value.split('-'))
    sources = sorted({chord_key(row[0]) for row in matrix_rows})
    assert len(sources) == 228
    assert [chord_key(row[0]) for row in matrix_rows] == [source for source in sources for _ in range(227)]
    for source in sources:
        targets = [chord_key(row[2]) for row in matrix_rows if chord_key(row[0]) == source]
        assert len(targets) == 227 and source not in targets
        assert targets == sorted(targets)

    farthest, farthest_bytes = run_to_file('normal-farthest', BINARIES['farthest'][0], [], ROOT / f'farthest-{PROFILE}.txt')
    farthest_text = farthest_bytes.decode('utf-8')
    assert farthest.returncode == 0 and not farthest.stderr
    assert 'total: 228' in farthest_text and 'Farthest chords (d=7)' in farthest_text
    distribution = {
        int(distance): int(count)
        for distance, count in re.findall(r'^  d=(\d+): (\d+) chords$', farthest_text, re.M)
    }
    assert distribution == {0: 1, 1: 8, 2: 18, 3: 36, 4: 45, 5: 66, 6: 44, 7: 10}
    assert 'Max geodesics at d=6: 176' in farthest_text
    saddle_lines = [line for line in farthest_text.splitlines() if re.match(r'  \[[0-9, ]+\] bc=', line)]
    assert len(saddle_lines) == 6, saddle_lines
    saddle_values = [float(line.rsplit('bc=', 1)[1]) for line in saddle_lines]
    saddle_pcs = {tuple(int(pc) for pc in re.search(r'\[([^]]+)\]', line).group(1).split(', ')) for line in saddle_lines}
    oracle_bytes = CENTRALITY_ORACLE.read_bytes()
    oracle = json.loads(oracle_bytes)
    oracle_max = max(row['normalized_float'] for row in oracle['scores'])
    oracle_saddles = {tuple(row['pcs']) for row in oracle['scores'] if row['normalized_float'] == oracle_max}
    assert saddle_pcs == oracle_saddles
    assert all(round(value, 6) == round(oracle_max, 6) for value in saddle_values)

    ridge, ridge_bytes = run_to_file('normal-ridge-report', BINARIES['oth_ridge_verify'][0], [], ROOT / f'oth-ridge-{PROFILE}.txt')
    ridge_text = ridge_bytes.decode('utf-8')
    assert ridge.returncode == 0 and not ridge.stderr
    ridge_lines = set(ridge_text.splitlines())
    for line in [
        '  [PASS] |B| = 228', '  [PASS] # orbits = 14',
        '  [PASS] orbit sizes sum to 228', '  [PASS] max orbit degree = 8',
        '  [PASS] degree-8 orbits = {Q777, Q787, Q686}',
        '  [PASS] |ridge| = 30 (= 12 + 12 + 6)',
        '  [PASS] max-betweenness orbit is Q686 (Saddle)',
        'max inversion stability = 2 achieved by: [Q676, Q686, Q688]',
        '  [PASS] Q686 attains max inversion stability',
        '  [FAIL] Q686 is the *unique* max-inversion-stability orbit',
        '  [PASS] Q686 has max degree (tied with Q777, Q787)',
        '  [PASS] no atomic edges between ridge chords (ridge-edge theorem)',
        'total ordered length-2 ridge walks = 384',
        '  [PASS] total ordered length-2 ridge walks = 384',
        '  [PASS] # distinct walk types = 6',
        'ordered walks via Q786 = 288 / 384 = 0.7500',
        '  [PASS] Q786 mediates 75% of all length-2 ridge walks (NOT 87.5%)',
        'R(Q777) ∩ R(Q787) ∩ R(Q686) = [Q786]',
        '  [PASS] Q786 is the unique orbit reachable from all three ridge orbits in 1 step',
        '  [PASS] Saddle (Q686) cannot reach Q877 in one step (wing asymmetry)',
        'of 240 pcset edges out of ridge chords, 48 require fiber rotation at the voicing level',
        '  [PASS] AT LEAST ONE pcset edge needs voicing rotation (pcset-vs-voicing distinction is real)',
    ]:
        assert line in ridge_lines, line
    assert ridge_text.count('  [FAIL]') == 1
    orbit_facts = {
        'Q777': (12, 8), 'Q767': (12, 4), 'Q787': (12, 8), 'Q676': (6, 4),
        'Q686': (6, 8), 'Q878': (12, 4), 'Q868': (12, 4), 'Q776': (24, 5),
        'Q877': (24, 6), 'Q867': (24, 4), 'Q876': (24, 5), 'Q788': (24, 4),
        'Q786': (24, 6), 'Q688': (12, 6),
    }
    for orbit_id, (size, degree) in orbit_facts.items():
        assert re.search(rf'^  {orbit_id}  size=\s*{size} degree={degree} recipe=', ridge_text, re.M)
        assert f'  [PASS] {orbit_id} per-chord neighbor sum = {degree}' in ridge_lines
    connector_rows = {
        'Q776': '(Summit=1.00, Plateau=0.00, Saddle=1.00)',
        'Q786': '(Summit=1.00, Plateau=2.00, Saddle=1.00)',
        'Q867': '(Summit=1.00, Plateau=0.00, Saddle=0.00)',
        'Q877': '(Summit=1.00, Plateau=1.00, Saddle=0.00)',
    }
    for orbit_id, values in connector_rows.items():
        assert f'  [PASS] {orbit_id} -> {values} expected ' in ridge_text

    cli = BINARIES['cli'][0]
    for label, args in [('help', ['--help']), ('version', ['--version'])]:
        result, raw = run_with_file_size_limit(
            f'clap-{label}-stdout-efbig', cli, args,
            ROOT / f'clap-{label}-efbig-{PROFILE}.out')
        assert result.returncode == 1 and not raw and result.stderr, (label, result.returncode, result.stderr)
    normal_help = run_captured('clap-help-normal', cli, ['--help'])
    normal_version = run_captured('clap-version-normal', cli, ['--version'])
    assert normal_help.returncode == 0 and b'Usage:' in normal_help.stdout
    assert normal_version.returncode == 0 and not normal_version.stderr
    assert normal_version.stdout == b'mt 0.7.0\n', normal_version.stdout
    for label, args in [('help', ['--help']), ('version', ['--version'])]:
        code, stderr = launch_closed_reader(f'clap-{label}-closed-stdout', cli, args)
        assert code == 0 and not stderr, (label, code, stderr)
    app_efbig, app_bytes = run_with_file_size_limit(
        'application-stdout-efbig', cli, ['oth', 'modes', '--opening', '1'],
        ROOT / f'application-efbig-{PROFILE}.out')
    assert app_efbig.returncode == 1 and not app_bytes and app_efbig.stderr
    json_export = run_captured('oth-export-full-json', cli, ['oth', 'export'])
    assert json_export.returncode == 0 and not json_export.stderr
    json_summary = validate_full_json_export(json_export.stdout.decode('utf-8'))
    finite_oracles = validate_finite_oracles()
    code, stderr = launch_closed_reader('closed-stdout-invalid-orbit', cli,
                                        ['oth', 'modes', '--orbit', 'Q777suffix'])
    assert code == 1 and b'invalid orbit' in stderr
    code, stderr = launch_closed_reader('closed-stdout-clap-error', cli,
                                        ['oth', 'modes', '--unknown'])
    assert code == 2 and (b'Usage:' in stderr or b'usage:' in stderr)

    geo = BINARIES['geodesic'][0]
    orbit = BINARIES['orbit_progression'][0]
    harm = BINARIES['harmonize_melody'][0]
    geo_base = ['--start-orbit', 'Q777', '--start-pitch', 'C3',
                '--end-orbit', 'Q686', '--end-pitch', 'C3']
    geo_value_pairs = [('--start-orbit', 'Q777'), ('--start-pitch', 'C3'),
                       ('--end-orbit', 'Q686'), ('--end-pitch', 'C3'),
                       ('--export-midi', str(ROOT / 'matrix.mid')),
                       ('--duration', 'whole'), ('--bpm', '120')]
    for flag, _value in geo_value_pairs:
        args = [token for i in range(0, len(geo_base), 2)
                for token in geo_base[i:i + 2] if geo_base[i] != flag]
        code, stderr = launch_closed_reader(f'geodesic-missing-{flag}', geo, args + [flag])
        assert code == 1 and flag.encode() in stderr
        args_with_next = [*args, flag, '--allow-inversions']
        code, stderr = launch_closed_reader(f'geodesic-missing-before-next-{flag}', geo, args_with_next)
        assert code == 1 and flag.encode() in stderr
    for flag, value in geo_value_pairs:
        args = list(geo_base)
        if flag in ('--start-orbit', '--start-pitch', '--end-orbit', '--end-pitch'):
            idx = args.index(flag)
            args[idx + 1] = value
        else:
            args.extend([flag, value])
        args.extend([flag, value])
        code, stderr = launch_closed_reader(f'geodesic-duplicate-{flag}', geo, args)
        assert code == 1 and b'duplicate' in stderr.lower()
    orbit_value_pairs = [('--input', str(INPUT)), ('--root-pitch', 'C3'),
                         ('--export-midi', str(ROOT / 'matrix-orbit.mid')),
                         ('--duration', 'whole'), ('--bpm', '120'), ('--inversion', '0')]
    for flag, value in orbit_value_pairs:
        args = (['--input', '--root-pitch', 'C3'] if flag == '--input'
                else ['--input', str(INPUT), flag])
        code, stderr = launch_closed_reader(f'orbit-missing-{flag}', orbit, args)
        assert code == 1 and flag.encode() in stderr
        args = (['--input', '--root-pitch', 'C3'] if flag == '--input'
                else ['--input', str(INPUT), flag, '--inversion', '0'])
        if flag == '--inversion':
            args = ['--input', str(INPUT), flag, '--root-pitch', 'C3']
        code, stderr = launch_closed_reader(f'orbit-missing-before-next-{flag}', orbit, args)
        assert code == 1 and flag.encode() in stderr
        duplicate = ['--input', str(INPUT), flag, value, flag, value]
        code, stderr = launch_closed_reader(f'orbit-duplicate-{flag}', orbit, duplicate)
        assert code == 1 and b'duplicate' in stderr.lower()
    for flag, args in [('--allow-inversions', ['--allow-inversions', '--allow-inversions']),
                       ('--list-all', ['--list-all', '--list-all'])]:
        code, stderr = launch_closed_reader(f'geodesic-duplicate-{flag}', geo, [*geo_base, *args])
        assert code == 1 and b'duplicate' in stderr.lower()
    for args, label in [
        (['--sort='], 'sort-equals-empty'),
        (['--sort', 'movement'], 'sort-separated'),
        (['--sort=unsupported'], 'sort-unknown'),
        (['--export-midi'], 'export-path-missing'),
    ]:
        code, stderr = launch_closed_reader('harmonize-' + label, harm, args)
        assert code == 1 and stderr
    for flag, value in [('--duration', 'eighth'), ('--inversion', '4'),
                        ('--bpm', '-1'), ('--bpm', '60000001'),
                        ('--bpm', '4294967295')]:
        code, stderr = launch_closed_reader(f'orbit-invalid-{flag}-{value}', orbit,
            ['--input', str(INPUT), flag, value])
        assert code == 1 and flag.encode() in stderr
    for bpm in ['0', '1', '2', '3', '4', '120', '60000000', '60000001', '4294967295']:
        code, stderr = launch_closed_reader(f'geodesic-bpm-{bpm}', geo,
            [*geo_base, '--bpm', bpm])
        assert (code == 0) == (bpm in ('4', '120', '60000000'))
        if code != 0:
            assert b'--bpm' in stderr
        orbit_result, orbit_stderr = launch_closed_reader(f'orbit-bpm-{bpm}', orbit,
            ['--input', str(INPUT), '--bpm', bpm])
        assert (orbit_result == 0) == (bpm in ('4', '120', '60000000'))
        if orbit_result != 0:
            assert b'--bpm' in orbit_stderr
    valid_geo_flags = run_captured('geodesic-boolean-value-adjacency', geo,
        [*geo_base, '--allow-inversions', '--bpm', '120', '--list-all', '--duration', 'half'])
    assert valid_geo_flags.returncode == 0 and not valid_geo_flags.stderr
    for inversion in range(4):
        valid_inversion = run_captured(f'orbit-inversion-{inversion}-without-export', orbit,
            ['--input', str(INPUT), '--root-pitch', 'C3', '--inversion', str(inversion)])
        assert valid_inversion.returncode == 0 and not valid_inversion.stderr
    outdir = ROOT / 'directory-destination'
    outdir.mkdir(exist_ok=True)
    sentinel = ROOT / 'sentinel.mid'
    sentinel.write_bytes(b'preserve-existing-destination')

    invalid_cases = [
        ('invalid-geodesic-preserves-sentinel', geo,
         ['--start-orbit', 'Q777', '--start-pitch', 'G9', '--end-orbit', 'Q686', '--end-pitch', 'C3', '--export-midi', str(sentinel)]),
        ('invalid-orbit-inversion-preserves-sentinel', orbit,
         ['--input', str(INPUT), '--root-pitch', 'A7', '--inversion', '1', '--export-midi', str(sentinel)]),
        ('invalid-harmonize-sort-preserves-sentinel', harm,
         ['--sort=unsupported', '--export-midi', str(sentinel)]),
    ]
    for name, exe, args in invalid_cases:
        sentinel.write_bytes(b'preserve-existing-destination')
        code, stderr = launch_closed_reader(name, exe, args)
        assert code == 1 and stderr and sentinel.read_bytes() == b'preserve-existing-destination', (name, code, stderr)
        absent = ROOT / f'{name}-absent.mid'
        absent.unlink(missing_ok=True)
        args_without_destination = list(args)
        args_without_destination[-1] = str(absent)
        code, stderr = launch_closed_reader(name + '-absent', exe, args_without_destination)
        assert code == 1 and stderr and not absent.exists(), (name, code, stderr)

    bad_orbit_file = ROOT / 'bad-orbit-input.txt'
    bad_orbit_file.write_text('# skipped\n\nQ777suffix\n')
    code, stderr = launch_closed_reader('orbit-input-line-error', orbit,
        ['--input', str(bad_orbit_file)])
    assert code == 1 and b'--input line 3' in stderr and b'Q777suffix' in stderr
    empty_orbit_file = ROOT / 'empty-orbit-input.txt'
    empty_orbit_file.write_text('# no data\n\n')
    code, stderr = launch_closed_reader('orbit-empty-input-error', orbit,
        ['--input', str(empty_orbit_file)])
    assert code == 1 and b'contains no orbit lines' in stderr

    zero_edge_args = ['--start-orbit', 'Q777', '--start-pitch', 'C3', '--end-orbit', 'Q777', '--end-pitch', 'C3']
    same, same_bytes = run_to_file('geodesic-zero-edge-physical-same', geo, zero_edge_args, ROOT / f'geodesic-zero-edge-{PROFILE}.txt')
    assert same.returncode == 0 and not same.stderr and b'total voice movement: 0 semitones' in same_bytes
    zero_edge_export_path = ROOT / f'geodesic-zero-edge-{PROFILE}.mid'
    same_export = run_captured('geodesic-zero-edge-physical-same-export', geo,
                               [*zero_edge_args, '--export-midi', str(zero_edge_export_path)])
    assert same_export.returncode == 0 and not same_export.stderr
    assert names_to_midi(same_export.stdout.decode()) == [[48, 55, 62, 69]]
    assert b'total voice movement: 0 semitones' in same_export.stdout
    zero_edge_smf = validate_file(zero_edge_export_path, same_export.stdout.decode(),
                                  [0], 1920, 4, 2, 500000)
    zero_edge_note_ons = [event for event in zero_edge_smf['tracks'][1] if event[1] == 'on']
    assert [event[3] for event in zero_edge_note_ons] == [48, 55, 62, 69]
    mismatch_args = ['--start-orbit', 'Q777', '--start-pitch', 'C3', '--end-orbit', 'Q777', '--end-pitch', 'C4', '--export-midi', str(sentinel)]
    sentinel.write_bytes(b'preserve-existing-destination')
    code, stderr = launch_closed_reader('geodesic-zero-edge-octave-mismatch', geo, mismatch_args)
    assert code == 1 and b'zero-edge path endpoints' in stderr and sentinel.read_bytes() == b'preserve-existing-destination'
    mismatch_absent = ROOT / f'geodesic-zero-edge-mismatch-absent-{PROFILE}.mid'
    mismatch_absent.unlink(missing_ok=True)
    mismatch_absent_args = [*mismatch_args[:-1], str(mismatch_absent)]
    code, stderr = launch_closed_reader('geodesic-zero-edge-octave-mismatch-absent', geo, mismatch_absent_args)
    assert code == 1 and b'zero-edge path endpoints' in stderr and not mismatch_absent.exists()

    code, stderr = launch_closed_reader('directory-file-failure', orbit,
        ['--input', str(INPUT), '--export-midi', str(outdir)])
    assert code == 1 and b'write MIDI file' in stderr and str(outdir).encode() in stderr

    export_cases = [
        ('geodesic', geo, ['--start-orbit', 'Q777', '--start-pitch', 'C3', '--end-orbit', 'Q686', '--end-pitch', 'C3'], ROOT / f'geodesic-{PROFILE}.mid', 2, [0], 1920, 4, 2, 500000),
        ('orbit_progression', orbit, ['--input', str(INPUT)], ROOT / f'orbit-progression-{PROFILE}.mid', 2, [0], 1920, 4, 2, 500000),
        ('harmonize_melody', harm, [], ROOT / f'harmonize-{PROFILE}.mid', 3, [0, 1], 240, 7, 3, 500000),
    ]
    decoded = {}
    for name, exe, args, path, tracks, channels, duration, signature, denominator, tempo in export_cases:
        normal = run_captured('normal-export-' + name, exe, [*args, '--export-midi', str(path)])
        assert normal.returncode == 0 and not normal.stderr, (name, normal.stderr)
        groups = names_to_midi(normal.stdout.decode())
        assert groups, (name, normal.stdout[:200])
        parsed = parse_smf(path)
        assert parsed['track_count'] == tracks and parsed['division'] == 480
        decoded[name] = {'path': str(path), 'bytes': parsed['bytes'], 'format': parsed['format'],
                         'tracks': parsed['track_count'], 'division': parsed['division'],
                         'stdout_positions': groups, 'note_on_count': sum(1 for tr in parsed['tracks'] for e in tr if e[1]=='on')}
        code, stderr = launch_closed_reader('valid-export-before-closed-stdout-' + name,
                                             exe, [*args, '--export-midi', str(path)])
        assert code == 0 and not stderr and path.is_file(), (name, code, stderr)
        validate_file(path, normal.stdout.decode(), channels, duration, signature, denominator, tempo)
        if name in ('geodesic', 'orbit_progression'):
            flag = ROOT / f'{name}-{PROFILE}.mid'
            for duration_name, duration_beats in [('whole', 4), ('half', 2), ('quarter', 1)]:
                no_export = run_captured(f'{name}-{duration_name}-without-export', exe,
                                         [*args, '--duration', duration_name])
                assert no_export.returncode == 0 and not no_export.stderr
                duration_file = ROOT / f'{name}-{duration_name}-{PROFILE}.mid'
                with_export = run_captured(f'{name}-{duration_name}-with-export', exe,
                                           [*args, '--duration', duration_name, '--export-midi', str(duration_file)])
                assert with_export.returncode == 0 and not with_export.stderr
                validate_file(duration_file, with_export.stdout.decode(), channels,
                              duration_beats * 480, signature, denominator, tempo)

    low_input = ROOT / f'one-q777-{PROFILE}.txt'
    low_input.write_text('Q777\n')
    low_path = ROOT / f'q777-a7-{PROFILE}.mid'
    a7 = run_captured('orbit-q777-a7-positive-export', orbit,
                      ['--input', str(low_input), '--root-pitch', 'A7', '--export-midi', str(low_path)])
    assert a7.returncode == 0 and not a7.stderr
    assert names_to_midi(a7.stdout.decode()) == [[105, 112, 119, 126]]
    validate_file(low_path, a7.stdout.decode(), [0], 1920, 4, 2, 500000)

    fixed_low = run_captured('geodesic-q777-c-minus-one-to-q686-c-minus-one', geo,
        ['--start-orbit', 'Q777', '--start-pitch', 'C-1', '--end-orbit', 'Q686', '--end-pitch', 'C-1'])
    fixed_low_text = fixed_low.stdout.decode()
    expected_low_lines = [
        'Chord-graph distance: 2 edges',
        'Geodesics found: 2',
        'Best geodesic (total voice movement: 2 semitones):',
        '  Position 1: C-1–G-1–D0–A0 (Q(7,7,7) [major], Summit)',
        '  Position 2: C-1–F#-1–D0–A0 (Q(7,8,6), Slope)  (L1: 1)',
        '  Position 3: C-1–F#-1–D0–G#0 (Q(6,8,6) [augmented], Saddle)  (L1: 1)',
    ]
    assert fixed_low.returncode == 0 and not fixed_low.stderr
    assert all(line in fixed_low_text.splitlines() for line in expected_low_lines)

    functional = run_captured('harmonize-functional-ranking', harm, ['--sort=functional'])
    functional_text = functional.stdout.decode('utf-8')
    assert functional.returncode == 0 and not functional.stderr
    sections = functional_text.split('=== ')[1:]
    expected_sections = [
        'Both dualities (quintal + quartal), K=5',
        'Quintal only, K=3',
        'Quartal only, K=3',
    ]
    assert all(any(section.startswith(title) for section in sections) for title in expected_sections)
    for section in sections:
        title = section.split(' ===', 1)[0]
        if title not in expected_sections:
            continue
        keys = []
        for line in section.splitlines():
            match = re.match(r'Progression \d+ \(total movement: (\d+) semitones \| (.*)\)$', line)
            if match:
                movement = int(match.group(1))
                summary = match.group(2).rsplit(', ', 1)[0]
                pathway_count = 0 if summary == 'no pathways' else len(summary.split(', '))
                keys.append((-pathway_count, movement))
        assert len(keys) == {'Both dualities (quintal + quartal), K=5': 5,
                             'Quintal only, K=3': 3, 'Quartal only, K=3': 3}[title]
        assert keys == sorted(keys), (title, keys)

    movement_record = next(row for row in records if row['case'] == 'normal-export-harmonize_melody')
    finite_harmonization = validate_finite_harmonization(
        movement_record['stdout'], functional.stdout.decode('utf-8'))
    harmony_smf = parse_smf(ROOT / f'harmonize-{PROFILE}.mid')
    # Track 1 carries the melody; track 2 is the channel-1 harmonization.
    harmony_track = harmony_smf['tracks'][2]
    harmony_events = [event for event in harmony_track if event[1] in ('on', 'off')]
    harmony_ons = [event for event in harmony_events if event[1] == 'on']
    harmony_offs = [event for event in harmony_events if event[1] == 'off']
    expected_harmony_notes = finite_harmonization['expected_notes']
    assert len(expected_harmony_notes) == 308
    assert len(harmony_ons) == len(harmony_offs) == 308
    assert [event[3] for event in harmony_ons] == expected_harmony_notes
    assert [event[3] for event in harmony_offs] == expected_harmony_notes
    assert all(event[2] == 1 and event[4] == 70 for event in harmony_ons)
    assert all(event[2] == 1 and event[4] == 0 for event in harmony_offs)
    for group_index, chord in enumerate(
            chord for group in finite_harmonization['expected_groups'] for chord in group):
        start = group_index * 8
        chunk = harmony_events[start:start + 8]
        assert [event[1] for event in chunk] == ['on'] * 4 + ['off'] * 4
        assert [event[3] for event in chunk[:4]] == chord
        assert [event[3] for event in chunk[4:]] == chord
        assert all(event[0] == group_index * 240 for event in chunk[:4])
        assert all(event[0] == group_index * 240 + 240 for event in chunk[4:])
    finite_harmonization['decoded_smf_note_ons'] = len(harmony_ons)
    finite_harmonization['decoded_smf_note_offs'] = len(harmony_offs)
    finite_harmonization.pop('expected_groups')
    finite_harmonization.pop('expected_notes')
    (ROOT / f'finite-harmonization-comparison-{PROFILE}.json').write_text(
        json.dumps(finite_harmonization, indent=2) + '\n')

    (ROOT / f'process-results-{PROFILE}.json').write_text(json.dumps({
        'host': platform.platform(), 'python': platform.python_version(),
        'source_lock_sha256': '72df4a8d719c5b7018e27cbdce226dd1dcf0a9acf84569e45090222f8c887f23',
        'effective_rustup_toolchain': os.environ['RUSTUP_TOOLCHAIN'],
        'cargo_target_dir': os.environ['CARGO_TARGET_DIR'],
        'accepted12_source_commit': 'ecc80f04ce99d32e7ec824848234ee6aff620756', 'reviewed_candidate_commit': '383296ead8aba1260c23f68dc2bfe9bfc11681da',
        'source_freeze': str(SOURCE_FREEZE), 'source_freeze_sha256': SOURCE_FREEZE_SHA256,
        'accepted04_centrality_oracle': str(CENTRALITY_ORACLE),
        'accepted04_centrality_oracle_sha256': hashlib.sha256(oracle_bytes).hexdigest(),
        'accepted04_max_saddle_score': oracle_max,
        'pipe_primitive': 'os.pipe; reader closed before Popen; survivor passed as stdout',
        'valid_closed_stdout_processes': list(BINARIES),
        'decoded_exports': decoded, 'full_json': json_summary,
        'finite_harmonization': finite_harmonization,
        'finite_oracles': finite_oracles, 'records': records,
    }, indent=2) + '\n')
    log = [f"host={platform.platform()} Python={platform.python_version()}",
           'closed-reader protocol: os.pipe(), close read fd before Popen, pass write fd as stdout, close parent writer after spawn, capture stderr, timeout=120s.']
    for row in records:
        log.append(json.dumps(row, sort_keys=True))
    log.append('decoded_exports=' + json.dumps(decoded, sort_keys=True))
    (ROOT / f'process-results-{PROFILE}.log').write_text('\n'.join(log) + '\n')
    print(f'PASS ({PROFILE}): actual CLI + all six example binaries tolerate closed stdout; matrix/farthest/ridge reports and geodesic zero-edge behavior are checked; invalid application/file cases fail before stdout and preserve sentinels; whole/half/quarter exports and all three valid exports precede quiet stdout cancellation and decode with expected SMF headers/tracks/tempo/ticks/notes; functional ranking is ordered by path count then movement.')

if __name__ == '__main__':
    main()
