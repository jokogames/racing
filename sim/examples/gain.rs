//! What hopping gains on drifting over the opening of a circuit, both from a perfect start:
//! `cargo run --release -p racing-sim --example gain -- halo 30`.

use std::sync::Arc;

use racing_sim::TICK_SECONDS;
use racing_sim::autopilot::{self, Style, hopper::Hopper};
use racing_sim::car::{Car, CarInput, CarTuning};
use racing_sim::race::{self, StartTiming};
use racing_sim::track::Track;

fn main() {
    let mut arguments = std::env::args().skip(1);
    let key = arguments.next().unwrap_or_else(|| "halo".into());
    let seconds: f32 = arguments.next().map_or(30.0, |text| text.parse().unwrap());
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../server/data");
    let read = |path: String| std::fs::read_to_string(format!("{root}/{path}")).unwrap();
    let tuning: CarTuning = ron::from_str(&read("car.ron".into())).unwrap();
    let description = ron::from_str(&read(format!("tracks/{key}.ron"))).unwrap();
    let track = Arc::new(Track::build(&description).unwrap());
    // How far along the road each has come, tick by tick.
    let run = |hops: bool, ticks: u32| -> Vec<f32> {
        let (mut car, mut start) = (Car::on_grid(&track, 0), StartTiming::default());
        let mut pilot = Hopper::default();
        start.accelerator(true, 0.0);
        let mut before = track.project_near(car.position, car.road).distance;
        let mut along = 0.0;
        (1..=ticks)
            .map(|tick| {
                let drive = |car: &Car| autopilot::drive_in_style(Style::Drift, car, &track);
                let input: CarInput = if hops {
                    pilot.input(&car, &tuning, &track, drive)
                } else {
                    drive(&car)
                };
                race::racing_tick(&mut car, &mut start, input, tick, 0, &tuning, &track);
                let here = track.project_near(car.position, car.road).distance;
                let half = track.length() / 2.0;
                along += (here - before + half).rem_euclid(track.length()) - half;
                before = here;
                along
            })
            .collect()
    };
    let ticks = (seconds / TICK_SECONDS) as u32;
    let hopped = run(true, ticks);
    let drifted = run(false, ticks * 3);
    for second in (5..=seconds as usize).step_by(5) {
        let reached = hopped[(second as f32 / TICK_SECONDS) as usize - 1];
        let later = drifted.iter().position(|along| *along >= reached);
        println!(
            "{second:3} s: {reached:5.0} m, reached drifting at {:.2} s",
            later.map_or(f32::NAN, |tick| tick as f32 * TICK_SECONDS)
        );
    }
}
