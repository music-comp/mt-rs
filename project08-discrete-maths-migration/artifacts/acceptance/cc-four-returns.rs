// Render the archived transport probe's generated walk as the historical SMF.
// Usage: cc-four-returns WALK OUTPUT
use std::{env, fs};

fn vlq(mut n: u32) -> Vec<u8> {
    let mut bytes = vec![(n & 127) as u8];
    n >>= 7;
    while n > 0 {
        bytes.push(128 | (n & 127) as u8);
        n >>= 7;
    }
    bytes.reverse();
    bytes
}
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = kind.to_vec();
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(data);
    out
}
fn meta(kind: u8, data: &[u8]) -> Vec<u8> {
    let mut out = vec![255, kind];
    out.extend(vlq(data.len() as u32));
    out.extend(data);
    out
}
fn track(mut events: Vec<(u32, Vec<u8>)>, end: u32) -> Vec<u8> {
    events.push((end, meta(47, &[])));
    let mut prev = 0;
    let mut bytes = Vec::new();
    for (tick, event) in events {
        assert!(tick >= prev);
        bytes.extend(vlq(tick - prev));
        bytes.extend(event);
        prev = tick;
    }
    chunk(b"MTrk", &bytes)
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3);
    let walk = fs::read_to_string(&args[1]).unwrap();
    let rows: Vec<[u8; 4]> = walk
        .lines()
        .skip(1)
        .map(|line| {
            line.split_once('[')
                .unwrap()
                .1
                .split_once(']')
                .unwrap()
                .0
                .split(',')
                .map(|x| x.trim().parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 49);
    assert!(rows.windows(2).all(|p| {
        p[0].iter()
            .zip(p[1])
            .map(|(&a, b)| a.abs_diff(b) as u32)
            .sum::<u32>()
            == 1
    }));
    let ticks: Vec<u32> = (0..49).map(|i| (i / 12 * 16 + i % 12) * 480).collect();
    let end = ticks[48] + 4 * 480;
    let mut midi = chunk(b"MThd", &[0, 1, 0, 5, 1, 224]);
    let mut conductor = vec![
        (0, meta(3, b"OTH - Four returns")),
        (0, meta(81, &[7, 161, 32])),
        (0, meta(88, &[4, 2, 24, 8])),
    ];
    for (i, label) in ["C <5>", "C <5> / D", "C <5> / G", "C <5> / A", "C <5> +8va"]
        .iter()
        .enumerate()
    {
        conductor.push((ticks[12 * i], meta(6, label.as_bytes())));
    }
    midi.extend(track(conductor, end));
    for (ch, (name, program, velocity)) in [
        ("Bassoon", 70, 78),
        ("Clarinet", 71, 70),
        ("Oboe", 68, 62),
        ("Flute", 73, 68),
    ]
    .into_iter()
    .enumerate()
    {
        let mut events = vec![
            (0, meta(3, name.as_bytes())),
            (0, vec![192 + ch as u8, program]),
        ];
        let mut last = None;
        for (&tick, row) in ticks.iter().zip(&rows) {
            let pitch = row[ch];
            if last == Some(pitch) {
                continue;
            }
            if let Some(old) = last {
                events.push((tick, vec![128 + ch as u8, old, 0]));
            }
            events.push((tick, vec![144 + ch as u8, pitch, velocity]));
            last = Some(pitch);
        }
        events.push((end, vec![128 + ch as u8, last.unwrap(), 0]));
        midi.extend(track(events, end));
    }
    fs::write(&args[2], midi).unwrap();
}
