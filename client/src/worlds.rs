//! The worlds of the twelve circuits (since v1.0.0-rc.83, the user's word: "tu vas faire douze
//! niveaux tous beaux, intéressants [...] bien distinct en la plupart des choses, mais pas en terme
//! de finesse de détails disponibles et pas trop dans la palette de couleur").
//!
//! Like the test hall, a world is worked out from the road alone: a track file only names it, so
//! any circuit can be put in any world. Each has a sky (`dome.rs`), a light and an air of its own
//! ([`Look`]), a ground or a sea, a barrier, a road and things that stand nowhere else. What keeps
//! them of one family is shared: the barriers' profile, which is what a car hits, the same slate,
//! cyan and amber in different shares, the surfaces of `polish.rs`, which add to any of them the
//! grain of stone, the rows of windows or the waves, and the same count of things to a kilometer.

mod deep;
mod heights;
mod kit;
mod land;
mod look;
mod sea;
mod town;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use racing_sim::track::{Theme, Track};

use crate::dome::{Dome, DomeAssets};
use crate::geometry::Geometry;
use crate::glow::Glow;
use crate::polish::{Polish, PolishUniform, Polished};
use crate::track::lab;
pub use look::{Look, lightning, look};

/// The side of the squares of ground a world is cut into, so only those in sight are drawn, in
/// meters.
const PIECE: f32 = 240.0;
/// How many meters a texture's tile covers.
const TILE: f32 = 8.0;

/// A world split by how its surfaces take light.
#[derive(Default)]
pub struct Parts {
    /// The road, under the texture of its world.
    pub road: Geometry,
    /// What is made: painted, metal, glass, each surface with its own finish.
    pub made: Geometry,
    /// What stands with rows of windows in its sides.
    pub windowed: Geometry,
    /// What is found: rock, earth, snow, trunks.
    pub wild: Geometry,
    /// Leaves and cloth, thin and seen from both sides.
    pub leaves: Geometry,
    /// Water, or lava.
    pub water: Geometry,
    pub neon: Geometry,
    /// Light added to what is behind it.
    pub glow: Geometry,
}

/// How the road, the water and the windows of a world are.
pub struct Surfaces {
    pub road: lab::RoadKind,
    /// How rough the road is, how strongly it mirrors the sky and how much it is worn.
    pub road_finish: Vec3,
    /// The city's lights drawn out in it.
    pub wet: f32,
    /// The share of the windows that are lit.
    pub windows: f32,
    /// How broken rock and earth look.
    pub grain: f32,
    /// What lies on the flat of rock and earth, and how thickly.
    pub cover: Color,
    pub covered: f32,
    /// How marked the beds of the rock are.
    pub beds: f32,
    /// Waves: how steep, how many meters long, how fast; and 1 for lava.
    pub waves: Vec4,
    pub water_rough: f32,
}

impl Default for Surfaces {
    fn default() -> Self {
        Self {
            road: lab::RoadKind::Asphalt,
            road_finish: Vec3::new(0.34, 0.9, 0.16),
            wet: 0.0,
            windows: 0.4,
            grain: 1.0,
            cover: Color::BLACK,
            covered: 0.0,
            beds: 0.0,
            waves: Vec4::new(0.12, 26.0, 1.0, 0.0),
            water_rough: 0.08,
        }
    }
}

/// Builds the circuit in its world, every entity marked with `marker`, and answers how many
/// triangles that took.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    polished: &mut Assets<Polished>,
    images: &mut Assets<Image>,
    domes: &mut Assets<Dome>,
    glows: &mut Assets<Glow>,
    ball: &DomeAssets,
    track: &Track,
    look: &Look,
    marker: impl Component + Clone,
) -> usize {
    let (parts, surfaces) = build(track, look);
    let triangles = [
        &parts.road,
        &parts.made,
        &parts.windowed,
        &parts.wild,
        &parts.leaves,
        &parts.water,
        &parts.neon,
        &parts.glow,
    ]
    .iter()
    .map(|part| part.triangles())
    .sum();
    commands.spawn((marker.clone(), crate::dome::sky(look, ball, domes)));

    let uniform = mirror(look);
    let mut add = |texture: Option<Handle<Image>>, rough: f32, uniform: PolishUniform| {
        polished.add(Polished {
            base: StandardMaterial {
                base_color_texture: texture,
                perceptual_roughness: rough,
                reflectance: 0.15,
                ..default()
            },
            extension: Polish { uniform },
        })
    };
    let finish = surfaces.road_finish;
    let road = add(
        Some(images.add(lab::texture(surfaces.road))),
        finish.x,
        PolishUniform {
            surface: Vec4::new(finish.y, 0.0, finish.z, 2.0),
            play: Vec4::new(look.caustics, surfaces.wet, 0.0, 0.0),
            ..uniform
        },
    );
    let made = add(
        None,
        0.45,
        PolishUniform {
            surface: Vec4::new(0.9, 1.0, 0.0, 2.0),
            play: Vec4::new(look.caustics, 0.0, 0.0, 0.0),
            ..uniform
        },
    );
    let windowed = add(
        None,
        0.45,
        PolishUniform {
            surface: Vec4::new(0.8, 1.0, 0.0, 2.0),
            play: Vec4::new(look.caustics, 0.0, surfaces.windows, 0.0),
            ..uniform
        },
    );
    let wild = add(
        None,
        0.85,
        PolishUniform {
            surface: Vec4::new(0.45, 1.0, 0.0, 2.0),
            play: Vec4::new(look.caustics, 0.0, 0.0, surfaces.grain),
            cover: surfaces
                .cover
                .to_linear()
                .to_vec3()
                .extend(surfaces.covered),
            beds: Vec4::new(surfaces.beds, 0.0, 0.0, 0.0),
            ..uniform
        },
    );
    let water = add(
        None,
        surfaces.water_rough,
        PolishUniform {
            surface: Vec4::new(1.0, 0.0, 0.0, 2.0),
            water: surfaces.waves,
            ..uniform
        },
    );
    let leaves = polished.add(Polished {
        base: StandardMaterial {
            perceptual_roughness: 0.8,
            reflectance: 0.1,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: Polish {
            uniform: PolishUniform {
                surface: Vec4::new(0.2, 0.0, 0.0, 2.0),
                play: Vec4::new(look.caustics, 0.0, 0.0, 0.0),
                ..uniform
            },
        },
    });
    debug!(
        road = parts.road.triangles(),
        made = parts.made.triangles(),
        windowed = parts.windowed.triangles(),
        wild = parts.wild.triangles(),
        leaves = parts.leaves.triangles(),
        water = parts.water.triangles(),
        neon = parts.neon.triangles(),
        glow = parts.glow.triangles(),
        "world triangles"
    );
    for (part, material, tiled, shadow) in [
        (parts.road, road, true, true),
        (parts.made, made, false, true),
        (parts.windowed, windowed, false, true),
        (parts.wild, wild, false, true),
        (parts.leaves, leaves, false, true),
        (parts.water, water, false, false),
    ] {
        for piece in part.split(PIECE) {
            let mesh = if tiled {
                piece.into_tiled_mesh(TILE)
            } else {
                piece.into_finished_mesh()
            };
            let mut entity = commands.spawn((
                marker.clone(),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
            ));
            if !shadow {
                entity.insert(NotShadowCaster);
            }
        }
    }
    let neon = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    for piece in parts.neon.split(PIECE) {
        commands.spawn((
            marker.clone(),
            Mesh3d(meshes.add(piece.into_mesh())),
            MeshMaterial3d(neon.clone()),
            NotShadowCaster,
        ));
    }
    let glow = glows.add(Glow {
        density: Vec4::splat(look.density),
    });
    for piece in parts.glow.split(PIECE) {
        commands.spawn((
            marker.clone(),
            Mesh3d(meshes.add(piece.into_finished_mesh())),
            MeshMaterial3d(glow.clone()),
            NotShadowCaster,
        ));
    }
    triangles
}

/// What a surface standing in `look` mirrors.
pub fn mirror(look: &Look) -> PolishUniform {
    let color = |color: Color, more: f32| color.to_linear().to_vec3().extend(more);
    PolishUniform {
        air: color(look.air, look.density),
        high: color(look.sky.high, look.sky.climb),
        low: color(look.air, look.sky.under_seen),
        sun: look.sun.normalize().extend(look.glint),
        sun_color: color(look.sunlight, 0.0),
        ..default()
    }
}

/// What stands in the world of `look` around `track`.
fn build(track: &Track, look: &Look) -> (Parts, Surfaces) {
    crate::palette::with_neons(look.neons, || {
        let mut site = kit::Site::new(track, look);
        let surfaces = match look.theme {
            Theme::Harbor => sea::harbor(&mut site),
            Theme::Storm => sea::storm(&mut site),
            Theme::Forest => land::forest(&mut site),
            Theme::Canyon => land::canyon(&mut site),
            Theme::Summit => land::summit(&mut site),
            Theme::Dam => land::dam(&mut site),
            Theme::Ice => heights::ice(&mut site),
            Theme::Sky => heights::sky(&mut site),
            Theme::Orbit => heights::orbit(&mut site),
            Theme::City => town::city(&mut site),
            Theme::Forge => town::forge(&mut site),
            Theme::Abyss | Theme::Night | Theme::Lab => deep::abyss(&mut site),
        };
        (site.parts, surfaces)
    })
}

/// A bit of each surface a world is drawn with, for the loading screen to make their pipelines
/// (see `warm_up.rs`).
pub fn samples(
    meshes: &mut Assets<Mesh>,
    polished: &mut Assets<Polished>,
) -> [(Handle<Mesh>, Handle<Polished>); 2] {
    let mut square = Geometry::default();
    square.quad_facing_up(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec3::new(x, 0.1, z)),
        Color::BLACK,
    );
    let mesh = meshes.add(square.into_finished_mesh());
    [None, Some(bevy::render::render_resource::Face::Back)].map(|cull| {
        let material = Polished {
            base: StandardMaterial {
                double_sided: cull.is_none(),
                cull_mode: cull,
                ..default()
            },
            extension: Polish {
                uniform: PolishUniform::default(),
            },
        };
        (mesh.clone(), polished.add(material))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shipped world, built for its circuit, within what a frame can hold; `--nocapture`
    /// prints where each one's triangles go.
    #[test]
    fn every_world_keeps_to_its_triangles() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../server/data/tracks");
        let (mut worlds, mut heavy) = (0, Vec::new());
        for file in std::fs::read_dir(folder).unwrap() {
            let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
            let description: racing_sim::track::TrackDescription = ron::from_str(&text).unwrap();
            let Some(look) = look(description.theme) else {
                continue;
            };
            worlds += 1;
            let track = Track::build(&description).unwrap();
            let (parts, _) = build(&track, &look);
            let counts = [
                &parts.road,
                &parts.made,
                &parts.windowed,
                &parts.wild,
                &parts.leaves,
                &parts.water,
                &parts.neon,
                &parts.glow,
            ]
            .map(Geometry::triangles);
            let all: usize = counts.iter().sum();
            println!("{:10} {all:8} {counts:?}", description.name);
            if all >= 750_000 {
                heavy.push((description.name, all));
            }
        }
        assert!(heavy.is_empty(), "too many triangles: {heavy:?}");
        assert_eq!(worlds, 12);
    }
}
