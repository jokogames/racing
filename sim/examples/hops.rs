//! Laps the circuits hopping: `cargo run --release -p racing-sim --example hops -- halo`. Says
//! where the hopping pilot (`autopilot::hopper`) hops, how fast, and what the lap comes to
//! against a lap of drifts.

use racing_sim::TICK_SECONDS;
use racing_sim::autopilot::{self, Style, hopper::Hopper};
use racing_sim::car::{Car, CarTuning};
use racing_sim::track::Track;

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let read = |path: &str| std::fs::read_to_string(format!("{root}/server/data/{path}")).unwrap();
    let tuning: CarTuning = ron::from_str(&read("car.ron")).unwrap();
    let mut verbose = false;
    for key in std::env::args().skip(1) {
        if key == "-v" {
            verbose = true;
            continue;
        }
        let track = std::sync::Arc::new(
            Track::build(&ron::from_str(&read(&format!("tracks/{key}.ron"))).unwrap()).unwrap(),
        );
        let mut car = Car::on_grid(&track, 0);
        let mut pilot = Hopper::default();
        let (mut laps, mut lap_from, mut before) = (0, 0.0, 0.0);
        let mut slowest = std::time::Duration::ZERO;
        print!("{key:10}");
        for tick in 0..60 * 180 {
            let time = tick as f32 * TICK_SECONDS;
            let hops = pilot.hops;
            let landings = pilot.landings;
            let asked = std::time::Instant::now();
            let input = pilot.input(&car, &tuning, &track, |car| {
                autopilot::drive_in_style(Style::Drift, car, &track)
            });
            slowest = slowest.max(asked.elapsed());
            let here = track.project_near(car.position, car.road);
            if verbose && (pilot.hops != hops || pilot.landings != landings) {
                println!(
                    "{time:6.2} s at {:5.0} m, {:4.0} across, {:3.0} m/s, landing {}, plates {}, {:?}",
                    here.distance,
                    here.lateral,
                    car.velocity.length(),
                    pilot.landings,
                    pilot.plates,
                    pilot.hop
                );
            }
            car.step(input, &tuning, &track);
            let after = track.project_near(car.position, car.road).distance;
            if before > track.length() * 0.9 && after < track.length() * 0.1 {
                laps += 1;
                print!(
                    " | lap {laps}: {:.1} s, {} hops, {} landed, {} plates, {} falls",
                    time - lap_from,
                    pilot.hops,
                    pilot.landings,
                    pilot.plates,
                    car.respawns
                );
                lap_from = time;
                if laps == 2 {
                    break;
                }
            }
            before = after;
        }
        let drift = autopilot::drive_lap(&track, &tuning, Style::Drift, 150.0, 0);
        println!(
            " | drifting {:.1} s | slowest answer {slowest:?}",
            drift.lap_time.unwrap_or(0.0)
        );
    }
}
