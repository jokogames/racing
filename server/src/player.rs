//! Who plays, whatever they play through.

use std::fmt;

use racing_protocol::CarLook;
use racing_protocol::auth::PublicKey;

/// Persistent player identity: a guest's public key, or the number an account was given when it was
/// created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub PublicKey);

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The first 8 bytes are enough to tell players apart in logs.
        self.0[..8]
            .iter()
            .try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: PlayerId,
    pub nickname: String,
    /// Without an account: no ranked.
    pub guest: bool,
    /// The public key of the device playing, which an account's sign-out forgets.
    pub device: PublicKey,
    /// How their car looks, as last chosen.
    pub look: CarLook,
    /// A car the server drives, with no connection behind it (since v0.1.71).
    pub bot: bool,
    /// Came in only to watch (since v0.1.71): spectates every race, never gets a car.
    pub watching: bool,
}
