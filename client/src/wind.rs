//! Streaks of air going by at speed (since v0.85.1, the user's word "il faut travailler le feedback
//! au global"): thin lines of light over and beside the player's car, none until it nears its top
//! speed, more and thicker past it, on a boost or the turbo. The road is wide and what stands
//! beside it far: up close, nothing said how fast the car went.
//!
//! One mesh and one material for all of them, so they are drawn together.

use std::f32::consts::PI;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use racing_protocol::PlayerStatus;

use crate::geometry::{Frame, Geometry};
use crate::lobby::CurrentLobby;
use crate::race::{RaceUpdate, RaceView};
use crate::screen::Screen;
use crate::world;

/// How many there are at most.
const STREAKS: usize = 28;
/// They show from this share of top speed, all of them that much further.
const FROM: f32 = 0.85;
const RANGE: f32 = 0.45;
/// They go by from this far ahead of the car to this far behind it, in meters.
const AHEAD: f32 = 55.0;
const BEHIND: f32 = 15.0;
/// How far from the car's way they pass, in meters: clear of the car, and of the camera behind it.
const NEAR: f32 = 4.5;
const FAR: f32 = 10.0;
/// How thick they are, at first and at most, and how long, in meters.
const THICK: (f32, f32) = (0.012, 0.035);
const LONG: (f32, f32) = (2.0, 6.0);
/// How quickly they come and go with the speed, per second.
const FOLLOW: f32 = 5.0;

pub struct WindPlugin;

impl Plugin for WindPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Lobby), spawn_streaks)
            .add_systems(
                Update,
                blow.after(RaceUpdate).run_if(in_state(Screen::Lobby)),
            );
    }
}

/// One streak, by its number.
#[derive(Component)]
struct Streak(usize);

fn spawn_streaks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Built and drawn as the flames are, which are always on screen: a mesh of another make would
    // have its pipeline made in the middle of the race, which freezes a browser.
    let mut bar = Geometry::default();
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    bar.block(&frame, Vec3::splat(-0.5), Vec3::splat(0.5), Color::WHITE);
    let mesh = meshes.add(bar.into_mesh());
    let material = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.35, 0.5, 0.7),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    for index in 0..STREAKS {
        commands.spawn((
            Streak(index),
            DespawnOnExit(Screen::Lobby),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

/// What the wind is at: how far it has gone by, in meters, and how strong it is, from 0 to 1.
#[derive(Default)]
struct Wind {
    gone: f32,
    strength: f32,
}

fn blow(
    time: Res<Time>,
    view: Res<RaceView>,
    current: Res<CurrentLobby>,
    mut wind: Local<Wind>,
    mut streaks: Query<(&Streak, &mut Transform, &mut Visibility)>,
) {
    let membership = current.0.as_ref();
    // Only while the player drives: the cameras of the finish stand anywhere.
    let racing = membership.is_some_and(|member| member.own_status() == Some(PlayerStatus::Racing));
    let top_speed = membership
        .and_then(|member| member.state.as_ref())
        .map(|state| state.tuning.top_speed);
    let (Some(car), Some(top_speed), true) = (view.own_car, top_speed, racing) else {
        *wind = Wind::default();
        for (_, _, mut visibility) in &mut streaks {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let seconds = time.delta_secs();
    let speed = car.velocity.length();
    let asked = strength(speed / top_speed, car.is_boosting());
    wind.strength += (asked - wind.strength) * (1.0 - (-FOLLOW * seconds).exp());
    wind.gone = (wind.gone + speed * seconds) % (AHEAD + BEHIND);

    let middle = world::position(car.position, view.followed_height + car.altitude + 1.0);
    let way = world::rotation_on_surface(car.velocity.to_angle(), view.followed_gradient);
    let shown = (wind.strength * STREAKS as f32).round() as usize;
    for (streak, mut transform, mut visibility) in &mut streaks {
        if streak.0 >= shown {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        *transform = Transform::from_translation(middle)
            .with_rotation(way)
            .mul_transform(place(streak.0, wind.gone, wind.strength));
    }
}

/// How strong the wind is at `share` of top speed.
fn strength(share: f32, boosting: bool) -> f32 {
    let fast = ((share - FROM) / RANGE).clamp(0.0, 1.0);
    if boosting && fast > 0.0 {
        (fast + 0.3).min(1.0)
    } else {
        fast
    }
}

/// Where streak `index` is along the car's way, `+x` ahead, once `gone` meters have gone by.
fn place(index: usize, gone: f32, strength: f32) -> Transform {
    // Each at its own place, however many show: spread by turns that never line up.
    let turn = |ratio: f32| (index as f32 * ratio + 0.37).fract();
    let along = AHEAD - (gone + turn(0.618_034) * (AHEAD + BEHIND)) % (AHEAD + BEHIND);
    // Over the car and on both its sides, none under the road.
    let angle = PI * (0.03 + 0.94 * turn(0.754_877_7));
    let out = NEAR + (FAR - NEAR) * turn(0.569_840_3);
    let long = LONG.0 + (LONG.1 - LONG.0) * strength;
    let thick = THICK.0 + (THICK.1 - THICK.0) * strength;
    Transform::from_xyz(along, out * angle.sin(), out * angle.cos())
        .with_scale(Vec3::new(long, thick, thick))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_rises_with_the_speed() {
        assert_eq!(strength(0.8, false), 0.0);
        assert_eq!(strength(0.5, true), 0.0);
        assert!(strength(1.0, false) < strength(1.0, true));
        assert_eq!(strength(1.5, false), 1.0);
    }

    /// They go by from ahead to behind, never through the car nor under the road.
    #[test]
    fn a_streak_goes_by_clear_of_the_car() {
        for index in 0..STREAKS {
            for step in 0..70 {
                let at = place(index, step as f32, 1.0).translation;
                assert!((-BEHIND..=AHEAD).contains(&at.x), "{at}");
                assert!(at.y > 0.0 && Vec2::new(at.y, at.z).length() >= NEAR - 1e-3);
            }
            let (before, after) = (place(index, 10.0, 1.0), place(index, 10.5, 1.0));
            let moved = before.translation.x - after.translation.x;
            assert!((moved - 0.5).abs() < 1e-3 || moved < -60.0, "{moved}");
        }
    }
}
