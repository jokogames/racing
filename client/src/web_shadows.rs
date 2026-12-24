//! The sun's shadow in a browser, in a shader of the game's own rather than Bevy's.
//!
//! On Windows a browser hands every shader to Direct3D's compiler, which took about 23 seconds for
//! each lit material, on the page's only thread: a first visit froze for some three minutes in all,
//! up to the first race. Nearly all of it went to shadows the
//! game never shows (those of lamps, soft ones, a second cascade) and to the nine reads of the
//! sun's. `web_shadows.wgsl` keeps the sun, its one cascade and four reads, and takes the place of
//! Bevy's `render/shadows.wgsl` under the same name: under 4 seconds a material.
//!
//! Natively the shaders are made off the main thread, and Bevy's own stay.

use std::path::{Path, PathBuf};

use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::prelude::*;

/// Where Bevy keeps the shader replaced, among its embedded assets.
const REPLACED: &str = "bevy_pbr/render/shadows.wgsl";

/// Added after Bevy's own plugins, which put theirs there and ask for it: on the web nothing is
/// read before the app runs, so this one is what they get.
pub struct WebShadowsPlugin;

impl Plugin for WebShadowsPlugin {
    fn build(&self, app: &mut App) {
        app.world()
            .resource::<EmbeddedAssetRegistry>()
            .insert_asset(
                PathBuf::new(),
                Path::new(REPLACED),
                include_bytes!("web_shadows.wgsl").as_slice(),
            );
    }
}
