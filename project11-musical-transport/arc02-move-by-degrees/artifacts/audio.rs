//! Render the actual MIDI parts to a stereo PCM preview using simple additive voices.
use super::{END, Note, Q, TEMPO};
use std::{f64::consts::TAU, ffi::OsStr, fs};
const RATE: usize = 44100;
fn sample(tick: u32) -> usize {
    (tick as u64 * TEMPO as u64 * RATE as u64 / (Q as u64 * 1_000_000)) as usize
}
pub fn render(parts: &[Vec<Note>; 4], out: &OsStr) {
    let mut mix = vec![[0.0_f64; 2]; sample(END) + RATE * 3];
    for (p, part) in parts.iter().enumerate() {
        let pan: [f64; 4] = [0.39, 0.64, 0.25, 0.76];
        let angle = pan[p] * TAU / 4.0;
        for &(on, off, key, velocity) in part {
            let a = sample(on);
            let b = sample(off);
            let f = 440.0 * 2.0_f64.powf((f64::from(key) - 69.0) / 12.0);
            let level = (f64::from(velocity) / 84.0).powf(1.35) * [0.88, 0.74, 1.0, 0.8][p];
            for (j, frame) in mix[a..b + RATE * 2].iter_mut().enumerate() {
                let t = j as f64 / RATE as f64;
                let rel = ((a + j).saturating_sub(b)) as f64 / RATE as f64;
                let mut x = TAU * f * t;
                let tone = if p < 2 {
                    let vib = (TAU * (4.3 + 0.38 * p as f64) * t).sin() * (1.0 - (-3.0 * t).exp());
                    x += 0.00036 * f * vib + 0.1 * (TAU * 0.45 * t).sin();
                    let swell = (1.0 - (-10.0 * t).exp())
                        * (0.89 + 0.09 * (3.2 * t).sin())
                        * (-5.5 * rel).exp();
                    let body = 0.64 * x.sin()
                        + 0.28 * (x * 2.0).sin()
                        + 0.14 * (3.0 * x + 0.24).sin()
                        + 0.052 * (4.0 * x).sin()
                        + 0.039 * (5.0 * x).sin();
                    swell * (body + 0.21 * (x * 1.0013).sin()) + 0.19 * x.sin() * (-6.0 * t).exp()
                } else if p == 2 {
                    (x.sin() * (-0.91 * t).exp()
                        + 0.49 * (2.001 * x).sin() * (-2.75 * t).exp()
                        + 0.22 * (3.01 * x).sin() * (-4.8 * t).exp()
                        + 0.16 * (5.02 * x).sin() * (-12.0 * t).exp())
                        * (-5.5 * rel).exp()
                } else {
                    (0.84 * x.sin() * (-0.76 * t).exp()
                        + 0.17 * (x * 1.0016).sin() * (-1.05 * t).exp()
                        + 0.26 * (3.992 * x).sin() * (-3.2 * t).exp()
                        + 0.07 * (6.23 * x).sin() * (-15.0 * t).exp())
                        * (-3.9 * rel).exp()
                };
                let s = level * tone * (1.0 - (-225.0 * t).exp());
                frame[0] += s * angle.cos();
                frame[1] += s * angle.sin();
            }
        }
    }
    // Short reflections feed four differently timed, low-pass decay lines.
    for (dt, feedback) in [(1687, 0.79), (2099, 0.78), (2837, 0.73), (3391, 0.69)] {
        let mut delay = vec![[0.0; 2]; dt];
        let mut last = [0.0; 2];
        for (n, frame) in mix.iter_mut().enumerate() {
            let taps = &mut delay[n % dt];
            let dry = *frame;
            for ch in 0..2 {
                last[ch] += 0.46 * (taps[ch] - last[ch]);
                frame[ch] += 0.073 * last[ch];
                taps[ch] = dry[1 - ch] + feedback * last[ch];
            }
        }
    }
    let peak = mix.iter().flatten().map(|x| x.abs()).fold(0.0, f64::max);
    assert!(peak.is_finite() && peak > 0.01);
    let len = mix.len();
    let bytes = (len * 4) as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 2, 0]);
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((4 * RATE as u32).to_le_bytes());
    wav.extend([4, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for (n, frame) in mix.into_iter().enumerate() {
        let fade = ((len - n) as f64 / 22050.0).min(1.0);
        for x in frame {
            let y = (x / peak * 29500.0 * fade).round() as i16;
            wav.extend(y.to_le_bytes());
        }
    }
    assert_eq!(wav.len(), bytes as usize + 44);
    fs::write(out, wav).unwrap();
}
