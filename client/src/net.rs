//! Server connection. It hands what the server says to Bevy as [`NetEvent`] messages, and sends
//! what Bevy asks through [`Network::send`].
//!
//! The player connects from the first screen, as a guest or to their account, and can disconnect
//! to come in another way: the [`Network`] resource starts and ends sessions on demand. What a
//! session is depends on the build: a connection (`online.rs`), or, with the feature `solo`, the
//! races themselves held by the game, for the page itch.io shows (`solo.rs`, docs/web.md).

pub mod identity;
#[cfg(not(feature = "solo"))]
mod online;
#[cfg(feature = "solo")]
mod solo;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use racing_protocol::ranked::{LeaderboardEntry, QueueStatus, RankedProfile};
use racing_protocol::{
    CarId, CarLook, ClientMessage, Identity, JoinError, LobbyId, LobbySettings, LobbyState,
    LobbySummary, Login, OnlinePlayer, PublishError, RejectReason, ServerMessage, Snapshot,
    TrackInfo,
};

use self::identity::IdentityStore;
#[cfg(not(feature = "solo"))]
use self::online::{Session, prepare};
#[cfg(feature = "solo")]
pub use self::solo::Kept;
#[cfg(feature = "solo")]
use self::solo::{Session, prepare};
use crate::preferences::StoredPreferences;
use crate::settings::server_to_use;

pub struct NetPlugin {
    /// The server asked for on the command line or in the page address, as a WebSocket URL
    /// (`ws://` locally, `wss://` in production). Without one, the host the player set in the
    /// settings, or the default (see [`crate::settings::server_to_use`]).
    pub server: Option<String>,
    pub identity: IdentityStore,
}

/// What the server said, in the order it said it.
#[derive(Message, Debug)]
pub enum NetEvent {
    Welcome {
        tracks: Vec<TrackInfo>,
        /// Who the server took the player for.
        identity: Identity,
    },
    Lobbies(Vec<LobbySummary>),
    /// Everyone connected to the server, sent while browsing lobbies.
    Players(Vec<OnlinePlayer>),
    JoinedLobby {
        lobby: LobbyId,
        car: CarId,
        settings: LobbySettings,
    },
    JoinFailed(JoinError),
    Lobby(LobbyState),
    /// The lobby closed around the player, as a ranked match does after its results.
    LobbyEnded,
    /// Where the player stands on the ladder.
    Profile(RankedProfile),
    /// The player's experience, which makes their level and what they have unlocked.
    Progress(u32),
    /// The best players.
    Leaderboard(Vec<LeaderboardEntry>),
    /// Where the ranked queue stands while the player is in it, `None` once they are out.
    Queue(Option<QueueStatus>),
    Snapshot {
        snapshot: Snapshot,
        /// When the session received it, so frame timing does not add jitter.
        received: Instant,
    },
    /// The answer to a ping, and when it came in, for the same reason.
    Pong {
        number: u32,
        received: Instant,
    },
    Rejected(RejectReason),
    /// Every track again, one having been published (since v1.0.0-rc2).
    Tracks(Vec<TrackInfo>),
    /// What became of a circuit sent to be published from the editor.
    Published(Result<String, PublishError>),
    /// Whether feedback sent from the beta panel was kept (since v0.1.5).
    FeedbackReceived(bool),
    /// Always the last event of a session.
    Disconnected(String),
}

/// Where the player stands with the server.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub enum Connection {
    /// Not connected, and nothing went wrong.
    #[default]
    Offline,
    /// Under this name: a guest's, or the account's being signed in to.
    Connecting {
        nickname: String,
    },
    /// Authenticated, under this name, as a guest or not.
    Online {
        nickname: String,
        guest: bool,
    },
    Rejected(RejectReason),
    Disconnected {
        reason: String,
        /// Whether the server had welcomed the player, or could not be reached at all.
        was_online: bool,
    },
}

/// The connection to the server, if any.
#[derive(Resource)]
pub struct Network {
    server: String,
    identity: IdentityStore,
    session: Option<Session>,
    /// How to come back the way the server last welcomed the player: the same guest, or the
    /// account this device is now signed in to, without its password.
    resume: Option<(String, Login)>,
    /// How the player's car looks, said in every `Hello` and whenever it changes.
    look: CarLook,
}

impl Network {
    pub fn server(&self) -> &str {
        &self.server
    }

    /// Plays on another server from now on. A player connected to the one before is not any
    /// more: `true` if the server changed.
    pub fn set_server(&mut self, server: String, connection: &mut Connection) -> bool {
        if self.server == server {
            return false;
        }
        self.disconnect(connection);
        self.server = server;
        true
    }

    /// Connects the way the server last welcomed the player, if it has. `false` if it never has.
    pub fn resume(&mut self, connection: &mut Connection) -> bool {
        let Some((nickname, login)) = self.resume.clone() else {
            return false;
        };
        self.connect(nickname, login, connection);
        true
    }

    /// Signs this device out of the account it is connected to, and ends the session: the server
    /// forgets the device. Nothing comes back the way it came in.
    pub fn sign_out(&mut self, connection: &mut Connection) {
        self.send(ClientMessage::SignOut);
        self.disconnect(connection);
        self.forget();
    }

    /// The player's car looks like this from now on: the server is told at once if connected,
    /// and in every connection's `Hello`.
    pub fn set_look(&mut self, look: CarLook) {
        if self.look != look {
            self.look = look;
            self.send(ClientMessage::SetLook(look));
        }
    }

    /// Forgets how the player last came in.
    pub fn forget(&mut self) {
        self.resume = None;
    }

    /// Makes this device a new one: a new key, which no account knows and no guest has played
    /// under. What signing out does when the server cannot be told.
    pub fn new_device(&mut self) {
        if let Err(error) = self.identity.replace() {
            warn!(%error, "the device key could not be replaced");
        }
    }

    /// Connects with `login`, showing `nickname` meanwhile, ending any previous session.
    pub fn connect(&mut self, nickname: String, login: Login, connection: &mut Connection) {
        self.disconnect(connection);
        self.session = Some(Session::start(
            &self.server,
            &nickname,
            login,
            self.look,
            &self.identity,
        ));
        *connection = Connection::Connecting { nickname };
    }

    /// Closes the connection cleanly, if there is one. What the session still says is dropped.
    pub fn disconnect(&mut self, connection: &mut Connection) {
        if let Some(session) = self.session.take() {
            session.end();
        }
        *connection = Connection::Offline;
    }

    pub fn send(&self, message: ClientMessage) {
        // Without a session, there is nobody to tell.
        if let Some(session) = &self.session {
            session.send(message);
        }
    }
}

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        // The preferences are loaded by the time this is built: their plugin is added first.
        let preferences = app.world().get_resource::<StoredPreferences>();
        let chosen = preferences.and_then(|preferences| preferences.get().host.clone());
        let look = preferences.map_or(CarLook::default(), |preferences| {
            preferences.get().car_look()
        });
        let server = server_to_use(self.server.clone(), chosen.as_deref());

        prepare(app);

        app.add_message::<NetEvent>()
            .init_resource::<Connection>()
            .insert_resource(Network {
                server,
                identity: self.identity.clone(),
                session: None,
                resume: None,
                look,
            })
            .add_systems(First, forward_net_events);
    }
}

/// What the server said, as the game hears it; `None` for what a session keeps to itself.
fn event_of(message: ServerMessage, received: Instant) -> Option<NetEvent> {
    Some(match message {
        ServerMessage::Challenge { .. } => return None,
        ServerMessage::Welcome { tracks, identity } => NetEvent::Welcome { tracks, identity },
        ServerMessage::Lobbies(lobbies) => NetEvent::Lobbies(lobbies),
        ServerMessage::Players(players) => NetEvent::Players(players),
        ServerMessage::JoinedLobby {
            lobby,
            car,
            settings,
        } => NetEvent::JoinedLobby {
            lobby,
            car,
            settings,
        },
        ServerMessage::JoinFailed(error) => NetEvent::JoinFailed(error),
        ServerMessage::Lobby(state) => NetEvent::Lobby(state),
        ServerMessage::LobbyEnded => NetEvent::LobbyEnded,
        ServerMessage::Profile(profile) => NetEvent::Profile(profile),
        ServerMessage::Progress { xp } => NetEvent::Progress(xp),
        ServerMessage::Leaderboard(board) => NetEvent::Leaderboard(board),
        ServerMessage::Queue(status) => NetEvent::Queue(status),
        ServerMessage::Snapshot(snapshot) => NetEvent::Snapshot { snapshot, received },
        ServerMessage::Pong(number) => NetEvent::Pong { number, received },
        ServerMessage::Tracks(tracks) => NetEvent::Tracks(tracks),
        ServerMessage::Published(result) => NetEvent::Published(result),
        ServerMessage::FeedbackReceived(kept) => NetEvent::FeedbackReceived(kept),
        ServerMessage::Rejected(reason) => NetEvent::Rejected(reason),
    })
}

/// Hands the session's events to Bevy, and keeps [`Connection`] up to date.
fn forward_net_events(
    mut network: ResMut<Network>,
    mut connection: ResMut<Connection>,
    mut messages: MessageWriter<NetEvent>,
) {
    let Some(session) = &network.session else {
        return;
    };
    let events = session.events();

    for event in events {
        log_event(&event);
        match &event {
            NetEvent::Welcome { identity, .. } => {
                if matches!(*connection, Connection::Connecting { .. }) {
                    *connection = Connection::Online {
                        nickname: identity.name.clone(),
                        guest: identity.guest,
                    };
                }
                let login = if identity.guest {
                    Login::Guest {
                        name: identity.name.clone(),
                    }
                } else {
                    Login::Device
                };
                network.resume = Some((identity.name.clone(), login));
            }
            NetEvent::Rejected(reason) => *connection = Connection::Rejected(reason.clone()),
            NetEvent::Disconnected(reason) => {
                if !matches!(*connection, Connection::Rejected(_)) {
                    *connection = Connection::Disconnected {
                        reason: reason.clone(),
                        was_online: matches!(*connection, Connection::Online { .. }),
                    };
                }
                network.session = None;
            }
            _ => {}
        }
        messages.write(event);
    }
}

fn log_event(event: &NetEvent) {
    match event {
        NetEvent::Welcome { tracks, identity } => info!(
            tracks = tracks.len(),
            name = %identity.name,
            guest = identity.guest,
            "connected"
        ),
        NetEvent::JoinedLobby {
            lobby,
            car,
            settings,
        } => info!(%lobby, %car, name = %settings.name, "entered a lobby"),
        NetEvent::JoinFailed(error) => warn!(?error, "could not enter the lobby"),
        NetEvent::Rejected(reason) => warn!(?reason, "rejected by server"),
        NetEvent::Tracks(tracks) => info!(tracks = tracks.len(), "tracks listed again"),
        NetEvent::Published(result) => info!(?result, "circuit published"),
        NetEvent::FeedbackReceived(kept) => info!(kept, "feedback answered"),
        NetEvent::Disconnected(reason) => warn!(%reason, "disconnected from server"),
        NetEvent::Lobbies(_)
        | NetEvent::Players(_)
        | NetEvent::Lobby(_)
        | NetEvent::LobbyEnded
        | NetEvent::Profile(_)
        | NetEvent::Progress(_)
        | NetEvent::Leaderboard(_)
        | NetEvent::Queue(_)
        | NetEvent::Snapshot { .. }
        | NetEvent::Pong { .. } => {}
    }
}
