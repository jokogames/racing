//! The game played alone (feature `solo`): the races are held by the game itself
//! (`racing_server::solo`), with the rules and the bots of a server, and nothing goes over the
//! network. What the player earned is kept with their other choices (see [`super::identity`]).

use std::sync::Mutex;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use racing_protocol::{CarLook, ClientMessage, Login};
use racing_server::solo::Solo;

use super::identity::IdentityStore;
use super::{NetEvent, event_of};
use crate::lobby::PlayerProgress;
use crate::preferences::StoredPreferences;

/// Where the player's experience is kept: a number.
const XP_SLOT: &str = "solo-xp";

pub(super) fn prepare(app: &mut App) {
    app.add_systems(Startup, recall);
}

fn kept_xp(store: &IdentityStore) -> u32 {
    store
        .read(XP_SLOT)
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// The player's level is known before any race, and whether this browser keeps it.
fn recall(
    preferences: Res<StoredPreferences>,
    mut progress: ResMut<PlayerProgress>,
    mut commands: Commands,
) {
    let store = preferences.store();
    let xp = kept_xp(store);
    progress.xp = Some(xp);
    let kept = store.write(XP_SLOT, &xp.to_string());
    if let Err(error) = &kept {
        warn!("nothing is kept here: {error:#}");
    }
    commands.insert_resource(Kept(kept.is_ok()));
}

/// Whether what the player earns outlives the page.
#[derive(Resource)]
pub struct Kept(pub bool);

pub(super) struct Session(Mutex<Held>);

struct Held {
    /// Why there is no race to be had, once it has been said.
    solo: Result<Solo, Option<String>>,
    since: Instant,
    store: IdentityStore,
    xp: u32,
}

impl Session {
    pub(super) fn start(
        _server: &str,
        nickname: &str,
        _login: Login,
        look: CarLook,
        identity: &IdentityStore,
    ) -> Self {
        let xp = kept_xp(identity);
        // Any number will do.
        let turn = getrandom::u32().unwrap_or(0) % 1000;
        let solo =
            Solo::begin(nickname, look, xp, turn, 0.0).map_err(|error| Some(format!("{error:#}")));
        Self(Mutex::new(Held {
            solo,
            since: crate::slow_clock::now(),
            store: identity.clone(),
            xp,
        }))
    }

    pub(super) fn send(&self, message: ClientMessage) {
        if let Ok(solo) = &mut self.0.lock().expect("never poisoned").solo {
            solo.say(message);
        }
    }

    /// Runs the race until now, and gives what was said since the last time.
    pub(super) fn events(&self) -> Vec<NetEvent> {
        let mut held = self.0.lock().expect("never poisoned");
        let held = &mut *held;
        let solo = match &mut held.solo {
            Ok(solo) => solo,
            Err(why) => {
                return why.take().map(NetEvent::Disconnected).into_iter().collect();
            }
        };
        let now = crate::slow_clock::now();
        solo.live(now.saturating_duration_since(held.since).as_secs_f64());
        if solo.xp() != held.xp {
            held.xp = solo.xp();
            if let Err(error) = held.store.write(XP_SLOT, &held.xp.to_string()) {
                warn!("the experience is not kept: {error:#}");
            }
        }
        solo.heard()
            .into_iter()
            .filter_map(|told| {
                let at = held.since + std::time::Duration::from_secs_f64(told.at.max(0.0));
                event_of(told.message, at)
            })
            .collect()
    }

    pub(super) fn end(self) {}
}
