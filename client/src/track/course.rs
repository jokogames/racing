//! What a circuit wears whatever its world, the city at night apart: the polished road, the
//! barriers that hold the cars in, the lanes, the line, the gates and the plates. First the test
//! hall's (`lab.rs`), the twelve worlds' too since v1.0.0-rc.83, each in its own [`Paint`].

use bevy::prelude::*;
use racing_sim::track::{Track, TrackPoint};

use super::{
    MARKING_HEIGHT, SLAB, WALL_HEIGHT, WALL_THICKNESS, beside, for_each_road_segment,
    for_each_segment, girders, markings, on_road, road, road_strips, start_line, straight,
    underside,
};
use crate::geometry::{Frame, Geometry};
use crate::world;

/// A plate's face, and the neon that lines it (since v1.0.0-rc.71).
const PLATE: Color = Color::srgb(0.1, 0.22, 0.42);
const PLATE_NEON: Color = Color::srgb(0.2, 0.85, 1.0);
/// How long a panel of a barrier is, in meters.
const CELL: f32 = 16.0;

/// The colors of a circuit.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    pub road: Color,
    /// The dashes along the road: seen, and no brighter than they have to be.
    pub faint: Color,
    /// The barriers, one panel in four of them, their edges and their feet.
    pub barrier: Color,
    pub stripe: Color,
    pub edge: Color,
    pub dark: Color,
    /// How much the plates the road is laid in differ from one another, 0 for a road that is all of
    /// a piece: decks of steel and paved ways, 20 m by a quarter of the road.
    pub plates: f32,
}

/// Where a circuit goes: the road, what is painted or made, what glows and the light it throws.
pub struct Onto<'a> {
    pub road: &'a mut Geometry,
    pub plain: &'a mut Geometry,
    pub neon: &'a mut Geometry,
    pub glow: &'a mut Geometry,
}

/// The whole circuit.
pub fn course(onto: &mut Onto, track: &Track, paint: &Paint) {
    if paint.plates > 0.0 {
        plated_road(onto.road, track, paint);
    } else {
        road(onto.road, track, paint.road);
    }
    underside(onto.plain, track);
    barriers(onto, track, paint);
    start_line(onto.plain, track);
    markings::edge_lines(onto.plain, track);
    markings::grid_boxes(onto.plain, track);
    markings::pads(onto.neon, onto.glow, track);
    markings::gap_lips(onto.plain, onto.neon, onto.glow, track);
    markings::checkpoints(onto.neon, onto.glow, track);
    girders::girders(onto.plain, onto.neon, track);
    lanes(onto.plain, track, paint.faint);
    plates(onto, track);
}

/// The road laid in plates that follow its bends, each a shade of its own: something to see go by
/// on a wide road, without a joint fine enough to shimmer far ahead.
fn plated_road(geometry: &mut Geometry, track: &Track, paint: &Paint) {
    const LONG: f32 = 20.0;
    const COLUMNS: usize = 4;
    let count = (track.length() / LONG).round();
    let strips = road_strips();
    for_each_road_segment(track, |a, b, distance| {
        let row = (distance / track.length() * count) as usize;
        for index in 0..strips {
            let column = index * COLUMNS / strips;
            let plate = (row * COLUMNS + column) as u32;
            let mut hash = plate.wrapping_mul(0x9E37_79B9);
            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x85EB_CA6B);
            let share = (hash >> 16 & 0xFF) as f32 / 255.0 * 2.0 - 1.0;
            let left = 1.0 - 2.0 * index as f32 / strips as f32;
            let right = left - 2.0 / strips as f32;
            let color = paint.road.to_linear() * (1.0 + paint.plates * share);
            geometry.quad_facing_up(
                [
                    on_road(track, a, left * a.half_width, 0.0),
                    on_road(track, a, right * a.half_width, 0.0),
                    on_road(track, b, right * b.half_width, 0.0),
                    on_road(track, b, left * b.half_width, 0.0),
                ],
                Color::LinearRgba(color.with_alpha(1.0)),
            );
        }
    });
}

/// What holds a car in: a barrier with its edges cut off, orange and white, a line of light along
/// its foot in the color of its zone and the light it throws on the road. It stands where every
/// circuit's wall stands, as high, so what is seen is what is hit.
pub fn barriers(onto: &mut Onto, track: &Track, colors: &Paint) {
    const CUT: f32 = 0.14;
    const FOOT: f32 = 0.2;
    const LIGHT: f32 = 0.34;
    const REACH: f32 = 6.0;
    let (tall, thick) = (WALL_HEIGHT, WALL_THICKNESS);
    let striped = |distance: f32| (distance / CELL) as usize % 4 == 3;
    for side in [1.0f32, -1.0] {
        let mut piece = |from: f32, run: &[TrackPoint]| {
            let (Some(a), Some(b)) = (run.first(), run.last()) else {
                return;
            };
            let paint = if striped(from) {
                colors.stripe
            } else {
                colors.barrier
            };
            let at = |point: &TrackPoint, out: f32, height: f32| {
                let edge = side * point.half_width;
                let base = track.height_beside(point, edge);
                world::position(beside(*point, edge + side * out), base + height)
            };
            let inside = (at(a, thick / 2.0, tall / 2.0) + at(b, thick / 2.0, tall / 2.0)) / 2.0;
            let light = crate::palette::zone_neon(track, from).to_linear();
            for (glows, (out, height), (next_out, next_height), color) in [
                (false, (0.0, 0.0), (0.0, FOOT), colors.dark),
                (
                    true,
                    (0.0, FOOT),
                    (0.0, LIGHT),
                    Color::LinearRgba(light * 2.0),
                ),
                (false, (0.0, LIGHT), (0.0, tall - CUT), paint),
                (false, (0.0, tall - CUT), (CUT, tall), colors.edge),
                (false, (CUT, tall), (thick - CUT, tall), colors.dark),
                (false, (thick - CUT, tall), (thick, tall - CUT), colors.edge),
                (false, (thick, tall - CUT), (thick, -SLAB), colors.dark),
            ] {
                let geometry = if glows {
                    &mut *onto.neon
                } else {
                    &mut *onto.plain
                };
                geometry.quad_facing_away(
                    [
                        at(a, out, height),
                        at(b, out, height),
                        at(b, next_out, next_height),
                        at(a, next_out, next_height),
                    ],
                    inside,
                    color,
                );
            }
            let edge = |point: &TrackPoint, inward: f32| {
                let lateral = side * (point.half_width - inward);
                on_road(track, *point, lateral, 1.5 * MARKING_HEIGHT)
            };
            let (lit, dark) = (Color::LinearRgba(light * 0.3), Color::BLACK);
            onto.glow.quad_shaded(
                [edge(a, 0.0), edge(b, 0.0), edge(b, REACH), edge(a, REACH)],
                Vec3::Y,
                [lit, lit, dark, dark],
            );
        };
        let mut run: Vec<TrackPoint> = Vec::new();
        let mut from = 0.0;
        for_each_segment(track, |a, b, distance| {
            let middle = distance + track.spacing() / 2.0;
            let missing = track.breached(middle, side) || track.in_gap(middle);
            let goes_on = run.last().is_some_and(|last| last.position == a.position)
                && striped(from) == striped(distance)
                && distance - from < CELL
                && straight(&run, &b);
            if missing || !goes_on {
                piece(from, &run);
                run.clear();
            }
            if missing {
                return;
            }
            if run.is_empty() {
                run.push(a);
                from = distance;
            }
            run.push(b);
        });
        piece(from, &run);
    }
}

/// Lanes painted along the road, dashes 12 m long that follow its bends: they run toward where the
/// road goes, so the speed is read in them and nothing crosses them.
fn lanes(plain: &mut Geometry, track: &Track, color: Color) {
    const LANES: usize = 6;
    const EVERY: f32 = 36.0;
    const DASH: f32 = 12.0;
    const PIECES: usize = 3;
    let dashes = (track.length() / EVERY) as usize;
    for dash in 0..dashes {
        let from = track.length() * dash as f32 / dashes as f32;
        if track.in_gap(from) || track.in_gap(from + DASH) {
            continue;
        }
        for lane in 1..LANES {
            for piece in 0..PIECES {
                let at = |piece: usize| track.point_at(from + DASH * piece as f32 / PIECES as f32);
                let (a, b) = (at(piece), at(piece + 1));
                let line = |point: &TrackPoint, out: f32| {
                    let share = 2.0 * lane as f32 / LANES as f32 - 1.0;
                    on_road(
                        track,
                        *point,
                        share * point.half_width + out,
                        MARKING_HEIGHT,
                    )
                };
                plain.quad_facing_up(
                    [
                        line(&a, 0.12),
                        line(&a, -0.12),
                        line(&b, -0.12),
                        line(&b, 0.12),
                    ],
                    color,
                );
            }
        }
    }
}

/// The plates an air dodge lands a car on: tall blue panels standing on their wall, lined in
/// neon along their top and their ends, with a stripe of it every few meters so their speed past
/// the car is seen.
fn plates(onto: &mut Onto, track: &Track) {
    const STEP: f32 = 4.0;
    const THICK: f32 = 0.5;
    for plate in track.plates() {
        let side = if plate.side == racing_sim::track::scenery::Side::Left {
            1.0
        } else {
            -1.0
        };
        let pieces = (plate.length / STEP).ceil().max(1.0) as usize;
        for piece in 0..pieces {
            let distance = (plate.at + piece as f32 * STEP).rem_euclid(track.length());
            let point = track.point_at(distance);
            let base = track.height_beside(&point, side * point.half_width);
            // x along the road, z to its left, from the foot of the wall.
            let frame = Frame::new(
                world::position(point.position, base),
                world::direction(point.direction),
                world::direction(point.direction.perp()),
            );
            // A little toward the road, so its face never fights with the barrier's.
            let inner = side * (point.half_width - 0.04);
            let (near, far) = (inner, inner + side * THICK);
            let (z0, z1) = (near.min(far), near.max(far));
            let along = STEP.min(plate.length - piece as f32 * STEP) + 0.05;
            onto.plain.block(
                &frame,
                Vec3::new(0.0, 0.0, z0),
                Vec3::new(along, plate.height, z1),
                PLATE,
            );
            onto.neon.block(
                &frame,
                Vec3::new(0.0, plate.height - 0.35, z0 - 0.05),
                Vec3::new(along, plate.height, z1 + 0.05),
                PLATE_NEON,
            );
            // And along its foot, on the face the road sees.
            onto.neon.block(
                &frame,
                Vec3::new(0.0, 0.2, inner.min(inner - side * 0.02)),
                Vec3::new(along, 0.36, inner.max(inner - side * 0.02)),
                PLATE_NEON,
            );
            if piece % 3 == 0 {
                onto.neon.block(
                    &frame,
                    Vec3::new(0.0, WALL_HEIGHT, z0 - 0.06),
                    Vec3::new(0.25, plate.height, z1 + 0.06),
                    PLATE_NEON,
                );
            }
        }
    }
}

/// What tells the way at speed, in the twelve worlds only: a band of paint along each edge of the
/// road, and arrows on the outside of the bends, in the color of their zone.
pub fn signs(plain: &mut Geometry, track: &Track, paint: &Paint) {
    /// The band: how far from the wall, how wide, and how long one of its blocks is.
    const FROM_WALL: f32 = 2.2;
    const WIDE: f32 = 1.5;
    const BLOCK: f32 = 14.0;
    /// The arrows: how far apart, how far each of their arms reaches back and aside, how thick
    /// they are, and how hard the road has to turn for them, in radians a meter.
    const EVERY: f32 = 30.0;
    const BACK: f32 = 3.6;
    const ASIDE: f32 = 4.2;
    const THICK: f32 = 1.3;
    const TURNING: f32 = 1.0 / 900.0;
    const PIECES: usize = 4;
    let (color, dark) = (
        paint.stripe.mix(&paint.road, 0.35),
        paint.road.mix(&paint.dark, 0.6),
    );
    for side in [1.0f32, -1.0] {
        for_each_segment(track, |a, b, distance| {
            if track.in_gap(distance) || track.in_gap(distance + track.spacing()) {
                return;
            }
            let color = if (distance / BLOCK) as usize % 2 == 0 {
                color
            } else {
                dark
            };
            let edge = |point: &TrackPoint, inward: f32| {
                let lateral = side * (point.half_width - inward);
                on_road(track, *point, lateral, 0.8 * MARKING_HEIGHT)
            };
            plain.quad_facing_up(
                [
                    edge(&a, FROM_WALL),
                    edge(&a, FROM_WALL + WIDE),
                    edge(&b, FROM_WALL + WIDE),
                    edge(&b, FROM_WALL),
                ],
                color,
            );
        });
    }
    let arrows = (track.length() / EVERY) as usize;
    for arrow in 0..arrows {
        let tip = arrow as f32 * EVERY;
        if [-BACK - 4.0, 0.0, 6.0]
            .iter()
            .any(|off| track.in_gap((tip + off).rem_euclid(track.length())))
        {
            continue;
        }
        let (before, after) = (track.point_at(tip - 15.0), track.point_at(tip + 15.0));
        let turn = before.direction.angle_to(after.direction) / 30.0;
        if turn.abs() < TURNING {
            continue;
        }
        let color = crate::palette::zone_neon(track, tip).mix(&paint.road, 0.45);
        for arm in [1.0f32, -1.0] {
            for piece in 0..PIECES {
                let at = |share: f32, along: f32| {
                    let point = track.point_at(tip - BACK * share + along);
                    let middle = -turn.signum() * point.half_width * 0.62;
                    let lateral = middle + arm * ASIDE * share;
                    on_road(track, point, lateral, MARKING_HEIGHT)
                };
                let (near, far) = (
                    piece as f32 / PIECES as f32,
                    (piece + 1) as f32 / PIECES as f32,
                );
                plain.quad_facing_up(
                    [
                        at(near, 0.0),
                        at(near, -THICK),
                        at(far, -THICK),
                        at(far, 0.0),
                    ],
                    color,
                );
            }
        }
    }

    // And down the middle, three chevrons now and then: the way, and how fast it goes by.
    const APART: f32 = 150.0;
    let pairs = (track.length() / APART) as usize;
    for pair in 0..pairs {
        let middle = (pair as f32 + 0.5) * track.length() / pairs as f32;
        if (-3..4).any(|off| track.in_gap(middle + off as f32 * 10.0)) {
            continue;
        }
        for (offset, share) in [(0.0, 0.4), (5.0, 0.6), (10.0, 0.8)] {
            let tip = middle - offset;
            let color = crate::palette::zone_neon(track, tip).mix(&paint.road, share);
            for arm in [1.0f32, -1.0] {
                for piece in 0..PIECES {
                    let at = |share: f32, along: f32| {
                        let point = track.point_at(tip - 2.6 * share + along);
                        on_road(track, point, arm * 3.2 * share, MARKING_HEIGHT)
                    };
                    let near = piece as f32 / PIECES as f32;
                    let far = (piece + 1) as f32 / PIECES as f32;
                    plain.quad_facing_up(
                        [at(near, 0.0), at(near, -1.3), at(far, -1.3), at(far, 0.0)],
                        color,
                    );
                }
            }
        }
    }
}
