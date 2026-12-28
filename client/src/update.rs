//! Keeping an installed game up to date, natively (docs/installer.md): the Windows installer is
//! made with Velopack, and so are the updates. Each GitHub release carries the full package and the
//! feed (`releases.<channel>.json`). Since v1.0.0-rc.82 the game updates itself as it starts, the user's
//! word "faire en sorte que les jeux se mettent à jour au lancement du jeu": the loading screen looks
//! there, downloads a newer version if there is one, its progress shown, and starts again in it. Any
//! press of Escape or the gamepad's east button goes on to the game at once; the download then ends
//! behind it, the first screen offers to restart, and Velopack puts the version in place at the next
//! start in any case. With no answer within [`PATIENCE`], as without a network, the game starts.
//!
//! A game that was not installed (`run.ps1`, a build of the workspace, the zip) has nothing to
//! update and looks for nothing. The web game is always the deployed one.

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, OnceLock};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use velopack::locator::{LocationContext, auto_locate_app_manifest};
use velopack::sources::{FileSource, GithubSource};
use velopack::{UpdateCheck, UpdateManager, VelopackApp, VelopackAsset};

use crate::i18n::{tr, trf};
use crate::screen::Screen;
use crate::ui::safe_area::SafeInset;
use crate::ui::theme::{self, Fonts};
use crate::ui::widgets::{ButtonKind, button_of_size, panel};
use crate::warm_up::Hold;

/// Where the releases are: the repository is public, and its releases are what the Release
/// workflow publishes (docs/releases.md).
const REPOSITORY: &str = "https://github.com/jokogames/racing";

/// How long the loading screen waits to hear whether there is a newer version, in seconds.
const PATIENCE: f32 = 4.0;

/// Whether this run was started by the updater, having just put a version in place: it never does so
/// again by itself, so a version that would not go in cannot restart the game for ever.
static JUST_UPDATED: OnceLock<bool> = OnceLock::new();

/// Velopack's own moments, before anything else: when the installer, the updater or the uninstaller
/// runs the game with its own arguments, it does what they ask and exits; and on a normal start it
/// puts in place an update downloaded the time before. Must be the first thing `main` does.
pub fn on_launch() {
    let _ = JUST_UPDATED.set(std::env::var_os("VELOPACK_RESTART").is_some());
    forget_release_candidates();
    VelopackApp::build().run();
}

/// Throws away a downloaded 1.0.0-rc.N package: the numbers went back to 0.x after 1.0.0-rc.84 (the
/// user's word on 2026-12-28, "Normalise la version de racing 0.x"), and Velopack, for which it is the
/// newer one, would put it back at the next start. A game at 1.0.0-rc.N comes here through the feed
/// `deploy/bridge.sh` makes.
fn forget_release_candidates() {
    let Ok(game) = auto_locate_app_manifest(LocationContext::FromCurrentExe) else {
        return;
    };
    let Ok(packages) = std::fs::read_dir(game.get_packages_dir()) else {
        return;
    };
    for package in packages.flatten() {
        if package.file_name().to_string_lossy().contains("-1.0.0-rc.") {
            let _ = std::fs::remove_file(package.path());
        }
    }
}

pub struct UpdatePlugin;

impl Plugin for UpdatePlugin {
    fn build(&self, app: &mut App) {
        let found = Found::default();
        let looking = found.clone();
        std::thread::Builder::new()
            .name("update".into())
            .spawn(move || look_for_an_update(&looking))
            .expect("starts the update thread");
        app.insert_resource(found)
            .add_systems(Update, update_first.run_if(in_state(Screen::Loading)))
            .add_systems(OnEnter(Screen::Login), spawn_banner)
            .add_systems(
                Update,
                spawn_banner_when_ready.run_if(in_state(Screen::Login)),
            );
    }
}

/// How far the look for an update has come, written by its thread.
#[derive(Clone, Default)]
enum Look {
    /// No answer yet.
    #[default]
    Asking,
    /// Up to date, not an installed game, or it failed: nothing more to wait for.
    Over,
    /// The version on its way, and how much of it is here, in hundredths.
    Downloading(String, i16),
    /// Downloaded and waiting.
    Ready(VelopackAsset),
}

#[derive(Resource, Clone, Default)]
struct Found(Arc<Mutex<Look>>);

impl Found {
    fn look(&self) -> Look {
        self.0.lock().map_or(Look::Over, |look| look.clone())
    }

    fn set(&self, look: Look) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = look;
        }
    }

    /// The update downloaded and waiting, once there is one.
    fn get(&self) -> Option<VelopackAsset> {
        match self.look() {
            Look::Ready(update) => Some(update),
            _ => None,
        }
    }
}

/// Holds the loading screen while a newer version is looked for and downloaded, then starts the game
/// again in it; a press of Escape or the gamepad's east button lets the game go on instead.
fn update_first(
    found: Res<Found>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    time: Res<Time<Real>>,
    mut hold: ResMut<Hold>,
    mut skipped: Local<bool>,
    mut waited: Local<f32>,
) {
    *skipped |= keys.just_pressed(KeyCode::Escape)
        || gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::East));
    *waited += time.delta_secs();
    let just_updated = JUST_UPDATED.get().copied().unwrap_or(false);
    let wanted = if *skipped || just_updated {
        Hold::No
    } else {
        match found.look() {
            Look::Asking if *waited < PATIENCE => Hold::Quiet,
            Look::Asking | Look::Over => Hold::No,
            Look::Downloading(version, percent) => Hold::Saying(trf(
                "UPDATING TO {version}  {percent}%  ·  ESC TO PLAY NOW",
                &[("version", &version), ("percent", &percent)],
            )),
            Look::Ready(update) => {
                // Tried once: were it to fail, the game goes on and the first screen offers it.
                *skipped = true;
                restart_into(&update);
                Hold::No
            }
        }
    };
    hold.set_if_neq(wanted);
}

/// The environment variable holding a folder to update from instead of the releases, to try an update
/// without publishing one: the packages and their feed, `releases.<channel>.json`.
const UPDATES_FOLDER: &str = "RACING_UPDATES";

fn manager() -> Result<UpdateManager, String> {
    match std::env::var_os(UPDATES_FOLDER) {
        Some(folder) => UpdateManager::new(FileSource::new(folder), None, None),
        None => UpdateManager::new(GithubSource::new(REPOSITORY, None, true), None, None),
    }
    .map_err(|error| error.to_string())
}

/// Once per run, off the main thread: the check and the download are plain blocking requests.
fn look_for_an_update(found: &Found) {
    found.set(newer_version(found).map_or(Look::Over, Look::Ready));
}

/// The newer version there is, downloaded.
fn newer_version(found: &Found) -> Option<VelopackAsset> {
    // Not installed: the error says so, and there is nothing to do.
    let manager = match manager() {
        Ok(manager) => manager,
        Err(error) => {
            debug!("not looking for updates: {error}");
            return None;
        }
    };
    info!(
        "version {}, looking for an update",
        manager.get_current_version_as_string()
    );
    let update = match manager.check_for_updates() {
        Ok(UpdateCheck::UpdateAvailable(update)) => update,
        Ok(_) => {
            info!("the game is up to date");
            return None;
        }
        Err(error) => {
            warn!("could not look for an update: {error}");
            return None;
        }
    };
    let version = update.TargetFullRelease.Version.clone();
    info!("downloading version {version}");
    found.set(Look::Downloading(version.clone(), 0));
    let (sender, percents) = channel();
    let (told, name) = (found.clone(), version.clone());
    // Ends by itself once the download drops its end of the channel.
    let telling = std::thread::spawn(move || {
        for percent in percents {
            told.set(Look::Downloading(name.clone(), percent));
        }
    });
    let downloaded = manager.download_updates(&update, Some(sender));
    let _ = telling.join();
    if let Err(error) = downloaded {
        warn!("could not download version {version}: {error}");
        return None;
    }
    info!("version {version} is ready");
    Some(update.TargetFullRelease)
}

#[derive(Component)]
struct Banner;

fn spawn_banner_when_ready(
    found: Res<Found>,
    banners: Query<(), With<Banner>>,
    commands: Commands,
    fonts: Res<Fonts>,
) {
    if banners.is_empty() && found.get().is_some() {
        spawn_banner(found, commands, fonts);
    }
}

/// Top middle of the first screen, clear of the title and the player's card: the version waiting,
/// and RESTART to have it now.
fn spawn_banner(found: Res<Found>, mut commands: Commands, fonts: Res<Fonts>) {
    let Some(update) = found.get() else {
        return;
    };
    commands
        .spawn((
            Banner,
            SafeInset,
            DespawnOnExit(Screen::Login),
            GlobalZIndex(40),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                justify_content: JustifyContent::Center,
                padding: UiRect::top(px(12)),
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    panel(),
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(14),
                        padding: UiRect::new(px(14), px(6), px(6), px(6)),
                        border: px(1.5).all(),
                        border_radius: BorderRadius::all(px(theme::RADIUS_SMALL)),
                        ..default()
                    },
                    BorderColor::all(theme::AMBER),
                ))
                .with_children(|banner| {
                    banner.spawn((
                        Text::new(trf(
                            "VERSION {version} IS READY",
                            &[("version", &update.Version.to_uppercase())],
                        )),
                        fonts.caption(13.0),
                        theme::CAPTION_SPACING,
                        TextColor(theme::TEXT),
                    ));
                    banner
                        .spawn(button_of_size(
                            &fonts,
                            ButtonKind::Secondary,
                            tr("RESTART"),
                            13.0,
                        ))
                        .observe(restart);
                });
        });
}

fn restart(_: On<Activate>, found: Res<Found>) {
    if let Some(update) = found.get() {
        restart_into(&update);
    }
}

/// Hands over to Velopack, which closes the game, puts the new version in place and starts it.
fn restart_into(update: &VelopackAsset) {
    match manager().and_then(|manager| {
        manager
            .apply_updates_and_restart(update)
            .map_err(|error| error.to_string())
    }) {
        Ok(()) => std::process::exit(0),
        Err(error) => warn!("could not restart into version {}: {error}", update.Version),
    }
}
