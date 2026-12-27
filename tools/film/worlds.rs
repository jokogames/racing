// The music of the trailer of the twelve circuits: uplifting trance at 140 BPM, written to a 16-bit
// stereo WAV, one Rust file and no dependency, like trance.rs and acid.rs. Everything is
// synthesized here: kick, rolling bass, hats, clap, a pluck in sixteenths with its echo, wide pads,
// and what the others do not have, a melody sung by a stack of detuned sawtooths.
//
// 24 bars of 1.714 s and the last chord ringing, 43 s in all: the opening (4 bars: pads and pluck, a
// riser), the first drop (8 bars, the melody), the breath (2 bars, no drums), the second drop (8
// bars, the melody an octave wider), and the end (2 bars ringing out under the title).
//
//     rustc -O tools/film/worlds.rs -o target/tmp/worlds.exe && target/tmp/worlds.exe target/tmp/worlds.wav

use std::f32::consts::{PI, TAU};
use std::fs::File;
use std::io::{BufWriter, Write};

const RATE: f32 = 44_100.0;
const BPM: f32 = 140.0;
const BARS: usize = 24;
/// Where each section begins, in bars.
const DROP1: usize = 4;
const BREATH: usize = 12;
const DROP2: usize = 14;
const END: usize = 22;

/// The chords, a bar each: F, G, Am, Em, then F, G, C, E, as semitones from A.
const CHORDS: [[i32; 3]; 8] = [
    [-4, 0, 3],
    [-2, 2, 5],
    [0, 3, 7],
    [-5, -2, 2],
    [-4, 0, 3],
    [-2, 2, 5],
    [-9, 3, 7],
    [-5, -1, 2],
];

/// The melody, two bars a line, in eighths: semitones from A4, `HOLD` keeping the note before.
const HOLD: i32 = 99;
const MELODY: [i32; 64] = [
    7, HOLD, HOLD, 3, HOLD, 5, 7, HOLD, 10, HOLD, HOLD, 7, HOLD, 5, 3, 5, //
    7, HOLD, HOLD, 12, HOLD, 10, 7, HOLD, 5, HOLD, HOLD, 2, HOLD, 3, 5, HOLD, //
    7, HOLD, HOLD, 3, HOLD, 5, 7, HOLD, 10, HOLD, HOLD, 12, HOLD, 14, 15, HOLD, //
    15, HOLD, 14, 12, HOLD, 10, 7, HOLD, 11, HOLD, HOLD, HOLD, 14, HOLD, 11, HOLD,
];

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

struct Track {
    left: Vec<f32>,
    right: Vec<f32>,
}
impl Track {
    fn new(length: usize) -> Self {
        Self { left: vec![0.0; length], right: vec![0.0; length] }
    }
    fn add(&mut self, at: usize, l: f32, r: f32) {
        if at < self.left.len() {
            self.left[at] += l;
            self.right[at] += r;
        }
    }
}

fn hz(semitones: f32, a: f32) -> f32 {
    a * 2f32.powf(semitones / 12.0)
}

fn chord(bar: usize) -> [i32; 3] {
    if bar >= END { [-12, 3, 7] } else { CHORDS[bar % 8] }
}

/// A low-pass of one pole's share of the way, for `cutoff` in hertz.
fn pole(cutoff: f32) -> f32 {
    1.0 - (-TAU * cutoff / RATE).exp()
}

fn dropping(bar: usize) -> bool {
    (DROP1..BREATH).contains(&bar) || (DROP2..END).contains(&bar)
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "worlds.wav".into());
    let step_samples = 60.0 / BPM / 4.0 * RATE;
    let steps = BARS * 16;
    let music = (steps as f32 * step_samples) as usize;
    let length = music + RATE as usize * 3;
    let at_step = |step: usize| (step as f32 * step_samples) as usize;
    let mut rng = Rng(0x12c1_4c17);

    let mut duck = vec![1.0f32; length];
    let (mut dry, mut pumped, mut send) =
        (Track::new(length), Track::new(length), Track::new(length));

    for step in 0..steps {
        let (bar, in_bar, at) = (step / 16, step % 16, at_step(step));
        // The last half bar before the second drop and the end is left open.
        let kicks = dropping(bar) && !(bar + 1 == BREATH && in_bar >= 12);
        if in_bar % 4 == 0 && kicks {
            let mut phase = 0.0f32;
            for i in 0..(0.36 * RATE) as usize {
                let t = i as f32 / RATE;
                phase += (47.0 + 150.0 * (-t * 34.0).exp()) / RATE;
                let click = if t < 0.003 { (1.0 - t / 0.003) * 0.3 } else { 0.0 };
                let body = (TAU * phase).sin() * (-t * 8.5).exp() * (t / 0.0015).min(1.0);
                let s = (body * 1.15).tanh() + click;
                dry.add(at + i, s, s);
                if at + i < length {
                    duck[at + i] = duck[at + i].min(1.0 - 0.72 * (-t / 0.1).exp());
                }
            }
        }
        if in_bar % 4 != 0 && dropping(bar) {
            let f = hz(chord(bar)[0].rem_euclid(12) as f32 - 12.0, 110.0);
            let (mut phase, mut low, mut low2) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..(step_samples * 0.92) as usize {
                let t = i as f32 / RATE;
                phase = (phase + f / RATE).fract();
                let g = pole(260.0 + 1500.0 * (-t * 28.0).exp());
                low += g * (2.0 * phase - 1.0 - low);
                low2 += g * (low - low2);
                let s = low2 * (t / 0.002).min(1.0) * (-t * 12.0).exp() * 0.75;
                dry.add(at + i, s, s);
            }
        }
        if dropping(bar) {
            let open = in_bar % 4 == 2;
            let (level, decay) = if open { (0.13, 20.0) } else { (0.035, 100.0) };
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for i in 0..(0.26 * RATE) as usize {
                let t = i as f32 / RATE;
                let n = rng.next();
                let s = (n - 2.0 * a + b) * level * (-t * decay).exp();
                (b, a) = (a, n);
                dry.add(at + i, s * 0.85, s * 1.1);
            }
            if in_bar == 4 || in_bar == 12 {
                let mut band = (0.0f32, 0.0f32);
                let tune = 2.0 * (PI * 1500.0 / RATE).sin();
                for i in 0..(0.3 * RATE) as usize {
                    let t = i as f32 / RATE;
                    let burst = [0.0f32, 0.011, 0.021]
                        .iter()
                        .map(|s| if t >= *s { (-(t - s) * 150.0).exp() } else { 0.0 })
                        .fold(0.0, f32::max)
                        .max((-t * 17.0).exp() * 0.55);
                    band.0 += tune * band.1;
                    let high = rng.next() - band.0 - 0.7 * band.1;
                    band.1 += tune * high;
                    let s = band.1 * burst * 0.6;
                    dry.add(at + i, s * 1.05, s * 0.95);
                    send.add(at + i, s * 0.15, s * 0.15);
                }
            }
        }
        // The snare roll into each drop.
        for (from, to) in [(DROP1 - 2, DROP1), (BREATH + 1, DROP2)] {
            if (from..to).contains(&bar) {
                let progress = (step - from * 16) as f32 / ((to - from) * 16) as f32;
                let per: usize = if progress < 0.5 { 1 } else { 2 };
                if progress < 0.25 && in_bar % 2 == 1 {
                    continue;
                }
                for k in 0..per {
                    let sub = at + (k as f32 * step_samples / per as f32) as usize;
                    let mut phase = 0.0f32;
                    for i in 0..(0.11 * RATE) as usize {
                        let t = i as f32 / RATE;
                        phase += (190.0 + 240.0 * progress) / RATE;
                        let s = (rng.next() * 0.8 + (TAU * phase).sin() * 0.4)
                            * (0.06 + 0.3 * progress * progress)
                            * (-t * 38.0).exp();
                        dry.add(sub + i, s, s);
                    }
                }
            }
        }
    }

    // A crash and a boom on each section.
    for bar in [DROP1, DROP1 + 4, BREATH, DROP2, DROP2 + 4, END] {
        let at = at_step(bar * 16);
        let big = if bar == DROP1 || bar == DROP2 || bar == END { 1.0 } else { 0.55 };
        let mut last = 0.0f32;
        for i in 0..(2.8 * RATE) as usize {
            let t = i as f32 / RATE;
            let n = rng.next();
            let wash = (n - last) * 0.19 * (-t * 1.5).exp() * big;
            last = n;
            let boom = (TAU * (40.0 * t + 1.2 * (1.0 - (-t * 9.0).exp()))).sin();
            let boom = boom * 0.5 * (-t * 2.6).exp() * big;
            dry.add(at + i, wash * 0.9 + boom, wash * 1.1 + boom);
        }
    }

    // White noise rising into each drop.
    for (from, to) in [(1, DROP1), (BREATH, DROP2)] {
        let (start, span) = (at_step(from * 16), at_step((to - from) * 16));
        let mut band = (0.0f32, 0.0f32);
        for i in 0..span {
            let progress = i as f32 / span as f32;
            let tune = 2.0 * (PI * (280.0 * 42f32.powf(progress)).min(14_000.0) / RATE).sin();
            band.0 += tune * band.1;
            let high = rng.next() - band.0 - 0.5 * band.1;
            band.1 += tune * high;
            let s = band.1 * 0.13 * progress * progress;
            dry.add(start + i, s * (1.0 - 0.3 * progress), s * (0.7 + 0.3 * progress));
        }
    }

    // The pads: three notes of seven detuned sawtooths.
    const DETUNE: [f32; 7] = [-0.011, -0.007, -0.003, 0.0, 0.003, 0.007, 0.011];
    {
        let mut phases = [[0.0f32; 7]; 3];
        for (index, phase) in phases.iter_mut().flatten().enumerate() {
            *phase = (index as f32 * 0.137).fract();
        }
        let (mut low, mut low2, mut level) = ([0.0f32; 2], [0.0f32; 2], 0.0f32);
        for i in 0..length {
            let bar = ((i as f32 / step_samples) as usize / 16).min(BARS - 1);
            let wanted = if bar < DROP1 {
                1.1
            } else if (BREATH..DROP2).contains(&bar) {
                1.7
            } else if bar >= END {
                2.4
            } else {
                0.62
            };
            let left = (length - i) as f32 / (RATE * 3.0);
            level += (wanted * left.min(1.0) - level) * (1.0 - (-1.0 / (0.35 * RATE)).exp());
            let mut sum = [0.0f32; 2];
            for (note, semis) in chord(bar).iter().enumerate() {
                for (k, detune) in DETUNE.iter().enumerate() {
                    let phase = &mut phases[note][k];
                    *phase = (*phase + hz(*semis as f32, 220.0) * (1.0 + detune) / RATE).fract();
                    let pan = k as f32 / 6.0;
                    sum[0] += (2.0 * *phase - 1.0) * (1.0 - pan);
                    sum[1] += (2.0 * *phase - 1.0) * pan;
                }
            }
            let share = i as f32 / at_step(DROP1 * 16) as f32;
            let g = pole(if bar < DROP1 { 700.0 + 2600.0 * share } else { 2900.0 });
            for side in 0..2 {
                low[side] += g * (sum[side] - low[side]);
                low2[side] += g * (low[side] - low2[side]);
            }
            let s = 0.027 * level;
            pumped.add(i, low2[0] * s, low2[1] * s);
            send.add(i, low2[0] * s * 0.25, low2[1] * s * 0.25);
        }
    }

    // The pluck: the chord up and down in sixteenths.
    for step in 0..END * 16 {
        let bar = step / 16;
        let note = [0usize, 2, 1, 2, 0, 1, 2, 1][step % 8];
        let octave = if step % 4 == 3 { 880.0 } else { 440.0 };
        let f = hz(chord(bar)[note] as f32, octave);
        let level = if bar < DROP1 {
            0.03 + 0.05 * step as f32 / (DROP1 * 16) as f32
        } else {
            0.06
        };
        let (mut phase, mut low) = (0.0f32, 0.0f32);
        for i in 0..(step_samples * 1.6) as usize {
            let t = i as f32 / RATE;
            phase = (phase + f / RATE).fract();
            let raw = if phase < 0.5 { 0.5 } else { -0.5 } + phase - 0.5;
            low += pole(800.0 + 5200.0 * (-t * 26.0).exp()) * (raw - low);
            let s = low * (t / 0.002).min(1.0) * (-t * 9.0).exp() * level;
            let pan = if step % 2 == 0 { 0.75 } else { 1.25 };
            pumped.add(at_step(step) + i, s * pan, s * (2.0 - pan));
            send.add(at_step(step) + i, s * 0.75, s * 0.75);
        }
    }

    // The melody, over both drops.
    for (from, to, wide) in [(DROP1, BREATH, false), (DROP2, END, true)] {
        let mut index = 0;
        while index < (to - from) * 8 {
            let note = MELODY[index % 64];
            let mut long = 1;
            while index + long < (to - from) * 8 && MELODY[(index + long) % 64] == HOLD {
                long += 1;
            }
            let at = at_step(from * 16 + index * 2);
            let last = (long as f32 * 2.0 * step_samples) as usize;
            let voices: &[(f32, f32)] =
                if wide { &[(440.0, 1.0), (880.0, 0.45)] } else { &[(440.0, 1.0)] };
            for &(octave, share) in voices {
                let mut phases = [0.0f32; 7];
                for (k, phase) in phases.iter_mut().enumerate() {
                    *phase = (k as f32 * 0.381).fract();
                }
                let mut low = [0.0f32; 2];
                for i in 0..last + (0.12 * RATE) as usize {
                    let t = i as f32 / RATE;
                    let bend = 1.0 + 0.004 * (TAU * 5.2 * t).sin() * (t * 2.5 - 0.5).clamp(0.0, 1.0);
                    let mut sum = [0.0f32; 2];
                    for (k, detune) in DETUNE.iter().enumerate() {
                        let f = hz(note as f32, octave) * (1.0 + detune * 0.8) * bend;
                        phases[k] = (phases[k] + f / RATE).fract();
                        let pan = k as f32 / 6.0;
                        sum[0] += (2.0 * phases[k] - 1.0) * (1.0 - pan);
                        sum[1] += (2.0 * phases[k] - 1.0) * pan;
                    }
                    let g = pole(2600.0 + 3800.0 * (-t * 7.0).exp());
                    let gone = if i > last { 1.0 - (i - last) as f32 / (0.12 * RATE) } else { 1.0 };
                    let s = (t / 0.004).min(1.0) * gone * (0.65 + 0.35 * (-t * 5.0).exp()) * share;
                    for side in 0..2 {
                        low[side] += g * (sum[side] - low[side]);
                    }
                    let s = s * 0.062;
                    pumped.add(at + i, low[0] * s, low[1] * s);
                    send.add(at + i, low[0] * s * 0.4, low[1] * s * 0.4);
                }
            }
            index += long;
        }
    }

    // The echo, a dotted eighth, crossing from side to side and darkening.
    let delay = (3.0 * step_samples) as usize;
    let mut echo = Track::new(length);
    let mut tone = [0.0f32; 2];
    for i in 0..length {
        let (l, r) = if i >= delay {
            (
                send.right[i - delay] + echo.right[i - delay] * 0.46,
                send.left[i - delay] + echo.left[i - delay] * 0.46,
            )
        } else {
            (0.0, 0.0)
        };
        tone[0] += pole(3200.0) * (l - tone[0]);
        tone[1] += pole(3200.0) * (r - tone[1]);
        echo.left[i] = tone[0];
        echo.right[i] = tone[1];
    }

    let mix = |i: usize, dry: &[f32], pumped: &[f32], echo: &[f32]| {
        ((dry[i] * 0.62 + (pumped[i] + echo[i] * 0.8) * duck[i]) * 1.05).tanh()
    };
    let samples: Vec<[f32; 2]> = (0..length)
        .map(|i| {
            [
                mix(i, &dry.left, &pumped.left, &echo.left),
                mix(i, &dry.right, &pumped.right, &echo.right),
            ]
        })
        .collect();
    let peak = samples.iter().flatten().fold(0.01f32, |most, s| most.max(s.abs()));
    let mut file = BufWriter::new(File::create(&out).expect("the wav file"));
    let bytes = (length * 4) as u32;
    file.write_all(b"RIFF").unwrap();
    file.write_all(&(36 + bytes).to_le_bytes()).unwrap();
    file.write_all(b"WAVEfmt ").unwrap();
    file.write_all(&16u32.to_le_bytes()).unwrap();
    file.write_all(&1u16.to_le_bytes()).unwrap();
    file.write_all(&2u16.to_le_bytes()).unwrap();
    file.write_all(&(RATE as u32).to_le_bytes()).unwrap();
    file.write_all(&(RATE as u32 * 4).to_le_bytes()).unwrap();
    file.write_all(&4u16.to_le_bytes()).unwrap();
    file.write_all(&16u16.to_le_bytes()).unwrap();
    file.write_all(b"data").unwrap();
    file.write_all(&bytes.to_le_bytes()).unwrap();
    for sample in samples.iter().flatten() {
        let value = (sample / peak * 0.93 * 32_767.0) as i16;
        file.write_all(&value.to_le_bytes()).unwrap();
    }
    println!("{out}: {:.1} s", length as f32 / RATE);
}
