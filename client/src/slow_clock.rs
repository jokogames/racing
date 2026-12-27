//! The clock the network's messages are timed by, which a film can slow down (since
//! v1.0.0-rc.83).
//!
//! Drawing, reading back and writing sixty images a second is more than a machine does while it
//! also runs a race. So a film is taken slowly: the server runs `RACING_SLOW` times slower
//! (`lobby::SLOW`), this clock too, and every frame the client draws is a sixtieth of a second
//! after the one before, however long it took to make. Played back, the film runs at the game's
//! pace with every image different. Everywhere else this is the ordinary clock.

use std::sync::OnceLock;

use bevy::platform::time::Instant;

static SLOWED: OnceLock<(Instant, f64)> = OnceLock::new();

/// Makes the clock run `times` slower, from now.
#[cfg(not(target_arch = "wasm32"))]
pub fn slow_down(times: f64) {
    let _ = SLOWED.set((Instant::now(), times.max(1.0)));
}

/// What time it is, for anything measured against the game's own time.
pub fn now() -> Instant {
    let now = Instant::now();
    match SLOWED.get() {
        Some((from, times)) => *from + now.saturating_duration_since(*from).div_f64(*times),
        None => now,
    }
}

/// How long to wait until it is `instant`.
#[cfg(not(target_arch = "wasm32"))]
pub fn until(instant: Instant) -> std::time::Duration {
    let times = SLOWED.get().map_or(1.0, |(_, times)| *times);
    instant.saturating_duration_since(now()).mul_f64(times)
}
