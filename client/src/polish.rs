//! Polished surfaces: the road of the test hall and the cars, which mirror the place they are in.
//!
//! Nothing is rendered twice and no picture is stored: the lamps of the hall hang in even rows, so
//! the shader works out which one a mirrored ray meets (see `polish.wgsl`), and lamps slide over
//! the road and the paint at speed for the price of a few dozen instructions a pixel. The rest is
//! Bevy's own material, shadows and fog included.

use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// A [`StandardMaterial`] that mirrors its place.
pub type Polished = ExtendedMaterial<StandardMaterial, Polish>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Polish {
    #[uniform(100)]
    pub uniform: PolishUniform,
}

/// What the shader reads: see `polish.wgsl` for what each number is.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
pub struct PolishUniform {
    pub lamps: Vec4,
    pub surface: Vec4,
    pub air: Vec4,
    pub high: Vec4,
    pub low: Vec4,
    pub sun: Vec4,
    pub sun_color: Vec4,
    pub water: Vec4,
    pub play: Vec4,
    pub cover: Vec4,
    pub beds: Vec4,
}

impl MaterialExtension for Polish {
    fn fragment_shader() -> ShaderRef {
        "embedded://racing_client/polish.wgsl".into()
    }
}

/// The lamps of the hall standing now, for the cars to mirror (see `track/lab.rs`).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct HallLamps(pub Vec4);

pub struct PolishPlugin;

impl Plugin for PolishPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "polish.wgsl");
        app.init_resource::<HallLamps>()
            .add_plugins(MaterialPlugin::<Polished>::default());
    }
}
