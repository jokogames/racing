//! A player alone: their race, the same as a server's ([`crate::lobby`]), run by the game itself
//! with no network, no account and no file. Time passes only while [`Solo::live`] is called, once
//! a frame, so the race waits while the page is hidden.
//!
//! What a server is for is not here: lobbies to join, the ladder, publishing a circuit.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use bytes::Bytes;
use racing_protocol::{
    self as protocol, CarId, CarLook, ClientMessage, Identity, JoinError, LobbyId, LobbySettings,
    PublishError, ServerMessage, TrackInfo, rewards,
};
use racing_sim::TICK_SECONDS;
use racing_sim::car::CarTuning;
use racing_sim::track::{Track, TrackDescription};
use tokio::sync::mpsc;

use crate::content::LoadedTrack;
use crate::lobby::{Lobby, LobbyKind, Timings};
use crate::player::{Player, PlayerId};

const CAR: &str = include_str!("../data/car.ron");

macro_rules! tracks {
    ($($key:literal),* $(,)?) => {
        &[$(($key, include_str!(concat!("../data/tracks/", $key, ".ron")))),*]
    };
}

/// The circuits of `data/tracks`, all of them (a test sees to it).
const TRACKS: &[(&str, &str)] = tracks![
    "abyss",
    "boulevard",
    "bunny",
    "cascade",
    "halo",
    "marina",
    "mesa",
    "polaris",
    "sequoia",
    "summit",
    "tempest",
    "vulcan",
    "zephyr",
];

/// Laps of a quick race, as on a server.
const QUICK_LAPS: u8 = 2;
/// Cars there is room for in one.
const QUICK_PLACES: u8 = 8;

/// A race late by more than this, in seconds, does not catch up: the page was hidden, or the
/// machine busy, and the race waited.
const LATE: f64 = 0.25;

/// Something the player is told.
pub struct Told {
    pub message: ServerMessage,
    /// When it became true, on the clock given to [`Solo::live`]: a frame hears of several ticks
    /// at once, each of which had its moment.
    pub at: f64,
}

struct Race {
    lobby: Lobby,
    car: CarId,
    snapshots: mpsc::Receiver<Bytes>,
}

pub struct Solo {
    /// The circuits, by key; the one raced is built when its race is.
    tracks: BTreeMap<String, TrackDescription>,
    tuning: CarTuning,
    player: Player,
    xp: u32,
    race: Option<Race>,
    next_id: u32,
    /// When the next tick is due.
    next_tick: f64,
    now: f64,
    told: Vec<Told>,
}

impl Solo {
    /// The player comes in under `name`, with the experience they had. `turn` is any number: the
    /// first quick race is on another circuit from one to the next.
    pub fn begin(name: &str, look: CarLook, xp: u32, turn: u32, now: f64) -> Result<Self> {
        let tracks = TRACKS
            .iter()
            .map(|(key, text)| {
                let description = ron::from_str(text).with_context(|| format!("circuit {key}"))?;
                Ok(((*key).to_owned(), description))
            })
            .collect::<Result<BTreeMap<String, TrackDescription>>>()?;
        let tuning: CarTuning = ron::from_str(CAR).context("car.ron")?;
        let id = [1; 32];
        let mut solo = Self {
            tracks,
            tuning,
            player: Player {
                id: PlayerId(id),
                nickname: name.to_owned(),
                guest: true,
                device: id,
                look: rewards::shown(look.checked(), xp),
                bot: false,
                watching: false,
            },
            xp,
            race: None,
            next_id: turn,
            next_tick: now,
            now,
            told: Vec::new(),
        };
        let tracks = solo
            .tracks
            .iter()
            .map(|(key, description)| TrackInfo {
                key: key.clone(),
                description: description.clone(),
                author: None,
            })
            .collect();
        solo.tell(ServerMessage::Welcome {
            tracks,
            identity: Identity {
                name: name.to_owned(),
                guest: true,
            },
        });
        solo.tell(ServerMessage::Progress { xp });
        solo.tell(ServerMessage::Lobbies(Vec::new()));
        Ok(solo)
    }

    /// The player's experience, to be kept.
    pub fn xp(&self) -> u32 {
        self.xp
    }

    /// What the player has been told since the last time.
    pub fn heard(&mut self) -> Vec<Told> {
        std::mem::take(&mut self.told)
    }

    /// What the player asks for.
    pub fn say(&mut self, message: ClientMessage) {
        match message {
            ClientMessage::CreateLobby(settings) => self.enter(settings, LobbyKind::Custom),
            ClientMessage::QuickPlay => {
                let settings = self.quick_race();
                self.enter(settings, LobbyKind::QuickPlay);
            }
            ClientMessage::JoinLobby(_) | ClientMessage::Watch(_) => {
                self.tell(ServerMessage::JoinFailed(JoinError::NoSuchLobby));
            }
            ClientMessage::QueueRanked => {
                self.tell(ServerMessage::JoinFailed(JoinError::AccountRequired));
            }
            ClientMessage::PublishTrack(_) => {
                self.tell(ServerMessage::Published(Err(PublishError::AccountRequired)));
            }
            ClientMessage::TryTrack(_) => {
                self.tell(ServerMessage::JoinFailed(JoinError::InvalidTrack));
            }
            ClientMessage::Feedback { .. } => self.tell(ServerMessage::FeedbackReceived(false)),
            ClientMessage::Ping(number) => self.tell(ServerMessage::Pong(number)),
            ClientMessage::SetLook(look) => {
                self.player.look = rewards::shown(look.checked(), self.xp);
            }
            ClientMessage::LeaveLobby => self.leave(),
            ClientMessage::Input { input, tick, seq } => {
                if let Some(race) = &mut self.race {
                    race.lobby.input(race.car, input, tick, seq);
                }
            }
            ClientMessage::Honk => {
                if let Some(race) = &mut self.race {
                    race.lobby.honk(race.car);
                }
            }
            ClientMessage::Abandon => {
                if let Some(race) = &mut self.race {
                    race.lobby.abandon(race.car);
                }
            }
            // Coming in, the queue and signing out are between a player and a server.
            ClientMessage::Hello { .. }
            | ClientMessage::ChallengeResponse { .. }
            | ClientMessage::LeaveQueue
            | ClientMessage::SignOut => {}
        }
    }

    /// Runs the race up to `now`, on any clock counting seconds.
    pub fn live(&mut self, now: f64) {
        self.now = now;
        if now - self.next_tick > LATE {
            self.next_tick = now;
        }
        let Some(mut race) = self.race.take() else {
            self.next_tick = now;
            return;
        };
        while self.next_tick <= now {
            let at = self.next_tick;
            self.next_tick += f64::from(TICK_SECONDS);
            race.lobby.tick();
            for (_, gained) in race.lobby.gains.take().into_iter().flatten() {
                self.xp = self.xp.saturating_add(gained);
            }
            // The state first, so the player hears of a phase before the snapshots that follow it.
            if std::mem::take(&mut race.lobby.changed) {
                let message = ServerMessage::Lobby(race.lobby.state());
                self.told.push(Told { message, at });
            }
            while let Ok(bytes) = race.snapshots.try_recv() {
                match protocol::decode(&bytes) {
                    Ok(message) => self.told.push(Told { message, at }),
                    Err(error) => tracing::error!(%error, "a snapshot cannot be read"),
                }
            }
        }
        self.race = Some(race);
    }

    fn tell(&mut self, message: ServerMessage) {
        self.told.push(Told {
            message,
            at: self.now,
        });
    }

    /// A race on the next circuit, in turn among those of the three pools (as a server's quick
    /// play: the test hall has no difficulty and is left out).
    fn quick_race(&self) -> LobbySettings {
        let pooled: Vec<&String> = self
            .tracks
            .iter()
            .filter(|(_, description)| description.difficulty.is_some())
            .map(|(key, _)| key)
            .collect();
        LobbySettings {
            name: "Quick Play".into(),
            track: pooled[self.next_id as usize % pooled.len()].clone(),
            laps: QUICK_LAPS,
            min_players: 2,
            max_players: QUICK_PLACES,
            bots: 0,
            tuning: Vec::new(),
        }
    }

    fn enter(&mut self, settings: LobbySettings, kind: LobbyKind) {
        if let Err(error) = self.open(settings, kind) {
            self.tell(ServerMessage::JoinFailed(error));
        }
    }

    fn open(&mut self, settings: LobbySettings, kind: LobbyKind) -> Result<(), JoinError> {
        if !settings.is_valid() || self.tuning.tweaked(settings.tweaks()).is_err() {
            return Err(JoinError::InvalidSettings);
        }
        let description = self
            .tracks
            .get(&settings.track)
            .ok_or(JoinError::UnknownTrack)?;
        let track = Track::build(description).map_err(|_| JoinError::InvalidTrack)?;
        let track = Arc::new(LoadedTrack {
            description: description.clone(),
            track: Arc::new(track),
            author: None,
        });
        let id = LobbyId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1);
        let timings = Timings {
            // Nobody else will come: the bots are there, and the race starts.
            quick_solo: Duration::ZERO,
            ..Timings::default()
        };
        let (lobby, (car, snapshots)) = Lobby::open(
            id,
            settings.clone(),
            track,
            self.tuning.clone(),
            timings,
            kind,
            self.player.clone(),
        );
        self.tell(ServerMessage::JoinedLobby {
            lobby: id,
            car,
            settings,
        });
        self.tell(ServerMessage::Lobby(lobby.state()));
        self.race = Some(Race {
            lobby,
            car,
            snapshots,
        });
        self.next_tick = self.now;
        Ok(())
    }

    fn leave(&mut self) {
        if self.race.take().is_some() {
            let xp = self.xp;
            self.player.look = rewards::shown(self.player.look, xp);
            self.tell(ServerMessage::Progress { xp });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use racing_protocol::{LobbyPhase, LobbyState, PlayerStatus};
    use racing_sim::car::CarInput;

    fn solo() -> Solo {
        Solo::begin("Ada", CarLook::default(), 0, 0, 0.0).expect("the game's own data is valid")
    }

    /// The last state told, and how many snapshots with it.
    fn hear(solo: &mut Solo, state: &mut Option<LobbyState>) -> usize {
        let mut snapshots = 0;
        for told in solo.heard() {
            match told.message {
                ServerMessage::Lobby(new) => *state = Some(new),
                ServerMessage::Snapshot(_) => snapshots += 1,
                _ => {}
            }
        }
        snapshots
    }

    #[test]
    fn every_circuit_of_the_server_is_here() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/tracks");
        let mut there: Vec<String> = std::fs::read_dir(dir)
            .expect("the tracks are there")
            .map(|entry| entry.expect("readable").file_name().into_string().unwrap())
            .filter_map(|name| name.strip_suffix(".ron").map(str::to_owned))
            .collect();
        there.sort();
        let mut here: Vec<String> = TRACKS.iter().map(|(key, _)| (*key).to_owned()).collect();
        here.sort();
        assert_eq!(here, there, "the list of TRACKS in server/src/solo.rs");
    }

    #[test]
    fn a_quick_race_starts_at_once_against_bots_and_pays() {
        let mut solo = solo();
        assert!(matches!(
            solo.heard()[0].message,
            ServerMessage::Welcome { ref identity, .. } if identity.name == "Ada"
        ));
        solo.say(ClientMessage::QuickPlay);
        let mut state = None;
        let mut now = 0.0;
        let (mut raced, mut finished) = (false, false);
        // Nobody at the wheel: the bots come in, then the race is called off for the player.
        while !finished && now < 600.0 {
            now += 1.0 / 60.0;
            solo.live(now);
            hear(&mut solo, &mut state);
            let state = state.as_ref().expect("told at once");
            assert_eq!(state.players.len(), 4);
            raced |= matches!(state.phase, LobbyPhase::Racing { .. });
            finished = matches!(state.phase, LobbyPhase::Results { .. });
        }
        assert!(raced && finished);
        assert!(solo.xp() > 0);
        let xp = solo.xp();
        solo.say(ClientMessage::LeaveLobby);
        assert!(solo.heard().iter().any(
            |told| matches!(told.message, ServerMessage::Progress { xp: told } if told == xp)
        ));
    }

    #[test]
    fn a_race_waits_while_the_page_is_hidden() {
        let mut solo = solo();
        solo.say(ClientMessage::CreateLobby(LobbySettings {
            name: "Race".into(),
            track: "marina".into(),
            laps: 1,
            min_players: 1,
            max_players: 8,
            bots: 7,
            tuning: Vec::new(),
        }));
        let mut state = None;
        solo.live(0.1);
        assert!(hear(&mut solo, &mut state) >= 6);
        assert_eq!(state.as_ref().unwrap().players.len(), 8);
        // A minute away: one tick, not three thousand.
        solo.live(60.0);
        assert_eq!(hear(&mut solo, &mut state), 1);
        solo.say(ClientMessage::Input {
            input: CarInput {
                accelerate: true,
                ..CarInput::default()
            },
            tick: 0,
            seq: 1,
        });
        solo.live(60.1);
        assert!(hear(&mut solo, &mut state) >= 5);
        assert_eq!(
            state.unwrap().players[0].status,
            PlayerStatus::Racing,
            "on the grid with the others"
        );
        solo.say(ClientMessage::JoinLobby(LobbyId(9)));
        assert!(matches!(
            solo.heard()[0].message,
            ServerMessage::JoinFailed(JoinError::NoSuchLobby)
        ));
    }
}
