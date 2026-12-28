//! The game's version, small and faint in the bottom left corner of every screen (since v0.85.0, the
//! user's word "En bas à gauche pour racing et mmo, on doit [voir] la version en discret"). Films
//! taken with `--clean` go without it.

use bevy::prelude::*;

use super::safe_area::SafeInset;
use super::theme::{self, Fonts};
use super::touch::Touchscreen;
use crate::settings::Script;

/// Over the loading screen too, which covers everything else.
const OVER_EVERYTHING: GlobalZIndex = GlobalZIndex(1001);

pub struct VersionTagPlugin;

impl Plugin for VersionTagPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

fn spawn(
    mut commands: Commands,
    fonts: Res<Fonts>,
    script: Res<Script>,
    touchscreen: Res<Touchscreen>,
) {
    if script.clean {
        return;
    }
    commands
        .spawn((
            SafeInset,
            OVER_EVERYTHING,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .with_children(|corner| {
            corner.spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(touchscreen.pick(8.0, 6.0)),
                    bottom: px(touchscreen.pick(4.0, 2.0)),
                    ..default()
                },
                Text::new(super::version()),
                fonts.text(touchscreen.pick(11.0, 9.0), 500),
                TextColor(theme::TEXT.with_alpha(0.4)),
                TextShadow {
                    offset: Vec2::new(0.0, 1.0),
                    color: Color::BLACK.with_alpha(0.35),
                },
            ));
        });
}
