//! The races: their rules, their circuits, and the two ways they are run. On a network
//! ([`online`], the server's program), and in the game itself for a player alone ([`solo`],
//! which needs nothing of the feature `online` and builds for a browser).

// What only the network uses stays compiled without it, rather than marked item by item.
#![cfg_attr(not(feature = "online"), allow(dead_code))]

#[cfg(feature = "online")]
mod accounts;
mod content;
#[cfg(feature = "online")]
mod directory;
#[cfg(feature = "online")]
mod feedback;
mod lobby;
#[cfg(feature = "online")]
mod matchmaking;
#[cfg(feature = "online")]
pub mod online;
mod player;
#[cfg(feature = "online")]
mod progress;
mod ranking;
#[cfg(feature = "online")]
mod session;
pub mod solo;
#[cfg(all(test, feature = "online"))]
mod tests;
