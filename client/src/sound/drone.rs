//! The sound that never stops while a car is on screen: its thrusters, the air it pushes through
//! and the squeal of a drift. One stream, played from the start of the game to its end, whose voices
//! follow a handful of numbers the game sets every frame; with nothing to hear it plays silence.
//!
//! It is not the engine of v0.1.6, which fired like a piston engine and was taken out, nor the
//! turbine of v0.1.23, a steady whine over a steady rush of air, which the user heard as a vacuum
//! cleaner ("Arrange le son, que ca fasse moins aspirateur", v0.1.50). The car is a hovercraft on
//! thrusters, and this is their hum: a low chord of two voices beating slowly against each other,
//! rising with the speed, over a dark wind that comes in gusts and stays under it. Nothing in it
//! knocks, nothing whines unless a boost is pushing, and nothing in it stands still.

use std::f32::consts::TAU;
use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use bevy::audio::{ChannelCount, Decodable, Sample, SampleRate, Source};
use bevy::prelude::*;

use super::tone::{Filter, Hiss, SAMPLE_RATE};

/// How loud the whole drone is at its fullest: under the one-shot sounds, which must stand out.
const AMPLITUDE: f32 = 0.2;
/// Seconds the voices take to follow what the game asks: frames come 60 times a second and
/// samples 44,100, and a voice that jumped from one frame's value to the next would crackle.
const GLIDE: f32 = 0.06;
/// The game's numbers are read again every this many samples.
const READ_EVERY: u32 = 64;

/// What the drone is asked to sound like, set by the game every frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Drive {
    /// 1 while there is a car to hear, 0 otherwise.
    pub on: f32,
    /// The car's speed as a share of its top speed: beyond 1 on a boost or down a dive.
    pub speed: f32,
    /// How hard a boost pushes: 0 none, 0.6 a drift's or a start's, 1 the turbo.
    pub boost: f32,
    /// How hard the car slides in a drift, from 0, gripping, to 1.
    pub drift: f32,
    /// How far the drift has charged, from 0 to 1: the squeal rises with it.
    pub charge: f32,
    /// 1 while the thruster burns: a low roar of its own.
    pub thrust: f32,
    /// 1 while the car flies: the hum thins and the air whistles past it (since v1.0.0-rc.70).
    pub flight: f32,
    /// 1 while the car rides one wheel: the growl of a tyre loaded alone (since v1.0.0-rc.70).
    pub wheel: f32,
}

/// [`Drive`] as the audio thread reads it while the game writes it: one number at a time, each
/// whole, which is all a sound gliding toward them needs.
#[derive(Default)]
pub struct Controls([AtomicU32; 8]);

impl Controls {
    pub fn set(&self, drive: Drive) {
        let values = [
            drive.on,
            drive.speed,
            drive.boost,
            drive.drift,
            drive.charge,
            drive.thrust,
            drive.flight,
            drive.wheel,
        ];
        for (slot, value) in self.0.iter().zip(values) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    fn get(&self) -> Drive {
        let [on, speed, boost, drift, charge, thrust, flight, wheel] = [0, 1, 2, 3, 4, 5, 6, 7]
            .map(|slot| f32::from_bits(self.0[slot].load(Ordering::Relaxed)));
        Drive {
            on,
            speed,
            boost,
            drift,
            charge,
            thrust,
            flight,
            wheel,
        }
    }
}

#[derive(Asset, TypePath, Clone)]
pub struct Drone(pub Arc<Controls>);

impl Decodable for Drone {
    type Decoder = DroneSamples;

    fn decoder(&self) -> Self::Decoder {
        DroneSamples {
            controls: self.0.clone(),
            asked: Drive::default(),
            now: Drive::default(),
            sample: 0,
            hum: 0.0,
            beat: 0.0,
            fifth: 0.0,
            whine: 0.0,
            cry: 0.0,
            second: 0.0,
            shiver: 0.0,
            gust: 0.0,
            air: Hiss::new(0xa1e),
            grit: Hiss::new(0x9217),
            blast: Hiss::new(0xb1a5),
            whoosh: Hiss::new(0x5ee7),
            rubber: Hiss::new(0x7e4e),
            growl: 0.0,
            wind: Filter::default(),
            skid: Filter::default(),
            scrape: Filter::default(),
            burn: Filter::default(),
            whistle: Filter::default(),
            tyre: Filter::default(),
            squeal: Filter::default(),
        }
    }
}

/// The drone, played out sample by sample, for as long as anyone listens.
pub struct DroneSamples {
    controls: Arc<Controls>,
    /// What the game last asked for, and what is sounding now, gliding toward it.
    asked: Drive,
    now: Drive,
    sample: u32,
    /// Where the voices of the hum, the whine and the drift's squeal are in their cycles, from 0
    /// to 1.
    hum: f32,
    beat: f32,
    fifth: f32,
    whine: f32,
    cry: f32,
    second: f32,
    /// How far the squeal's pitch has wandered, a slow noise.
    shiver: f32,
    /// Where the wind is in its slow gusts, from 0 to 1.
    gust: f32,
    air: Hiss,
    grit: Hiss,
    blast: Hiss,
    whoosh: Hiss,
    rubber: Hiss,
    /// Where the tyre's growl is in its cycle, from 0 to 1.
    growl: f32,
    wind: Filter,
    skid: Filter,
    scrape: Filter,
    burn: Filter,
    whistle: Filter,
    tyre: Filter,
    squeal: Filter,
}

impl Iterator for DroneSamples {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.sample.is_multiple_of(READ_EVERY) {
            self.asked = self.controls.get();
        }
        self.sample = self.sample.wrapping_add(1);
        let glide = 1.0 / (GLIDE * SAMPLE_RATE as f32);
        let follow = |now: &mut f32, asked: f32| *now += (asked - *now) * glide;
        follow(&mut self.now.on, self.asked.on);
        follow(&mut self.now.speed, self.asked.speed.clamp(0.0, 2.0));
        follow(&mut self.now.boost, self.asked.boost);
        follow(&mut self.now.drift, self.asked.drift);
        follow(&mut self.now.charge, self.asked.charge);
        follow(&mut self.now.thrust, self.asked.thrust);
        follow(&mut self.now.flight, self.asked.flight);
        follow(&mut self.now.wheel, self.asked.wheel);
        let Drive {
            on,
            speed,
            boost,
            drift,
            charge,
            thrust,
            flight,
            wheel,
        } = self.now;
        if on < 1e-4 {
            return Some(0.0);
        }
        let step = 1.0 / SAMPLE_RATE as f32;

        // The thrusters: a low chord rather than a note. Two voices a hair apart, from 46 Hz
        // standing still to 98 at top speed, beat against each other slowly, so the hum breathes
        // instead of standing still; a fifth above them makes it a chord, and an octave lets a
        // small speaker say it at all. Pushed gently into saturation, it is warm rather than
        // pure. Nothing sings above it: the whine that made a vacuum cleaner of it (v0.1.23 to
        // v0.1.49) is only heard, far quieter, while a boost pushes.
        let pitch = (46.0 + 52.0 * speed) * (1.0 + 0.12 * boost);
        self.hum = (self.hum + pitch * step).fract();
        self.beat = (self.beat + (pitch * 1.006 + 0.6) * step).fract();
        self.fifth = (self.fifth + pitch * 1.498 * step).fract();
        self.whine = (self.whine + pitch * 5.02 * step).fract();
        let chord = (TAU * self.hum).sin()
            + 0.8 * (TAU * self.beat).sin()
            + 0.35 * (TAU * self.fifth).sin()
            + 0.3 * (TAU * 2.0 * self.hum + 0.3).sin();
        let hum = (chord * 0.9).tanh();
        let whine = (TAU * self.whine).sin() * 0.05 * boost;
        // Off the road the hum loses its body, the thrusters pushing on nothing.
        let thrusters =
            hum * (0.2 + 0.2 * speed.min(1.3) + 0.1 * boost) * (1.0 - 0.45 * flight) + whine;

        // The air: nothing standing still, and at speed a dark rush kept well under the hum,
        // rising and falling in slow gusts so it never settles into one steady hiss; it opens up
        // and roars only on a boost.
        self.gust = (self.gust + 0.23 * step).fract();
        let gust =
            1.0 + 0.25 * (TAU * self.gust).sin() + 0.15 * (TAU * 2.7 * self.gust + 1.0).sin();
        let (rush, _) = self.wind.run(
            self.air.next(),
            110.0 + 420.0 * speed * speed + 700.0 * boost,
            0.9,
        );
        let wind = rush * gust * (0.1 * speed * speed + 0.32 * boost);

        // The drift: tyres crying on the road (since v0.85.1, the user's word "Fais un nouveau son
        // pour le drift"; a narrow hiss until then). Two voices a little off a third, rich as
        // rubber sticking and slipping is, their pitch never still: it wanders with a slow noise,
        // falls as the car slides further across and climbs as the drift charges. Around them
        // the grit of the road, and under them the low scrape of the car pushed sideways.
        let grit = self.grit.next();
        self.shiver += (grit - self.shiver) * 0.0016;
        let cry = (640.0 + 260.0 * charge - 110.0 * drift) * (1.0 + 3.0 * self.shiver);
        self.cry = (self.cry + cry * step).fract();
        self.second = (self.second + cry * 1.27 * step).fract();
        let voice = |at: f32| {
            (TAU * at).sin() + 0.45 * (TAU * 2.0 * at).sin() + 0.2 * (TAU * 3.0 * at).sin()
        };
        let (_, hiss) = self.skid.run(grit, 2.0 * cry, 0.3);
        let (_, scrape) = self.scrape.run(grit, 190.0 + 60.0 * speed.min(2.0), 0.8);
        // It catches and lets go, unevenly, rather than sounding one steady note.
        let catching = (0.75 + 14.0 * self.shiver).clamp(0.35, 1.0);
        let skid = drift
            * (0.11 * catching * (voice(self.cry) + 0.6 * voice(self.second))
                + 0.12 * hiss
                + 0.55 * scrape);

        // The thruster under the car: a low, rough roar of its own while it burns.
        let (_, roar) = self.burn.run(self.blast.next(), 260.0, 1.1);
        let burn = roar * 0.45 * thrust;

        // In flight: the air whistling past the body, a band of noise higher the faster it goes,
        // over the wind that is already there (since v1.0.0-rc.70).
        let (_, whistled) =
            self.whistle
                .run(self.whoosh.next(), 700.0 + 900.0 * speed.min(2.0), 0.35);
        let whistle = whistled * 0.22 * flight * speed.min(1.6);

        // On one wheel: one tyre carrying the car, a low growl of rubber that rises with the
        // speed, rough, under a thin squeal (since v1.0.0-rc.70).
        self.growl = (self.growl + (38.0 + 30.0 * speed.min(2.0)) * step).fract();
        let rubber = self.rubber.next();
        let (rumble, _) = self.tyre.run(rubber, 140.0 + 60.0 * speed.min(2.0), 1.0);
        let (_, squeal) = self
            .squeal
            .run(rubber, 2400.0 + 600.0 * speed.min(2.0), 0.15);
        let tyre = wheel * (1.6 * rumble * (0.6 + 0.4 * (TAU * self.growl).sin()) + 0.1 * squeal);

        Some((AMPLITUDE * on * (thrusters + wind + skid + burn + whistle + tyre)).clamp(-1.0, 1.0))
    }
}

impl Source for DroneSamples {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(1).expect("one channel")
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(SAMPLE_RATE).expect("a sample rate above zero")
    }

    /// It never ends.
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second of the drone, a second after the game asked for `drive`, and how loud it is.
    fn loudness(drive: Drive) -> (f32, f32) {
        let controls = Arc::new(Controls::default());
        controls.set(drive);
        let samples: Vec<f32> = Drone(controls)
            .decoder()
            .skip(SAMPLE_RATE as usize)
            .take(SAMPLE_RATE as usize)
            .collect();
        let peak = samples
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        let mean = (samples.iter().map(|sample| sample * sample).sum::<f32>()
            / samples.len() as f32)
            .sqrt();
        (peak, mean)
    }

    /// Silent with no car to hear; quiet standing on the grid, louder at speed, louder still
    /// drifting on the turbo, and never loud enough to clip or to drown the other sounds.
    #[test]
    fn the_drone_is_silent_off_and_grows_with_the_speed_without_clipping() {
        let car = |speed: f32| Drive {
            on: 1.0,
            speed,
            ..default()
        };
        assert_eq!(loudness(Drive::default()), (0.0, 0.0));
        let (_, standing) = loudness(car(0.0));
        let (_, racing) = loudness(car(1.0));
        let (peak, flat_out) = loudness(Drive {
            boost: 1.0,
            drift: 1.0,
            charge: 1.0,
            thrust: 1.0,
            ..car(1.55)
        });
        println!("standing {standing}, racing {racing}, flat out {flat_out}, peak {peak}");
        assert!(standing > 0.01 && standing < racing && racing < flat_out);
        assert!(peak < 0.6, "{peak}");
    }

    /// At top speed with no boost the drone is a low hum, not a hiss: next to nothing of it is
    /// high. Measured as the energy of the change from one sample to the next against the energy
    /// of the sound, which is 2 for white noise, 0.02 for a tone of 1 kHz and 0.0002 for one of
    /// 100 Hz. The drone stands at 0.0003.
    #[test]
    fn at_speed_the_drone_is_a_hum_not_a_hiss() {
        let controls = Arc::new(Controls::default());
        controls.set(Drive {
            on: 1.0,
            speed: 1.0,
            ..default()
        });
        let samples: Vec<f32> = Drone(controls)
            .decoder()
            .skip(SAMPLE_RATE as usize)
            .take(SAMPLE_RATE as usize)
            .collect();
        let energy: f32 = samples.iter().map(|sample| sample * sample).sum();
        let change: f32 = samples
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).powi(2))
            .sum();
        println!("brightness {}", change / energy);
        assert!(change / energy < 0.004, "{}", change / energy);
    }

    /// The squeal of a drift is heard over the drone, more the harder the slide, and rises as the
    /// drift charges.
    #[test]
    fn a_drift_squeals_louder_sideways_and_higher_charged() {
        let sliding = |drift: f32, charge: f32| Drive {
            on: 1.0,
            speed: 1.0,
            drift,
            charge,
            ..default()
        };
        let (_, gripping) = loudness(sliding(0.0, 0.0));
        let (_, light) = loudness(sliding(0.4, 0.0));
        let (peak, hard) = loudness(sliding(1.0, 0.0));
        println!("gripping {gripping}, light {light}, hard {hard}, peak {peak}");
        assert!(gripping < light && light < hard);
        assert!(hard > 1.1 * gripping, "{hard} over {gripping}");
        assert!(peak < 0.6, "{peak}");
    }

    /// What the game asks for is glided to, not jumped to: no click when a car appears.
    #[test]
    fn a_car_appearing_fades_in() {
        let controls = Arc::new(Controls::default());
        let mut samples = Drone(controls.clone()).decoder();
        assert_eq!(samples.next(), Some(0.0));
        controls.set(Drive {
            on: 1.0,
            speed: 1.0,
            ..default()
        });
        let first: Vec<f32> = samples.by_ref().take(400).collect();
        let steepest = first
            .windows(2)
            .fold(0.0f32, |most, pair| most.max((pair[1] - pair[0]).abs()));
        assert!(steepest < 0.01, "{steepest}");
    }
}
