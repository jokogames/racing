//! Recording what the game draws, for films (since v0.1.71): `--record <dir>` saves the window's
//! image `--record-fps` times a second for `--record-seconds`, then quits.
//!
//! Only what the game itself renders is saved, never the screen around it. Since v1.0.0-rc.83 the
//! recording has a time of its own (`slow_clock.rs`): each image is exactly one frame of the film
//! after the last, none is skipped, and the game waits for the encoders when they fall behind. With
//! `--record-slow 4` and a server slowed by as much, a film is truly at 60 frames a second on a
//! machine that draws fifteen. `--record-from` starts it at a moment of the race.

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use racing_protocol::LobbyPhase;
use racing_sim::TICK_RATE;

use crate::lobby::CurrentLobby;
use crate::race::RaceView;
use crate::slow_clock;

/// Threads encoding frames.
const ENCODERS: usize = 2;
/// Frames waiting to be encoded at most; past it the game waits.
const QUEUE: usize = 48;

#[derive(Debug)]
pub struct RecordPlugin {
    pub dir: PathBuf,
    pub fps: f32,
    pub seconds: f32,
    /// How many times slower than the game's pace the film is taken.
    pub slow: f32,
    /// Only one frame in so many is kept: a look all round a lap in a few images.
    pub every: u32,
    /// Seconds into the race the film begins at; at once without.
    pub from: Option<f32>,
    /// The images go to `film.mp4` in the folder, through ffmpeg, rather than one file each.
    pub video: bool,
}

/// Since when the film has been rolling, in seconds of [`Time<Real>`]: what the images and the
/// sound both count from.
#[derive(Resource, Default)]
pub struct Rolling {
    from: Option<f32>,
    pub since: Option<f64>,
}

#[derive(Resource)]
struct Recording {
    images: u64,
    taken: u64,
    every: u64,
    seen: u64,
    queued: Arc<Mutex<usize>>,
    frames: mpsc::SyncSender<(u64, Image)>,
}

impl Plugin for RecordPlugin {
    fn build(&self, app: &mut App) {
        std::fs::create_dir_all(&self.dir).expect("the recording's directory can be made");
        let (frames, receiver) = mpsc::sync_channel::<(u64, Image)>(QUEUE);
        let receiver = Arc::new(Mutex::new(receiver));
        let queued = Arc::new(Mutex::new(0usize));
        let images = (self.seconds * self.fps / self.every.max(1) as f32).round() as u64;
        if self.video {
            let (receiver, queued) = (Arc::clone(&receiver), Arc::clone(&queued));
            let (path, fps) = (self.dir.join("film.mp4"), self.fps);
            std::thread::spawn(move || {
                if let Ok(frames) = receiver.lock()
                    && let Err(problem) = into_video(&frames, images, &path, fps, &queued)
                {
                    error!(%problem, "the film could not be written: is ffmpeg there?");
                }
            });
        }
        let encoders = if self.video { 0 } else { ENCODERS };
        for _ in 0..encoders {
            let dir = self.dir.clone();
            let receiver = Arc::clone(&receiver);
            let queued = Arc::clone(&queued);
            std::thread::spawn(move || {
                loop {
                    let next = receiver.lock().map(|receiver| receiver.recv());
                    let Ok(Ok((number, image))) = next else {
                        return;
                    };
                    let path = dir.join(format!("frame_{number:06}.png"));
                    match image.try_into_dynamic() {
                        Ok(dynamic) => {
                            if let Err(problem) = save_fast(&dynamic.to_rgb8(), &path) {
                                error!(%problem, path = %path.display(), "a frame could not be saved");
                            }
                        }
                        Err(problem) => error!(%problem, "a frame could not be converted"),
                    }
                    if let Ok(mut queued) = queued.lock() {
                        *queued = queued.saturating_sub(1);
                    }
                }
            });
        }
        slow_clock::slow_down(f64::from(self.slow));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / f64::from(self.fps.max(1.0)),
        )))
        .insert_resource(Rolling {
            from: self.from,
            since: None,
        })
        .insert_resource(Recording {
            images,
            taken: 0,
            every: u64::from(self.every.max(1)),
            seen: 0,
            queued,
            frames,
        })
        .add_systems(PreUpdate, roll)
        .add_systems(Last, (take_frame, keep_pace).chain());
    }
}

/// A frame as a PNG compressed fast and unfiltered: five times quicker to write than the default,
/// for a file about twice as large, which is what keeps 60 frames a second (since v1.0.0-rc.70).
fn save_fast(frame: &image::RgbImage, path: &std::path::Path) -> image::ImageResult<()> {
    use image::ImageEncoder;
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    PngEncoder::new_with_quality(file, CompressionType::Fast, FilterType::NoFilter).write_image(
        frame.as_raw(),
        frame.width(),
        frame.height(),
        image::ExtendedColorType::Rgb8,
    )
}

/// Hands the images to ffmpeg as they are, in order, until all `images` have come.
fn into_video(
    frames: &mpsc::Receiver<(u64, Image)>,
    images: u64,
    path: &std::path::Path,
    fps: f32,
    queued: &Mutex<usize>,
) -> std::io::Result<()> {
    use std::io::Write;
    use std::net::TcpListener;
    use std::process::Command;
    // A local connection rather than a pipe: on Windows ffmpeg took a pipe that was slow to fill
    // for one that had ended, and images were lost or cut short.
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = format!("tcp://{}", listener.local_addr()?);
    let mut early = std::collections::BTreeMap::new();
    let mut next = 0;
    let mut encoder = None;
    while next < images {
        let Ok((number, image)) = frames.recv() else {
            break;
        };
        early.insert(number, image);
        while let Some(image) = early.remove(&next) {
            if encoder.is_none() {
                let size = image.size();
                let blue_first =
                    format!("{:?}", image.texture_descriptor.format).starts_with("Bgra");
                let child = Command::new("ffmpeg")
                    .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt"])
                    .arg(if blue_first { "bgr0" } else { "rgb0" })
                    .args(["-s", &format!("{}x{}", size.x, size.y)])
                    .args(["-r", &fps.to_string(), "-i", &address])
                    // Nearly lossless and quick: it is cut and written again after.
                    .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "12"])
                    .args(["-pix_fmt", "yuv420p", "-threads", "2"])
                    .arg(path)
                    .stdin(std::process::Stdio::null())
                    .spawn()?;
                encoder = Some((child, listener.accept()?.0));
            }
            if let (Some((_, input)), Some(pixels)) = (encoder.as_mut(), image.data.as_ref()) {
                input.write_all(pixels)?;
            }
            next += 1;
            // The last one counts once the file is closed: the game quits when none is waiting.
            if next == images
                && let Some((mut encoder, input)) = encoder.take()
            {
                drop(input);
                encoder.wait()?;
            }
            if let Ok(mut queued) = queued.lock() {
                *queued = queued.saturating_sub(1);
            }
        }
    }
    Ok(())
}

/// Begins the film when its moment has come.
fn roll(
    mut rolling: ResMut<Rolling>,
    time: Res<Time<Real>>,
    lobby: Option<Res<CurrentLobby>>,
    view: Option<Res<RaceView>>,
) {
    if rolling.since.is_some() {
        return;
    }
    let race = || {
        let phase = &lobby.as_ref()?.0.as_ref()?.state.as_ref()?.phase;
        let view = view.as_ref()?;
        let LobbyPhase::Racing { start_tick } = phase else {
            return None;
        };
        let tick = view.own_tick.or(view.tick)?;
        Some((tick - f64::from(*start_tick)) / f64::from(TICK_RATE))
    };
    let begun = match rolling.from {
        Some(from) => race().is_some_and(|race| race >= f64::from(from)),
        None => true,
    };
    if begun {
        rolling.since = Some(time.elapsed_secs_f64());
    }
}

/// Waits until the frame just drawn is due: the film's frames are all as long as each other, the
/// time they take to make is not.
fn keep_pace(time: Res<Time<Real>>) {
    if let Some(due) = time.last_update() {
        std::thread::sleep(slow_clock::until(due));
    }
}

fn take_frame(
    mut commands: Commands,
    mut recording: ResMut<Recording>,
    rolling: Res<Rolling>,
    mut exit: MessageWriter<AppExit>,
    mut waited: Local<u32>,
) {
    if rolling.since.is_none() {
        return;
    }
    if recording.taken >= recording.images {
        // Every frame asked for is in the queue or written: give the last ones time to come back
        // from the graphics card, and the encoders to finish.
        *waited += 1;
        let waiting = recording.queued.lock().map_or(0, |queued| *queued);
        if *waited > 30 && waiting == 0 {
            exit.write(AppExit::Success);
        }
        return;
    }
    recording.seen += 1;
    if !(recording.seen - 1).is_multiple_of(recording.every) {
        return;
    }
    let number = recording.taken;
    recording.taken += 1;
    let frames = recording.frames.clone();
    let queued = Arc::clone(&recording.queued);
    commands.spawn(Screenshot::primary_window()).observe(
        move |captured: On<ScreenshotCaptured>| {
            if let Ok(mut count) = queued.lock() {
                *count += 1;
            }
            // Waits for room rather than losing an image.
            if frames.send((number, captured.image.clone())).is_err() {
                error!("nothing is left to encode the film's frames");
            }
        },
    );
}
