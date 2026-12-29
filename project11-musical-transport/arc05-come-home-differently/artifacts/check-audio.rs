//! Standalone Rust check of the PCM output. Takes the WAV file and the score as arguments.
use std::{env, f64::consts::TAU, fs};
const SR: usize = 44_100;
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let bytes = fs::read(&args[0]).unwrap();
    let raw = fs::read(&args[1]).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(&bytes[20..24], &[1, 0, 2, 0]);
    assert_eq!(&bytes[24..28], &(SR as u32).to_le_bytes());
    assert_eq!(&bytes[34..40], b"\x10\x00data");
    assert_eq!(bytes.len(), 51 * 4 * SR + 44);
    assert_eq!(&bytes[40..44], &((bytes.len() - 44) as u32).to_le_bytes());
    let (frames, rem) = bytes[44..].as_chunks::<4>();
    assert!(rem.is_empty());
    let stereo: Vec<_> = frames
        .iter()
        .map(|x| {
            [
                f64::from(i16::from_le_bytes([x[0], x[1]])) / 32768.,
                f64::from(i16::from_le_bytes([x[2], x[3]])) / 32768.,
            ]
        })
        .collect();
    let peak = stereo.iter().flatten().map(|v| v.abs()).fold(0., f64::max);
    assert!((0.85..0.94).contains(&peak));
    let rms = |rows: &[[f64; 2]]| {
        (rows.iter().flatten().map(|v| v * v).sum::<f64>() / (2 * rows.len()) as f64).sqrt()
    };
    assert!(rms(&stereo[50 * SR..]) < 0.005);
    assert!(stereo.iter().any(|[x, y]| (x - y).abs() > 0.1));
    let (bars, tail) = raw.as_chunks::<4>();
    assert_eq!(bars.len(), 32);
    assert!(tail.is_empty());
    println!(
        "Stereo 44100 Hz, 51 s incl. decay, peak {:.2} dBFS",
        20. * peak.log10()
    );
    for (bar, row) in bars.iter().enumerate() {
        let start = bar * 3 * SR / 2;
        let amp = rms(&stereo[start..start + 3 * SR / 2]);
        assert!(amp > 0.01);
        // Half-second Hann window after the last attack in each two-beat stop. Compare local
        // fundamental energy with the neighbouring equal-tempered semitones.
        let wave = &stereo[start + 9 * SR / 10..start + 9 * SR / 10 + SR / 2];
        let energy = |key: u8| {
            let frequency = 440. * 2.0_f64.powf((f64::from(key) - 69.) / 12.);
            let (mut re, mut im) = (0., 0.);
            for (i, [l, r]) in wave.iter().enumerate() {
                let t = i as f64 / SR as f64;
                let w = (l + r) * (1. - (TAU * 2. * t).cos());
                let (s, c) = (frequency * TAU * t).sin_cos();
                re += w * c;
                im += w * s;
            }
            re * re + im * im
        };
        let margin = row.map(|p| 10. * (energy(p) / energy(p - 1).max(energy(p + 1))).log10());
        println!(
            "{:02} {:?}  RMS {:.1} dBFS  margins {:.1?} dB",
            bar + 1,
            row,
            20. * amp.log10(),
            margin
        );
        assert!(margin.into_iter().all(|x| x > 0.));
    }
}
