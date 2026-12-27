//! A pilot that bunny hops round bends, over holes and along plates (since v1.0.0-rc.83).
//!
//! [`super::BunnyHop`] knows one hop, straight ahead. This one looks for the next hop each time
//! the car touches the road: it plays a few hundred of them with [`Car::step`], the very rules the
//! race is run by -- how long to ride the wheel, where to throw the dodge, how to steer in the air,
//! how long to thrust -- then a second hop from where the best of them land, and takes the one that
//! gets furthest along the road for the time it takes and leaves the car well placed for the next.
//! Where no hop is safe, as in a tight bend, it leaves the car to the autopilot.

use std::sync::{Arc, OnceLock};

use super::super::TICK_SECONDS;
use super::super::car::{Car, CarInput, CarTuning, PLATE_PRESS};
use super::super::track::Track;

/// A hop is looked for from this share of the top speed, and this often in ticks while there is
/// none.
const FROM_SPEED: f32 = 0.9;
const EVERY: u32 = 8;
/// How many ticks ahead of the car its first hop is looked for, so the answer is there in time.
const AHEAD: u32 = 30;
/// The speed a hop is measured against, in m/s: what it covers beyond it is what it is worth.
const PAR: f32 = 205.0;
/// How far from the edge of the road a hop must land, in meters.
const MARGIN: f32 = 5.0;
/// How many first hops are followed by a second.
const FOLLOWED: usize = 14;
/// Where the car is tilted to, and its nose, in degrees.
const TILTED: f32 = 42.0;
const NOSE: f32 = 16.0;
/// How long the car stays on a plate, in seconds.
const HANG: f32 = 0.75;
/// What riding a plate is worth, in meters: it is worth seeing.
const PLATE_WORTH: f32 = 45.0;

/// One hop, from the road back to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hop {
    /// Seconds the car rides its wheel before it jumps.
    pub ride: f32,
    /// Where the dodge is thrown, as the stick's angle from straight ahead, in radians, right
    /// positive.
    pub aim: f32,
    /// The stick in the air until the car is tilted.
    pub steer: f32,
    /// Whether the drift button is held, the car keeping its line and its angle.
    pub hold: bool,
    /// Seconds of thrust, from the time the barrel roll is nearly round.
    pub thrust: f32,
    /// The side it tilts to: 1 right, -1 left.
    pub side: f32,
    pub turbo: bool,
}

impl Hop {
    /// What to press for the car as it is.
    pub fn input(&self, car: &Car, tuning: &CarTuning) -> CarInput {
        if !car.is_airborne() {
            let ridden = car.wheel <= 0.0 || car.wheel <= tuning.wheel_time - self.ride;
            return CarInput::new(true, if self.hold { 0.0 } else { self.steer })
                .with_drift(self.hold)
                .with_turbo(self.turbo)
                .with_jump(ridden && !car.jump_button);
        }
        if car.plated {
            let hung = car.pressed > 0.0 && car.pressed < PLATE_PRESS - HANG;
            return CarInput::new(true, 0.0).with_jump(hung && !car.jump_button);
        }
        let time = car.airtime;
        if !car.dodged && time >= super::HOP_DODGE {
            // Off a plate, the dodge goes back over the road; off the road, where it is aimed.
            let aim = if time > 0.6 {
                -self.aim * 0.5
            } else {
                self.aim
            };
            return CarInput::new(true, aim.sin())
                .with_drift(self.hold)
                .with_air_roll(false, aim.cos())
                .with_dash(!car.dash_button);
        }
        let thrust = (super::HOP_THRUST.0..super::HOP_THRUST.0 + self.thrust).contains(&time);
        let tilting = car.dodged && self.side * car.tilt.to_degrees() < TILTED;
        let pitching = car.dodged && car.nose.to_degrees() < NOSE;
        let input = CarInput::new(true, self.steer)
            .with_drift(self.hold)
            .with_thrust(thrust);
        if car.dodged && time > 0.2 && (tilting || pitching) {
            input
                .with_air_roll(true, if pitching { 1.0 } else { 0.0 })
                .with_roll(if tilting { self.side } else { 0.0 })
        } else {
            input
        }
    }
}

/// How a hop went.
struct Landed {
    car: Car,
    time: f32,
    /// Meters covered along the road.
    along: f32,
    plate: bool,
}

/// The hop played out, or `None` when it does not land on one wheel, on the road, well inside it.
fn play(hop: &Hop, mut car: Car, tuning: &CarTuning, track: &Track) -> Option<Landed> {
    let respawns = car.respawns;
    let mut at = track.project_near(car.position, car.road).distance;
    let (mut along, mut time, mut flown, mut plate) = (0.0, 0.0, false, false);
    for _ in 0..240 {
        car.step(hop.input(&car, tuning), tuning, track);
        time += TICK_SECONDS;
        let here = track.project_near(car.position, car.road);
        let half = track.length() / 2.0;
        along += (here.distance - at + half).rem_euclid(track.length()) - half;
        at = here.distance;
        plate |= car.plated;
        if car.respawns != respawns || car.is_falling() {
            return None;
        }
        let room = track.half_width_at(here.distance) - here.lateral.abs();
        if !car.plated && room < if plate { 1.5 } else { MARGIN } {
            // Toward a plate the car has to come close; anywhere else a wall is a wall.
            if !(car.dash > 0.0 || plate) {
                return None;
            }
        }
        if car.is_airborne() {
            flown = true;
        } else if flown {
            return (car.wheel > 0.0 && room > MARGIN).then_some(Landed {
                car,
                time,
                along,
                plate,
            });
        }
    }
    None
}

/// What a landing is worth: the meters gained on [`PAR`], a car in the middle of the road going
/// the way the road does a while ahead.
fn worth(landed: &Landed, track: &Track) -> f32 {
    let here = track.project_near(landed.car.position, landed.car.road);
    let speed = landed.car.velocity.length();
    let ahead = track.point_at(here.distance + speed * 0.5).direction;
    let off = ahead.angle_to(landed.car.velocity).abs();
    let across = here.lateral.abs() / track.half_width_at(here.distance);
    landed.along - PAR * landed.time + 0.8 * (speed - PAR) - 90.0 * off - 16.0 * across.powi(3)
        + if landed.plate { PLATE_WORTH } else { 0.0 }
}

/// The hops tried from `car`: all of them, or a few for the second.
fn tries(car: &Car, few: bool, mut each: impl FnMut(Hop)) {
    let turbo = car.turbo >= 1.0 && car.turbo_boost <= 0.0;
    let rides: &[f32] = if few { &[0.1] } else { &[0.05, 0.15] };
    let aims: &[f32] = if few {
        &[-0.9, -0.4, 0.0, 0.4, 0.9]
    } else {
        &[-1.4, -1.05, -0.7, -0.35, 0.0, 0.35, 0.7, 1.05, 1.4]
    };
    let steers: &[f32] = if few {
        &[-0.7, 0.0, 0.7]
    } else {
        &[-1.0, -0.5, 0.0, 0.5, 1.0]
    };
    let thrusts: &[f32] = if few { &[0.1] } else { &[0.0, 0.1, 0.25] };
    for &ride in rides {
        for &aim in aims {
            for &steer in steers {
                for &thrust in thrusts {
                    for hold in [true, false] {
                        // Holding its line, the stick does nothing.
                        if hold && (steer != 0.0 || !car.is_drifting()) {
                            continue;
                        }
                        each(Hop {
                            ride,
                            aim,
                            steer,
                            hold,
                            thrust,
                            side: if aim + steer * 0.1 < 0.0 { -1.0 } else { 1.0 },
                            turbo,
                        });
                    }
                }
            }
        }
    }
}

/// The best hop from `car`, if there is one with another after it.
pub fn next_hop(car: &Car, tuning: &CarTuning, track: &Track) -> Option<Hop> {
    let mut first: Vec<(f32, Hop, Landed)> = Vec::new();
    tries(car, false, |hop| {
        if let Some(landed) = play(&hop, *car, tuning, track) {
            first.push((worth(&landed, track), hop, landed));
        }
    });
    first.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut best: Option<(f32, Hop)> = None;
    for (_, hop, landed) in first.iter().take(FOLLOWED) {
        let gained =
            landed.along - PAR * landed.time + if landed.plate { PLATE_WORTH } else { 0.0 };
        tries(&landed.car, true, |second| {
            if let Some(after) = play(&second, landed.car, tuning, track) {
                let worth = gained + worth(&after, track);
                if best.is_none_or(|(most, _)| worth > most) {
                    best = Some((worth, *hop));
                }
            }
        });
    }
    best.map(|(_, hop)| hop)
}

/// A hop being looked for on a thread of its own: a few hundred hops played twice take longer than
/// a frame.
#[derive(Debug, Clone)]
struct Search {
    found: Arc<OnceLock<Option<Hop>>>,
    /// Where along the lap the hop starts.
    from: f32,
}

impl Search {
    fn new(car: Car, tuning: &CarTuning, track: &Arc<Track>) -> Self {
        let from = track.project_near(car.position, car.road).distance;
        let found = Arc::new(OnceLock::new());
        let (answer, tuning, track) = (Arc::clone(&found), tuning.clone(), Arc::clone(track));
        let search = move || {
            let _ = answer.set(next_hop(&car, &tuning, &track));
        };
        #[cfg(target_arch = "wasm32")]
        search();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(search);
        Self { found, from }
    }

    fn answer(&self) -> Option<Hop> {
        #[cfg(target_arch = "wasm32")]
        return self.found.get().copied().flatten();
        #[cfg(not(target_arch = "wasm32"))]
        *self.found.wait()
    }
}

/// A lap hopped wherever it can be. Each hop is looked for during the one before it, from where
/// that one will land.
#[derive(Debug, Clone, Default)]
pub struct Hopper {
    pub hop: Option<Hop>,
    /// Landings on one wheel, hops started and plates ridden, for whoever watches.
    pub landings: u32,
    pub hops: u32,
    pub plates: u32,
    search: Option<Search>,
    flown: bool,
    plated: bool,
    asked: u32,
}

impl Hopper {
    /// What to press, `autopilot` telling what it would for a car.
    pub fn input(
        &mut self,
        car: &Car,
        tuning: &CarTuning,
        track: &Arc<Track>,
        autopilot: impl Fn(&Car) -> CarInput,
    ) -> CarInput {
        if car.plated && !self.plated {
            self.plates += 1;
        }
        self.plated = car.plated;
        if car.is_airborne() {
            self.flown = true;
        } else if self.flown {
            self.flown = false;
            self.landings += u32::from(car.wheel > 0.0);
            self.hop = None;
            self.asked = 0;
            if car.wheel <= 0.0 {
                // Not where it was to land: looked for anew.
                self.search = None;
            } else if let Some(search) = self.search.take() {
                self.start(search.answer(), car, tuning, track);
            }
        }
        if self.hop.is_none() && !car.is_airborne() {
            if let Some(search) = &self.search {
                let here = track.project_near(car.position, car.road).distance;
                let half = track.length() / 2.0;
                let past = (here - search.from + half).rem_euclid(track.length()) - half;
                if past >= -0.5 {
                    let answer = search.answer();
                    self.search = None;
                    self.start(answer, car, tuning, track);
                }
            } else if self.asked.is_multiple_of(EVERY) {
                let mut then = *car;
                for _ in 0..AHEAD {
                    then.step(autopilot(&then), tuning, track);
                }
                if then.velocity.length() > tuning.top_speed * FROM_SPEED && !then.is_airborne() {
                    self.search = Some(Search::new(then, tuning, track));
                }
            }
            self.asked = self.asked.wrapping_add(1);
        }
        match &self.hop {
            Some(hop) => hop.input(car, tuning),
            None => autopilot(car),
        }
    }

    fn start(&mut self, hop: Option<Hop>, car: &Car, tuning: &CarTuning, track: &Arc<Track>) {
        self.hop = hop;
        let Some(hop) = hop else {
            return;
        };
        self.hops += 1;
        self.search =
            play(&hop, *car, tuning, track).map(|landed| Search::new(landed.car, tuning, track));
    }
}
