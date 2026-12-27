//! The film's sound (since v1.0.0-rc.70, the user's word "Il faudra des sons dans la vidéo
//! aussi"): with `--record`, everything the game plays is also mixed, sample by sample, into one
//! track, `sound.wav` beside the frames, on the frames' own clock, so the two are put together
//! as they happened. Nothing is taken from the sound card: every sound is written in code, so the
//! track is made from the same sources, whatever the volume the game is started with.

use std::path::PathBuf;

use bevy::audio::{Decodable, Volume};
use bevy::prelude::*;

use super::Sounds;
use super::drone::{Drone, DroneSamples};
use super::tone::SAMPLE_RATE;
use crate::record::Rolling;

pub struct TapePlugin {
    pub dir: PathBuf,
    pub seconds: f32,
}

#[derive(Resource)]
struct Tape {
    dir: PathBuf,
    seconds: f64,
    samples: Vec<f32>,
    drone: Option<DroneSamples>,
    /// The sample the drone has been mixed in up to.
    drone_at: usize,
    written: bool,
}

impl Plugin for TapePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Tape {
            dir: self.dir.clone(),
            seconds: f64::from(self.seconds),
            samples: Vec::new(),
            drone: None,
            drone_at: 0,
            written: false,
        })
        .add_systems(
            Last,
            (
                tape_sounds::<super::tone::Tone>,
                tape_sounds::<super::bang::Recorded>,
                tape_drone,
            )
                .chain(),
        );
    }
}

impl Tape {
    /// The sample the recording is at now, or `None` before it has begun (see `record.rs`).
    fn at(rolling: &Rolling, now: f64) -> Option<usize> {
        let since = rolling.since?;
        Some(((now - since) * f64::from(SAMPLE_RATE)) as usize)
    }

    /// Mixes `samples` in from sample `from`, `volume` times as loud.
    fn mix(&mut self, from: usize, samples: impl Iterator<Item = f32>, volume: f32) {
        for (index, sample) in samples.enumerate() {
            let at = from + index;
            if at >= self.samples.len() {
                self.samples.resize(at + 1, 0.0);
            }
            self.samples[at] += sample * volume;
        }
    }
}

/// Every sound of a kind as it starts playing, mixed in whole where it starts.
fn tape_sounds<S: Asset + Decodable>(
    mut tape: ResMut<Tape>,
    time: Res<Time<Real>>,
    rolling: Res<Rolling>,
    assets: Res<Assets<S>>,
    started: Query<(&AudioPlayer<S>, &PlaybackSettings), Added<AudioPlayer<S>>>,
) {
    let Some(at) = Tape::at(&rolling, time.elapsed_secs_f64()) else {
        return;
    };
    for (player, settings) in &started {
        let Some(sound) = assets.get(&player.0) else {
            continue;
        };
        let volume = match settings.volume {
            Volume::Linear(volume) => volume,
            other => other.to_linear(),
        };
        tape.mix(at, sound.decoder(), volume);
    }
}

/// The drone, without a break, as far as the recording has come; and the track written once the
/// recording is over.
fn tape_drone(
    mut tape: ResMut<Tape>,
    time: Res<Time<Real>>,
    rolling: Res<Rolling>,
    sounds: Option<Res<Sounds>>,
) {
    let now = time.elapsed_secs_f64();
    let Some(at) = Tape::at(&rolling, now) else {
        return;
    };
    if tape.drone.is_none()
        && let Some(sounds) = &sounds
    {
        tape.drone = Some(Drone(sounds.drone.clone()).decoder());
    }
    if let Some(mut drone) = tape.drone.take() {
        let from = tape.drone_at;
        if at > from {
            let more: Vec<f32> = (&mut drone).take(at - from).collect();
            tape.mix(from, more.into_iter(), 1.0);
            tape.drone_at = at;
        }
        tape.drone = Some(drone);
    }
    let elapsed = at as f64 / f64::from(SAMPLE_RATE);
    if elapsed > tape.seconds && !tape.written {
        tape.written = true;
        let path = tape.dir.join("sound.wav");
        match std::fs::write(&path, wav(&tape.samples)) {
            Ok(()) => {
                info!(path = %path.display(), seconds = tape.samples.len() as f32 / SAMPLE_RATE as f32, "the film's sound is written")
            }
            Err(problem) => {
                error!(%problem, path = %path.display(), "the film's sound could not be written")
            }
        }
    }
}

/// A mono 16-bit WAV of `samples`, brought down to stay under full scale if it would clip.
fn wav(samples: &[f32]) -> Vec<u8> {
    let peak = samples
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    let scale = if peak > 0.9 { 0.9 / peak } else { 1.0 };
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|sample| (((sample * scale).clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes())
        .collect();
    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wav_holds_its_samples_under_full_scale() {
        let wav = wav(&[0.0, 2.0, -1.0]);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(wav.len(), 44 + 6);
        let loudest = i16::from_le_bytes([wav[46], wav[47]]);
        assert!(loudest > 29_000 && loudest < 30_000, "{loudest}");
    }
}
