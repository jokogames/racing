//! The light of the place the camera is in: the night of the city and the menus, one of the twelve
//! worlds (`worlds/look.rs`, since v1.0.0-rc.83), or the bright test
//! hall of a circuit whose theme is `Theme::Lab` (since v1.0.0-rc.59).
//!
//! Tone mapping is off, so a surface's color is its own times the light on it, and past 1 it burns
//! out: the night lights dark surfaces hard, the hall lights pale ones softly, and only what is
//! brighter than white glows there.

use bevy::light::GlobalAmbientLight;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use racing_sim::track::Theme;

use crate::camera::{self, CameraPlaced, MainCamera};
use crate::polish::{HallLamps, PolishUniform, Polished};
use crate::race::CarAssets;
use crate::sky::Sky;
use crate::track::CurrentTheme;

/// The air of the hall, and how fast it closes in: a straight is seen down most of a kilometer, and
/// fades out before the camera stops drawing, at a kilometer.
pub(crate) const AIR: Color = Color::srgb(0.56, 0.67, 0.79);
pub(crate) const AIR_DENSITY: f32 = 0.0019;
const LAMPS: Color = Color::srgb(1.0, 0.985, 0.96);
const LAMPS_ILLUMINANCE: f32 = 2400.0;
const HALL_AMBIENT: Color = Color::srgb(0.9, 0.95, 1.0);
const HALL_BRIGHTNESS: f32 = 900.0;
/// Only neon and lights pass it: the hall's white must not glow.
const HALL_BLOOM_THRESHOLD: f32 = 1.15;
/// Over this height the camera is at the results' stage, in the night whatever the circuit.
pub(crate) const STAGE_FROM: f32 = 2000.0;
/// How far the camera sees where no world says otherwise, in meters.
const FAR: f32 = 1000.0;

pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            light_the_place
                .after(CameraPlaced)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

type Seen = (
    &'static Transform,
    Option<&'static mut DistanceFog>,
    Option<&'static mut Bloom>,
    &'static mut Projection,
);

#[allow(clippy::too_many_arguments)]
fn light_the_place(
    theme: Option<Res<CurrentTheme>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
    mut lights: Query<(&mut DirectionalLight, &mut Transform), Without<MainCamera>>,
    mut cameras: Query<Seen, With<MainCamera>>,
    mut skies: Query<&mut Visibility, With<Sky>>,
    cars: Option<Res<CarAssets>>,
    lamps: Res<HallLamps>,
    time: Res<Time>,
    mut polished: ResMut<Assets<Polished>>,
    mut was: Local<Option<(Light, Vec4)>>,
    mut moon: Local<Option<Transform>>,
) {
    let Ok((camera, fog, bloom, mut projection)) = cameras.single_mut() else {
        return;
    };
    let theme = theme
        .filter(|_| camera.translation.y < STAGE_FROM)
        .map_or(Theme::Night, |theme| theme.0);
    let light = Light::of(theme);
    // The quality settings put a fresh bloom on the camera now and then: looked at every frame.
    if let Some(mut bloom) = bloom
        && bloom.prefilter.threshold != light.bloom
    {
        bloom.prefilter.threshold = light.bloom;
    }
    // So is the sky, built again when the graphics level changes.
    let sky_seen = if theme == Theme::Night {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut sky in &mut skies {
        sky.set_if_neq(sky_seen);
    }
    // Left for the menus, a place's fog has already made way for theirs, which is not touched.
    if let Some(mut fog) = fog {
        let before = was.map(|(light, _)| light.air);
        if fog.color != light.air && (theme != Theme::Night || before == Some(fog.color)) {
            fog.color = light.air;
            fog.falloff = FogFalloff::ExponentialSquared {
                density: light.density,
            };
        }
    }
    if theme == Theme::Storm {
        ambient.brightness =
            light.ambient.1 * (1.0 + 1.6 * crate::worlds::lightning(time.elapsed_secs_wrapped()));
    }
    if *was == Some((light, lamps.0)) {
        return;
    }
    *was = Some((light, lamps.0));
    // The cars mirror the place they are in.
    if let Some(mut paint) = cars.and_then(|cars| polished.get_mut(&cars.hull_material)) {
        let air = light.air.to_linear();
        let mirror = &mut paint.extension.uniform;
        let surface = mirror.surface.truncate();
        *mirror = match crate::worlds::look(theme) {
            Some(look) => PolishUniform {
                surface: surface.extend(2.0),
                play: Vec4::new(look.caustics, 0.0, 0.0, 0.0),
                ..crate::worlds::mirror(&look)
            },
            None => PolishUniform {
                lamps: lamps.0,
                surface: surface.extend(f32::from(u8::from(theme == Theme::Lab))),
                air: Vec4::new(air.red, air.green, air.blue, light.density),
                ..default()
            },
        };
    }
    (ambient.color, ambient.brightness) = light.ambient;
    clear.0 = light.clear;
    for (mut sun, mut place) in &mut lights {
        let moon = *moon.get_or_insert(*place);
        (sun.color, sun.illuminance) = light.sun;
        *place = match light.from {
            Some(from) => Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y),
            None => moon,
        };
    }
    if let Projection::Perspective(view) = &mut *projection {
        view.far = light.far;
    }
}

/// All there is to the light of a place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Light {
    air: Color,
    density: f32,
    clear: Color,
    ambient: (Color, f32),
    sun: (Color, f32),
    /// Where the sun stands, the moon's own place for none.
    from: Option<Vec3>,
    bloom: f32,
    far: f32,
}

impl Light {
    fn of(theme: Theme) -> Self {
        let night = Self {
            air: camera::HAZE,
            density: camera::HAZE_DENSITY,
            clear: crate::BACKGROUND,
            ambient: (
                camera::NIGHT_AMBIENT,
                GlobalAmbientLight::default().brightness,
            ),
            sun: (camera::MOONLIGHT, DirectionalLight::default().illuminance),
            from: None,
            bloom: camera::BLOOM.prefilter.threshold,
            far: FAR,
        };
        if theme == Theme::Lab {
            return Self {
                air: AIR,
                density: AIR_DENSITY,
                clear: AIR,
                ambient: (HALL_AMBIENT, HALL_BRIGHTNESS),
                sun: (LAMPS, LAMPS_ILLUMINANCE),
                bloom: HALL_BLOOM_THRESHOLD,
                ..night
            };
        }
        crate::worlds::look(theme).map_or(night, |look| Self {
            air: look.air,
            density: look.density,
            clear: look.air,
            ambient: (look.ambient, look.ambient_light),
            sun: (look.sunlight, look.sun_lux),
            from: Some(look.sun),
            bloom: look.bloom,
            far: look.far,
        })
    }
}
