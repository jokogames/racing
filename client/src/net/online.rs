//! A session with a server. It runs outside Bevy's systems: on a thread of its own with a tokio
//! runtime on native, on the page's event loop on the web, where there are no threads.

use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};

use anyhow::Result;
#[cfg(not(target_arch = "wasm32"))]
use bevy::platform::time::Instant;
use bevy::prelude::*;
use futures_util::{SinkExt, StreamExt};
use racing_protocol::{
    self as protocol, CarLook, ClientMessage, Login, PROTOCOL_VERSION, ServerMessage, auth,
};
use tokio::sync::{mpsc as async_mpsc, oneshot};
use tokio_tungstenite_wasm::{Message, WebSocketStream};

#[cfg(not(target_arch = "wasm32"))]
use super::Network;
use super::identity::IdentityStore;
use super::{NetEvent, event_of};

/// What connections need of the app, once.
pub(super) fn prepare(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    let _ = app;
    #[cfg(not(target_arch = "wasm32"))]
    {
        // rustls is told who does its arithmetic once, before the first `wss://` connection. A
        // browser does its own TLS.
        let _ = rustls::crypto::ring::default_provider().install_default();
        app.add_systems(Last, close_on_exit.after(bevy::window::ExitSystems));
    }
}

/// Bevy's ends of the channels to a running session.
pub(super) struct Session {
    outbox: async_mpsc::UnboundedSender<ClientMessage>,
    events: Mutex<Receiver<NetEvent>>,
    /// Tells the session to close the connection. Dropping it does too.
    shutdown: Mutex<Option<oneshot::Sender<()>>>,
}

impl Session {
    /// Connects with `login`.
    pub(super) fn start(
        server: &str,
        _nickname: &str,
        login: Login,
        look: CarLook,
        identity: &IdentityStore,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        let (outbox, outgoing) = async_mpsc::unbounded_channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let server = server.to_owned();
        let identity = identity.clone();
        spawn_session(move || async move {
            let channels = Channels {
                events: &sender,
                outgoing,
                shutdown,
            };
            let reason = run_session(&server, login, look, &identity, channels)
                .await
                .unwrap_or_else(|error| format!("{error:#}"));
            let _ = sender.send(NetEvent::Disconnected(reason));
        });
        Self {
            outbox,
            events: Mutex::new(receiver),
            shutdown: Mutex::new(Some(shutdown_sender)),
        }
    }

    pub(super) fn send(&self, message: ClientMessage) {
        // Fails only once the connection is over.
        let _ = self.outbox.send(message);
    }

    /// What has been heard since the last time.
    pub(super) fn events(&self) -> Vec<NetEvent> {
        self.events
            .lock()
            .expect("network event channel poisoned")
            .try_iter()
            .collect()
    }

    pub(super) fn end(self) {
        self.request_shutdown();
    }

    /// `true` if the session was still running to hear it.
    fn request_shutdown(&self) -> bool {
        let sender = self
            .shutdown
            .lock()
            .expect("shutdown sender poisoned")
            .take();
        sender.is_some_and(|sender| sender.send(()).is_ok())
    }
}

/// Native: a thread of its own, running a single-threaded tokio runtime.
#[cfg(not(target_arch = "wasm32"))]
fn spawn_session<F: Future<Output = ()>>(session: impl FnOnce() -> F + Send + 'static) {
    std::thread::Builder::new()
        .name("net".into())
        .spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("failed to build tokio runtime")
                .block_on(session());
        })
        .expect("failed to spawn network thread");
}

/// Web: no threads, so the session runs on the page's event loop, between frames.
#[cfg(target_arch = "wasm32")]
fn spawn_session<F: Future<Output = ()> + 'static>(session: impl FnOnce() -> F) {
    wasm_bindgen_futures::spawn_local(session());
}

/// The session's ends of the channels to Bevy.
struct Channels<'a> {
    events: &'a Sender<NetEvent>,
    outgoing: async_mpsc::UnboundedReceiver<ClientMessage>,
    shutdown: oneshot::Receiver<()>,
}

/// Connects, authenticates, then relays until the server leaves or `shutdown` fires. Returns the
/// disconnection reason.
async fn run_session(
    server: &str,
    login: Login,
    look: CarLook,
    identity: &IdentityStore,
    channels: Channels<'_>,
) -> Result<String> {
    let Channels {
        events,
        mut outgoing,
        mut shutdown,
    } = channels;
    let key = identity.load_or_create()?;
    let mut socket = tokio::select! {
        socket = tokio_tungstenite_wasm::connect(server) => socket?,
        _ = &mut shutdown => return Ok("client quit".into()),
    };

    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        public_key: key.verifying_key().to_bytes(),
        login,
        look,
    };
    send(&mut socket, &hello).await?;

    loop {
        tokio::select! {
            message = receive(&mut socket) => {
                let Some(message) = message? else {
                    return Ok("connection closed by server".into());
                };
                match message {
                    ServerMessage::Challenge { nonce } => {
                        let signature = auth::sign_challenge(&key, &nonce);
                        send(&mut socket, &ClientMessage::ChallengeResponse { signature }).await?;
                    }
                    ServerMessage::Rejected(reason) => {
                        let _ = events.send(NetEvent::Rejected(reason));
                        return Ok("rejected by server".into());
                    }
                    message => {
                        if let Some(event) = event_of(message, crate::slow_clock::now()) {
                            let _ = events.send(event);
                        }
                    }
                }
            }
            Some(message) = outgoing.recv() => send(&mut socket, &message).await?,
            // Also fires if the sender is dropped, which is just as much a reason to stop.
            _ = &mut shutdown => {
                // What was asked for before is said first: signing out, for one.
                while let Ok(message) = outgoing.try_recv() {
                    send(&mut socket, &message).await?;
                }
                socket.close().await?;
                return Ok("client quit".into());
            }
        }
    }
}

async fn send(socket: &mut WebSocketStream, message: &ClientMessage) -> Result<()> {
    socket
        .send(Message::Binary(protocol::encode(message).into()))
        .await?;
    Ok(())
}

/// Next message from the server, or `None` if it closed the connection.
async fn receive(socket: &mut WebSocketStream) -> Result<Option<ServerMessage>> {
    while let Some(message) = socket.next().await {
        match message? {
            Message::Binary(bytes) => return Ok(Some(protocol::decode(&bytes)?)),
            Message::Close(_) => break,
            // The protocol doesn't use text frames.
            Message::Text(_) => {}
        }
    }
    Ok(None)
}

/// Closes the connection before the app exits, so the server sees the player leave instead of a
/// dropped connection. Blocks the last frame for at most one second.
///
/// Native only: on the web, the session runs on the page's event loop, which cannot make progress
/// while a frame blocks, and closing the page closes the connection anyway.
#[cfg(not(target_arch = "wasm32"))]
fn close_on_exit(mut exits: MessageReader<AppExit>, network: Res<Network>) {
    const CLOSE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(1);

    if exits.read().next().is_none() {
        return;
    }
    let Some(session) = &network.session else {
        return;
    };
    if !session.request_shutdown() {
        return;
    }

    let receiver = session
        .events
        .lock()
        .expect("network event channel poisoned");
    let deadline = Instant::now() + CLOSE_TIMEOUT;
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        let Ok(event) = receiver.recv_timeout(remaining) else {
            break;
        };
        super::log_event(&event);
        if matches!(event, NetEvent::Disconnected(_)) {
            break;
        }
    }
}
