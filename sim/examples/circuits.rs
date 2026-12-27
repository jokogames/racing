//! Draws the game's twelve circuits: `cargo run --release -p racing-sim --example circuits`.
//!
//! A circuit is written here as a driver would tell it, bend after bend, with what stands on each
//! one: its height, its width, a gap, a gate. The lap never quite closes when told that way, so the
//! straights and the radii are moved as little as it takes until it does, everything placed along
//! the lap follows, and the track file is written to `server/data/tracks`. The files are what the
//! game reads; this is where to change them. Each circuit is then lapped by the autopilot, and a map
//! of it goes to `target/circuits/<key>.ppm`.

#[path = "circuits/draw.rs"]
mod draw;
#[path = "circuits/list.rs"]
mod list;
#[path = "circuits/map.rs"]
mod map;

use racing_sim::autopilot::{self, Style};
use racing_sim::car::{Car, CarTuning};
use racing_sim::track::Track;

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let tuning: CarTuning =
        ron::from_str(&std::fs::read_to_string(format!("{root}/server/data/car.ron")).unwrap())
            .unwrap();
    std::fs::create_dir_all(format!("{root}/target/circuits")).unwrap();
    for mut circuit in list::all() {
        if !only.is_empty() && !only.contains(&circuit.key) {
            continue;
        }
        let (description, text) = circuit.solve();
        let track = Track::build(&description);
        map::draw(
            &description,
            track.as_ref().ok(),
            &format!("{root}/target/circuits/{}.ppm", circuit.key),
        );
        let track = match track {
            Ok(track) => track,
            Err(error) => {
                println!("{:10} {error}", circuit.key);
                continue;
            }
        };
        std::fs::write(
            format!("{root}/server/data/tracks/{}.ron", circuit.key),
            text,
        )
        .unwrap();
        print!("{:10} {:5.0} m", circuit.key, track.length());
        for (style, late) in [
            (Style::Grip, 0),
            (Style::Grip, 6),
            (Style::Drift, 0),
            (Style::Drift, 6),
        ] {
            let report = autopilot::drive_lap(&track, &tuning, style, 150.0, late);
            print!(
                " | {style:?} {late}: {:5.1} s, {:3} wall, {} falls, {:.0} % drifting, {:.0} m/s",
                report.lap_time.unwrap_or(f32::NAN),
                report.wall_ticks,
                report.falls,
                100.0 * report.drift_ticks as f32 / (60.0 * report.lap_time.unwrap_or(1.0)),
                report.top_speed,
            );
        }
        println!();
        if only.len() == 1 {
            troubles(&track, &tuning);
        }
    }
}

/// Where the drifting autopilot falls, and where it runs along a wall.
fn troubles(track: &Track, tuning: &CarTuning) {
    let mut car = Car::on_grid(track, 0);
    let mut last = f32::MIN;
    for tick in 0..60 * 60 {
        let before = car;
        let input = autopilot::drive_in_style(Style::Drift, &car, track);
        car.step(input, tuning, track);
        let at = track.project_near(before.position, before.road);
        let walled = at.lateral.abs() >= track.half_width_at(at.distance) - 1.3;
        let fell = car.respawns > before.respawns;
        if fell || (walled && (at.distance - last).abs() > 60.0) {
            println!(
                "  {:5.1} s, {:5.0} m: {} {:.0} m to the left, {:.0} m/s, drifting {}",
                tick as f32 / 60.0,
                at.distance,
                if fell { "fell" } else { "wall" },
                at.lateral,
                before.velocity.length(),
                before.is_drifting(),
            );
        }
        if walled {
            last = at.distance;
        }
    }
}
