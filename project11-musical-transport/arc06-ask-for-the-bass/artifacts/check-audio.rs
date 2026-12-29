//! Check the stereo preview at every one of the prescribed musical stops.
use std::{env, f64::consts::TAU, fs};
const RATE: usize = 44100;
fn sample(beat: usize) -> usize {
    beat * RATE * (60_000_000 / 76) / 1_000_000
}
fn main() {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let schedule = fs::read_to_string(&args[1]).unwrap();
    let pair = schedule.lines().any(|l| l.starts_with("26 stops,"));
    let end = if pair { 33 } else { 52 };
    let bytes = fs::read(&args[0]).unwrap();
    assert_eq!(&bytes[..4], b"RIFF");
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(&bytes[20..24], &[1, 0, 2, 0]);
    assert_eq!(&bytes[24..28], &(RATE as u32).to_le_bytes());
    assert_eq!(&bytes[34..36], &16u16.to_le_bytes());
    let (frames, tail) = bytes[44..].as_chunks::<4>();
    assert!(tail.is_empty());
    assert_eq!(frames.len(), sample(end) + 3 * RATE);
    let pcm: Vec<_> = frames
        .iter()
        .map(|p| {
            [
                i16::from_le_bytes([p[0], p[1]]),
                i16::from_le_bytes([p[2], p[3]]),
            ]
            .map(|s| f64::from(s) / 32768.)
        })
        .collect();
    let rms = |x: &[[f64; 2]]| {
        (x.iter().flatten().map(|v| v * v).sum::<f64>() / (2 * x.len()) as f64).sqrt()
    };
    let peak = pcm.iter().flatten().map(|s| s.abs()).fold(0.0, f64::max);
    assert!((0.85..0.95).contains(&peak));
    assert!(pcm.iter().any(|[a, b]| (a - b).abs() > 0.1));
    assert!(rms(&pcm[sample(end) + RATE * 2..]) < 0.005);
    for &rest in if pair { &[16][..] } else { &[16, 35][..] } {
        assert!(rms(&pcm[sample(rest) + RATE / 2..sample(rest + 1)]) < 0.025);
    }
    println!(
        "Stereo 44100 Hz, {:.3} s with decay, peak {:.2} dBFS",
        pcm.len() as f64 / RATE as f64,
        20. * peak.log10()
    );

    let mut n = 0;
    for line in schedule.lines().filter(|l| l.contains("..")) {
        let (beat, rest) = line.trim().split_once("..").unwrap();
        let at = beat.parse::<usize>().unwrap();
        let (_, p) = rest.split_once('[').unwrap();
        let keys: [i32; 4] = p
            .trim_end_matches(']')
            .split(',')
            .map(|s| s.trim().parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let begin = sample(at) + RATE / 5;
        let window = &pcm[begin..begin + RATE / 2];
        let amp = rms(window);
        assert!(amp > 0.01);
        let power = |key: i32| {
            let f = 440. * 2f64.powf(f64::from(key - 69) / 12.);
            let mut sums = [[0., 0.]; 2];
            for (j, frame) in window.iter().enumerate() {
                let t = j as f64 / RATE as f64;
                let w = 1. - (TAU * 2. * t).cos();
                let (s, c) = (TAU * f * t).sin_cos();
                for (sum, v) in sums.iter_mut().zip(frame) {
                    sum[0] += w * v * c;
                    sum[1] += w * v * s;
                }
            }
            sums.iter().flatten().map(|x| x * x).sum::<f64>()
        };
        let db = keys.map(|key| 10. * (power(key) / power(key - 1).max(power(key + 1))).log10());
        println!(
            "Beat {at:02} {keys:?} RMS {:.1} dBFS, margins {db:.1?} dB",
            20. * amp.log10()
        );
        assert!(db.iter().all(|&x| x > 0.));
        n += 1;
    }
    assert_eq!(n, if pair { 26 } else { 40 });
}
