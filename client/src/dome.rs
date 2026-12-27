//! The sky of the twelve worlds (since v1.0.0-rc.83): a ball around the camera whose every pixel is
//! worked out by `dome.wgsl`. The night over the city and the menus keeps its own (`sky.rs`).

use bevy::asset::embedded_asset;
use bevy::light::NotShadowCaster;
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::transform::TransformSystems;

use crate::camera::{CameraPlaced, MainCamera};
use crate::worlds::Look;

/// Its size, a share of how far the camera sees.
const REACH: f32 = 0.92;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Dome {
    #[uniform(0)]
    uniform: DomeUniform,
}

/// What the shader reads: see `dome.wgsl` for what each number is.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct DomeUniform {
    high: Vec4,
    low: Vec4,
    under: Vec4,
    sun: Vec4,
    sun_color: Vec4,
    cloud: Vec4,
    aurora: Vec4,
    planet: Vec4,
}

impl Material for Dome {
    fn fragment_shader() -> ShaderRef {
        "embedded://racing_client/dome.wgsl".into()
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }
}

/// The ball, which goes wherever the camera goes.
#[derive(Component)]
struct Ball;

pub struct DomePlugin;

impl Plugin for DomePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "dome.wgsl");
        app.add_plugins(MaterialPlugin::<Dome>::default())
            .init_resource::<DomeAssets>()
            .add_systems(
                PostUpdate,
                follow
                    .after(CameraPlaced)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// The ball's mesh, made once.
#[derive(Resource)]
pub struct DomeAssets {
    ball: Handle<Mesh>,
}

impl FromWorld for DomeAssets {
    fn from_world(world: &mut World) -> Self {
        let ball = Sphere::new(1.0).mesh().uv(24, 12);
        Self {
            ball: world.resource_mut::<Assets<Mesh>>().add(ball),
        }
    }
}

/// The sky of `look`, everything it takes to be drawn but its place.
pub fn sky(look: &Look, assets: &DomeAssets, domes: &mut Assets<Dome>) -> impl Bundle {
    let sky = &look.sky;
    let color = |color: Color, more: f32| color.to_linear().to_vec3().extend(more);
    (
        Ball,
        Mesh3d(assets.ball.clone()),
        MeshMaterial3d(
            domes.add(Dome {
                uniform: DomeUniform {
                    high: color(sky.high, sky.stars),
                    low: color(look.air, sky.climb),
                    under: color(sky.under, f32::from(u8::from(sky.space))),
                    sun: look.sun.normalize().extend(sky.sun_size.to_radians().cos()),
                    sun_color: color(look.sunlight, sky.halo),
                    cloud: color(sky.cloud, sky.cover),
                    aurora: color(sky.aurora, sky.aurora_light),
                    planet: sky
                        .planet
                        .normalize_or_zero()
                        .extend(sky.planet_size.to_radians().sin()),
                },
            }),
        ),
        NotShadowCaster,
        bevy::camera::visibility::NoFrustumCulling,
        // Seen from inside.
        Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0) * look.far * REACH),
    )
}

fn follow(
    cameras: Query<&Transform, (With<MainCamera>, Without<Ball>)>,
    mut balls: Query<(&mut Transform, &mut Visibility), With<Ball>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    // The results' stage stands in the night, whatever the circuit.
    let seen = if camera.translation.y < crate::ambience::STAGE_FROM {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (mut ball, mut visibility) in &mut balls {
        ball.translation = camera.translation;
        visibility.set_if_neq(seen);
    }
}
