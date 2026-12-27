//! The worlds with nothing under the road but air, or ice: the frozen sea under the northern
//! lights, the islands over the clouds, the station around its planet.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Surfaces;
use super::kit::*;
use super::land::banners;
use crate::dice::Dice;
use crate::geometry::Frame;
use crate::palette::zone_neon;
use crate::track::course::Paint;
use crate::track::lab::RoadKind;

/// A station in orbit: rings around the road, a wheel turning in the middle of it all, wings of
/// solar panels, ships at their docks.
pub fn orbit(site: &mut Site) -> Surfaces {
    site.road(&Paint {
        road: Color::srgb(0.2, 0.225, 0.29),
        faint: Color::srgb(0.42, 0.5, 0.6),
        barrier: PALE,
        stripe: ORANGE,
        edge: STEEL,
        dark: DARK,
        plates: 0.24,
    });
    keel(site);
    rings(site);
    wheel(site);
    let mut dice = Dice::new(0x0B17);
    for place in site.places(0x501A, 250.0, 90.0, 420.0) {
        site.stand_away(place.gap);
        let turn = dice.range(0.0, TAU);
        let height = place.road + dice.range(-70.0, 60.0);
        let at = Vec3::new(place.at.x, height, place.at.y);
        match dice.below(6) {
            0..=2 => solar_wing(site, at, turn, &mut dice),
            3 => module(site, at, turn, &mut dice),
            4 => dish(site, at, turn, dice.range(16.0, 30.0)),
            _ => ship(site, at, turn, dice.range(0.8, 1.6), &mut dice),
        }
    }
    site.stand_away(0.0);
    // Rocks drifting far off, and a few not so far.
    for place in site.places(0xA57E, 260.0, 260.0, 1200.0) {
        site.stand_away(place.gap);
        if dice.below(3) > 0 {
            continue;
        }
        let size = dice.range(8.0, 34.0) * (0.6 + place.gap / 900.0);
        let at = Vec3::new(
            place.at.x,
            place.road + dice.range(-260.0, 240.0),
            place.at.y,
        );
        let stretch = Vec3::new(
            dice.range(0.7, 1.3),
            dice.range(0.6, 1.0),
            dice.range(0.7, 1.3),
        );
        let tone = blend(SLATE, Color::srgb(0.34, 0.3, 0.3), dice.range(0.0, 1.0));
        boulder(&mut site.parts.wild, at, stretch * size, &mut dice, tone);
    }
    site.stand_away(0.0);
    Surfaces {
        road: RoadKind::Smooth,
        road_finish: Vec3::new(0.24, 1.0, 0.1),
        windows: 0.5,
        grain: 1.2,
        ..default()
    }
}

/// The station's frame under the road: two lattices along its edges, tied across.
fn keel(site: &mut Site) {
    const EVERY: f32 = 32.0;
    let stops = site.along(EVERY, 0.0);
    let step = site.track.length() / (site.track.length() / EVERY).round();
    for distance in stops {
        let next = distance + step;
        if site.track.in_gap(next) || site.track.in_gap(next + 6.0) {
            continue;
        }
        let half = site.track.half_width_at(distance);
        let made = &mut site.parts.made;
        let (a, b) = (site.track.point_at(distance), site.track.point_at(next));
        let at = |point: &racing_sim::track::TrackPoint, side: f32, down: f32| {
            crate::world::position(
                point.position + point.direction.perp() * side * half,
                site.track.height_beside(point, side * half) - down,
            )
        };
        let world = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
        for side in [-0.78f32, 0.78] {
            made.bar(&world, at(&a, side, 9.0), at(&b, side, 9.0), 0.9, STEEL);
            made.bar(&world, at(&a, side, 1.5), at(&b, side, 9.0), 0.5, SLATE);
            made.bar(&world, at(&a, side, 9.0), at(&a, side, 1.5), 0.6, STEEL);
        }
        made.bar(&world, at(&a, -0.78, 9.0), at(&a, 0.78, 9.0), 0.6, STEEL);
        made.bar(&world, at(&a, -0.78, 9.0), at(&b, 0.78, 9.0), 0.4, SLATE);
    }
}

/// Rings around the road, one in three of them wide and lit all round.
fn rings(site: &mut Site) {
    for (index, distance) in site.along(165.0, 60.0).into_iter().enumerate() {
        let (frame, half) = site.frame(distance);
        let great = index % 3 == 0;
        let radius = half + if great { 15.0 } else { 9.0 };
        let thick = if great { 2.4 } else { 1.1 };
        const PIECES: usize = 36;
        let ring = |radius: f32, along: f32| -> Vec<Vec3> {
            (0..=PIECES)
                .map(|piece| {
                    let angle = TAU * piece as f32 / PIECES as f32;
                    // Flattened, so it stays near the road.
                    frame.point(Vec3::new(
                        along,
                        6.0 + angle.sin() * radius * 0.72,
                        angle.cos() * radius,
                    ))
                })
                .collect()
        };
        let light = shade(
            zone_neon(site.track, distance),
            if great { 2.0 } else { 1.5 },
        );
        let parts = &mut site.parts;
        parts.made.finish(0.32, 0.6);
        pipe(
            &mut parts.made,
            &ring(radius, 0.0),
            thick,
            8,
            if great { PALE } else { STEEL },
        );
        if great {
            for along in [-5.0, 5.0] {
                pipe(&mut parts.made, &ring(radius + 1.0, along), 0.7, 6, SLATE);
            }
            for piece in 0..12 {
                let angle = TAU * (piece as f32 + 0.5) / 12.0;
                let foot = Vec3::new(0.0, 6.0 + angle.sin() * radius * 0.72, angle.cos() * radius);
                parts.made.bevelled_block(
                    &frame,
                    foot - Vec3::new(6.4, 3.0, 3.0),
                    foot + Vec3::new(6.4, 3.0, 3.0),
                    0.7,
                    if piece % 3 == 0 { ORANGE } else { SLATE },
                );
            }
        }
        parts.made.finish(0.5, 0.0);
        pipe(
            &mut parts.neon,
            &ring(radius - thick - 0.1, 0.0),
            0.28,
            4,
            light,
        );
    }
}

/// The wheel in the middle of the circuit, and the spindle it turns on.
fn wheel(site: &mut Site) {
    let middle = site.middle();
    // As far from the road as the infield allows.
    let mut best = (site.near(middle).gap, middle);
    for step in 0..400 {
        let share = Vec2::new((step % 20) as f32, (step / 20) as f32) / 19.0;
        let at = site.min + (site.max - site.min) * share;
        let gap = site.near(at).gap;
        // Inside the lap only: nearer the middle than the road's corners are.
        if gap > best.0 && at.distance(middle) < 0.32 * (site.max - site.min).min_element() {
            best = (gap, at);
        }
    }
    let (room, at) = best;
    let radius = (room - 70.0).clamp(120.0, 380.0);
    let height = site.track.point_at(0.0).height;
    let center = Vec3::new(at.x, height + 40.0, at.y);
    let tilt = Quat::from_euler(EulerRot::XYZ, 0.34, 0.0, 0.2);
    let axis = tilt * Vec3::Y;
    let (u, v) = (tilt * Vec3::X, tilt * Vec3::Z);
    let parts = &mut site.parts;
    let rim = |angle: f32, radius: f32, up: f32| {
        center + (u * angle.cos() + v * angle.sin()) * radius + axis * up
    };
    let circle = |radius: f32, up: f32, pieces: usize| -> Vec<Vec3> {
        (0..=pieces)
            .map(|piece| rim(TAU * piece as f32 / pieces as f32, radius, up))
            .collect()
    };
    const PIECES: usize = 72;
    // The rim is a building, its windows looking out and in.
    let (deep, tall) = (radius * 0.075, radius * 0.06);
    for piece in 0..PIECES {
        let (a, b) = (
            TAU * piece as f32 / PIECES as f32,
            TAU * (piece + 1) as f32 / PIECES as f32,
        );
        let inside = rim((a + b) / 2.0, radius, 0.0);
        let bay = piece % 6 == 0;
        let grow = if bay { 1.25 } else { 1.0 };
        let (deep, tall) = (deep * grow, tall * grow);
        let corner = |angle: f32, out: f32, up: f32| rim(angle, radius + out * deep, up * tall);
        for (lit, from, to, color) in [
            (true, (1.0, -0.6), (1.0, 0.6), SLATE),
            (false, (1.0, 0.6), (0.5, 1.0), PALE),
            (
                false,
                (0.5, 1.0),
                (-0.5, 1.0),
                if bay { ORANGE } else { PALE },
            ),
            (false, (-0.5, 1.0), (-1.0, 0.6), PALE),
            (true, (-1.0, 0.6), (-1.0, -0.6), SLATE),
            (false, (-1.0, -0.6), (-0.5, -1.0), STEEL),
            (false, (-0.5, -1.0), (0.5, -1.0), STEEL),
            (false, (0.5, -1.0), (1.0, -0.6), STEEL),
        ] {
            let part = if lit {
                &mut parts.windowed
            } else {
                &mut parts.made
            };
            part.quad_facing_away(
                [
                    corner(a, from.0, from.1),
                    corner(b, from.0, from.1),
                    corner(b, to.0, to.1),
                    corner(a, to.0, to.1),
                ],
                inside,
                color,
            );
        }
    }
    for (up, light) in [(1.02, site.look.neons[0]), (-1.02, site.look.neons[1])] {
        pipe(
            &mut parts.neon,
            &circle(radius, up * tall, PIECES),
            0.7,
            4,
            shade(light, 1.8),
        );
    }
    for spoke in 0..6 {
        let angle = TAU * spoke as f32 / 6.0;
        lattice(
            &mut parts.made,
            rim(angle, radius * 0.12, 0.0),
            rim(angle, radius - deep, 0.0),
            radius * 0.05,
            radius * 0.035,
            radius * 0.08,
            1.5,
            STEEL,
        );
        cylinder(
            &mut parts.made,
            rim(angle, radius * 0.1, 0.0),
            rim(angle, radius - deep, 0.0),
            radius * 0.012,
            radius * 0.012,
            8,
            PALE,
            PALE,
        );
    }
    // The spindle.
    let mut up = -0.75;
    for (long, wide, end, color) in [
        (0.2, 0.02, 0.05, STEEL),
        (0.25, 0.08, 0.08, PALE),
        (0.04, 0.095, 0.095, ORANGE),
        (0.52, 0.12, 0.12, PALE),
        (0.04, 0.14, 0.14, SLATE),
        (0.3, 0.09, 0.07, PALE),
        (0.1, 0.07, 0.02, STEEL),
        (0.3, 0.008, 0.004, STEEL),
    ] {
        cylinder(
            &mut parts.made,
            center + axis * up * radius,
            center + axis * (up + long) * radius,
            wide * radius,
            end * radius,
            24,
            color,
            color,
        );
        up += long;
    }
    parts.neon.block(
        &standing(center + axis * up * radius, 0.0),
        Vec3::splat(-1.6),
        Vec3::splat(1.6),
        RED_LIGHT,
    );
    halo(
        &mut parts.glow,
        center + axis * up * radius,
        14.0,
        shade(RED_LIGHT, 0.25),
    );
}

/// A mast with two wings of panels, turned to the sun.
fn solar_wing(site: &mut Site, at: Vec3, turn: f32, dice: &mut Dice) {
    let long = dice.range(46.0, 74.0);
    let frame = standing(at, turn);
    let made = &mut site.parts.made;
    lattice(
        made,
        frame.point(Vec3::new(-long, 0.0, 0.0)),
        frame.point(Vec3::new(long, 0.0, 0.0)),
        2.6,
        2.6,
        11.0,
        0.4,
        STEEL,
    );
    made.finish(0.4, 0.5);
    cylinder(
        made,
        at - Vec3::Y * 9.0,
        at + Vec3::Y * 9.0,
        4.0,
        4.0,
        14,
        PALE,
        PALE,
    );
    cylinder(
        made,
        at + Vec3::Y * 9.0,
        at + Vec3::Y * 12.0,
        4.0,
        1.5,
        14,
        ORANGE,
        STEEL,
    );
    let lean = 0.7f32;
    let up = Vec3::new(0.0, lean.sin(), lean.cos());
    for wing in [-1.0f32, 1.0] {
        for panel in 0..4 {
            let x = wing * (9.0 + panel as f32 * (long - 9.0) / 4.0);
            let wide = (long - 9.0) / 4.0 - 1.2;
            for side in [-1.0f32, 1.0] {
                // Cells of dark glass in a pale frame.
                let corner = |along: f32, out: f32| {
                    frame.point(
                        Vec3::new(x + wing * wide * along, 0.0, 0.0)
                            + up * side * (2.4 + 17.0 * out),
                    )
                };
                made.finish(0.4, 0.5);
                for (from, to) in [
                    ((0.0, 0.0), (1.0, 0.0)),
                    ((0.0, 1.0), (1.0, 1.0)),
                    ((0.0, 0.0), (0.0, 1.0)),
                    ((1.0, 0.0), (1.0, 1.0)),
                ] {
                    made.bar(
                        &Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z),
                        corner(from.0, from.1),
                        corner(to.0, to.1),
                        0.36,
                        PALE,
                    );
                }
                made.finish(0.14, 0.35);
                for cell in 0..5 {
                    let (from, to) = (cell as f32 / 5.0 + 0.012, (cell + 1) as f32 / 5.0 - 0.012);
                    let quad = [
                        corner(0.02, from),
                        corner(0.98, from),
                        corner(0.98, to),
                        corner(0.02, to),
                    ];
                    let normal = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalize();
                    let blue = shade(NAVY, if cell % 2 == 0 { 1.0 } else { 1.35 });
                    made.quad(quad, normal, blue);
                    made.quad(quad.map(|corner| corner - normal * 0.12), -normal, SLATE);
                }
            }
        }
    }
    made.finish(0.5, 0.0);
}

/// Living quarters: cylinders in a row, their ends capped, a node between two.
fn module(site: &mut Site, at: Vec3, turn: f32, dice: &mut Dice) {
    let frame = standing(at, turn);
    let parts = &mut site.parts;
    let mut x = -60.0;
    for piece in 0..4 {
        let long = dice.range(20.0, 30.0);
        let wide = dice.range(6.0, 8.5);
        let point = |x: f32| frame.point(Vec3::new(x, 0.0, 0.0));
        cylinder(
            &mut parts.windowed,
            point(x),
            point(x + long),
            wide,
            wide,
            18,
            SLATE,
            SLATE,
        );
        cylinder(
            &mut parts.made,
            point(x - 1.6),
            point(x),
            wide * 0.72,
            wide + 0.3,
            18,
            STEEL,
            PALE,
        );
        cylinder(
            &mut parts.made,
            point(x + long),
            point(x + long + 1.6),
            wide + 0.3,
            wide * 0.72,
            18,
            PALE,
            STEEL,
        );
        for rib in 1..3 {
            let at = x + long * rib as f32 / 3.0;
            cylinder(
                &mut parts.made,
                point(at - 0.6),
                point(at + 0.6),
                wide + 0.35,
                wide + 0.35,
                18,
                PALE,
                PALE,
            );
        }
        if piece % 2 == 1 {
            let node = point(x + long / 2.0);
            cylinder(
                &mut parts.made,
                node + Vec3::Y * wide,
                node + Vec3::Y * (wide + 16.0),
                3.4,
                3.4,
                14,
                PALE,
                PALE,
            );
            dome(
                &mut parts.made,
                node + Vec3::Y * (wide + 16.0),
                4.6,
                4.0,
                14,
                TEAL,
            );
        }
        x += long + 3.2;
    }
    parts.neon.block(
        &frame,
        Vec3::new(-62.6, -0.8, -0.8),
        Vec3::new(-61.8, 0.8, 0.8),
        RED_LIGHT,
    );
}

/// A dish listening to the planet.
pub fn dish(site: &mut Site, at: Vec3, turn: f32, wide: f32) {
    let made = &mut site.parts.made;
    let axis = (Quat::from_rotation_y(turn) * Vec3::new(0.8, 0.6, 0.0)).normalize();
    let side = axis.cross(Vec3::Y).normalize();
    let up = side.cross(axis);
    const RINGS: usize = 5;
    const SIDES: usize = 24;
    let place = |ring: usize, spoke: usize| {
        let share = ring as f32 / RINGS as f32;
        let angle = TAU * spoke as f32 / SIDES as f32;
        at + (side * angle.cos() + up * angle.sin()) * wide * share
            + axis * wide * 0.36 * share * share
    };
    for ring in 0..RINGS {
        for spoke in 0..SIDES {
            let quad = [
                place(ring + 1, spoke),
                place(ring + 1, spoke + 1),
                place(ring, spoke + 1),
                place(ring, spoke),
            ];
            let normal = (quad[2] - quad[0])
                .cross(quad[3] - quad[1])
                .normalize_or(axis);
            let normal = if normal.dot(axis) < 0.0 {
                -normal
            } else {
                normal
            };
            made.quad(quad, normal, if ring + 1 == RINGS { ORANGE } else { PALE });
            made.quad(quad.map(|corner| corner - normal * 0.3), -normal, STEEL);
        }
    }
    let horn = at + axis * wide * 0.7;
    for leg in 0..3 {
        made.bar(
            &Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z),
            place(4, leg * 8),
            horn,
            0.4,
            STEEL,
        );
    }
    cylinder(
        made,
        horn - axis,
        horn + axis * 2.0,
        1.4,
        0.8,
        10,
        STEEL,
        STEEL,
    );
    cylinder(
        made,
        at - axis * wide * 0.5,
        at,
        wide * 0.12,
        wide * 0.2,
        12,
        SLATE,
        STEEL,
    );
}

/// A freighter: a spine of holds between its bridge and its thrusters.
fn ship(site: &mut Site, at: Vec3, turn: f32, size: f32, dice: &mut Dice) {
    let frame = standing(at, turn);
    let parts = &mut site.parts;
    let part = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * size;
    parts.made.bevelled_block(
        &frame,
        part(-44.0, -2.0, -2.0),
        part(44.0, 2.0, 2.0),
        0.6,
        STEEL,
    );
    let paints = [TEAL, ORANGE, PALE, NAVY, RUST];
    for bay in 0..5 {
        let x = -30.0 + bay as f32 * 12.5;
        for (y, z) in [(-6.5, -6.5), (-6.5, 1.5), (1.5, -6.5), (1.5, 1.5)] {
            if dice.below(6) == 0 {
                continue;
            }
            parts.made.bevelled_block(
                &frame,
                part(x, y, z),
                part(x + 11.5, y + 5.0, z + 5.0),
                0.35 * size,
                paints[dice.below(5)],
            );
        }
    }
    parts
        .windowed
        .block(&frame, part(34.0, -7.0, -7.0), part(48.0, 7.0, 7.0), SLATE);
    parts.made.tapered_block(
        &frame,
        part(48.0, -6.0, -6.0),
        part(58.0, 6.0, 6.0),
        0.7,
        PALE,
    );
    parts.made.bevelled_block(
        &frame,
        part(33.0, 7.0, -8.0),
        part(49.0, 9.0, 8.0),
        0.5,
        ORANGE,
    );
    parts.made.bevelled_block(
        &frame,
        part(-54.0, -8.0, -8.0),
        part(-42.0, 8.0, 8.0),
        1.2,
        SLATE,
    );
    for (y, z) in [(-4.0, -4.0), (-4.0, 4.0), (4.0, -4.0), (4.0, 4.0)] {
        let (from, to) = (
            frame.point(part(-54.0, y, z)),
            frame.point(part(-60.0, y, z)),
        );
        cylinder(
            &mut parts.made,
            from,
            to,
            2.2 * size,
            3.3 * size,
            14,
            STEEL,
            DARK,
        );
        let back = (to - from).normalize();
        cylinder(
            &mut parts.neon,
            to - back * 0.4,
            to - back * 0.3,
            2.8 * size,
            2.8 * size,
            12,
            LAMP_COLD,
            LAMP_COLD,
        );
        cone(
            &mut parts.glow,
            to,
            to + back * 24.0 * size,
            2.6 * size,
            0.6,
            shade(LAMP_COLD, 0.2),
        );
    }
}

/// The frozen sea: icebergs held in the ice, a station on its stilts, a ship that waits for spring,
/// and the northern lights over it all.
pub fn ice(site: &mut Site) -> Surfaces {
    let (deep, white) = (Color::srgb(0.16, 0.46, 0.62), Color::srgb(0.8, 0.92, 0.98));
    let snow = Color::srgb(0.74, 0.84, 0.92);
    site.road(&Paint {
        road: Color::srgb(0.22, 0.33, 0.43),
        faint: Color::srgb(0.72, 0.84, 0.92),
        barrier: Color::srgb(0.16, 0.3, 0.46),
        stripe: ORANGE,
        edge: white,
        dark: Color::srgb(0.1, 0.16, 0.24),
        plates: 0.12,
    });
    let level = site.lowest - 7.0;
    site.water(level, Color::srgb(0.2, 0.36, 0.46));
    site.columns(70.0, 2.4, |_, _| level, Color::srgb(0.5, 0.62, 0.72));
    site.lamps(120.0, 9.0, NAVY, LAMP_COLD);
    let mut dice = Dice::new(0x1CE);
    // Cracks run across the ice, white where they closed again.
    for place in site.places(0xC4AC, 90.0, -80.0, 700.0) {
        site.stand_away(place.gap);
        let mut heading = dice.range(0.0, TAU);
        let mut at = place.at;
        for _ in 0..9 {
            heading += dice.range(-0.5, 0.5);
            let next = at + Vec2::from_angle(heading) * dice.range(10.0, 26.0);
            let side = (next - at).normalize().perp() * dice.range(0.12, 0.5);
            let on = |at: Vec2| Vec3::new(at.x, level + 0.12, at.y);
            site.parts.made.quad(
                [
                    on(at - side),
                    on(next - side),
                    on(next + side),
                    on(at + side),
                ],
                Vec3::Y,
                shade(white, 0.8),
            );
            at = next;
        }
    }
    site.stand_away(0.0);
    // Slabs pushed up where two floes met, snow behind them.
    for place in site.places(0x51AB, 34.0, 6.0, 420.0) {
        site.stand_away(place.gap);
        if noise(place.at / 120.0).abs() > 0.2 {
            continue;
        }
        let at = Vec3::new(place.at.x, level - 1.0, place.at.y);
        let size = dice.range(2.0, 6.5);
        let frame = Frame::new(
            at,
            Vec3::new(
                dice.range(-1.0, 1.0),
                dice.range(0.1, 0.7),
                dice.range(-1.0, 1.0),
            )
            .normalize(),
            Vec3::new(dice.range(-1.0, 1.0), 0.0, dice.range(-1.0, 1.0)).normalize_or(Vec3::Z),
        );
        site.parts.made.finish(0.16, 0.05);
        site.parts.made.bevelled_block(
            &frame,
            Vec3::new(-size, -0.4, -size),
            Vec3::new(size, 1.0, size * 0.7),
            0.3,
            blend(deep, white, dice.range(0.3, 0.9)),
        );
        site.parts.made.finish(0.5, 0.0);
        dome(
            &mut site.parts.wild,
            at + Vec3::new(size, 0.6, 0.0),
            size * 1.6,
            size * 0.4,
            12,
            snow,
        );
    }
    site.stand_away(0.0);
    // Icebergs, the great ones far from the road.
    for place in site.places(0xBE46, 105.0, 16.0, 900.0) {
        site.stand_away(place.gap);
        if dice.below(5) < 2 {
            continue;
        }
        let foot = Vec3::new(place.at.x, level - 2.0, place.at.y);
        let size = (place.gap * 0.34).clamp(5.0, 95.0) * dice.range(0.5, 1.0);
        let tall = size * dice.range(0.9, 1.9);
        site.parts.made.finish(0.14, 0.05);
        for spire in 0..3 + dice.below(4) {
            let off = Vec2::from_angle(dice.range(0.0, TAU))
                * size
                * if spire == 0 {
                    0.0
                } else {
                    dice.range(0.3, 0.85)
                };
            let share = if spire == 0 {
                1.0
            } else {
                dice.range(0.3, 0.7)
            };
            crystal(
                &mut site.parts.made,
                foot + Vec3::new(off.x, 0.0, off.y),
                size * 0.5 * share.sqrt(),
                tall * share,
                &mut dice,
                deep,
                white,
            );
        }
        site.parts.made.finish(0.5, 0.0);
        dome(
            &mut site.parts.wild,
            foot + Vec3::Y * 1.5,
            size * 1.25,
            size * 0.14,
            18,
            snow,
        );
    }
    site.stand_away(0.0);
    // Tusks of ice meeting over the road, lit from inside.
    for distance in site.along(430.0, 180.0) {
        let light = shade(zone_neon(site.track, distance), 0.9);
        let (frame, half) = site.frame(distance);
        for pair in 0..3 {
            let along = pair as f32 * 15.0 - 15.0;
            let grow = [0.86, 1.0, 0.86][pair];
            for side in [-1.0f32, 1.0] {
                let points: Vec<Vec3> = (0..=12)
                    .map(|step| {
                        let share = step as f32 / 12.0;
                        let angle = share * 1.42;
                        frame.point(Vec3::new(
                            along + 3.0 * share,
                            level - frame.height() - 2.0
                                + (CLEAR + 16.0 - level + frame.height()) * angle.sin() * grow,
                            side * (half + 9.0) * angle.cos().max(0.0).powf(0.7)
                                + side * 5.0 * share,
                        ))
                    })
                    .collect();
                site.parts.made.finish(0.12, 0.05);
                horn(
                    &mut site.parts.made,
                    &points,
                    |share| 5.0 * (1.0 - share).powf(0.7) * grow + 0.05,
                    9,
                    |share| blend(deep, white, 0.25 + 0.75 * share),
                );
                site.parts.made.finish(0.5, 0.0);
                let inside: Vec<Vec3> = points[2..11]
                    .iter()
                    .map(|at| {
                        *at + (frame.point(Vec3::ZERO) + Vec3::Y * 8.0 - *at).normalize() * 4.4
                    })
                    .collect();
                pipe(&mut site.parts.neon, &inside, 0.2, 4, light);
            }
        }
    }
    // The station.
    for place in site.places(0x57A7, 330.0, 34.0, 170.0) {
        site.stand_away(place.gap);
        let turn = dice.range(0.0, TAU);
        let deck = level + 9.0;
        for hut in 0..4 {
            let off = Vec2::from_angle(turn) * (hut as f32 * 23.0 - 34.0);
            let at = place.at + off;
            if site.near(at).gap < 16.0 {
                continue;
            }
            let frame = standing(Vec3::new(at.x, deck, at.y), turn);
            let parts = &mut site.parts;
            for (x, z) in [(-7.0, -4.0), (7.0, -4.0), (7.0, 4.0), (-7.0, 4.0)] {
                parts.made.bar(
                    &frame,
                    Vec3::new(x * 1.3, -11.0, z * 1.4),
                    Vec3::new(x, 0.5, z),
                    0.7,
                    STEEL,
                );
            }
            parts.windowed.block(
                &frame,
                Vec3::new(-10.0, 0.6, -5.4),
                Vec3::new(10.0, 7.4, 5.4),
                NAVY,
            );
            parts.made.bevelled_block(
                &frame,
                Vec3::new(-10.6, -0.4, -6.0),
                Vec3::new(10.6, 1.0, 6.0),
                0.4,
                ORANGE,
            );
            parts.made.bevelled_block(
                &frame,
                Vec3::new(-10.6, 7.2, -6.0),
                Vec3::new(10.6, 8.8, 6.0),
                0.6,
                PALE,
            );
            parts.made.bevelled_block(
                &frame,
                Vec3::new(10.0, 1.4, -1.8),
                Vec3::new(13.4, 5.4, 1.8),
                0.6,
                PALE,
            );
            match hut {
                1 => dome(
                    &mut parts.made,
                    frame.point(Vec3::new(0.0, 8.6, 0.0)),
                    5.0,
                    5.4,
                    20,
                    PALE,
                ),
                2 => dish(site, frame.point(Vec3::new(0.0, 15.0, 0.0)), turn, 6.0),
                _ => {
                    let mast = frame.point(Vec3::new(5.0, 8.0, 0.0));
                    lattice(
                        &mut parts.made,
                        mast,
                        mast + Vec3::Y * 26.0,
                        1.8,
                        0.7,
                        2.6,
                        0.2,
                        ORANGE,
                    );
                    parts.neon.block(
                        &standing(mast + Vec3::Y * 26.4, 0.0),
                        Vec3::splat(-0.5),
                        Vec3::splat(0.5),
                        RED_LIGHT,
                    );
                }
            }
        }
    }
    site.stand_away(0.0);
    let mut berths = site.places(0x5819, 240.0, 90.0, 260.0);
    berths.truncate(3);
    for place in berths {
        super::sea::vessel(
            site,
            Vec3::new(place.at.x, level, place.at.y),
            dice.range(0.0, TAU),
            1.0,
            &mut dice,
        );
    }
    // The coast far off.
    ranges(
        site,
        1050.0,
        level,
        150.0,
        blend(deep, white, 0.4),
        &mut dice,
    );
    Surfaces {
        road: RoadKind::Frost,
        road_finish: Vec3::new(0.2, 1.0, 0.12),
        grain: 0.7,
        cover: snow,
        covered: 1.0,
        windows: 0.95,
        waves: Vec4::new(0.03, 40.0, 0.0, 0.0),
        water_rough: 0.16,
        ..default()
    }
}

/// Mountains standing round the circuit, `away` meters from it.
pub fn ranges(site: &mut Site, away: f32, level: f32, tall: f32, color: Color, dice: &mut Dice) {
    let (middle, half) = (site.middle(), (site.max - site.min) / 2.0 + away);
    let round = (TAU * half.max_element() / 230.0) as usize;
    for index in 0..round {
        let angle = TAU * index as f32 / round as f32;
        let at = middle + Vec2::from_angle(angle) * half * dice.range(0.92, 1.2);
        let grow = tall * dice.range(0.5, 1.5);
        boulder(
            &mut site.parts.wild,
            Vec3::new(at.x, level - grow * 0.2, at.y),
            Vec3::new(
                dice.range(150.0, 260.0),
                grow * 1.3,
                dice.range(150.0, 260.0),
            ),
            dice,
            color,
        );
    }
}

/// The islands over the clouds: gardens in flower, white pavilions, falls into nothing, balloons.
pub fn sky(site: &mut Site) -> Surfaces {
    let marble = Color::srgb(0.84, 0.84, 0.88);
    site.road(&Paint {
        road: Color::srgb(0.34, 0.36, 0.43),
        faint: Color::srgb(0.66, 0.68, 0.74),
        barrier: Color::srgb(0.78, 0.79, 0.84),
        stripe: TEAL,
        edge: Color::srgb(0.92, 0.7, 0.4),
        dark: Color::srgb(0.2, 0.24, 0.34),
        plates: 0.12,
    });
    let level = site.lowest - 85.0;
    let mut dice = Dice::new(0x5C1E);
    let cloud = Color::srgb(0.8, 0.8, 0.87);
    site.water(level, cloud);
    for place in site.places(0xC10D, 125.0, -200.0, 900.0) {
        site.stand_away(place.gap);
        let size = dice.range(40.0, 105.0);
        let high = size * dice.range(0.24, 0.5);
        let at = Vec3::new(place.at.x, level - high * 0.25, place.at.y);
        for puff in 0..if place.gap < 450.0 { 3 } else { 2 } {
            let off = Vec2::from_angle(dice.range(0.0, TAU)) * size * 0.55 * puff as f32 * 0.6;
            let share = 1.0 - puff as f32 * 0.24;
            egg(
                &mut site.parts.leaves,
                at + Vec3::new(off.x, 0.0, off.y),
                Vec3::new(size, high, size * 0.8) * share,
                if place.gap < 300.0 { 12 } else { 9 },
                shade(cloud, 0.72),
                Color::srgb(0.9, 0.88, 0.92),
            );
        }
    }
    site.stand_away(0.0);
    // A viaduct of slender piers, an arch from one to the next.
    site.columns(56.0, 3.0, |_, _| level - 8.0, marble);
    viaduct(site, marble);
    site.lamps(112.0, 9.0, Color::srgb(0.72, 0.6, 0.4), LAMP);
    banners(site, 520.0, 260.0);
    for (index, place) in site
        .places(0x15AD, 195.0, 34.0, 620.0)
        .into_iter()
        .enumerate()
    {
        site.stand_away(place.gap);
        if dice.below(8) == 0 {
            continue;
        }
        let wide = (place.gap * 0.55).clamp(14.0, 85.0) * dice.range(0.75, 1.05);
        let up = if place.gap < 110.0 {
            dice.range(-16.0, 5.0)
        } else {
            dice.range(-50.0, 75.0)
        };
        island(
            site,
            Vec3::new(place.at.x, place.road + up, place.at.y),
            wide,
            index,
            &mut dice,
            marble,
        );
    }
    site.stand_away(0.0);
    for place in site.places(0xBA11, 240.0, 40.0, 420.0) {
        site.stand_away(place.gap);
        let at = Vec3::new(place.at.x, place.road + dice.range(24.0, 105.0), place.at.y);
        balloon(site, at, dice.range(9.0, 17.0), &mut dice);
    }
    site.stand_away(0.0);
    Surfaces {
        road_finish: Vec3::new(0.32, 0.8, 0.1),
        grain: 1.2,
        beds: 0.5,
        cover: Color::srgb(0.32, 0.46, 0.32),
        covered: 0.95,
        windows: 0.5,
        waves: Vec4::new(0.09, 260.0, 0.12, 0.0),
        water_rough: 0.95,
        ..default()
    }
}

/// Arches between the piers of the road.
fn viaduct(site: &mut Site, stone: Color) {
    let stops = site.along(56.0, 9.0);
    let step = site.track.length() / (site.track.length() / 56.0).round();
    for distance in stops {
        if site.track.in_gap(distance + step * 0.5)
            || site.track.in_gap(distance + step)
            || site.track.in_gap(distance + step - 12.0)
        {
            continue;
        }
        for side in [-0.6f32, 0.6] {
            let points: Vec<Vec3> = (0..=10)
                .map(|piece| {
                    let share = piece as f32 / 10.0;
                    let point = site.track.point_at(distance + step * share);
                    let up = (1.0 - (2.0 * share - 1.0).abs().powf(2.4)) * 17.0;
                    site.beside(&point, side * point.half_width, -21.0 + up)
                })
                .collect();
            pipe(&mut site.parts.made, &points, 1.5, 8, stone);
        }
    }
}

/// An island: a garden on top, bare rock hanging under it.
fn island(site: &mut Site, at: Vec3, wide: f32, index: usize, dice: &mut Dice, marble: Color) {
    let sides = site.parts.wild.fewer(22, wide * 0.15);
    let rock = Color::srgb(0.5, 0.44, 0.48);
    let grass = Color::srgb(0.34, 0.44, 0.32);
    let shift = Vec2::new(dice.range(0.0, 500.0), dice.range(0.0, 500.0));
    let rim = |side: usize| {
        let angle = TAU * (side % sides) as f32 / sides as f32;
        let out = Vec2::from_angle(angle);
        (out, 1.0 + 0.3 * noise(shift + out * 1.6))
    };
    // From the middle of the garden over the edge and down to the tip.
    let rings: [(f32, f32); 10] = [
        (0.0, 0.07),
        (0.35, 0.06),
        (0.7, 0.03),
        (0.95, 0.0),
        (1.0, -0.05),
        (0.86, -0.22),
        (0.62, -0.42),
        (0.42, -0.72),
        (0.2, -1.05),
        (0.0, -1.35),
    ];
    let place = |ring: usize, side: usize| {
        let (out, push) = rim(side);
        let (r, y) = rings[ring];
        let jag = if ring >= 5 && ring < 9 {
            1.0 + 0.36 * noise(shift + out * 3.1 + ring as f32 * 1.9)
        } else {
            1.0
        };
        at + Vec3::new(
            out.x * r * push * jag * wide,
            y * wide * if ring > 4 { 0.9 } else { 1.0 },
            out.y * r * push * jag * wide,
        )
    };
    for ring in 0..rings.len() - 1 {
        for side in 0..sides {
            let mut quad = [
                place(ring, side),
                place(ring, side + 1),
                place(ring + 1, side + 1),
                place(ring + 1, side),
            ];
            if ring == 0 {
                quad.reverse();
            }
            let color = if ring < 3 {
                grass
            } else {
                shade(rock, 1.05 - 0.06 * ring as f32)
            };
            site.parts
                .wild
                .quad_facing_away(quad, at - Vec3::Y * wide * 0.3, color);
        }
    }
    // Trees in flower.
    let blossom = [
        Color::srgb(0.9, 0.56, 0.56),
        Color::srgb(0.92, 0.7, 0.5),
        Color::srgb(0.46, 0.62, 0.46),
    ];
    let trees = wide * 0.42 * site.parts.leaves.detail(wide * 0.5);
    for _ in 0..trees as usize {
        let off = Vec2::from_angle(dice.range(0.0, TAU)) * dice.range(0.35, 0.88) * wide;
        let tall = dice.range(8.0, 15.0);
        let tip = blossom[(index + dice.below(2)) % 3];
        let kind = Conifer {
            trunk: tall * 0.045,
            bare: 0.42,
            wide: tall * 0.5,
            tiers: 5,
            boughs: 8,
            bark: Color::srgb(0.36, 0.27, 0.28),
            deep: shade(tip, 0.42),
            tip,
        };
        conifer(
            &mut site.parts,
            at + Vec3::new(off.x, wide * 0.02, off.y),
            tall,
            &kind,
            dice,
        );
    }
    let ground = at + Vec3::Y * wide * 0.06;
    let parts = &mut site.parts;
    if index % 3 == 0 && wide > 24.0 {
        // A pavilion under a dome.
        let r = (wide * 0.2).clamp(6.0, 14.0);
        cylinder(
            &mut parts.made,
            ground - Vec3::Y * 2.0,
            ground + Vec3::Y * 1.0,
            r * 1.35,
            r * 1.3,
            24,
            marble,
            marble,
        );
        for column in 0..10 {
            let angle = TAU * column as f32 / 10.0;
            let foot = ground + Vec3::new(angle.cos() * r, 1.0, angle.sin() * r);
            cylinder(
                &mut parts.made,
                foot,
                foot + Vec3::Y * r * 1.1,
                r * 0.075,
                r * 0.06,
                8,
                marble,
                marble,
            );
        }
        let top = ground + Vec3::Y * (1.0 + r * 1.1);
        cylinder(
            &mut parts.made,
            top,
            top + Vec3::Y * r * 0.16,
            r * 1.16,
            r * 1.16,
            24,
            marble,
            marble,
        );
        parts.made.finish(0.25, 0.5);
        dome(
            &mut parts.made,
            top + Vec3::Y * r * 0.16,
            r * 1.05,
            r * 0.9,
            24,
            TEAL,
        );
        cylinder(
            &mut parts.made,
            top + Vec3::Y * r,
            top + Vec3::Y * r * 1.6,
            r * 0.05,
            0.01,
            8,
            ORANGE,
            ORANGE,
        );
        parts.made.finish(0.5, 0.0);
        parts.neon.block(
            &standing(ground + Vec3::Y * r * 0.7, 0.4),
            Vec3::splat(-r * 0.09),
            Vec3::splat(r * 0.09),
            LAMP,
        );
        halo(
            &mut parts.glow,
            ground + Vec3::Y * r * 0.7,
            r,
            shade(LAMP, 0.16),
        );
    } else if index % 3 == 1 && wide > 20.0 {
        // White houses, a blue dome on some.
        for house in 0..5 {
            let angle = TAU * house as f32 / 5.0 + 0.3;
            let off = Vec3::new(angle.cos(), 0.0, angle.sin()) * wide * 0.24;
            let frame = standing(ground + off, angle);
            let (half, tall) = (
                Vec2::new(dice.range(3.4, 5.4), dice.range(3.0, 4.6)),
                dice.range(6.0, 14.0),
            );
            tower(parts, &frame, half, tall, marble, marble);
            if house % 2 == 0 {
                dome(
                    &mut parts.made,
                    ground + off + Vec3::Y * (tall + 1.0),
                    half.y * 0.9,
                    half.y * 0.8,
                    18,
                    Color::srgb(0.16, 0.36, 0.6),
                );
            }
        }
    }
    if index % 2 == 0 {
        // A stream going over the edge.
        let side = dice.below(sides);
        let (out, push) = rim(side);
        let out = Vec3::new(out.x, 0.0, out.y);
        let across = out.cross(Vec3::Y) * wide * 0.055;
        let lip = at + out * wide * push * 0.99 + Vec3::Y * 0.3;
        let long = wide * 2.2;
        for step in 0..8 {
            let fall = |step: usize| {
                let share = step as f32 / 8.0;
                (
                    lip + out * (3.0 + 8.0 * share.sqrt()) - Vec3::Y * long * share * share,
                    1.0 + share,
                    0.5 * (1.0 - share),
                )
            };
            let ((a, wa, la), (b, wb, lb)) = (fall(step), fall(step + 1));
            let light = |by: f32| Color::srgb(by, by * 1.04, by * 1.08);
            parts.glow.quad_shaded(
                [
                    a - across * wa,
                    a + across * wa,
                    b + across * wb,
                    b - across * wb,
                ],
                out,
                [light(la), light(la), light(lb), light(lb)],
            );
        }
    }
}

/// A balloon: its envelope in gores of two colors, its basket and its flame.
fn balloon(site: &mut Site, at: Vec3, wide: f32, dice: &mut Dice) {
    let paints = [
        (ORANGE, PALE),
        (TEAL, PALE),
        (NAVY, Color::srgb(0.9, 0.7, 0.42)),
        (RUST, PALE),
    ];
    let (one, two) = paints[dice.below(4)];
    const GORES: usize = 16;
    let profile = [
        (0.18, -1.35),
        (0.42, -1.05),
        (0.78, -0.55),
        (0.98, 0.0),
        (0.94, 0.4),
        (0.7, 0.76),
        (0.36, 0.96),
        (0.0, 1.02),
    ];
    for step in 0..profile.len() - 1 {
        let slope = |index: usize| {
            let (a, b) = (
                profile[index.saturating_sub(1)],
                profile[(index + 1).min(profile.len() - 1)],
            );
            Vec2::new(b.1 - a.1, a.0 - b.0).normalize()
        };
        for gore in 0..GORES {
            let out = |side: usize| {
                let angle = TAU * (side % GORES) as f32 / GORES as f32;
                Vec3::new(angle.cos(), 0.0, angle.sin())
            };
            let corner = |side: usize, index: usize| {
                let (r, y) = profile[index];
                let n = slope(index);
                (
                    at + (out(side) * r + Vec3::Y * y) * wide,
                    out(side) * n.x + Vec3::Y * n.y,
                )
            };
            let four = [
                corner(gore, step),
                corner(gore + 1, step),
                corner(gore + 1, step + 1),
                corner(gore, step + 1),
            ];
            let color = if gore % 2 == 0 { one } else { two };
            site.parts
                .leaves
                .facet(four.map(|c| c.0), four.map(|c| c.1), [color; 4]);
        }
    }
    let basket = at - Vec3::Y * wide * 1.9;
    let frame = standing(basket, 0.0);
    let half = wide * 0.13;
    let parts = &mut site.parts;
    parts.made.bevelled_block(
        &frame,
        Vec3::splat(-half),
        Vec3::new(half, half * 0.7, half),
        half * 0.15,
        Color::srgb(0.46, 0.3, 0.2),
    );
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        parts.made.bar(
            &frame,
            Vec3::new(x * half, half * 0.6, z * half),
            Vec3::new(x * half * 1.2, wide * 0.55, z * half * 1.2),
            0.1,
            DARK,
        );
    }
    let flame = basket + Vec3::Y * wide * 0.4;
    cylinder(
        &mut parts.neon,
        flame,
        flame + Vec3::Y * wide * 0.3,
        half * 0.4,
        0.02,
        8,
        LAMP,
        ORANGE,
    );
}
