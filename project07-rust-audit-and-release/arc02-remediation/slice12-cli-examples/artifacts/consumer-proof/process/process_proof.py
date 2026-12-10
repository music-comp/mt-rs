#!/usr/bin/env python3
"""POSIX closed-reader and decoded-export evidence for Slice12 actual binaries."""
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

SOURCE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
PROFILE = sys.argv[1] if len(sys.argv) > 1 else 'debug'
if PROFILE not in ('debug', 'release'):
    raise SystemExit('profile must be debug or release')
TARGET = Path('/private/tmp/mt-rs-cc12-target') / PROFILE
ROOT = Path(__file__).parent
INPUT = ROOT / 'orbits.txt'
INPUT.write_text('# fixed process fixture\nQ777\nQ686\n')
CENTRALITY_ORACLE = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice04-centrality-normalization/artifacts/centrality_expected.json')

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
    argv = [str(executable), *args]
    try:
        process = subprocess.Popen(argv, cwd=SOURCE, stdout=write_fd,
                                   stderr=subprocess.PIPE, close_fds=True)
    finally:
        os.close(write_fd)
    stderr = process.communicate(timeout=120)[1]
    record = {'case': name, 'argv': argv, 'cwd': str(SOURCE),
              'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
              'target_root': str(TARGET), 'source_commit': 'c0c8784fbb5de15980475a73842ee1c1017f0e1d',
              'stdout_primitive': 'POSIX os.pipe; read fd closed before Popen',
              'exit': process.returncode, 'stdout_bytes_observed': 0,
              'stderr': stderr.decode('utf-8', 'replace')}
    records.append(record)
    save_partial()
    return process.returncode, stderr


def run_captured(name, executable, args):
    argv = [str(executable), *args]
    completed = subprocess.run(argv, cwd=SOURCE, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, timeout=120)
    records.append({'case': name, 'argv': argv, 'cwd': str(SOURCE),
                    'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
                    'target_root': str(TARGET), 'source_commit': 'c0c8784fbb5de15980475a73842ee1c1017f0e1d',
                    'exit': completed.returncode,
                    'stdout': completed.stdout.decode('utf-8', 'replace'),
                    'stderr': completed.stderr.decode('utf-8', 'replace')})
    save_partial()
    return completed


def run_to_file(name, executable, args, output_path):
    argv = [str(executable), *args]
    with output_path.open('wb') as output_file:
        completed = subprocess.run(argv, cwd=SOURCE, stdout=output_file,
                                   stderr=subprocess.PIPE, timeout=120)
    raw = output_path.read_bytes()
    records.append({'case': name, 'argv': argv, 'cwd': str(SOURCE),
                    'binary_sha256': hashlib.sha256(executable.read_bytes()).hexdigest(),
                    'target_root': str(TARGET), 'source_commit': 'c0c8784fbb5de15980475a73842ee1c1017f0e1d',
                    'exit': completed.returncode, 'stdout_file': str(output_path),
                    'stdout_bytes': len(raw), 'stdout_sha256': hashlib.sha256(raw).hexdigest(),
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
    tracks, offset = [], 14
    for _ in range(track_count):
        assert data[offset:offset + 4] == b'MTrk'
        length = int.from_bytes(data[offset + 4:offset + 8], 'big')
        track = data[offset + 8:offset + 8 + length]
        offset += 8 + length
        events, pos, tick, running = [], 0, 0, None
        while pos < len(track):
            delta, pos = read_vlq(track, pos)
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
    assert offset == len(data), (offset, len(data))
    return {'format': fmt, 'track_count': track_count, 'division': division,
            'tracks': tracks, 'bytes': len(data)}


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
    assert conductor[-1][1:3] == ('meta', 0x2f)
    expected_groups = names_to_midi(stdout)
    assert expected_groups, stdout[:300]
    for track, channel, velocity in zip(tracks[1:], expected_channels, [80, 70][:len(expected_channels)]):
        assert track[0] == (0, 'program', channel, 0)
        ons = [event for event in track if event[1] == 'on']
        offs = [event for event in track if event[1] == 'off']
        if len(expected_channels) == 1:
            assert all(len(group) == 4 for group in expected_groups)
            expected_notes = [pitch for group in expected_groups for pitch in group]
        elif channel == 0:
            expected_notes = [pitch for _ in range(11) for pitch in [60, 62, 64, 62, 67, 69, 72]]
        else:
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
        assert track[-1][0] == (ons[-1][0] + duration if ons else 0)
    return parsed


def assert_closed_success(name, exe, args):
    code, stderr = launch_closed_reader(name, exe, args)
    assert code == 0 and not stderr, (name, code, stderr)


def main():
    assert platform.system() == 'Darwin', platform.platform()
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
    assert '[FAIL]' in ridge_text and 'Q686 is the *unique* max-inversion-stability orbit' in ridge_text
    assert '|B| = 228' in ridge_text and 'Q786 mediates 75%' in ridge_text

    cli = BINARIES['cli'][0]
    code, stderr = launch_closed_reader('closed-stdout-invalid-orbit', cli,
                                        ['oth', 'modes', '--orbit', 'Q777suffix'])
    assert code == 1 and b'invalid orbit' in stderr
    code, stderr = launch_closed_reader('closed-stdout-clap-error', cli,
                                        ['oth', 'modes', '--unknown'])
    assert code == 2 and (b'Usage:' in stderr or b'usage:' in stderr)

    geo = BINARIES['geodesic'][0]
    orbit = BINARIES['orbit_progression'][0]
    harm = BINARIES['harmonize_melody'][0]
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
    mismatch_args = ['--start-orbit', 'Q777', '--start-pitch', 'C3', '--end-orbit', 'Q777', '--end-pitch', 'C4', '--export-midi', str(sentinel)]
    sentinel.write_bytes(b'preserve-existing-destination')
    code, stderr = launch_closed_reader('geodesic-zero-edge-octave-mismatch', geo, mismatch_args)
    assert code == 1 and b'zero-edge path endpoints' in stderr and sentinel.read_bytes() == b'preserve-existing-destination'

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

    (ROOT / f'process-results-{PROFILE}.json').write_text(json.dumps({
        'host': platform.platform(), 'python': platform.python_version(),
        'source_lock_sha256': 'bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd',
        'accepted04_centrality_oracle': str(CENTRALITY_ORACLE),
        'accepted04_centrality_oracle_sha256': hashlib.sha256(oracle_bytes).hexdigest(),
        'accepted04_max_saddle_score': oracle_max,
        'pipe_primitive': 'os.pipe; reader closed before Popen; survivor passed as stdout',
        'valid_closed_stdout_processes': list(BINARIES),
        'decoded_exports': decoded, 'records': records,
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
