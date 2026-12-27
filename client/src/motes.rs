//! What floats, falls or rises in the air of a world (since v1.0.0-rc.83): rain over the storm,
//! snow on the summit, embers over the lava, bubbles in the deep. One small mesh that never
//! changes, moved around the camera by `motes.wgsl`, so it costs one draw whatever it shows.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::ambience::STAGE_FROM;
use crate::camera::{CameraPlaced, MainCamera};
use crate::dice::Dice;

/// How many of them a box holds.
const COUNT: usize = 1800;

/// What is in the air of a world, and how it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    pub color: Color,
    pub seen: f32,
    /// In meters a second.
    pub drift: Vec3,
    /// How far each sways aside, in meters.
    pub sway: f32,
    /// Half its width, and how long it is drawn out along its way, in meters.
    pub size: f32,
    pub long: f32,
    /// The side of the box around the camera they are in, in meters.
    pub within: f32,
    pub twinkle: f32,
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Motes {
    #[uniform(0)]
    uniform: MotesUniform,
}

/// What the shader reads: see `motes.wgsl` for what each number is.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct MotesUniform {
    color: Vec4,
    drift: Vec4,
    shape: Vec4,
}

impl Material for Motes {
    fn vertex_shader() -> ShaderRef {
        "embedded://racing_client/motes.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://racing_client/motes.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The entity they are drawn by.
#[derive(Component)]
struct Cloud;

pub struct MotesPlugin;

impl Plugin for MotesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "motes.wgsl");
        app.add_plugins(MaterialPlugin::<Motes>::default())
            .init_resource::<MotesMesh>()
            .add_systems(PostUpdate, clear_the_stage.after(CameraPlaced));
    }
}

/// The box's mesh, made once.
#[derive(Resource)]
pub struct MotesMesh(Handle<Mesh>);

impl FromWorld for MotesMesh {
    fn from_world(world: &mut World) -> Self {
        let mut dice = Dice::new(83);
        let mut places = Vec::with_capacity(COUNT * 4);
        let mut corners = Vec::with_capacity(COUNT * 4);
        let mut rolls = Vec::with_capacity(COUNT * 4);
        let mut indices = Vec::with_capacity(COUNT * 6);
        for mote in 0..COUNT as u32 {
            let place = [
                dice.range(0.0, 1.0),
                dice.range(0.0, 1.0),
                dice.range(0.0, 1.0),
            ];
            let roll = [
                dice.range(0.0, 1.0),
                dice.range(0.0, 1.0),
                dice.range(0.0, 1.0),
                1.0,
            ];
            for corner in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0f32]] {
                places.push(place);
                corners.push(corner);
                rolls.push(roll);
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|corner| mote * 4 + corner));
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, rolls)
        .with_inserted_indices(Indices::U32(indices));
        Self(world.resource_mut::<Assets<Mesh>>().add(mesh))
    }
}

/// What fills the air, everything it takes to be drawn: its place is the camera's, by the shader.
pub fn motes(air: &Air, mesh: &MotesMesh, materials: &mut Assets<Motes>) -> impl Bundle {
    let color = air.color.to_linear();
    (
        Cloud,
        Mesh3d(mesh.0.clone()),
        MeshMaterial3d(materials.add(Motes {
            uniform: MotesUniform {
                color: color.to_vec3().extend(air.seen),
                drift: air.drift.extend(air.sway),
                shape: Vec4::new(air.size, air.long, air.within, air.twinkle),
            },
        })),
        NotShadowCaster,
        NoFrustumCulling,
        Transform::default(),
    )
}

/// The results' stage stands above any weather.
fn clear_the_stage(
    cameras: Query<&Transform, With<MainCamera>>,
    mut boxes: Query<&mut Visibility, With<Cloud>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let seen = if camera.translation.y < STAGE_FROM {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut boxes {
        visibility.set_if_neq(seen);
    }
}
