//! The GRAPHICS and the SOUND tabs of the settings (one dialog of their own, GRAPHICS & SOUND, from
//! v1.0.0-rc4 to v1.0.0-rc.80; the user's word then: "des jauges pour le volume générale, musique
//! (grisé car a venir), et klaxxon").
//!
//! The general volume and the horns' as neon bars stepped with ‹ and ›, the music's greyed until
//! there is music, and how fine the game is drawn: AUTO, fitted to the machine (`quality.rs`), or
//! a level of the player's own, with what the game made of the machine written under it.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Activate;

use super::settings::{column, row, value_button};
use super::theme::{self, Fonts};
use super::touch::Touchscreen;
use super::widgets::{ButtonKind, ButtonLabel, button};
use crate::i18n::{tr, trf};
use crate::pace::{BACKGROUND_RATES, RATES, next_rate};
use crate::preferences::{AudioPreferences, StoredPreferences};
use crate::quality::{MOTION_BLUR_AVAILABLE, Quality, Setting, Video};

/// How wide a button showing a value is here, on a desk and on a phone: "VERY HIGH" after AUTO.
const VALUE_WIDTH: (f32, f32) = (220.0, 140.0);

/// Which volume a row holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Volume {
    Master,
    Music,
    Horns,
}

impl Volume {
    fn get(self, audio: &AudioPreferences) -> u8 {
        match self {
            Volume::Master => audio.master,
            Volume::Music => audio.music,
            Volume::Horns => audio.horns,
        }
    }

    fn set(self, audio: &mut AudioPreferences, value: u8) {
        let value = value.min(10);
        match self {
            Volume::Master => audio.master = value,
            Volume::Music => audio.music = value,
            Volume::Horns => audio.horns = value,
        }
    }
}

/// A ‹ or › beside a volume.
#[derive(Component, Clone, Copy)]
struct Step {
    volume: Volume,
    by: i8,
}

/// A volume's bar, filled to it.
#[derive(Component, Clone, Copy)]
pub(super) struct Fill(Volume);

#[derive(Component)]
pub(super) struct GraphicsButton;

#[derive(Component)]
pub(super) struct GraphicsLine;

/// A button stepping one of the video settings (since v1.0.0-rc.53).
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum VideoChoice {
    Vsync,
    MaxFps,
    BackgroundFps,
    Antialiasing,
    MotionBlur,
}

impl VideoChoice {
    /// Whether it is offered: the frame rates are not in a browser, which sets its own, nor on a
    /// phone, where nothing runs in the background and the page is full.
    fn offered(self, touchscreen: Touchscreen) -> bool {
        !matches!(self, VideoChoice::MaxFps | VideoChoice::BackgroundFps)
            || !(cfg!(target_arch = "wasm32") || touchscreen.0)
    }

    fn label(self, video: &Video) -> &'static str {
        let on_off = |on: bool| if on { "ON" } else { "OFF" };
        match self {
            VideoChoice::Vsync => on_off(video.vsync),
            VideoChoice::MaxFps => fps(video.max_fps, "NO LIMIT"),
            VideoChoice::BackgroundFps => fps(video.background_fps, "THE SAME"),
            VideoChoice::Antialiasing => video.antialiasing.name(),
            VideoChoice::MotionBlur if !MOTION_BLUR_AVAILABLE => "NOT IN A BROWSER",
            VideoChoice::MotionBlur => on_off(video.motion_blur),
        }
    }

    fn step(self, video: &mut Video) {
        match self {
            VideoChoice::Vsync => video.vsync = !video.vsync,
            VideoChoice::MaxFps => video.max_fps = next_rate(&RATES, video.max_fps),
            VideoChoice::BackgroundFps => {
                video.background_fps = next_rate(&BACKGROUND_RATES, video.background_fps);
            }
            VideoChoice::Antialiasing => video.antialiasing = video.antialiasing.next(),
            VideoChoice::MotionBlur => video.motion_blur = !video.motion_blur,
        }
    }
}

/// A frame rate as its button shows it, `none` for 0.
fn fps(rate: u16, none: &'static str) -> &'static str {
    match rate {
        0 => none,
        10 => "10 FPS",
        30 => "30 FPS",
        60 => "60 FPS",
        75 => "75 FPS",
        90 => "90 FPS",
        120 => "120 FPS",
        144 => "144 FPS",
        165 => "165 FPS",
        240 => "240 FPS",
        // Written by hand in the preferences: kept, and a press goes back to the first.
        _ => "CUSTOM",
    }
}

/// The button stepping the display mode (since v0.1.5).
#[derive(Component)]
pub(super) struct DisplayButton;

/// The volumes, in the tab's `body`. Returns what takes the focus first.
pub(super) fn spawn_sound(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    body: Entity,
) -> Entity {
    let pick = |desk: f32, phone: f32| touchscreen.pick(desk, phone);
    let mut first = body;
    let list = column(commands, touchscreen, body);
    for (volume, label, help) in [
        (Volume::Master, "Volume", "Everything the game plays."),
        (Volume::Music, "Music", "Coming soon."),
        (Volume::Horns, "Horns", "Yours and everyone else's."),
    ] {
        let soon = volume == Volume::Music;
        let mut buttons = Vec::new();
        for by in [-1, 1] {
            let mut entity = commands.spawn((
                Step { volume, by },
                button(fonts, ButtonKind::Secondary, if by < 0 { "‹" } else { "›" }),
            ));
            entity.insert(Node {
                width: px(pick(40.0, 46.0)),
                height: px(pick(36.0, 46.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: px(1.5).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_SMALL)),
                ..default()
            });
            if soon {
                entity.insert(InteractionDisabled);
            } else {
                entity.observe(step);
            }
            buttons.push(entity.id());
        }
        if volume == Volume::Master {
            first = buttons[1];
        }
        let bar = commands
            .spawn((
                Node {
                    width: px(pick(240.0, 200.0)),
                    height: px(10),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::WHITE.with_alpha(0.1)),
            ))
            .with_child((
                Fill(volume),
                Node {
                    width: percent(0),
                    height: percent(100),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(if soon { theme::TEXT_FAINT } else { theme::NEON }),
                BoxShadow::new(
                    if soon {
                        Color::NONE
                    } else {
                        theme::NEON.with_alpha(0.8)
                    },
                    px(0),
                    px(0),
                    px(0),
                    px(8),
                ),
            ))
            .id();
        let color = if soon { theme::TEXT_FAINT } else { theme::TEXT };
        let row = row(
            commands,
            fonts,
            (label, color),
            help,
            &[buttons[0], bar, buttons[1]],
        );
        commands.entity(list).add_child(row);
    }
    first
}

/// The level, the video settings and the display, in the tab's `body`. Returns what takes the
/// focus first.
pub(super) fn spawn_graphics(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    body: Entity,
) -> Entity {
    let width = touchscreen.pick(VALUE_WIDTH.0, VALUE_WIDTH.1);
    let graphics = value_button(commands, fonts, touchscreen, width, GraphicsButton);
    commands.entity(graphics).observe(step_graphics);
    let mut rows = vec![row(
        commands,
        fonts,
        ("Graphics", theme::TEXT),
        "How fine the game is drawn.",
        &[graphics],
    )];
    // The video settings: vertical sync, the frame rates, the edges' smoothing, motion blur.
    for (choice, label, help) in [
        (
            VideoChoice::Vsync,
            "Vertical sync",
            "Frames in step with the screen: no tearing.",
        ),
        (
            VideoChoice::MaxFps,
            "Frame rate",
            "At most. Higher asks more of the machine.",
        ),
        (
            VideoChoice::BackgroundFps,
            "In the background",
            "At most, while another window has the focus.",
        ),
        (
            VideoChoice::Antialiasing,
            "Anti-aliasing",
            "AUTO follows the level. FXAA is the lightest.",
        ),
        (
            VideoChoice::MotionBlur,
            "Motion blur",
            "On a turbo and out of a big drift.",
        ),
    ] {
        if !choice.offered(touchscreen) {
            continue;
        }
        let button = value_button(commands, fonts, touchscreen, width, choice);
        if choice == VideoChoice::MotionBlur && !MOTION_BLUR_AVAILABLE {
            commands.entity(button).insert(InteractionDisabled);
        } else {
            commands.entity(button).observe(step_video);
        }
        rows.push(row(commands, fonts, (label, theme::TEXT), help, &[button]));
    }
    let line = commands
        .spawn((
            GraphicsLine,
            Text::default(),
            fonts.text(13.0, 400),
            TextColor(theme::TEXT_FAINT),
        ))
        .id();
    if touchscreen.0 {
        // Two columns, so nothing scrolls. The display is not offered: the FULL SCREEN button of
        // the first screen does it in a browser, and the app always is.
        let columns = commands
            .spawn(Node {
                column_gap: px(22),
                ..default()
            })
            .id();
        for pair in rows.chunks(2) {
            let half = commands
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    row_gap: px(10),
                    ..default()
                })
                .add_children(pair)
                .id();
            commands.entity(columns).add_child(half);
        }
        commands.entity(body).add_children(&[columns, line]);
        return graphics;
    }
    // The display: windowed, borderless or full screen (in a browser, windowed or full screen).
    let display = value_button(commands, fonts, touchscreen, width, DisplayButton);
    commands.entity(display).observe(step_display);
    let help = if cfg!(target_arch = "wasm32") {
        "The page, or the browser's full screen."
    } else {
        "A window, the whole screen as a window, or full screen."
    };
    rows.push(row(
        commands,
        fonts,
        ("Display", theme::TEXT),
        help,
        &[display],
    ));
    rows.push(line);
    let list = column(commands, touchscreen, body);
    // Closer together than in the other tabs: seven rows in the same height.
    commands
        .entity(list)
        .entry::<Node>()
        .and_modify(|mut node| node.row_gap = px(12));
    commands.entity(list).add_children(&rows);
    graphics
}

fn step(activate: On<Activate>, steps: Query<&Step>, mut preferences: ResMut<StoredPreferences>) {
    let Ok(step) = steps.get(activate.entity) else {
        return;
    };
    preferences.update(|preferences| {
        let value = step.volume.get(&preferences.audio) as i8 + step.by;
        step.volume
            .set(&mut preferences.audio, value.clamp(0, 10) as u8);
    });
}

fn step_graphics(_: On<Activate>, mut preferences: ResMut<StoredPreferences>) {
    preferences.update(|preferences| preferences.graphics = preferences.graphics.next());
}

fn step_video(
    activate: On<Activate>,
    choices: Query<&VideoChoice>,
    mut preferences: ResMut<StoredPreferences>,
) {
    let Ok(choice) = choices.get(activate.entity) else {
        return;
    };
    preferences.update(|preferences| choice.step(&mut preferences.video));
}

fn step_display(_: On<Activate>, mut preferences: ResMut<StoredPreferences>) {
    preferences.update(|preferences| preferences.display = preferences.display.next());
}

/// Keeps the bars, the graphics button and its line in step with what is stored and detected.
pub(super) fn refresh(
    preferences: Res<StoredPreferences>,
    quality: Res<Quality>,
    mut fills: Query<(&Fill, &mut Node)>,
    graphics: Query<&Children, With<GraphicsButton>>,
    display: Query<&Children, With<DisplayButton>>,
    video: Query<(&VideoChoice, &Children)>,
    mut labels: Query<&mut Text, (With<ButtonLabel>, Without<GraphicsLine>)>,
    mut lines: Query<&mut Text, (With<GraphicsLine>, Without<ButtonLabel>)>,
) {
    let stored = preferences.get();
    for (fill, mut node) in &mut fills {
        let width = percent(f32::from(fill.0.get(&stored.audio).min(10)) * 10.0);
        if node.width != width {
            node.width = width;
        }
    }
    let label = match stored.graphics {
        Setting::Auto => format!("AUTO  ·  {}", tr(quality.level.name())),
        Setting::Fixed(level) => tr(level.name()).to_owned(),
    };
    for children in &graphics {
        for child in children {
            if let Ok(mut text) = labels.get_mut(*child)
                && text.0 != label
            {
                text.0 = label.clone();
            }
        }
    }
    for (choice, children) in &video {
        let label = tr(choice.label(&stored.video));
        for child in children {
            if let Ok(mut text) = labels.get_mut(*child)
                && text.0 != label
            {
                text.0 = label.to_owned();
            }
        }
    }
    let display_label = tr(stored.display.name());
    for children in &display {
        for child in children {
            if let Ok(mut text) = labels.get_mut(*child)
                && text.0 != display_label
            {
                text.0 = display_label.to_owned();
            }
        }
    }
    let machine = &quality.machine;
    let line = if machine.gpu.is_empty() {
        tr("AUTO fits the game to this machine.").to_owned()
    } else {
        trf(
            "This machine: {gpu}, {threads} threads. It holds {level}; AUTO draws less if a race runs slow.",
            &[
                ("gpu", &machine.gpu),
                ("threads", &machine.threads),
                ("level", &tr(quality.detected.name())),
            ],
        )
    };
    for mut text in &mut lines {
        if text.0 != line {
            text.0 = line.clone();
        }
    }
}
