//! The worlds over open water: the port at dusk and the rigs in the storm.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Surfaces;
use super::kit::*;
use super::land::turbine;
use crate::dice::Dice;
use crate::geometry::Frame;
use crate::palette::zone_neon;
use crate::track::course::Paint;

const WORLD: fn() -> Frame = || Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
const PAINTS: [Color; 7] = [
    TEAL,
    ORANGE,
    NAVY,
    RUST,
    Color::srgb(0.66, 0.7, 0.76),
    Color::srgb(0.2, 0.32, 0.46),
    Color::srgb(0.78, 0.58, 0.3),
];

/// A container port at dusk: basins, stacks, cranes over the ships, a lighthouse, the town's
/// lights across the water.
pub fn harbor(site: &mut Site) -> Surfaces {
    site.road(&Paint {
        road: Color::srgb(0.25, 0.27, 0.33),
        faint: Color::srgb(0.52, 0.55, 0.6),
        barrier: Color::srgb(0.88, 0.52, 0.16),
        stripe: Color::srgb(0.14, 0.17, 0.24),
        edge: PALE,
        dark: DARK,
        plates: 0.1,
    });
    let level = site.lowest - 7.5;
    site.water(level, Color::srgb(0.06, 0.12, 0.18));
    site.columns(48.0, 2.6, |_, _| level, CONCRETE);
    site.lamps(92.0, 11.0, SLATE, LAMP);
    let mut dice = Dice::new(0x4A4B);
    // The quays: a yard every so often, square to the compass as ports are laid out.
    let quay = level + 4.2;
    const CELL: f32 = 74.0;
    let (min, max) = (site.min - 330.0, site.max + 330.0);
    let (columns, rows) = (
        ((max.x - min.x) / CELL) as usize,
        ((max.y - min.y) / CELL) as usize,
    );
    let solid = |site: &Site, column: i32, row: i32| {
        let middle = min + (Vec2::new(column as f32, row as f32) + 0.5) * CELL;
        let gap = site.near(middle).gap;
        gap > 46.0
            && gap < 270.0
            && noise(Vec2::new(column as f32, row as f32) * 0.31 + 7.7) > -0.12
    };
    let mut berths: Vec<(Vec2, f32)> = Vec::new();
    for row in 0..rows as i32 {
        for column in 0..columns as i32 {
            if !solid(site, column, row) {
                continue;
            }
            let middle = min + (Vec2::new(column as f32, row as f32) + 0.5) * CELL;
            site.stand_away(site.near(middle).gap);
            let frame = standing(Vec3::new(middle.x, quay, middle.y), 0.0);
            let half = CELL / 2.0;
            let parts = &mut site.parts;
            parts.made.block(
                &frame,
                Vec3::new(-half, -9.0, -half),
                Vec3::new(half, 0.0, half),
                Color::srgb(0.36, 0.38, 0.43),
            );
            for (side, open) in [
                (0, !solid(site, column, row - 1)),
                (1, !solid(site, column, row + 1)),
                (2, !solid(site, column - 1, row)),
                (3, !solid(site, column + 1, row)),
            ] {
                if !open {
                    continue;
                }
                // The edge of the quay: a painted curb, fenders, bollards.
                let turn = [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X][side];
                let edge = Frame::new(frame.point(turn * half), Vec3::Y.cross(turn), turn);
                let parts = &mut site.parts;
                parts.made.block(
                    &edge,
                    Vec3::new(-half, 0.0, -1.2),
                    Vec3::new(half, 0.5, 0.0),
                    ORANGE,
                );
                for fender in 0..6 {
                    let x = -half + 6.0 + fender as f32 * 12.4;
                    parts.made.bevelled_block(
                        &edge,
                        Vec3::new(x - 0.8, -4.0, 0.0),
                        Vec3::new(x + 0.8, -0.4, 0.9),
                        0.2,
                        DARK,
                    );
                    cylinder(
                        &mut parts.made,
                        edge.point(Vec3::new(x + 4.0, 0.4, -2.0)),
                        edge.point(Vec3::new(x + 4.0, 1.5, -2.0)),
                        0.4,
                        0.6,
                        8,
                        DARK,
                        STEEL,
                    );
                }
                let water = middle + Vec2::new(turn.x, turn.z) * (half + 24.0);
                if side < 2 && site.near(water).gap > 40.0 && dice.below(3) == 0 {
                    crane(site, &edge, &mut dice);
                    berths.push((water, 0.0));
                }
            }
            stacks(site, &frame, half, &mut dice);
        }
    }
    site.stand_away(0.0);
    let mut moored: Vec<Vec2> = Vec::new();
    for (at, turn) in berths {
        let clear = [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().all(|share| {
            let at = at + Vec2::X * share * 105.0;
            let cell = ((at - min) / CELL).floor();
            site.near(at).gap > 24.0 && !solid(site, cell.x as i32, cell.y as i32)
        });
        if clear
            && moored.iter().all(|other| {
                (*other - at).abs().max_element() > 230.0 || (other.y - at.y).abs() > 60.0
            })
        {
            moored.push(at);
            vessel(site, Vec3::new(at.x, level, at.y), turn, 1.0, &mut dice);
        }
    }
    // Boats and buoys in the open basins.
    for place in site.places(0xB0A7, 95.0, 14.0, 520.0) {
        site.stand_away(place.gap);
        let cell = ((place.at - min) / CELL).floor();
        if solid(site, cell.x as i32, cell.y as i32) || dice.below(3) == 0 {
            continue;
        }
        let at = Vec3::new(place.at.x, level, place.at.y);
        if dice.below(2) == 0 {
            buoy(site, at, &mut dice);
        } else if place.gap > 26.0 {
            boat(
                site,
                at,
                dice.range(0.0, TAU),
                dice.range(0.8, 1.5),
                &mut dice,
            );
        }
    }
    site.stand_away(0.0);
    for distance in site.along(560.0, 330.0) {
        let light = shade(zone_neon(site.track, distance), 1.8);
        portal(site, distance, ORANGE, STEEL, light);
    }
    // The lighthouse, out at the end of everything.
    let end = Vec2::new(site.max.x + 170.0, site.min.y - 90.0);
    lighthouse(site, Vec3::new(end.x, level, end.y));
    skyline(site, 1000.0, level, 150.0, &mut dice);
    Surfaces {
        windows: 0.6,
        waves: Vec4::new(0.1, 17.0, 0.9, 0.0),
        wet: 0.12,
        ..default()
    }
}

/// Containers in rows, ribbed, two or three colors to a stack.
fn stacks(site: &mut Site, frame: &Frame, half: f32, dice: &mut Dice) {
    const LONG: f32 = 14.0;
    const WIDE: f32 = 3.2;
    const TALL: f32 = 3.4;
    let kind = dice.below(6);
    let gap = site
        .near(Vec2::new(
            frame.point(Vec3::ZERO).x,
            frame.point(Vec3::ZERO).z,
        ))
        .gap;
    if kind == 0 {
        // A shed, its doors lit.
        tower(
            &mut site.parts,
            frame,
            Vec2::new(half * 0.66, half * 0.42),
            12.0,
            SLATE,
            STEEL,
        );
        for door in 0..4 {
            let x = -18.0 + door as f32 * 11.0;
            site.parts.neon.block(
                frame,
                Vec3::new(x, 0.0, half * 0.42),
                Vec3::new(x + 6.0, 6.0, half * 0.42 + 0.1),
                shade(LAMP, 0.4),
            );
        }
        return;
    }
    if kind == 1 {
        // Tanks.
        for (x, z) in [(-15.0, -15.0), (15.0, -15.0), (15.0, 15.0), (-15.0, 15.0)] {
            let foot = frame.point(Vec3::new(x, 0.0, z));
            let tall = dice.range(10.0, 17.0);
            cylinder(
                &mut site.parts.made,
                foot,
                foot + Vec3::Y * tall,
                11.0,
                11.0,
                26,
                PALE,
                PALE,
            );
            dome(
                &mut site.parts.made,
                foot + Vec3::Y * tall,
                11.0,
                2.4,
                26,
                PALE,
            );
            cylinder(
                &mut site.parts.made,
                foot + Vec3::Y * tall * 0.6,
                foot + Vec3::Y * tall * 0.72,
                11.1,
                11.1,
                26,
                ORANGE,
                ORANGE,
            );
        }
        return;
    }
    for row in 0..3 {
        for bay in 0..4 {
            for lane in 0..4 {
                let base = Vec3::new(
                    -half + 6.0 + bay as f32 * (LONG + 1.4),
                    0.0,
                    -half + 7.0 + row as f32 * 22.0 + lane as f32 * (WIDE + 0.2),
                );
                let most = if gap < 90.0 { 4 } else { 5 };
                for level in 0..dice.below(most) {
                    let from = base + Vec3::Y * level as f32 * TALL;
                    container(
                        site,
                        frame,
                        from,
                        Vec3::new(LONG, TALL - 0.08, WIDE),
                        PAINTS[dice.below(PAINTS.len())],
                    );
                }
            }
        }
    }
}

fn container(site: &mut Site, frame: &Frame, from: Vec3, size: Vec3, paint: Color) {
    let made = &mut site.parts.made;
    made.block(frame, from, from + size, shade(paint, 0.85));
    if made.detail(2.0) < 0.5 {
        // Its rails are thinner than a line from there.
        return;
    }
    for rail in [0.0, size.y - 0.26] {
        made.block(
            frame,
            from + Vec3::new(-0.05, rail, -0.05),
            from + Vec3::new(size.x + 0.05, rail + 0.26, size.z + 0.05),
            paint,
        );
    }
}

/// A crane astride the quay, its boom out over the ships, everything lattice.
fn crane(site: &mut Site, edge: &Frame, dice: &mut Dice) {
    let paint = [TEAL, ORANGE, PALE][dice.below(3)];
    let made = &mut site.parts.made;
    let (x, tall) = (dice.range(-16.0, 16.0), 46.0);
    let at = |dx: f32, y: f32, z: f32| edge.point(Vec3::new(x + dx, y, z));
    for dx in [-9.0f32, 9.0] {
        for z in [-3.0f32, -25.0] {
            made.bar(&WORLD(), at(dx, 0.0, z), at(dx * 0.8, tall, z), 1.7, paint);
            made.bevelled_block(
                edge,
                Vec3::new(x + dx - 3.2, 0.0, z - 1.2),
                Vec3::new(x + dx + 3.2, 2.2, z + 1.2),
                0.3,
                DARK,
            );
        }
        made.bar(
            &WORLD(),
            at(dx * 0.95, 15.0, -3.0),
            at(dx * 0.95, 15.0, -25.0),
            1.3,
            paint,
        );
        made.bar(
            &WORLD(),
            at(dx * 0.95, 15.0, -3.0),
            at(dx * 0.8, tall, -25.0),
            0.8,
            paint,
        );
    }
    for z in [-3.0, -25.0] {
        made.bar(&WORLD(), at(-7.4, tall, z), at(7.4, tall, z), 1.5, paint);
        made.bar(&WORLD(), at(-9.0, 15.0, z), at(9.0, 15.0, z), 1.3, paint);
    }
    lattice(
        made,
        at(0.0, tall + 2.0, -46.0),
        at(0.0, tall + 2.0, 58.0),
        5.0,
        4.0,
        6.0,
        0.55,
        paint,
    );
    let top = at(0.0, tall + 25.0, -8.0);
    for dx in [-6.0f32, 6.0] {
        made.bar(&WORLD(), at(dx, tall, -3.0), top, 0.9, paint);
        made.bar(&WORLD(), at(dx, tall, -25.0), top, 0.7, paint);
    }
    for z in [54.0, 26.0, -44.0] {
        made.bar(&WORLD(), top, at(0.0, tall + 4.0, z), 0.32, DARK);
    }
    made.bevelled_block(
        edge,
        Vec3::new(x - 5.0, tall + 3.6, -40.0),
        Vec3::new(x + 5.0, tall + 10.0, -24.0),
        0.6,
        SLATE,
    );
    let trolley = dice.range(10.0, 44.0);
    made.bevelled_block(
        edge,
        Vec3::new(x - 2.4, tall - 2.6, trolley - 2.4),
        Vec3::new(x + 2.4, tall - 0.6, trolley + 2.4),
        0.3,
        ORANGE,
    );
    let hung = tall - dice.range(10.0, 26.0);
    for (dx, dz) in [(-2.0, -1.0), (2.0, -1.0), (2.0, 1.0), (-2.0, 1.0)] {
        made.bar(
            &WORLD(),
            at(dx, tall - 2.0, trolley + dz),
            at(dx, hung, trolley + dz),
            0.12,
            DARK,
        );
    }
    let paint = PAINTS[dice.below(PAINTS.len())];
    container(
        site,
        edge,
        Vec3::new(x - 7.0, hung - 3.4, trolley - 1.6),
        Vec3::new(14.0, 3.2, 3.2),
        paint,
    );
    let parts = &mut site.parts;
    parts.neon.block(
        edge,
        Vec3::new(x - 1.6, tall - 4.6, 3.0),
        Vec3::new(x + 1.6, tall - 2.4, 6.0),
        shade(LAMP, 0.7),
    );
    for z in [57.0, -46.0] {
        parts.neon.block(
            edge,
            Vec3::new(x - 0.6, tall + 5.2, z - 0.6),
            Vec3::new(x + 0.6, tall + 6.4, z + 0.6),
            RED_LIGHT,
        );
    }
    cone(
        &mut parts.glow,
        at(0.0, tall - 0.5, 14.0),
        at(0.0, 0.5, 14.0),
        1.0,
        14.0,
        shade(LAMP, 0.06),
    );
}

/// A container ship 200 m long, lying along `turn`.
pub fn vessel(site: &mut Site, at: Vec3, turn: f32, size: f32, dice: &mut Dice) {
    let frame = standing(at, turn);
    let hull = [NAVY, RUST, Color::srgb(0.13, 0.3, 0.34)][dice.below(3)];
    let long = 98.0 * size;
    // Half width at the waterline and at the deck, along the ship.
    let line = |share: f32, up: f32| {
        let bow = ((share - 0.72) / 0.28).max(0.0);
        let stern = ((0.1 - share) / 0.1).max(0.0);
        15.0 * size
            * (1.0 - bow.powf(2.0 - 0.5 * up) * (1.0 - 0.1 * up))
            * (1.0 - 0.3 * stern)
            * (0.86 + 0.14 * up)
    };
    const PIECES: usize = 18;
    let height =
        |share: f32, up: f32| (-3.0 + 15.0 * up + 5.0 * up * ((share - 0.8) / 0.2).max(0.0)) * size;
    let corner = |piece: usize, up: f32, side: f32| {
        let share = piece as f32 / PIECES as f32;
        let rake = 8.0 * up * ((share - 0.8) / 0.2).max(0.0) * size;
        frame.point(Vec3::new(
            -long + 2.0 * long * share + rake,
            height(share, up),
            side * line(share, up),
        ))
    };
    let inside = |piece: usize| {
        frame.point(Vec3::new(
            -long + 2.0 * long * (piece as f32 + 0.5) / PIECES as f32,
            4.0 * size,
            0.0,
        ))
    };
    let made = &mut site.parts.made;
    for piece in 0..PIECES {
        for (low, high, color) in [(0.0, 0.3, RUST), (0.3, 0.86, hull), (0.86, 1.0, PALE)] {
            for side in [-1.0f32, 1.0] {
                made.quad_facing_away(
                    [
                        corner(piece, low, side),
                        corner(piece + 1, low, side),
                        corner(piece + 1, high, side),
                        corner(piece, high, side),
                    ],
                    inside(piece),
                    color,
                );
            }
        }
        made.quad_facing_up(
            [
                corner(piece, 0.95, -1.0),
                corner(piece + 1, 0.95, -1.0),
                corner(piece + 1, 0.95, 1.0),
                corner(piece, 0.95, 1.0),
            ],
            SLATE,
        );
    }
    made.quad_facing_away(
        [
            corner(0, 0.0, -1.0),
            corner(0, 0.0, 1.0),
            corner(0, 1.0, 1.0),
            corner(0, 1.0, -1.0),
        ],
        inside(0),
        hull,
    );
    let deck = 11.6 * size;
    for bay in 0..9 {
        let x = -52.0 * size + bay as f32 * 15.0 * size;
        for lane in 0..7 {
            let z = (-11.6 + lane as f32 * 3.35) * size;
            if x > 58.0 * size && !(1..6).contains(&lane) {
                continue;
            }
            for level in 0..2 + dice.below(4) {
                container(
                    site,
                    &frame,
                    Vec3::new(x, deck + level as f32 * 3.4 * size, z),
                    Vec3::new(14.0, 3.3, 3.2) * size,
                    PAINTS[dice.below(PAINTS.len())],
                );
            }
        }
    }
    // The bridge, aft.
    let parts = &mut site.parts;
    let part = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * size;
    parts.windowed.block(
        &frame,
        part(-80.0, 11.0, -11.0),
        part(-66.0, 36.0, 11.0),
        PALE,
    );
    parts.made.bevelled_block(
        &frame,
        part(-81.0, 32.0, -17.0),
        part(-65.0, 34.0, 17.0),
        0.4,
        PALE,
    );
    parts.windowed.block(
        &frame,
        part(-78.0, 34.0, -9.0),
        part(-66.4, 38.0, 9.0),
        DARK,
    );
    parts.made.bevelled_block(
        &frame,
        part(-79.0, 38.0, -10.0),
        part(-65.6, 39.4, 10.0),
        0.4,
        PALE,
    );
    parts.made.bevelled_block(
        &frame,
        part(-92.0, 11.0, -4.0),
        part(-84.0, 34.0, 4.0),
        1.0,
        hull,
    );
    parts.made.block(
        &frame,
        part(-92.1, 27.0, -4.1),
        part(-83.9, 30.0, 4.1),
        ORANGE,
    );
    parts.made.bar(
        &frame,
        part(-72.0, 39.0, 0.0),
        part(-72.0, 50.0, 0.0),
        0.6 * size,
        STEEL,
    );
    parts.neon.block(
        &frame,
        part(-72.6, 50.0, -0.6),
        part(-71.4, 51.2, 0.6),
        RED_LIGHT,
    );
    parts.made.bar(
        &frame,
        part(94.0, 16.0, 0.0),
        part(94.0, 27.0, 0.0),
        0.6 * size,
        STEEL,
    );
    parts.neon.block(
        &frame,
        part(93.4, 27.0, -0.6),
        part(94.6, 28.2, 0.6),
        LAMP_COLD,
    );
}

/// A tug or a trawler.
fn boat(site: &mut Site, at: Vec3, turn: f32, size: f32, dice: &mut Dice) {
    let frame = standing(at, turn);
    let hull = PAINTS[dice.below(PAINTS.len())];
    let part = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * size;
    let parts = &mut site.parts;
    let ring = |y: f32, grow: f32| {
        [
            (-9.0, -2.6),
            (-9.6, 0.0),
            (-9.0, 2.6),
            (3.0, 3.4),
            (8.0, 2.0),
            (11.0, 0.0),
            (8.0, -2.0),
            (3.0, -3.4),
        ]
        .map(|(x, z)| frame.point(part(x * grow, y + 0.09 * x.max(0.0) * grow, z * grow)))
    };
    parts
        .made
        .prism(&ring(-1.0, 0.84), &ring(2.2, 1.0), DARK, hull);
    parts
        .windowed
        .block(&frame, part(-4.0, 2.0, -2.0), part(1.6, 7.0, 2.0), PALE);
    parts.made.bevelled_block(
        &frame,
        part(-4.6, 6.8, -2.5),
        part(2.2, 7.5, 2.5),
        0.2,
        ORANGE,
    );
    parts.made.bar(
        &frame,
        part(-2.0, 7.0, 0.0),
        part(-2.0, 13.0, 0.0),
        0.25,
        DARK,
    );
    parts
        .neon
        .block(&frame, part(-2.3, 13.0, -0.3), part(-1.7, 13.6, 0.3), LAMP);
    halo(
        &mut parts.glow,
        frame.point(part(-2.0, 13.3, 0.0)),
        3.4 * size,
        shade(LAMP, 0.16),
    );
}

fn buoy(site: &mut Site, at: Vec3, dice: &mut Dice) {
    let green = dice.below(2) == 0;
    let (paint, light) = if green {
        (TEAL, Color::linear_rgb(0.2, 2.2, 1.3))
    } else {
        (RUST, RED_LIGHT)
    };
    let parts = &mut site.parts;
    cylinder(
        &mut parts.made,
        at - Vec3::Y,
        at + Vec3::Y * 1.4,
        2.4,
        2.2,
        14,
        paint,
        paint,
    );
    lattice(
        &mut parts.made,
        at + Vec3::Y * 1.4,
        at + Vec3::Y * 7.0,
        2.4,
        0.9,
        1.9,
        0.16,
        paint,
    );
    parts.neon.block(
        &standing(at + Vec3::Y * 7.4, 0.0),
        Vec3::splat(-0.45),
        Vec3::splat(0.45),
        light,
    );
    halo(&mut parts.glow, at + Vec3::Y * 7.4, 5.0, shade(light, 0.14));
}

fn lighthouse(site: &mut Site, at: Vec3) {
    let mut dice = Dice::new(0x117E);
    for rock in 0..9 {
        let off = Vec2::from_angle(rock as f32 * 0.7) * 20.0;
        boulder(
            &mut site.parts.wild,
            at + Vec3::new(off.x, 0.0, off.y),
            Vec3::new(17.0, 9.0, 15.0),
            &mut dice,
            Color::srgb(0.3, 0.31, 0.36),
        );
    }
    let parts = &mut site.parts;
    for band in 0..7 {
        let (low, high) = (6.0 + band as f32 * 9.0, 15.0 + band as f32 * 9.0);
        let wide = |up: f32| 8.0 - up * 0.052;
        let paint = if band % 2 == 0 { PALE } else { RUST };
        cylinder(
            &mut parts.made,
            at + Vec3::Y * low,
            at + Vec3::Y * high,
            wide(low),
            wide(high),
            24,
            paint,
            paint,
        );
    }
    let top = at + Vec3::Y * 69.0;
    cylinder(
        &mut parts.made,
        top,
        top + Vec3::Y * 1.4,
        6.6,
        6.6,
        24,
        SLATE,
        SLATE,
    );
    cylinder(
        &mut parts.neon,
        top + Vec3::Y * 1.4,
        top + Vec3::Y * 6.6,
        3.0,
        3.0,
        16,
        LAMP,
        LAMP,
    );
    dome(&mut parts.made, top + Vec3::Y * 6.6, 4.2, 3.6, 20, RUST);
    halo(&mut parts.glow, top + Vec3::Y * 4.0, 30.0, shade(LAMP, 0.2));
    for turn in [0.6f32, 0.6 + TAU / 2.0] {
        let out = Vec3::new(turn.cos(), -0.02, turn.sin());
        cone(
            &mut parts.glow,
            top + Vec3::Y * 4.0 + out * 3.0,
            top + Vec3::Y * 4.0 + out * 420.0,
            2.0,
            30.0,
            shade(LAMP, 0.09),
        );
    }
}

/// A town across the water, its windows lit, `away` meters from the circuit.
pub fn skyline(site: &mut Site, away: f32, level: f32, tall: f32, dice: &mut Dice) {
    let (middle, half) = (site.middle(), (site.max - site.min) / 2.0 + away);
    let count = 190;
    for index in 0..count {
        let angle = TAU * index as f32 / count as f32;
        // Quarters with nothing but the sea between them.
        let dense = noise(Vec2::new(angle * 1.7 + 3.0, 1.0));
        if dense < -0.12 {
            continue;
        }
        let at = middle + Vec2::from_angle(angle) * half * dice.range(0.95, 1.12);
        let frame = standing(Vec3::new(at.x, level, at.y), angle);
        let high = tall * dice.range(0.25, 1.0) * (0.4 + dense.max(0.0) * 1.8);
        let half = Vec2::new(dice.range(14.0, 26.0), dice.range(14.0, 26.0));
        site.parts.windowed.block(
            &frame,
            Vec3::new(-half.x, -6.0, -half.y),
            Vec3::new(half.x, high, half.y),
            SLATE,
        );
        if dice.below(3) == 0 {
            site.parts.windowed.block(
                &frame,
                Vec3::new(-half.x * 0.5, high, -half.y * 0.5),
                Vec3::new(half.x * 0.5, high * 1.3, half.y * 0.5),
                SLATE,
            );
            site.parts.neon.block(
                &frame,
                Vec3::new(-1.0, high * 1.3, -1.0),
                Vec3::new(1.0, high * 1.3 + 2.0, 1.0),
                RED_LIGHT,
            );
        }
    }
}

/// Rigs at sea in the storm: decks on their legs, derricks, flares, turbines, a wreck.
pub fn storm(site: &mut Site) -> Surfaces {
    let yellow = Color::srgb(0.84, 0.6, 0.16);
    site.road(&Paint {
        road: Color::srgb(0.2, 0.225, 0.27),
        faint: Color::srgb(0.5, 0.54, 0.58),
        barrier: yellow,
        stripe: DARK,
        edge: STEEL,
        dark: DARK,
        plates: 0.18,
    });
    let level = site.lowest - 24.0;
    site.water(level, Color::srgb(0.05, 0.1, 0.125));
    // The road stands on lattices, as the rigs do.
    for distance in site.along(64.0, 9.0) {
        let point = site.track.point_at(distance);
        if [-0.6, 0.0, 0.6]
            .iter()
            .any(|share| site.over_another(distance, share * point.half_width))
        {
            continue;
        }
        let tops = [-0.62f32, 0.62].map(|side| site.beside(&point, side * point.half_width, -1.4));
        for top in tops {
            lattice(
                &mut site.parts.made,
                top.with_y(level - 6.0),
                top,
                7.0,
                4.4,
                8.0,
                0.75,
                STEEL,
            );
            cylinder(
                &mut site.parts.made,
                top.with_y(level - 6.0),
                top.with_y(level + 5.0),
                3.0,
                3.0,
                12,
                yellow,
                yellow,
            );
        }
        lattice(
            &mut site.parts.made,
            tops[0] - Vec3::Y * 4.0,
            tops[1] - Vec3::Y * 4.0,
            4.0,
            4.0,
            6.0,
            0.5,
            STEEL,
        );
    }
    site.lamps(76.0, 9.0, DARK, LAMP);
    for distance in site.along(480.0, 210.0) {
        let light = shade(zone_neon(site.track, distance), 1.9);
        portal(site, distance, yellow, STEEL, light);
    }
    let mut dice = Dice::new(0x5709);
    for (index, place) in site
        .places(0x916, 300.0, 74.0, 480.0)
        .into_iter()
        .enumerate()
    {
        site.stand_away(place.gap);
        let at = Vec3::new(place.at.x, level, place.at.y);
        if index % 4 == 3 {
            vessel(site, at, dice.range(0.0, TAU), 0.8, &mut dice);
        } else {
            rig(
                site,
                at,
                place.road + dice.range(-6.0, 14.0),
                dice.range(0.0, TAU),
                yellow,
                &mut dice,
            );
        }
    }
    site.stand_away(0.0);
    // Turbines in rows, out where the sea is deep.
    for place in site.places(0x7B1E, 270.0, 130.0, 1000.0) {
        site.stand_away(place.gap);
        if dice.below(5) < 2 {
            continue;
        }
        let foot = Vec3::new(place.at.x, level, place.at.y);
        cylinder(
            &mut site.parts.made,
            foot - Vec3::Y * 4.0,
            foot + Vec3::Y * 12.0,
            5.0,
            4.6,
            14,
            yellow,
            yellow,
        );
        turbine(site, foot, dice.range(95.0, 135.0), 2.3, &mut dice);
    }
    site.stand_away(0.0);
    for place in site.places(0xB0A8, 120.0, 12.0, 400.0) {
        if dice.below(3) == 0 {
            buoy(site, Vec3::new(place.at.x, level, place.at.y), &mut dice);
        }
    }
    Surfaces {
        road_finish: Vec3::new(0.16, 1.0, 0.34),
        wet: 0.1,
        windows: 0.8,
        waves: Vec4::new(0.34, 42.0, 1.7, 0.0),
        water_rough: 0.14,
        ..default()
    }
}

/// An oil rig: four legs, two decks, a derrick, a crane, a flare burning off the side.
fn rig(site: &mut Site, at: Vec3, deck: f32, turn: f32, paint: Color, dice: &mut Dice) {
    let foot = standing(at, turn);
    let up = deck - at.y;
    let half = 27.0;
    let parts = &mut site.parts;
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let leg = |y: f32, grow: f32| {
            foot.point(Vec3::new(x * half * 0.78 * grow, y, z * half * 0.78 * grow))
        };
        cylinder(
            &mut parts.made,
            leg(-6.0, 1.12),
            leg(up, 1.0),
            4.2,
            3.6,
            16,
            shade(paint, 0.7),
            paint,
        );
        cylinder(
            &mut parts.made,
            leg(-2.0, 1.12),
            leg(3.0, 1.12),
            5.2,
            5.2,
            16,
            RUST,
            RUST,
        );
    }
    for level in [0.35f32, 0.7] {
        let y = up * level;
        for (a, b) in [
            ((-1.0, -1.0), (1.0, -1.0)),
            ((1.0, -1.0), (1.0, 1.0)),
            ((1.0, 1.0), (-1.0, 1.0)),
            ((-1.0, 1.0), (-1.0, -1.0)),
        ] {
            let to = |(x, z): (f32, f32), y: f32| Vec3::new(x * half * 0.8, y, z * half * 0.8);
            parts.made.bar(&foot, to(a, y), to(b, y), 1.1, STEEL);
            parts
                .made
                .bar(&foot, to(a, y), to(b, y + up * 0.3), 0.8, STEEL);
        }
    }
    let frame = standing(at.with_y(deck), turn);
    parts.made.bevelled_block(
        &frame,
        Vec3::new(-half, -1.0, -half),
        Vec3::new(half, 2.0, half),
        0.5,
        SLATE,
    );
    parts.made.bevelled_block(
        &frame,
        Vec3::new(-half, 11.0, -half),
        Vec3::new(half * 0.4, 12.6, half),
        0.4,
        SLATE,
    );
    parts.windowed.block(
        &frame,
        Vec3::new(-half + 2.0, 2.0, -half + 3.0),
        Vec3::new(-4.0, 11.0, half - 3.0),
        STEEL,
    );
    parts.windowed.block(
        &frame,
        Vec3::new(-half + 3.0, 12.6, -half + 4.0),
        Vec3::new(-10.0, 24.0, 4.0),
        PALE,
    );
    // Rails, lamps and pipes along the decks.
    for side in 0..4 {
        let turned = Frame::new(
            at.with_y(deck),
            foot.point(Quat::from_rotation_y(side as f32 * TAU / 4.0) * Vec3::X) - at,
            foot.point(Quat::from_rotation_y(side as f32 * TAU / 4.0) * Vec3::Z) - at,
        );
        parts.made.bar(
            &turned,
            Vec3::new(-half, 3.4, half),
            Vec3::new(half, 3.4, half),
            0.16,
            paint,
        );
        parts.made.bar(
            &turned,
            Vec3::new(-half, 0.4, half + 0.8),
            Vec3::new(half, 0.4, half + 0.8),
            0.9,
            ORANGE,
        );
        for lamp in 0..4 {
            let x = -half + 7.0 + lamp as f32 * 13.4;
            parts.neon.block(
                &turned,
                Vec3::new(x - 1.0, -0.5, half + 0.1),
                Vec3::new(x + 1.0, 0.2, half + 0.5),
                LAMP,
            );
        }
    }
    let derrick = frame.point(Vec3::new(13.0, 2.0, 8.0));
    lattice(
        &mut parts.made,
        derrick,
        derrick + Vec3::Y * 62.0,
        14.0,
        3.4,
        7.0,
        0.7,
        paint,
    );
    parts.made.bevelled_block(
        &standing(derrick + Vec3::Y * 62.0, turn),
        Vec3::new(-3.0, 0.0, -3.0),
        Vec3::new(3.0, 3.0, 3.0),
        0.4,
        RUST,
    );
    parts.neon.block(
        &standing(derrick + Vec3::Y * 65.6, turn),
        Vec3::splat(-0.8),
        Vec3::splat(0.8),
        RED_LIGHT,
    );
    halo(
        &mut parts.glow,
        derrick + Vec3::Y * 65.6,
        9.0,
        shade(RED_LIGHT, 0.14),
    );
    // The flare.
    let tip = frame.point(Vec3::new(half + 32.0, 34.0, -half * 0.6));
    lattice(
        &mut parts.made,
        frame.point(Vec3::new(half - 2.0, 1.0, -half * 0.6)),
        tip,
        5.0,
        1.8,
        5.0,
        0.4,
        STEEL,
    );
    let lean = Vec3::new(5.0, 0.0, 2.0);
    horn(
        &mut parts.neon,
        &[
            tip,
            tip + Vec3::Y * 5.0 + lean * 0.3,
            tip + Vec3::Y * 11.0 + lean,
            tip + Vec3::Y * 17.0 + lean * 2.0,
        ],
        |share| 2.6 * (1.0 - share) * (0.4 + 2.4 * share) + 0.02,
        8,
        |share| blend(LAMP, Color::linear_rgb(1.6, 0.35, 0.06), share),
    );
    halo(
        &mut parts.glow,
        tip + Vec3::Y * 8.0 + lean * 0.6,
        34.0,
        Color::linear_rgb(0.42, 0.18, 0.05),
    );
    // A pad for what flies in.
    let pad = frame.point(Vec3::new(-half - 4.0, 25.0, -half + 6.0));
    cylinder(
        &mut parts.made,
        pad,
        pad + Vec3::Y * 1.2,
        11.0,
        12.0,
        24,
        STEEL,
        TEAL,
    );
    for lamp in 0..8 {
        let out = Vec2::from_angle(TAU * lamp as f32 / 8.0) * 11.4;
        parts.neon.block(
            &standing(pad + Vec3::new(out.x, 1.6, out.y), 0.0),
            Vec3::splat(-0.3),
            Vec3::splat(0.3),
            LAMP_COLD,
        );
    }
    let post = frame.point(Vec3::new(2.0, 12.0, -14.0));
    cylinder(
        &mut parts.made,
        post - Vec3::Y * 10.0,
        post + Vec3::Y * 9.0,
        1.7,
        1.5,
        12,
        ORANGE,
        ORANGE,
    );
    let reach = Vec2::from_angle(dice.range(0.0, TAU)) * 34.0;
    lattice(
        &mut parts.made,
        post + Vec3::Y * 8.0,
        post + Vec3::new(reach.x, 27.0, reach.y),
        2.2,
        0.8,
        3.0,
        0.24,
        ORANGE,
    );
}
