//! How often the game is drawn, natively: at most so many frames a second, and fewer while another
//! window has the focus (60 and 30 unless the player chose otherwise in the settings, the user's
//! word of 2026-12-30: "60 fps target par défaut, background 30, vsync : on"). Only the drawing
//! waits: the connection has a thread of its own, and the prediction runs every tick up to the
//! server's clock however far apart the frames are.
//!
//! Not in a browser, which paces its page by itself, nor in a capture or a film, whose window never
//! has the focus.

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[cfg(not(target_arch = "wasm32"))]
use crate::preferences::StoredPreferences;

/// The frame rates offered with the focus, 0 for no limit. None under 60: AUTO would take 30 for a
/// machine too slow (`quality.rs`).
pub const RATES: [u16; 8] = [60, 75, 90, 120, 144, 165, 240, 0];
/// The ones offered in the background, 0 for the same as with the focus.
pub const BACKGROUND_RATES: [u16; 4] = [30, 10, 60, 0];

/// The rate after `rate` in `rates`, round again after the last.
pub fn next_rate(rates: &[u16], rate: u16) -> u16 {
    let index = rates.iter().position(|r| *r == rate);
    rates[index.map_or(0, |index| (index + 1) % rates.len())]
}

/// There while the pace is kept, so that the frame rate of a window in the background is not taken
/// for the machine's.
#[derive(Resource)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub struct Paced;

/// Whether the frames are held back because another window has the focus.
pub fn in_background(
    paced: Option<Res<Paced>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) -> bool {
    paced.is_some() && windows.single().is_ok_and(|window| !window.focused)
}

#[cfg(not(target_arch = "wasm32"))]
pub struct PacePlugin;

#[cfg(not(target_arch = "wasm32"))]
impl Plugin for PacePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Paced).add_systems(Last, pace);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn pace(
    preferences: Res<StoredPreferences>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut next: Local<Option<Instant>>,
) {
    let video = preferences.get().video;
    let focused = windows.single().is_ok_and(|window| window.focused);
    match frame(most(video.max_fps, video.background_fps, focused)) {
        Some(frame) => std::thread::sleep(wait(&mut next, Instant::now(), frame)),
        None => *next = None,
    }
}

/// Frames a second at most, 0 for no limit.
#[cfg(not(target_arch = "wasm32"))]
fn most(rate: u16, background: u16, focused: bool) -> u16 {
    match (focused, rate, background) {
        (true, ..) | (false, _, 0) => rate,
        (false, 0, _) => background,
        (false, ..) => rate.min(background),
    }
}

/// A frame's length, a hair under: at the screen's own rate, vertical sync alone sets the pace, and
/// the two never drift apart into a frame shown twice.
#[cfg(not(target_arch = "wasm32"))]
fn frame(most: u16) -> Option<Duration> {
    (most > 0).then(|| Duration::from_nanos(995_000_000 / u64::from(most)))
}

/// How long to wait before the next frame. Late, it does not run after what was missed.
#[cfg(not(target_arch = "wasm32"))]
fn wait(next: &mut Option<Instant>, now: Instant, frame: Duration) -> Duration {
    let due = next.unwrap_or(now).max(now);
    *next = Some(due + frame);
    due - now
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::quality::Video;

    #[test]
    fn sixty_then_thirty_with_vertical_sync() {
        // Settings kept from before the frame rates were one, too.
        let before: Video = ron::from_str("(antialiasing: Auto)").unwrap();
        for video in [Video::default(), before] {
            assert!(video.vsync);
            assert_eq!(most(video.max_fps, video.background_fps, true), 60);
            assert_eq!(most(video.max_fps, video.background_fps, false), 30);
        }
    }

    #[test]
    fn the_background_is_never_faster() {
        assert_eq!(most(0, 0, false), 0);
        assert_eq!(most(0, 30, false), 30);
        assert_eq!(most(144, 0, false), 144);
        assert_eq!(most(60, 60, false), 60);
        assert_eq!(frame(0), None);
    }

    #[test]
    fn every_rate_comes_round() {
        for rates in [&RATES[..], &BACKGROUND_RATES[..]] {
            let mut rate = rates[0];
            for expected in rates.iter().skip(1).chain(&rates[..1]) {
                rate = next_rate(rates, rate);
                assert_eq!(rate, *expected);
            }
            assert_eq!(next_rate(rates, 1), rates[0]);
        }
    }

    #[test]
    fn a_late_frame_is_not_run_after() {
        let (start, frame) = (Instant::now(), frame(60).unwrap());
        let mut next = None;
        assert_eq!(wait(&mut next, start, frame), Duration::ZERO);
        assert_eq!(wait(&mut next, start, frame), frame);
        let late = start + frame * 10;
        assert_eq!(wait(&mut next, late, frame), Duration::ZERO);
        assert_eq!(wait(&mut next, late, frame), frame);
    }
}
