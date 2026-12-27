//! The pilot of `--hop-bends` at work in a client: it presses to the tick, whatever the frames do.
//!
//! A hop is played out tick by tick before it is chosen (`autopilot::hopper`), and a press a tick
//! late lands it somewhere else: over the wall, more often than not. A frame covers no tick at
//! times, and two at others, and looking for a hop can take longer than several frames. But nothing
//! in a race touches a car apart from its own driver, so the whole of it is known from the grid:
//! a thread drives it there and then, by the rules both sides share, and the frames only place each
//! press on the tick it was meant for, a little ahead of the prediction.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, sync_channel};

use racing_sim::autopilot::hopper::Hopper;
use racing_sim::autopilot::{self, Style};
use racing_sim::car::{Car, CarInput, CarTuning};
use racing_sim::race::{self, StartTiming};
use racing_sim::track::Track;

/// How far ahead of the newest tick predicted the presses are placed, in ticks: what a frame that
/// takes its time may cost. Within `MAX_INPUT_LEAD`, the client's own lead included.
const LEAD: u32 = 16;
/// How long it drives, in ticks.
const RUN: u32 = 60 * 200;

#[derive(Default)]
pub struct HopAhead {
    /// The race it drives, by its start tick, and what it presses there, in order.
    run: Option<(u32, Receiver<(u32, CarInput)>)>,
    /// The first press not placed yet.
    next: Option<(u32, CarInput)>,
}

impl HopAhead {
    /// The presses to place now that `newest` is the last tick predicted.
    pub fn inputs(
        &mut self,
        newest: (u32, Car),
        start_tick: u32,
        tuning: &CarTuning,
        track: &Arc<Track>,
        style: Style,
    ) -> Vec<(u32, CarInput)> {
        let (tick, car) = newest;
        if self
            .run
            .as_ref()
            .is_none_or(|(start, _)| *start != start_tick)
        {
            if tick > start_tick {
                // Joined under way: not a race it can know from the grid.
                return Vec::new();
            }
            let (send, receive) = sync_channel(RUN as usize);
            let (tuning, track) = (tuning.clone(), Arc::clone(track));
            std::thread::spawn(move || {
                drive(car, start_tick, &tuning, &track, style, |at, input| {
                    send.send((at, input)).is_ok()
                });
            });
            self.run = Some((start_tick, receive));
            self.next = None;
        }
        let (_, run) = self.run.as_ref().expect("set above");
        let mut inputs = Vec::new();
        // Waits for the pilot when it has fallen behind, which a film slowed down enough never
        // sees.
        while let Some(press) = self.next.take().or_else(|| run.recv().ok()) {
            if press.0 > tick + LEAD {
                self.next = Some(press);
                break;
            }
            inputs.push(press);
        }
        inputs
    }
}

/// Drives `car` from its place on the grid, telling each press that differs from the one before
/// with its tick, for as long as it is listened to.
fn drive(
    mut car: Car,
    start_tick: u32,
    tuning: &CarTuning,
    track: &Arc<Track>,
    style: Style,
    mut press: impl FnMut(u32, CarInput) -> bool,
) {
    let mut start = StartTiming::default();
    let mut pilot = Hopper::default();
    let mut held = CarInput::default();
    for tick in start_tick..start_tick + RUN {
        let input = if tick == start_tick {
            // A perfect start.
            CarInput::new(true, 0.0)
        } else {
            pilot.input(&car, tuning, track, |car| {
                autopilot::drive_in_style(style, car, track)
            })
        };
        if input.accelerate != held.accelerate {
            start.accelerator(input.accelerate, f64::from(tick));
        }
        if input != held && !press(tick, input) {
            return;
        }
        held = input;
        race::racing_tick(&mut car, &mut start, input, tick, start_tick, tuning, track);
    }
}
