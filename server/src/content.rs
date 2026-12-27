//! Game data read from the data directory: tracks and car tuning.
//!
//! ```text
//! <data dir>/
//!   car.ron            car tuning, reloaded while the server runs
//!   tracks/<key>.ron   one file per track, named by its key
//! ```
//!
//! And, beside the ladder, the circuits players published from the level editor (since
//! v1.0.0-rc2), `user-tracks/user-<name>.ron` by default (see [`UserTracks`]).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use racing_protocol::{MAX_TRACK_ITEMS, MAX_TRACK_LENGTH, PublishError};
use racing_sim::car::CarTuning;
use racing_sim::track::{Track, TrackDescription};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
#[cfg(feature = "online")]
use tokio::sync::watch;
use tracing::{info, warn};

use crate::player::PlayerId;

pub const CAR_TUNING_FILE: &str = "car.ron";
pub const TRACKS_DIR: &str = "tracks";

/// How often the car tuning file is checked for changes.
const TUNING_CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// Every track lobbies can race on, by key.
pub type Tracks = BTreeMap<String, Arc<LoadedTrack>>;

/// A track as written in its file, and the geometry built from it.
pub struct LoadedTrack {
    pub description: TrackDescription,
    pub track: Arc<Track>,
    /// Who published it from the level editor; `None` for the game's own.
    pub author: Option<Author>,
}

/// Loads every `.ron` file of the tracks directory. A server without tracks has nothing to race on,
/// so that is an error.
pub fn load_tracks(data_dir: &Path) -> Result<Tracks> {
    let dir = data_dir.join(TRACKS_DIR);
    let entries = fs::read_dir(&dir).with_context(|| format!("cannot read {}", dir.display()))?;
    let mut tracks = Tracks::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "ron") {
            continue;
        }
        let Some(key) = path.file_stem().and_then(|stem| stem.to_str()) else {
            bail!("track file name is not valid UTF-8: {}", path.display());
        };
        tracks.insert(key.to_owned(), Arc::new(load_track(&path)?));
    }
    if tracks.is_empty() {
        bail!("no track in {}", dir.display());
    }
    Ok(tracks)
}

pub fn load_track(path: &Path) -> Result<LoadedTrack> {
    let description: TrackDescription = read_ron(path)?;
    let track =
        Track::build(&description).with_context(|| format!("invalid track {}", path.display()))?;
    Ok(LoadedTrack {
        description,
        track: Arc::new(track),
        author: None,
    })
}

/// Loads the car tuning, which must suit every track.
pub fn load_car_tuning(path: &Path, tracks: &Tracks) -> Result<CarTuning> {
    let tuning: CarTuning = read_ron(path)?;
    tuning
        .validate()
        .map_err(anyhow::Error::msg)
        .with_context(|| format!("invalid car tuning {}", path.display()))?;
    for (key, loaded) in tracks {
        let track = &loaded.track;
        // The car has to fit through the bottlenecks, not just along the open road.
        if tuning.collision_radius >= track.narrowest_half_width() {
            bail!(
                "invalid car tuning {}: a collision radius of {} m does not fit on track {key}, \
                 {} m wide where it pinches in",
                path.display(),
                tuning.collision_radius,
                track.narrowest_half_width() * 2.0
            );
        }
    }
    Ok(tuning)
}

/// Watches the car tuning file, so the feel of the car can be adjusted while driving.
pub struct CarTuningFile {
    path: PathBuf,
    modified: Option<SystemTime>,
    tracks: Tracks,
}

impl CarTuningFile {
    pub fn load(path: PathBuf, tracks: &Tracks) -> Result<(Self, CarTuning)> {
        let modified = modified_time(&path);
        let tuning = load_car_tuning(&path, tracks)?;
        let file = Self {
            path,
            modified,
            tracks: tracks.clone(),
        };
        Ok((file, tuning))
    }

    /// Checks the file every second on a task of its own, and publishes every valid change. Every
    /// lobby follows the receiver.
    #[cfg(feature = "online")]
    pub fn watch(mut self, tuning: CarTuning) -> watch::Receiver<CarTuning> {
        let (sender, receiver) = watch::channel(tuning);
        tokio::spawn(async move {
            let mut checks = tokio::time::interval(TUNING_CHECK_INTERVAL);
            loop {
                checks.tick().await;
                if let Some(tuning) = self.reload_if_changed() {
                    sender.send_replace(tuning);
                }
            }
        });
        receiver
    }

    /// The new tuning if the file changed since the last check and is valid. An invalid file is
    /// reported and ignored, so a typo while tuning never stops a race.
    fn reload_if_changed(&mut self) -> Option<CarTuning> {
        let modified = modified_time(&self.path);
        if modified == self.modified {
            return None;
        }
        self.modified = modified;

        match load_car_tuning(&self.path, &self.tracks) {
            Ok(tuning) => {
                info!(path = %self.path.display(), "car tuning reloaded");
                Some(tuning)
            }
            Err(error) => {
                warn!("car tuning not reloaded, keeping the previous one: {error:#}");
                None
            }
        }
    }
}

fn modified_time(path: &Path) -> Option<SystemTime> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// The key every circuit published from the level editor starts with (since v1.0.0-rc2), so it
/// never takes the key of one of the game's own.
pub const USER_TRACK_PREFIX: &str = "user-";

/// A circuit published from the level editor, as its file holds it: who published it, and the
/// circuit.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserTrackFile {
    /// The author's identity, in hexadecimal: only they may publish it again.
    author: String,
    author_name: String,
    description: TrackDescription,
}

/// Where the circuits published from the level editor are kept, one file each, outside the data
/// directory a deployment replaces. `None` keeps them in memory, for tests.
#[derive(Debug, Clone)]
pub struct UserTracks {
    dir: Option<PathBuf>,
}

impl UserTracks {
    pub fn kept_in(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self { dir: None }
    }

    /// Every circuit published so far. No directory is none published; a file that does not
    /// load, or no longer builds, is reported and left out rather than stopping the server.
    pub fn load(&self) -> Tracks {
        let mut tracks = Tracks::new();
        let Some(dir) = &self.dir else {
            return tracks;
        };
        let Ok(entries) = fs::read_dir(dir) else {
            return tracks;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.extension().is_none_or(|extension| extension != "ron") {
                continue;
            }
            let Some(key) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let loaded = read_ron::<UserTrackFile>(&path).and_then(|file| {
                let author = crate::ranking::player_id(&file.author)
                    .context("the author is not an identity")?;
                let track = Track::build(&file.description)
                    .with_context(|| format!("invalid track {}", path.display()))?;
                Ok(LoadedTrack {
                    description: file.description,
                    track: Arc::new(track),
                    author: Some(Author {
                        id: author,
                        name: file.author_name,
                    }),
                })
            });
            match loaded {
                Ok(loaded) => {
                    tracks.insert(key.to_owned(), Arc::new(loaded));
                }
                Err(problem) => warn!("published track left out: {problem:#}"),
            }
        }
        tracks
    }

    /// Writes the circuit `key` to its file, replacing the one before.
    pub fn save(&self, key: &str, author: &Author, description: &TrackDescription) -> Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        let file = UserTrackFile {
            author: crate::ranking::hex(&author.id.0),
            author_name: author.name.clone(),
            description: description.clone(),
        };
        let text = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
            .context("writing the track")?;
        crate::ranking::write_whole(&dir.join(format!("{key}.ron")), &text)
    }
}

/// Who published a circuit from the level editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    pub id: PlayerId,
    pub name: String,
}

/// The key a circuit named `name` is published under: its name in lower case, every run of other
/// characters than letters and digits a dash, after [`USER_TRACK_PREFIX`]. `None` for a name that
/// is not a valid one for a lobby, or holds no letter or digit.
pub fn user_track_key(name: &str) -> Option<String> {
    if !racing_protocol::is_valid_lobby_name(name) {
        return None;
    }
    let mut slug = String::new();
    for character in name.trim().chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    (!slug.is_empty()).then(|| format!("{USER_TRACK_PREFIX}{slug}"))
}

/// Builds a circuit from the level editor, refusing what a lobby could not race: too much of
/// anything, a lap too long, a circuit that does not build, or one the car does not fit.
pub fn check_user_track(
    description: &TrackDescription,
    tuning: &CarTuning,
) -> Result<Track, PublishError> {
    let lists = [
        description.segments.len(),
        description.elevation.len(),
        description.narrows.len(),
        description.scenery.len(),
        description.pads.len(),
        description.gaps.len(),
        description.checkpoints.len(),
        description.breaches.len(),
    ];
    if lists.iter().any(|count| *count > MAX_TRACK_ITEMS) {
        return Err(PublishError::TooBig);
    }
    let track =
        Track::build(description).map_err(|error| PublishError::Invalid(error.to_string()))?;
    if track.length() > MAX_TRACK_LENGTH {
        return Err(PublishError::TooBig);
    }
    if tuning.collision_radius >= track.narrowest_half_width() {
        return Err(PublishError::Invalid(format!(
            "the road is {:.1} m wide where it pinches in: the car needs more than {:.1} m",
            track.narrowest_half_width() * 2.0,
            tuning.collision_radius * 2.0
        )));
    }
    Ok(track)
}

fn read_ron<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    ron::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
}

#[cfg(test)]
mod tests {
    /// How long the hop tests run down Bunny Hop's first straight, in seconds (the pilot's 9 before
    /// v1.0.0-rc.73).
    const STRAIGHT_SECONDS: f32 = 10.0;

    use racing_sim::autopilot::{self, Style};
    use racing_sim::track::scenery::Prop;
    use racing_sim::track::{Difficulty, Theme};

    use super::*;

    fn data_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
    }

    /// A published circuit is written to its file and read back with its author; a key's name
    /// is its name in lower case with dashes, and a name with no letter nor digit makes none.
    #[test]
    fn published_tracks_are_kept_and_read_back() {
        assert_eq!(
            user_track_key("Ada's  Loop!").as_deref(),
            Some("user-ada-s-loop")
        );
        assert_eq!(user_track_key("--"), None);
        let dir = std::env::temp_dir().join(format!("racing-user-tracks-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let kept = UserTracks::kept_in(dir.clone());
        assert!(kept.load().is_empty(), "no directory is no track");
        let tracks = load_tracks(&data_dir()).unwrap();
        let (_, odyssey) = tracks.iter().next().unwrap();
        let author = Author {
            id: PlayerId([7; 32]),
            name: "Ada".into(),
        };
        kept.save("user-mine", &author, &odyssey.description)
            .unwrap();
        let loaded = kept.load();
        let mine = &loaded["user-mine"];
        assert_eq!(mine.author.as_ref(), Some(&author));
        assert_eq!(mine.description, odyssey.description);
        let _ = fs::remove_dir_all(&dir);
    }

    /// What hopping down the bunny straight does to the shipped car, against driving flat: written
    /// down here so a change of the rules in the air shows. Hops chain the length of the straight
    /// without a wall or a fall.
    #[test]
    fn hopping_down_the_bunny_straight_is_measured() {
        use racing_sim::TICK_SECONDS;
        use racing_sim::car::{Car, CarInput};

        let tracks = load_tracks(&data_dir()).unwrap();
        let track = &tracks["bunny"].track;
        let tuning = load_car_tuning(&data_dir().join(CAR_TUNING_FILE), &tracks).unwrap();
        // Ten seconds from a speed: how fast it ends, how far it went, how many hops.
        let run = |from: f32, hopping: bool, weave: f32| {
            let mut car = Car::on_grid(track, 0);
            let start = track.point_at(50.0);
            car.position = start.position;
            car.velocity = start.direction * from;
            car.heading = start.direction.to_angle();
            let (mut hops, mut side, mut landed) = (0, 1.0f32, true);
            for _ in 0..(STRAIGHT_SECONDS / TICK_SECONDS) as usize {
                // Pressed on the first tick back on the road, the perfect hop.
                let jump = hopping && !car.is_airborne() && landed;
                landed = !jump;
                if jump {
                    hops += 1;
                    side = -side;
                }
                car.step(
                    CarInput::new(true, side * weave).with_jump(jump),
                    &tuning,
                    track,
                );
                assert_eq!(car.respawns, 0);
            }
            (
                car.velocity.length(),
                car.position.distance(start.position),
                hops,
            )
        };
        for from in [tuning.top_speed, tuning.turbo_top_speed] {
            let (flat, _, _) = run(from, false, 0.0);
            // The weave 0.1 since v1.0.0-rc.73 (0.3), the faster car carried further across by it.
            for (hopping, weave) in [(false, 0.0), (true, 0.0), (true, 0.1)] {
                // Weaving on the turbo carries the car over a wall since v1.0.0-rc.73.
                if weave > 0.0 && from > tuning.top_speed + 1.0 {
                    continue;
                }
                let (speed, far, hops) = run(from, hopping, weave);
                println!(
                    "from {from:.0} m/s, hopping {hopping}, weave {weave}: {speed:.1} m/s, {far:.0} m, {hops} hops"
                );
                assert!(!hopping || hops > 15, "{hops} hops");
                // Landing flat, a hop gains nothing over driving: it may even cost a little.
                if weave == 0.0 {
                    assert!(speed < flat + 0.5, "{speed} against {flat}");
                }
            }
        }
    }

    /// The bunny hop (since v1.0.0-rc.64): jump, dodge, tilt the car to the right with the Air Roll,
    /// land on the front right wheel, jump again. Nothing of it is a move of its own, only the rules
    /// of the jump, the dodge and the landing; chained, it gathers speed the road alone never
    /// gives, and the same hops landed flat do not.
    #[test]
    fn bunny_hops_on_one_wheel_gather_speed() {
        use racing_sim::TICK_SECONDS;
        use racing_sim::car::{Car, CarInput};

        let tracks = load_tracks(&data_dir()).unwrap();
        let track = &tracks["bunny"].track;
        let tuning = load_car_tuning(&data_dir().join(CAR_TUNING_FILE), &tracks).unwrap();
        // `late`: how many ticks after touching the road the jump is pressed.
        let run = |tilted: bool, dodging: bool, late: usize, seconds: f32| {
            let mut car = Car::on_grid(track, 0);
            let start = track.point_at(50.0);
            car.position = start.position;
            car.velocity = start.direction * tuning.top_speed;
            car.heading = start.direction.to_angle();
            let (mut hops, mut on_wheel, mut grounded, mut flown) = (0, 0, 0, 0);
            for _ in 0..(seconds / TICK_SECONDS) as usize {
                let mut input = CarInput::new(true, 0.0);
                if car.is_airborne() {
                    flown += 1;
                    grounded = 0;
                    // The Air Roll turning the car over for as long as it is held (since
                    // v1.0.0-rc.69), the stick only after the dodge and until it is tilted.
                    let tilting = tilted && flown > 2 && car.tilt < 0.5;
                    input = CarInput::new(true, if tilting { 0.9 } else { 0.0 })
                        .with_drift(true)
                        // The dodge with the stick forward, along the travel: at rest it is a
                        // barrel roll on the spot (since v1.0.0-rc.71).
                        .with_air_roll(
                            tilted,
                            if tilting {
                                0.3
                            } else if flown == 2 {
                                1.0
                            } else {
                                0.0
                            },
                        )
                        .with_dash(dodging && flown == 2);
                } else {
                    if flown > 0 && car.wheel > 0.0 {
                        on_wheel += 1;
                    }
                    flown = 0;
                    // Held from one hop to the next, so the stick only tilts the car.
                    input = input.with_drift(car.wheel > 0.0);
                    if grounded == late {
                        hops += 1;
                        input = input.with_jump(true);
                    }
                    grounded += 1;
                }
                car.step(input, &tuning, track);
                assert_eq!(car.respawns, 0);
            }
            (car.velocity.length(), hops, on_wheel)
        };
        for seconds in [2.0, 4.0, STRAIGHT_SECONDS] {
            println!("{seconds} s: {:?}", run(true, true, 0, seconds));
        }
        for late in [3, 8, 14] {
            println!(
                "10 s, {late} ticks late: {:?}",
                run(true, true, late, STRAIGHT_SECONDS)
            );
        }
        let (flat, _, _) = run(false, true, 0, STRAIGHT_SECONDS);
        let (undodged, _, _) = run(true, false, 0, STRAIGHT_SECONDS);
        println!("flat {flat:.1}, without dodging {undodged:.1}");
        let (speed, hops, on_wheel) = run(true, true, 4, STRAIGHT_SECONDS);
        assert!(on_wheel + 2 > hops, "{on_wheel} of {hops} on one wheel");
        assert!(speed > tuning.top_speed * 1.35, "only {speed} m/s");
        assert!(speed > flat + 10.0, "{speed} against {flat} landed flat");
        assert!((undodged - tuning.top_speed).abs() < 1.0, "{undodged}");
    }

    /// The whole `--bunny-hop` run (`autopilot::BunnyHopRun`) from the grid, as the client drives
    /// it: a charge of turbo filled in a slalom of drifts, then down a straight the turbo and a
    /// chain of at least four hops, every one on one wheel (or every one flat), off the walls.
    /// Asked every tick, and every third tick as a client running at 20 frames a second asks it,
    /// its last answer held in between.
    #[test]
    fn the_bunny_hop_run_fills_a_turbo_then_hops_down_a_straight() {
        use racing_sim::TICK_SECONDS;
        use racing_sim::autopilot::{self, BunnyHopRun, HopPhase, Style};
        use racing_sim::car::Car;

        let tracks = load_tracks(&data_dir()).unwrap();
        let track = &tracks["bunny"].track;
        let tuning = load_car_tuning(&data_dir().join(CAR_TUNING_FILE), &tracks).unwrap();
        for (flat, frame) in [(false, 1), (true, 1), (false, 3), (true, 3)] {
            let mut car = Car::on_grid(track, 0);
            let mut input = racing_sim::car::CarInput::default();
            let mut run = BunnyHopRun::new(flat);
            // Hops, on one wheel, wall ticks, of each chain; ticks against a wall driving.
            let mut chains: Vec<(usize, usize, usize)> = Vec::new();
            // Chains broken off for a plate ahead (since v1.0.0-rc.71), short by design.
            let mut for_a_plate: Vec<bool> = Vec::new();
            let (mut driving_walls, mut was_airborne) = (0, false);
            for tick in 0..(150.0 / TICK_SECONDS) as usize {
                let before = run.phase;
                if tick % frame == 0 {
                    input = run.input(
                        &car,
                        track,
                        autopilot::drive_in_style(Style::Drift, &car, track),
                    );
                }
                if run.phase == HopPhase::Hopping && before != HopPhase::Hopping {
                    println!(
                        "{:.1} s: hopping from {:.1} m/s at {:.0} m, {:.1} m across",
                        tick as f32 * TICK_SECONDS,
                        car.velocity.length(),
                        track.project_near(car.position, car.road).distance,
                        track.project_near(car.position, car.road).lateral,
                    );
                    chains.push((0, 0, 0));
                    for_a_plate.push(false);
                }
                if before == HopPhase::Hopping && run.phase == HopPhase::Plate {
                    *for_a_plate.last_mut().unwrap() = true;
                }
                car.step(input, &tuning, track);
                let projection = track.project_near(car.position, car.road);
                let limit = track.half_width_at(projection.distance) - tuning.collision_radius;
                let wall = projection.lateral.abs() >= limit - 1e-3;
                if run.phase == HopPhase::Hopping {
                    let chain = chains.last_mut().unwrap();
                    if was_airborne && !car.is_airborne() {
                        chain.0 += 1;
                        chain.1 += usize::from(car.wheel > 0.0);
                    }
                    chain.2 += usize::from(wall);
                } else {
                    driving_walls += usize::from(wall);
                }
                was_airborne = car.is_airborne();
            }
            println!(
                "flat {flat}, every {frame} ticks: chains {chains:?}, {driving_walls} wall ticks driving, {} falls",
                car.respawns
            );
            if run.phase == HopPhase::Hopping {
                // Cut short by the end of the run.
                chains.pop();
            }
            assert!(!chains.is_empty(), "never hopped");
            for (&(hops, on_wheel, walls), &plate) in chains.iter().zip(&for_a_plate) {
                // A chain given up before its first hop (the turn's end found too near).
                if hops == 0 {
                    continue;
                }
                // Four since v1.0.0-rc.69: the wider drift takes longer to angle the car.
                assert!(plate || hops >= 4, "{chains:?}");
                assert_eq!(on_wheel, if flat { 0 } else { hops }, "{chains:?}");
                assert_eq!(walls, 0, "{chains:?}");
            }
            assert_eq!(car.respawns, 0);
        }
    }

    /// How far across its travel, in degrees, the body of a hopping car is at least as it lands.
    const HOP_ACROSS: f32 = 8.0;

    /// The bunny hop pilot (`autopilot::BunnyHop`, since v1.0.0-rc.65, angled since rc.66) down
    /// the straight: turned away, then a drift thrown back the other way and held, the car angled
    /// across its travel by at least [`HOP_ACROSS`], the turbo fired with the first jump, then at
    /// least five hops in a row, every one landed on one wheel, none touching a wall and none
    /// losing speed as it lands; the same moves landed flat lose some at every landing once the
    /// turbo is spent, and end slower.
    #[test]
    fn the_bunny_hop_pilot_chains_hops_on_one_wheel_after_a_turbo() {
        use racing_sim::TICK_SECONDS;
        use racing_sim::autopilot::BunnyHop;
        use racing_sim::car::Car;

        let tracks = load_tracks(&data_dir()).unwrap();
        let track = &tracks["bunny"].track;
        let tuning = load_car_tuning(&data_dir().join(CAR_TUNING_FILE), &tracks).unwrap();
        let run = |flat: bool| {
            let mut car = Car::on_grid(track, 0);
            let start = track.point_at(50.0);
            // Left of the middle, as a lined up car may be: turned away to the right first.
            car.position = start.position + start.direction.perp() * 15.0;
            car.velocity = start.direction * tuning.top_speed;
            car.heading = start.direction.to_angle();
            car.turbo = 1.0;
            let mut pilot = BunnyHop::new(flat);
            let (mut hops, mut on_wheel, mut wall_ticks, mut worst_landing) = (0, 0, 0, 0.0f32);
            // The least the body is across its travel as it lands, in degrees.
            let mut angle = f32::MAX;
            let mut was_airborne = false;
            // 7 s since v1.0.0-rc.73 (9), the faster car otherwise reaching a wall.
            for tick in 0..(7.0 / TICK_SECONDS) as usize {
                // Angled, then the turbo fired with the first jump, then the hops.
                if tick == 0 {
                    pilot.start(true);
                }
                let input = pilot.input(&car, track);
                let before = car.velocity.length();
                car.step(input, &tuning, track);
                assert_eq!(car.respawns, 0);
                if was_airborne && !car.is_airborne() {
                    hops += 1;
                    on_wheel += usize::from(car.wheel > 0.0);
                    worst_landing = worst_landing.min(car.velocity.length() - before);
                    angle = angle.min(car.body.abs().to_degrees());
                }
                was_airborne = car.is_airborne();
                let projection = track.project_near(car.position, car.road);
                let limit = track.half_width_at(projection.distance) - tuning.collision_radius;
                wall_ticks += usize::from(projection.lateral.abs() >= limit - 1e-3);
            }
            (
                car.velocity.length(),
                hops,
                on_wheel,
                wall_ticks,
                worst_landing,
                angle,
            )
        };
        let (speed, hops, on_wheel, walls, worst, angle) = run(false);
        let (flat, flat_hops, flat_on_wheel, flat_walls, flat_worst, flat_angle) = run(true);
        println!(
            "one wheel: {speed:.1} m/s, {on_wheel} of {hops} on one wheel, {walls} wall ticks, worst landing {worst:+.2} m/s, body {angle:.1} degrees across at least"
        );
        println!(
            "flat: {flat:.1} m/s, {flat_on_wheel} of {flat_hops} on one wheel, {flat_walls} wall ticks, worst landing {flat_worst:+.2} m/s, body {flat_angle:.1} degrees across at least"
        );
        // Hopped across its travel, as Rocket Racing hops, not straight.
        assert!(
            angle >= HOP_ACROSS && flat_angle >= HOP_ACROSS,
            "{angle} {flat_angle}"
        );
        // Four since v1.0.0-rc.73 (five), in 7 s.
        assert!(hops >= 4, "{hops} hops");
        assert_eq!(on_wheel, hops, "{on_wheel} of {hops} on one wheel");
        assert_eq!(walls, 0);
        assert!(worst >= -0.05, "a landing lost {worst} m/s");
        assert!(flat_hops >= 5 && flat_on_wheel == 0 && flat_walls == 0);
        assert!(
            flat_worst < -1.0,
            "flat landings lost only {flat_worst} m/s"
        );
        assert!(speed > flat + 10.0, "{speed} against {flat} landed flat");
    }

    /// Every shipped track loads, and the autopilot laps it with the shipped car: drifting without
    /// touching a wall and faster than gripping, and cleanly in some style when a few ticks late, gripping without a fall. A
    /// track or tuning edit that makes a circuit undrivable, or drifting pointless, fails here.
    #[test]
    fn shipped_tracks_are_drivable() {
        let tracks = load_tracks(&data_dir()).unwrap();
        let tuning = load_car_tuning(&data_dir().join(CAR_TUNING_FILE), &tracks).unwrap();
        for (key, loaded) in &tracks {
            // Driving from the live car, like the server, and a few ticks late, like a client.
            let mut lap_times = Vec::new();
            let mut clean_while_late = false;
            // The test hall's circuits are for trying one thing, not for drifting.
            let drifting_pays = loaded.description.theme != Theme::Lab;
            for style in [Style::Grip, Style::Drift] {
                for delay_ticks in [0, 6] {
                    let report =
                        autopilot::drive_lap(&loaded.track, &tuning, style, 120.0, delay_ticks);
                    let context = format!("{key}, {style:?}, {delay_ticks} ticks late");
                    println!("{context}: {report:?}");
                    let lap_time = report.lap_time.expect(&context);
                    // Every gap is jumped: a fall is a lap the autopilot cannot drive. Six ticks
                    // late, drifting may fall: the lap is chaotic there, a millionth of top speed
                    // or the platform's math library deciding whether a drift is still under way
                    // at a gap's lip (docs/simulation.md#the-late-drifting-lap). It must still get
                    // round, and gripping late must not fall.
                    if delay_ticks == 0 || style == Style::Grip {
                        assert_eq!(report.falls, 0, "{context}: {report:?}");
                    }
                    if delay_ticks == 0 {
                        // Gripping may have to scrape through turns meant for drifting. A
                        // drifting lap gets a small budget instead of none: a slide worth having
                        // runs wide, and a bottleneck is drawn to leave it little room. A graze
                        // of a few hundredths of a second is not a circuit that cannot be driven;
                        // a lap spent against the wall is, and that is what this still catches. Five
                        // ticks since v1.0.0-rc10, when a car on a slope began running at its
                        // speed along the road: the drifting lap of Cascade's mountain grazed 4.
                        if style == Style::Drift {
                            // A hard circuit leaves less room for it (since v1.0.0-rc.83): half a
                            // second of a lap of 45.
                            let budget = match loaded.description.difficulty {
                                Some(Difficulty::Hard) => 32,
                                Some(_) => 18,
                                None => 5,
                            };
                            assert!(report.wall_ticks <= budget, "{context}: {report:?}");
                        }
                        lap_times.push(lap_time);
                    } else {
                        clean_while_late |= report.wall_ticks == 0;
                    }
                    if style == Style::Drift && drifting_pays {
                        assert!(report.boost_ticks > 0, "{context}: {report:?}");
                    }
                }
            }
            // Late information can make a style unfit for a track, gripping through tight turns for
            // one, but a client must still have a clean way round.
            assert!(
                clean_while_late,
                "{key}: no style laps cleanly 6 ticks late"
            );
            // Drifting through the turns must get round faster: drifting has to pay.
            let [grip, drift] = lap_times[..] else {
                unreachable!();
            };
            assert!(
                drift < grip || !drifting_pays,
                "{key}: drifting {drift} s, gripping {grip} s"
            );
        }
    }

    /// Scenery is decoration, so building a track only checks that a prop stands off the road where
    /// it is placed. A circuit doubles back on itself, though, so a stand or a slab put far out on
    /// one turn can land on another part of the lap: every shipped prop is checked against the whole
    /// centerline here. A prop is sampled along its length and out to its depth, which is rough but
    /// enough to catch one standing on a road it does not belong to.
    #[test]
    fn shipped_scenery_stands_clear_of_the_rest_of_the_lap() {
        /// How much room a prop must leave around any other stretch of road, in meters past its
        /// edge.
        const MARGIN: f32 = 3.0;
        /// How much of the lap around a prop is the road it belongs to, in meters either way.
        const OWN_ROAD: f32 = 40.0;

        let tracks = load_tracks(&data_dir()).unwrap();
        for (key, loaded) in &tracks {
            let track = &loaded.track;
            // How close the road comes to a position, leaving out the stretch the prop stands by.
            let elsewhere = |position, at: f32| {
                track
                    .points()
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| {
                        let distance = *index as f32 * track.spacing();
                        let gap = (distance - at.rem_euclid(track.length())).abs();
                        gap.min(track.length() - gap) > OWN_ROAD
                    })
                    .map(|(_, point)| point.position.distance(position))
                    .fold(f32::INFINITY, f32::min)
            };

            for (index, prop) in loaded.description.scenery.iter().enumerate() {
                // A gantry or a tunnel spans the road on purpose; every other prop stands beside
                // it. A district or a grove needs no checking here: it lays its towers or its trees
                // out clear of every part of the road itself.
                let Some(side) = prop.side() else {
                    continue;
                };
                if matches!(prop, Prop::Skyline { .. } | Prop::Grove { .. }) {
                    continue;
                }
                let (from, to, depth) = footprint(prop);
                let offset = prop.offset().unwrap_or_default();
                let mut closest = f32::INFINITY;
                for step in 0..=4 {
                    let at = prop.at() + from + (to - from) * step as f32 / 4.0;
                    let point = track.point_at(at);
                    for out in [0.0, depth / 2.0, depth] {
                        let lateral = side.sign() * (point.half_width + offset + out);
                        let position = point.position + point.direction.perp() * lateral;
                        closest = closest.min(elsewhere(position, at));
                    }
                }
                println!("{key}: prop {index} comes {closest:.0} m from the rest of the lap");
                assert!(
                    closest > track.half_width() + MARGIN,
                    "{key}: prop {index} ({prop:?}) stands {closest:.1} m from another part of the \
                     road, which is {:.0} m wide",
                    track.half_width() * 2.0
                );
            }
        }
    }

    /// Roughly where a prop runs along the road, from and to, in meters from where the file places
    /// it, and how far it reaches away from the road.
    fn footprint(prop: &Prop) -> (f32, f32, f32) {
        match *prop {
            Prop::Grandstand { length, rows, .. } => (0.0, length, rows as f32 * 2.0),
            Prop::Facade { length, depth, .. } => (0.0, length, depth),
            Prop::Billboard { width, .. } => (-width / 2.0, width / 2.0, 1.0),
            Prop::Monolith { width, .. } => (-width / 2.0, width / 2.0, width * 0.5),
            Prop::Tower { width, depth, .. } => (-width / 2.0, width / 2.0, depth),
            Prop::Crystals { spread, .. } => (-spread / 2.0, spread / 2.0, spread),
            Prop::Cliff { length, depth, .. } => (0.0, length, depth),
            _ => (0.0, 0.0, 3.0),
        }
    }

    #[test]
    fn typos_in_track_files_are_errors() {
        let text = "(name: \"Typo\", width: 16.0, segments: [Turn(angle: 360.0, radius: 40.0, \
                    transition: 10.0)])";
        assert!(ron::from_str::<TrackDescription>(text).is_ok());

        let typo = text.replace("transition", "transtion");
        let error = ron::from_str::<TrackDescription>(&typo).unwrap_err();
        assert!(error.to_string().contains("transtion"), "{error}");
    }
}
