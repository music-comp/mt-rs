"""Check generated Arc06 MIDI events against the example transcripts."""
from pathlib import Path
import re


def track(data):
    events = []
    time = 0
    status = None
    cursor = iter(data)
    for byte in cursor:
        delta = byte & 127
        while byte & 128:
            byte = next(cursor)
            delta = delta * 128 + (byte & 127)
        time += delta
        key = next(cursor)
        if key & 128:
            status = key
            key = next(cursor)
        if status == 255:
            size = next(cursor)
            value = bytes(next(cursor) for _ in range(size))
            if key == 47:
                assert value == b"" and not list(cursor)
                return events
            if key == 81:
                assert int.from_bytes(value, "big") == 500_000
            status = None
        elif status >> 4 == 12:
            assert key == 0
        else:
            assert status >> 4 in (8, 9)
            events.append((time, status, key, next(cursor)))
    raise ValueError("missing end of track")


def read(name, count):
    data = Path(name + ".mid").read_bytes()
    assert data[:14] == bytes.fromhex("4d54686400000006000100") + bytes([count, 1, 224])
    data = data[14:]
    result = []
    for _ in range(count):
        assert data[:4] == b"MTrk"
        size = int.from_bytes(data[4:8], "big")
        result.append(track(data[8:8+size]))
        data = data[8+size:]
    assert not data and not result[0]
    return result[1:]


def notes(line):
    return [12*(int(octave)+1) + "C D EF G A B".index(letter) + bool(sharp)
            for letter, sharp, octave in re.findall(r"([A-G])(#?)(-?\d+)", line)]


def expected(rows, ticks, channel, velocity):
    result = []
    for i, row in enumerate(rows):
        result.extend((i*ticks, 144+channel, pitch, velocity) for pitch in row)
        result.extend(((i+1)*ticks, 128+channel, pitch, 0) for pitch in row)
    return result


for stem in ("return", "melody", "functional"):
    lines = Path(stem + ".txt").read_text().splitlines()
    chords = [notes(line.split(": ", 1)[1].split(" ")[0])
              for line in lines if line.strip().startswith("Position ")]
    assert all(len(chord) == 4 for chord in chords)
    if stem == "return":
        assert len(chords) == 9
        assert chords[0] == [48, 55, 62, 69]
        assert chords[-1] == [47, 54, 61, 68]
        assert read(stem, 2) == [expected(chords, 1920, 0, 80)]
    else:
        melody = [60, 62, 64, 62, 67, 69, 72] * 11
        assert [row[-1]+12 for row in chords] == melody
        assert read(stem, 3) == [
            expected([[p] for p in melody], 240, 0, 80),
            expected(chords, 240, 1, 70),
        ]
    print(stem, len(chords), "voicings matched")
