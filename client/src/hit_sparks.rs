//! Sparks where the car hits a wall (since v0.85.1, the user's word "il faut travailler le feedback
//! au global"): thrown off the side that touched, more of them and faster the harder the hit. Until
//! then a hit was a thud and a shake, and nothing on screen said where it was.
//!
//! A fixed number of sparks, taken in turn, with one mesh and one material.

use std::f32::consts::TAU;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::geometry::{Frame, Geometry};
use crate::race::RaceView;
use crate::screen::Screen;
use crate::weight::{FollowedPush, sway};
use crate::world;

const SPARKS: usize = 48;
/// A hit taking less than this from the car, in m/s, throws none; one taking this much or more
/// throws the most.
const HIT_FROM: f32 = 1.5;
const HIT_MOST: f32 = 14.0;
/// How many the lightest and the hardest hit throw.
const THROWN: (f32, f32) = (5.0, 24.0);
/// Seconds between two throws: scraping along a wall is a hit on every frame.
const EVERY: f32 = 0.06;
/// Seconds a spark lives, and the pull that brings it down, in m/s².
const LIFE: f32 = 0.45;
const FALL: f32 = 22.0;
/// How far from the car's middle its side is, and how high, in meters.
const SIDE: f32 = 1.2;
const HEIGHT: f32 = 0.5;
/// The share of the car's speed the sparks keep, left behind by the rest.
const CARRIED: f32 = 0.75;

pub struct HitSparksPlugin;

impl Plugin for HitSparksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Lobby), spawn_sparks)
            .add_systems(
                Update,
                (throw, fly)
                    .chain()
                    .after(sway)
                    .run_if(in_state(Screen::Lobby)),
            );
    }
}

#[derive(Component)]
struct HitSpark {
    /// Seconds it has left.
    left: f32,
    velocity: Vec3,
}

fn spawn_sparks(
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
        // Brighter than white, so it blooms.
        base_color: Color::linear_rgb(5.0, 2.6, 0.8),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    for _ in 0..SPARKS {
        commands.spawn((
            HitSpark {
                left: 0.0,
                velocity: Vec3::ZERO,
            },
            DespawnOnExit(Screen::Lobby),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

fn throw(
    time: Res<Time>,
    push: Res<FollowedPush>,
    view: Res<RaceView>,
    mut last: Local<f32>,
    mut thrown: Local<u32>,
    mut sparks: Query<(&mut HitSpark, &mut Transform, &mut Visibility)>,
) {
    let now = time.elapsed_secs();
    let (Some(push), Some((_, car))) = (push.0, view.followed) else {
        return;
    };
    let count = count(push.impact);
    // The wall pushes the car away from it.
    let away = Vec3::new(push.acceleration.x, 0.0, push.acceleration.z).normalize_or_zero();
    if count == 0 || away == Vec3::ZERO || now - *last < EVERY {
        return;
    }
    *last = now;
    let middle = world::position(car.position, view.followed_height + car.altitude + HEIGHT);
    let carried = world::direction(car.velocity) * CARRIED;
    let along = away.cross(Vec3::Y);
    let hard = (push.impact / HIT_MOST).min(1.0);
    for (mut spark, mut transform, mut visibility) in sparks
        .iter_mut()
        .filter(|(spark, _, _)| spark.left <= 0.0)
        .take(count)
    {
        *thrown = thrown.wrapping_add(1);
        // A spray without a pattern, from two turns that never line up.
        let around = (*thrown as f32 * 0.618_034).fract() * TAU;
        let pace = 0.35 + 0.65 * (*thrown as f32 * 0.754_877_7).fract();
        let out = away * pace + (along * around.cos() + Vec3::Y * around.sin().abs()) * 0.8;
        spark.velocity = carried + out * (5.0 + 9.0 * hard);
        spark.left = LIFE * pace;
        transform.translation = middle - away * SIDE;
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// How many sparks a hit that took `impact` m/s from the car throws.
fn count(impact: f32) -> usize {
    if impact < HIT_FROM {
        return 0;
    }
    let hard = ((impact - HIT_FROM) / (HIT_MOST - HIT_FROM)).min(1.0);
    (THROWN.0 + (THROWN.1 - THROWN.0) * hard) as usize
}

fn fly(time: Res<Time>, mut sparks: Query<(&mut HitSpark, &mut Transform, &mut Visibility)>) {
    let seconds = time.delta_secs();
    for (mut spark, mut transform, mut visibility) in &mut sparks {
        if spark.left <= 0.0 {
            continue;
        }
        spark.left -= seconds;
        if spark.left <= 0.0 {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        spark.velocity.y -= FALL * seconds;
        transform.translation += spark.velocity * seconds;
        // Drawn out along its way, thinner as it dies.
        transform.rotation = Quat::from_rotation_arc(Vec3::X, spark.velocity.normalize_or(Vec3::X));
        let share = spark.left / LIFE;
        transform.scale = Vec3::new(0.35, 0.05, 0.05) * (0.3 + 0.7 * share);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_harder_hit_throws_more_sparks() {
        assert_eq!(count(1.0), 0);
        assert!(count(2.0) >= 5 && count(2.0) < count(8.0));
        assert_eq!(count(30.0), 24);
    }
}
