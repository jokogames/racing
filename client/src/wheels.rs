//! The wheels turning and steering (since v0.85.1, the user's word "Les roues ne tournent pas").
//!
//! Drawn only: the simulation's car has no wheels. Every wheel is a mesh of its own, written about
//! its hub (`car_model::wheel_geometry`), under the car's `CarWheels`.

use std::f32::consts::PI;

use bevy::prelude::*;
use racing_protocol::CarId;
use racing_sim::car::Car;

use crate::car_model::WheelPlace;
use crate::race::{RaceUpdate, RaceView};
use crate::screen::Screen;

/// How fast a wheel is seen to turn at [`FULL_SPEED`], in radians per second, less with the root of
/// the speed. The real one would turn sixty times a second, which on a screen drawn as often looks
/// like a wheel standing still or going backward.
const SPIN: f32 = 24.0;
/// The speed it turns that fast at, in m/s: about the shipped car's top speed.
const FULL_SPEED: f32 = 155.5;
/// The furthest it turns from one frame to the next, in radians: under half the way from one bar of
/// the tread to the next (`car_model::TREADS`, 60 degrees apart), or it would seem to turn back.
const STEP_MOST: f32 = 0.44;
/// How far the front wheels steer at full lock, and the furthest they ever turn, in radians: more
/// would put them through the fenders.
const STEER: f32 = 20.0 * PI / 180.0;
const STEER_MOST: f32 = 24.0 * PI / 180.0;
/// Sideways in a drift, they point back toward where the car travels by this share of the body's
/// angle, as a driver catching a slide holds them, and into the turn by this share of [`STEER`].
const COUNTER: f32 = 0.7;
const DRIFT_STEER: f32 = 0.35;
/// How quickly they come round, per second.
const FOLLOW: f32 = 16.0;

pub struct WheelsPlugin;

impl Plugin for WheelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            turn_wheels
                .after(RaceUpdate)
                .run_if(in_state(Screen::Lobby)),
        );
    }
}

/// One wheel of a car.
#[derive(Component)]
pub struct Wheel {
    /// The race's car it is under; none in the menus, where it stands still.
    car: Option<CarId>,
    front: bool,
    radius: f32,
    /// How far it has rolled, and how far it is steered to the left, in radians.
    rolled: f32,
    steered: f32,
}

impl Wheel {
    pub fn new(car: Option<CarId>, place: &WheelPlace) -> Self {
        Self {
            car,
            front: place.front,
            radius: place.radius,
            rolled: 0.0,
            steered: 0.0,
        }
    }
}

fn turn_wheels(
    time: Res<Time>,
    view: Res<RaceView>,
    mut wheels: Query<(&mut Wheel, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (mut wheel, mut transform) in &mut wheels {
        let Some(car) = wheel
            .car
            .and_then(|id| view.cars.iter().find(|snapshot| snapshot.id == id))
            .map(|snapshot| &snapshot.car)
        else {
            continue;
        };
        wheel.rolled = (wheel.rolled + roll(car, wheel.radius, seconds)) % (2.0 * PI);
        if wheel.front {
            wheel.steered += (steer(car) - wheel.steered) * (1.0 - (-FOLLOW * seconds).exp());
        }
        // Rolling ahead, along `+x`, the top of the wheel goes ahead: a negative turn about `+z`.
        transform.rotation =
            Quat::from_rotation_y(wheel.steered) * Quat::from_rotation_z(-wheel.rolled);
    }
}

/// How far a wheel of `radius` is seen to roll in `seconds`.
fn roll(car: &Car, radius: f32, seconds: f32) -> f32 {
    let speed = if car.is_drifting() {
        car.velocity.length()
    } else {
        car.forward_speed()
    };
    let shown = (speed.abs() / radius).min(SPIN * (speed.abs() / FULL_SPEED).sqrt());
    (shown * seconds).min(STEP_MOST).copysign(speed)
}

/// Where the front wheels are steered, to the left positive.
fn steer(car: &Car) -> f32 {
    // Steering right is positive, a turn to the left is.
    let asked = -car.steering * STEER;
    let turned = if car.is_drifting() {
        // The body is swung into the turn: back the other way is where the car goes.
        asked * DRIFT_STEER - car.body * COUNTER
    } else {
        asked
    };
    turned.clamp(-STEER_MOST, STEER_MOST)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(speed: f32) -> Car {
        Car {
            velocity: Vec2::X * speed,
            ..Car::default()
        }
    }

    /// Faster the faster the car goes, at its true pace when slow, and never so far in a frame that
    /// it would seem to turn back.
    #[test]
    fn a_wheel_rolls_with_the_speed_and_never_seems_to_turn_back() {
        assert_eq!(roll(&at(0.0), 0.4, 1.0 / 60.0), 0.0);
        let slow = roll(&at(1.0), 0.4, 1.0 / 60.0);
        assert!(slow > 0.0 && slow <= 1.0 / 0.4 / 60.0 + 1e-6, "{slow}");
        let mut last = slow;
        for speed in [20.0, 60.0, 155.0] {
            let rolled = roll(&at(speed), 0.4, 1.0 / 60.0);
            assert!(rolled > last, "{rolled} at {speed}");
            last = rolled;
        }
        for frame in [1.0 / 20.0, 1.0 / 60.0] {
            assert!(roll(&at(300.0), 0.4, frame) < PI / 6.0);
        }
        assert!(roll(&at(-2.0), 0.4, 1.0 / 60.0) < 0.0);
    }

    /// Gripping, they point where the stick does; in a drift, back toward the travel.
    #[test]
    fn the_front_wheels_steer_and_catch_a_drift() {
        let right = Car {
            steering: 1.0,
            ..at(100.0)
        };
        assert!(steer(&right) < -0.2);
        let drifting = Car {
            drift: 1,
            body: -40.0f32.to_radians(),
            ..right
        };
        assert!(steer(&drifting) > 0.2, "{}", steer(&drifting));
    }
}
