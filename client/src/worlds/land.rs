//! The worlds with ground under the road: the forest of giants, the canyon, the mountain top and
//! the valley of the dam.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::Surfaces;
use super::kit::*;
use crate::dice::Dice;
use crate::geometry::Frame;
use crate::palette::zone_neon;
use crate::track::course::Paint;
use crate::track::lab::RoadKind;

const WORLD: fn() -> Frame = || Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Mountains: ridges where noise crosses zero.
fn ridges(at: Vec2, size: f32) -> f32 {
    let (mut sum, mut share, mut scale) = (0.0, 0.55, 1.0 / size);
    for octave in 0..4 {
        let ridge = 1.0 - noise(at * scale + octave as f32 * 31.7).abs() * 1.9;
        sum += share * ridge.max(0.0).powi(2);
        share *= 0.48;
        scale *= 2.1;
    }
    sum
}

/// A forest of giant trees: houses hung on their trunks, bridges from one to the next, lanterns.
pub fn forest(site: &mut Site) -> Surfaces {
    let bark = Color::srgb(0.42, 0.25, 0.2);
    let (deep, tip) = (Color::srgb(0.07, 0.17, 0.16), Color::srgb(0.24, 0.46, 0.34));
    let earth = Color::srgb(0.24, 0.21, 0.2);
    site.road(&Paint {
        road: Color::srgb(0.23, 0.25, 0.29),
        faint: Color::srgb(0.46, 0.5, 0.5),
        barrier: Color::srgb(0.4, 0.26, 0.2),
        stripe: Color::srgb(0.86, 0.68, 0.4),
        edge: Color::srgb(0.62, 0.5, 0.4),
        dark: Color::srgb(0.13, 0.11, 0.12),
        plates: 0.0,
    });
    let bounds = (site.min, site.max);
    site.terrain(
        18.0,
        360.0,
        3.5,
        20.0,
        0.55,
        |at, road, _| {
            let off = (at - at.clamp(bounds.0, bounds.1)).length();
            road - 6.0
                + rough(at, 230.0, 4) * 62.0
                + smooth(150.0, 1500.0, off) * 260.0 * ridges(at, 900.0)
        },
        |at, slope, _| {
            let patch = 0.5 + 0.5 * noise(Vec2::new(at.x, at.z) / 34.0);
            blend(earth, Color::srgb(0.2, 0.2, 0.17), patch * slope)
        },
    );
    let water = site.lowest - 13.0;
    site.water(water, Color::srgb(0.06, 0.13, 0.15));
    site.columns(
        74.0,
        2.4,
        |site, at| site.floor(at),
        Color::srgb(0.42, 0.4, 0.4),
    );
    site.lamps(88.0, 9.0, Color::srgb(0.2, 0.15, 0.14), LAMP);

    let mut dice = Dice::new(0xF0E5);
    // The giants, those near the road with every bough, the far ones simpler.
    let mut giants: Vec<(Vec3, f32, f32)> = Vec::new();
    for place in site.places(0x5E40, 50.0, 13.0, 330.0) {
        site.stand_away(place.gap);
        let foot = Vec3::new(place.at.x, site.floor(place.at) - 1.0, place.at.y);
        if foot.y < water {
            continue;
        }
        let near = place.gap < 90.0;
        let giant = dice.below(5) < 2 && place.gap > 16.0;
        let tall = if giant {
            dice.range(92.0, 138.0)
        } else {
            dice.range(38.0, 74.0)
        };
        let trunk = if giant { tall * 0.043 } else { tall * 0.018 };
        // A giant's crown opens over the road, higher than anything flies.
        let kind = Conifer {
            trunk,
            bare: if giant { 0.46 } else { 0.2 },
            wide: if giant {
                tall * 0.155
            } else {
                (tall * 0.19).min(place.gap - 1.0)
            },
            tiers: if near { 10 } else { 6 },
            boughs: if near { 8 } else { 6 },
            bark,
            deep,
            tip: blend(tip, Color::srgb(0.42, 0.5, 0.3), dice.range(0.0, 0.5)),
        };
        conifer(&mut site.parts, foot, tall, &kind, &mut dice);
        if giant && place.gap < 120.0 {
            giants.push((foot, trunk, tall));
        }
    }
    site.stand_away(0.0);
    tree_houses(site, &giants, &mut dice);
    for place in site.places(0xFE21, 13.0, 4.0, 46.0) {
        site.stand_away(place.gap);
        let at = Vec3::new(place.at.x, site.floor(place.at), place.at.y);
        if at.y < water {
            continue;
        }
        match dice.below(7) {
            0 => {
                let size = dice.range(1.2, 5.0);
                let stretch = Vec3::new(1.2, dice.range(0.6, 1.0), 1.0) * size;
                boulder(
                    &mut site.parts.wild,
                    at,
                    stretch,
                    &mut dice,
                    Color::srgb(0.36, 0.37, 0.4),
                );
            }
            1 | 2 => {}
            _ => {
                let size = dice.range(1.6, 3.6);
                fern(
                    &mut site.parts,
                    at,
                    size,
                    &mut dice,
                    Color::srgb(0.08, 0.2, 0.16),
                    Color::srgb(0.32, 0.56, 0.36),
                );
            }
        }
    }
    site.stand_away(0.0);
    fallen(site, bark, &mut dice);
    // The sun coming down between the crowns.
    let sun = site.look.sun.normalize();
    for place in site.places(0x5A95, 120.0, -40.0, 60.0) {
        site.stand_away(place.gap);
        if dice.below(3) > 0 {
            continue;
        }
        let foot = Vec3::new(place.at.x, site.floor(place.at), place.at.y);
        let light = shade(site.look.sunlight, dice.range(0.025, 0.055));
        cone(
            &mut site.parts.glow,
            foot + sun * 190.0,
            foot + sun * 14.0,
            5.0,
            13.0,
            light,
        );
    }
    site.stand_away(0.0);
    Surfaces {
        grain: 1.3,
        cover: Color::srgb(0.17, 0.29, 0.19),
        covered: 0.85,
        windows: 0.95,
        waves: Vec4::new(0.05, 14.0, 0.6, 0.0),
        ..default()
    }
}

/// Houses around the trunks of the giants beside the road, and bridges between neighbors.
fn tree_houses(site: &mut Site, giants: &[(Vec3, f32, f32)], dice: &mut Dice) {
    let wood = Color::srgb(0.5, 0.33, 0.24);
    let roof = Color::srgb(0.17, 0.24, 0.3);
    let mut decks: Vec<(Vec3, f32)> = Vec::new();
    for (index, (foot, trunk, _)) in giants.iter().enumerate() {
        if index % 3 != 0 {
            continue;
        }
        let near = site.near(Vec2::new(foot.x, foot.z));
        let deck = near.height.max(foot.y) + dice.range(20.0, 34.0);
        let wide = trunk + 5.0;
        if near.gap < wide + 4.0 {
            continue;
        }
        let at = foot.with_y(deck);
        let parts = &mut site.parts;
        cylinder(
            &mut parts.made,
            at - Vec3::Y * 5.0,
            at - Vec3::Y * 0.5,
            trunk * 0.95,
            wide,
            14,
            shade(wood, 0.6),
            wood,
        );
        cylinder(
            &mut parts.made,
            at - Vec3::Y * 0.5,
            at,
            wide + 0.4,
            wide + 0.4,
            14,
            wood,
            wood,
        );
        cylinder(
            &mut parts.windowed,
            at,
            at + Vec3::Y * 7.6,
            trunk + 2.6,
            trunk + 2.6,
            10,
            wood,
            wood,
        );
        cylinder(
            &mut parts.made,
            at + Vec3::Y * 7.4,
            at + Vec3::Y * 12.5,
            trunk + 5.2,
            trunk * 0.9,
            14,
            roof,
            shade(roof, 1.3),
        );
        for post in 0..10 {
            let angle = TAU * post as f32 / 10.0;
            let out = Vec3::new(angle.cos(), 0.0, angle.sin()) * wide;
            parts
                .made
                .bar(&WORLD(), at + out, at + out + Vec3::Y * 1.3, 0.16, wood);
            if post % 5 == 0 {
                let lamp = at + out * 1.04 + Vec3::Y * 6.2;
                parts.neon.block(
                    &standing(lamp, angle),
                    Vec3::splat(-0.45),
                    Vec3::splat(0.45),
                    LAMP,
                );
                halo(&mut parts.glow, lamp, 5.0, shade(LAMP, 0.16));
            }
        }
        for (other, reach) in &decks {
            let (a, b) = (at, *other);
            let far = a.distance(b);
            if far > 110.0 || (a.y - b.y).abs() > 14.0 {
                continue;
            }
            let along = (b - a).with_y(0.0).normalize();
            let (from, to) = (a + along * wide, b - along * *reach);
            // Never lower over a road than a hop goes.
            let clear = (0..=8).all(|step| {
                let at = from.lerp(to, step as f32 / 8.0);
                let near = site.near(Vec2::new(at.x, at.z));
                near.gap > 4.0 || at.y - far * 0.05 > near.height + CLEAR + 4.0
            });
            if clear {
                walkway(
                    &mut site.parts,
                    from,
                    to,
                    2.2,
                    far * 0.05,
                    wood,
                    shade(wood, 1.4),
                );
            }
        }
        decks.push((at, wide));
    }
}

/// Giants fallen across the road, on the rocks that stopped them.
fn fallen(site: &mut Site, bark: Color, dice: &mut Dice) {
    for distance in site.along(1500.0, 620.0) {
        let (frame, half) = site.frame(distance);
        let (a, b) = (
            frame.point(Vec3::new(-10.0, CLEAR + 9.0, half + 34.0)),
            frame.point(Vec3::new(12.0, CLEAR + 5.0, -half - 30.0)),
        );
        if site.near(Vec2::new(a.x, a.z)).gap < 12.0 || site.near(Vec2::new(b.x, b.z)).gap < 12.0 {
            continue;
        }
        cylinder(&mut site.parts.wild, a, b, 5.6, 4.4, 16, bark, bark);
        for step in 0..26 {
            let share = step as f32 / 26.0;
            let at = a.lerp(b, share) + Vec3::Y * 4.4;
            fern(
                &mut site.parts,
                at,
                dice.range(1.4, 2.8),
                dice,
                Color::srgb(0.08, 0.2, 0.15),
                Color::srgb(0.32, 0.55, 0.34),
            );
        }
        for end in [a, b] {
            let floor = site.floor(Vec2::new(end.x, end.z));
            let tall = end.y - floor;
            boulder(
                &mut site.parts.wild,
                Vec3::new(end.x, floor + tall * 0.4, end.z),
                Vec3::new(11.0, tall * 0.56, 11.0),
                dice,
                Color::srgb(0.4, 0.4, 0.43),
            );
        }
    }
}

/// A canyon late in the day: beds of rock, arches over the road, a river at the bottom.
pub fn canyon(site: &mut Site) -> Surfaces {
    let rock = Color::srgb(0.66, 0.4, 0.32);
    let pale = Color::srgb(0.78, 0.58, 0.46);
    site.road(&Paint {
        road: Color::srgb(0.27, 0.27, 0.31),
        faint: Color::srgb(0.52, 0.5, 0.5),
        barrier: Color::srgb(0.2, 0.42, 0.5),
        stripe: PALE,
        edge: Color::srgb(0.72, 0.74, 0.78),
        dark: Color::srgb(0.13, 0.13, 0.17),
        plates: 0.0,
    });
    let bounds = (site.min, site.max);
    // The plateau stands in steps, each cliff as far from the road as the noise pushes it.
    let high = site.highest;
    let step = move |at: Vec2, road: f32, gap: f32| {
        let pushed = gap + rough(at, 150.0, 3) * 74.0;
        let floor = road - 14.0 + rough(at, 90.0, 3) * 9.0;
        let mut height = floor;
        for (from, rise) in [(34.0, 26.0), (74.0, 38.0), (150.0, 44.0), (300.0, 52.0)] {
            height += rise * smooth(from, from + 15.0, pushed);
        }
        let off = (at - at.clamp(bounds.0, bounds.1)).length();
        let far = high + 120.0 + ridges(at, 700.0) * 90.0;
        height.lerp(
            far.max(height),
            smooth(150.0, 700.0, off) * smooth(-0.1, 0.25, noise(at / 480.0)),
        )
    };
    site.terrain(14.0, 330.0, 4.0, 14.0, 3.2, step, |at, slope, _| {
        let sand = 0.5 + 0.5 * noise(Vec2::new(at.x, at.z) / 60.0);
        let cliff = blend(rock, pale, 0.5 + 0.5 * noise(Vec2::new(at.y / 17.0, 3.3)));
        blend(
            cliff,
            blend(
                Color::srgb(0.7, 0.52, 0.42),
                Color::srgb(0.6, 0.45, 0.4),
                sand,
            ),
            smooth(0.7, 0.95, slope),
        )
    });
    let water = site.lowest - 15.0;
    site.water(water, Color::srgb(0.08, 0.24, 0.28));
    site.columns(
        66.0,
        2.8,
        |site, at| site.floor(at),
        Color::srgb(0.6, 0.46, 0.4),
    );
    site.lamps(130.0, 10.0, SLATE, LAMP);

    let mut dice = Dice::new(0xCA27);
    // Arches the wind left.
    for (index, distance) in site.along(720.0, 330.0).into_iter().enumerate() {
        let lean = dice.range(-14.0, 14.0);
        let (frame, half) = site.frame(distance);
        let reach = half + 26.0;
        let top = CLEAR + 16.0 + (index % 3) as f32 * 9.0;
        const PIECES: usize = 22;
        const SIDES: usize = 11;
        let points: Vec<(Vec3, f32)> = (0..=PIECES)
            .map(|piece| {
                let angle = PI * piece as f32 / PIECES as f32;
                let across = angle.cos();
                let out = across.signum() * across.abs().powf(0.7) * reach;
                let up = -30.0 + (top + 30.0) * angle.sin().powf(0.75);
                let thick = 9.0
                    + 9.0 * across.abs().powi(2)
                    + 2.0 * noise(Vec2::new(piece as f32 * 0.8, distance));
                (
                    frame.point(Vec3::new(lean * across, up + thick * 0.4, out)),
                    thick,
                )
            })
            .collect();
        let ring = |piece: usize, side: usize| {
            let (at, thick) = points[piece];
            let axis =
                (points[(piece + 1).min(PIECES)].0 - points[piece.saturating_sub(1)].0).normalize();
            let u = frame.point(Vec3::X) - frame.point(Vec3::ZERO);
            let v = axis.cross(u).normalize();
            let angle = TAU * (side % SIDES) as f32 / SIDES as f32;
            let push = 1.0
                + 0.24
                    * noise(Vec2::new(
                        piece as f32 * 0.9,
                        (side % SIDES) as f32 * 1.4 + distance,
                    ));
            at + (u * angle.cos() * 0.85 + v * angle.sin()) * thick * push
        };
        for piece in 0..PIECES {
            for side in 0..SIDES {
                site.parts.wild.quad_facing_away(
                    [
                        ring(piece, side),
                        ring(piece, side + 1),
                        ring(piece + 1, side + 1),
                        ring(piece + 1, side),
                    ],
                    (points[piece].0 + points[piece + 1].0) / 2.0,
                    blend(
                        rock,
                        pale,
                        0.5 + 0.4 * noise(Vec2::new(piece as f32, side as f32 * 0.5)),
                    ),
                );
            }
        }
        // A line of light along its belly, the color of the zone.
        let light = shade(zone_neon(site.track, distance), 1.6);
        let belly: Vec<Vec3> = points[5..=PIECES - 5]
            .iter()
            .map(|(at, thick)| *at - Vec3::Y * (thick * 1.18))
            .collect();
        pipe(&mut site.parts.neon, &belly, 0.24, 4, light);
    }
    // Needles and blocks.
    for place in site.places(0x9EED, 64.0, 24.0, 300.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at);
        let at = Vec3::new(place.at.x, floor, place.at.y);
        if floor < water + 1.0 {
            continue;
        }
        match dice.below(6) {
            0 => {
                let wide = dice.range(5.0, 11.0).min(place.gap * 0.4);
                let tall = dice.range(28.0, 74.0);
                needle(site, at, wide, tall, &mut dice, rock, pale);
            }
            1 | 2 => {
                let size = dice.range(2.0, 7.0);
                boulder(
                    &mut site.parts.wild,
                    at,
                    Vec3::new(1.2, 0.8, 1.0) * size,
                    &mut dice,
                    rock,
                );
            }
            3 => {
                let size = dice.range(1.4, 2.6);
                fern(
                    &mut site.parts,
                    at,
                    size,
                    &mut dice,
                    Color::srgb(0.16, 0.22, 0.2),
                    Color::srgb(0.5, 0.56, 0.42),
                );
            }
            _ => {}
        }
    }
    site.stand_away(0.0);
    dwellings(site, &mut dice);
    masts(site, 520.0, 46.0, &mut dice);
    Surfaces {
        grain: 1.5,
        beds: 0.85,
        cover: Color::srgb(0.7, 0.54, 0.44),
        covered: 0.35,
        windows: 0.7,
        waves: Vec4::new(0.08, 12.0, 1.4, 0.0),
        ..default()
    }
}

/// A needle of rock: slabs piled up, each a little out of line.
fn needle(
    site: &mut Site,
    at: Vec3,
    wide: f32,
    tall: f32,
    dice: &mut Dice,
    low: Color,
    high: Color,
) {
    const SIDES: usize = 9;
    let slabs = 7;
    let turn = dice.range(0.0, TAU);
    let mut shares: Vec<f32> = (0..=slabs)
        .map(|slab| 1.0 - 0.5 * slab as f32 / slabs as f32 + dice.range(-0.13, 0.13))
        .collect();
    shares[slabs] *= 0.7;
    let ring = |slab: usize, grow: f32| -> Vec<Vec3> {
        (0..SIDES)
            .map(|side| {
                let angle = turn + TAU * side as f32 / SIDES as f32;
                let push = 1.0 + 0.2 * noise(Vec2::new(side as f32 * 1.3, turn * 10.0));
                at + Vec3::new(angle.cos(), 0.0, angle.sin()) * wide * shares[slab] * push * grow
                    + Vec3::Y * (tall * slab as f32 / slabs as f32 - 3.0)
            })
            .collect()
    };
    for slab in 0..slabs {
        let tone = blend(low, high, dice.range(0.0, 1.0));
        site.parts.wild.prism(
            &ring(slab, 1.0),
            &ring(slab + 1, 1.1),
            shade(tone, 0.85),
            tone,
        );
    }
}

/// Houses let into the cliffs, stairs of lit rooms.
fn dwellings(site: &mut Site, dice: &mut Dice) {
    let clay = Color::srgb(0.7, 0.5, 0.4);
    for place in site.places(0xD3E1, 150.0, 40.0, 130.0) {
        site.stand_away(place.gap);
        if dice.below(3) > 0 {
            continue;
        }
        let turn = dice.range(0.0, TAU);
        for room in 0..dice.below(5) + 4 {
            let off = Vec2::from_angle(turn) * room as f32 * 9.0
                + Vec2::new(dice.range(-5.0, 5.0), dice.range(-5.0, 5.0));
            let at = place.at + off;
            if site.near(at).gap < 20.0 {
                continue;
            }
            let frame = standing(Vec3::new(at.x, site.floor(at), at.y), turn);
            let (half, tall) = (
                Vec2::new(dice.range(4.0, 7.0), dice.range(4.0, 6.0)),
                dice.range(6.0, 15.0),
            );
            tower(&mut site.parts, &frame, half, tall, clay, shade(clay, 1.2));
        }
    }
    site.stand_away(0.0);
}

/// Wind turbines, three blades each.
pub fn turbine(site: &mut Site, foot: Vec3, tall: f32, turn: f32, dice: &mut Dice) {
    let made = &mut site.parts.made;
    let hub = foot + Vec3::Y * tall;
    cylinder(
        made,
        foot - Vec3::Y * 8.0,
        hub,
        tall * 0.032,
        tall * 0.018,
        14,
        PALE,
        PALE,
    );
    let frame = standing(hub, turn);
    let nose = frame.point(Vec3::new(tall * 0.05, 0.0, 0.0));
    made.bevelled_block(
        &frame,
        Vec3::new(-tall * 0.06, -tall * 0.018, -tall * 0.018),
        Vec3::new(tall * 0.035, tall * 0.018, tall * 0.018),
        tall * 0.006,
        PALE,
    );
    cylinder(
        made,
        frame.point(Vec3::new(tall * 0.035, 0.0, 0.0)),
        nose,
        tall * 0.02,
        tall * 0.006,
        12,
        ORANGE,
        PALE,
    );
    let roll = dice.range(0.0, TAU);
    for blade in 0..3 {
        let angle = roll + TAU * blade as f32 / 3.0;
        let out = frame.point(Vec3::new(0.0, angle.sin(), angle.cos())) - hub;
        let across = frame.point(Vec3::new(0.35, angle.cos(), -angle.sin())) - hub;
        let root = frame.point(Vec3::new(tall * 0.042, 0.0, 0.0));
        let long = tall * 0.56;
        let at = |share: f32, side: f32| {
            let wide = tall * (0.05 * (1.0 - share) + 0.01) * if share < 0.1 { 0.4 } else { 1.0 };
            root + out * long * share + across.normalize() * wide * side
        };
        let facing = frame.point(Vec3::X) - hub;
        for (from, to) in [(0.0, 0.14), (0.14, 0.5), (0.5, 1.0)] {
            let quad = [at(from, -0.3), at(from, 0.7), at(to, 0.7), at(to, -0.3)];
            let color = if to == 1.0 {
                blend(PALE, ORANGE, 0.12)
            } else {
                PALE
            };
            made.quad(quad, facing, color);
            made.quad(quad.map(|corner| corner - facing * 0.3), -facing, color);
        }
    }
    site.parts.neon.block(
        &frame,
        Vec3::new(-1.0, tall * 0.018, -0.7),
        Vec3::new(0.4, tall * 0.018 + 1.4, 0.7),
        RED_LIGHT,
    );
}

/// Turbines on the high ground, one to every `apart` meters.
fn masts(site: &mut Site, apart: f32, tall: f32, dice: &mut Dice) {
    for place in site.places(0x711B, apart, 90.0, 420.0) {
        site.stand_away(place.gap);
        let foot = Vec3::new(place.at.x, site.floor(place.at), place.at.y);
        turbine(site, foot, tall * dice.range(1.4, 2.2), 0.8, dice);
    }
    site.stand_away(0.0);
}

fn snowy_pine() -> Conifer {
    Conifer {
        trunk: 0.7,
        bare: 0.12,
        wide: 6.0,
        tiers: 8,
        boughs: 8,
        bark: Color::srgb(0.27, 0.2, 0.2),
        deep: Color::srgb(0.09, 0.17, 0.2),
        tip: Color::srgb(0.74, 0.8, 0.88),
    }
}

/// The top of a mountain at first light: snow, chalets, cable cars, an observatory.
pub fn summit(site: &mut Site) -> Surfaces {
    let rock = Color::srgb(0.36, 0.37, 0.44);
    site.road(&Paint {
        road: Color::srgb(0.32, 0.35, 0.42),
        faint: Color::srgb(0.6, 0.66, 0.74),
        barrier: Color::srgb(0.7, 0.24, 0.2),
        stripe: PALE,
        edge: Color::srgb(0.86, 0.9, 0.95),
        dark: Color::srgb(0.14, 0.15, 0.2),
        plates: 0.0,
    });
    let bounds = (site.min, site.max);
    site.terrain(
        17.0,
        340.0,
        4.0,
        15.0,
        1.5,
        |at, road, gap| {
            let off = (at - at.clamp(bounds.0, bounds.1)).length();
            let crags = (ridges(at, 260.0) - 0.42) * 130.0 * smooth(10.0, 130.0, gap);
            let valley = smooth(60.0, 700.0, off) * 240.0;
            let peaks = smooth(500.0, 1500.0, off) * ridges(at + 400.0, 1300.0) * 900.0;
            road - 7.0 + rough(at, 80.0, 3) * 14.0 + crags - valley + peaks
        },
        |at, _, _| {
            blend(
                rock,
                Color::srgb(0.44, 0.42, 0.46),
                0.5 + 0.5 * noise(Vec2::new(at.x + at.y, at.z) / 46.0),
            )
        },
    );
    site.columns(
        62.0,
        2.2,
        |site, at| site.floor(at),
        Color::srgb(0.46, 0.49, 0.56),
    );
    site.lamps(96.0, 8.0, Color::srgb(0.16, 0.18, 0.24), LAMP);
    let mut dice = Dice::new(0x5A07);
    for place in site.places(0x91E5, 25.0, 9.0, 210.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at);
        let steep = (site.floor(place.at + Vec2::X * 8.0) - floor).abs()
            + (site.floor(place.at + Vec2::Y * 8.0) - floor).abs();
        let at = Vec3::new(place.at.x, floor, place.at.y);
        // Woods in some places and none in others.
        if steep < 9.0 && noise(place.at / 170.0) > -0.15 && dice.below(3) > 0 {
            let tall = dice.range(12.0, 27.0);
            let near = place.gap < 60.0;
            let kind = Conifer {
                trunk: tall * 0.026,
                wide: (tall * 0.27).min(place.gap - 2.0),
                tiers: if near { 9 } else { 6 },
                boughs: if near { 8 } else { 6 },
                ..snowy_pine()
            };
            conifer(&mut site.parts, at, tall, &kind, &mut dice);
        } else if dice.below(4) == 0 {
            let size = dice.range(2.0, 8.0);
            boulder(
                &mut site.parts.wild,
                at,
                Vec3::new(1.0, 1.2, 1.1) * size,
                &mut dice,
                rock,
            );
        }
    }
    site.stand_away(0.0);
    for place in site.places(0xC4A1, 120.0, 22.0, 110.0) {
        if dice.below(2) == 0 {
            chalet(site, place.at, dice.range(0.0, TAU), &mut dice);
        }
    }
    // Peaks all round, over the road at its highest.
    for place in site.places(0x9EA2, 330.0, 230.0, 700.0) {
        let wide = dice.range(210.0, 330.0).min((place.gap - 30.0) * 0.9);
        let foot = site.floor(place.at).min(place.road) - 30.0;
        let top = place.road + dice.range(30.0, 210.0) * wide / 240.0;
        let at = Vec3::new(place.at.x, foot, place.at.y);
        peak(
            &mut site.parts.wild,
            at,
            wide,
            top - foot,
            &mut dice,
            (rock, Color::srgb(0.8, 0.84, 0.92)),
        );
    }
    cable_cars(site);
    // The observatory on the highest ground beside the road.
    let best = site
        .places(0x0B5E, 40.0, 34.0, 90.0)
        .into_iter()
        .max_by(|a, b| a.road.total_cmp(&b.road));
    if let Some(place) = best {
        let at = Vec3::new(place.at.x, place.road + 2.0, place.at.y);
        let parts = &mut site.parts;
        cylinder(
            &mut parts.made,
            at - Vec3::Y * 60.0,
            at,
            24.0,
            20.0,
            28,
            SLATE,
            CONCRETE,
        );
        cylinder(
            &mut parts.windowed,
            at,
            at + Vec3::Y * 12.0,
            17.0,
            17.0,
            28,
            SLATE,
            SLATE,
        );
        cylinder(
            &mut parts.made,
            at + Vec3::Y * 12.0,
            at + Vec3::Y * 14.0,
            18.5,
            18.5,
            28,
            ORANGE,
            ORANGE,
        );
        dome(&mut parts.made, at + Vec3::Y * 14.0, 17.0, 17.0, 36, PALE);
        cylinder(
            &mut parts.made,
            at + Vec3::new(0.0, 20.0, 0.0),
            at + Vec3::new(-12.0, 38.0, 9.0),
            3.0,
            2.6,
            16,
            STEEL,
            DARK,
        );
    }
    // Flags of light across the road.
    banners(site, 640.0, 200.0);
    Surfaces {
        road: RoadKind::Frost,
        road_finish: Vec3::new(0.3, 0.9, 0.14),
        grain: 1.5,
        beds: 0.4,
        cover: Color::srgb(0.84, 0.89, 0.97),
        covered: 1.0,
        windows: 0.95,
        ..default()
    }
}

/// A chalet: stone under wood, a wide roof with its snow, lit windows, smoke from none.
fn chalet(site: &mut Site, at: Vec2, turn: f32, dice: &mut Dice) {
    let wood = Color::srgb(0.42, 0.27, 0.22);
    let foot = Vec3::new(at.x, site.floor(at) - 1.0, at.y);
    let frame = standing(foot, turn);
    let (x, z, tall) = (
        dice.range(6.0, 9.0),
        dice.range(5.0, 7.0),
        dice.range(6.0, 9.0),
    );
    let parts = &mut site.parts;
    parts.made.block(
        &frame,
        Vec3::new(-x - 0.6, -8.0, -z - 0.6),
        Vec3::new(x + 0.6, 2.4, z + 0.6),
        CONCRETE,
    );
    parts.windowed.block(
        &frame,
        Vec3::new(-x, 2.4, -z),
        Vec3::new(x, tall + 2.0, z),
        wood,
    );
    let (eave, ridge) = (tall + 1.4, tall + 6.6);
    for side in [-1.0f32, 1.0] {
        let corner = |along: f32, share: f32, up: f32| {
            frame.point(Vec3::new(
                along * (x + 1.8),
                ridge.lerp(eave, share) + up,
                side * share * (z + 2.2),
            ))
        };
        let low = [
            corner(-1.0, 0.0, 0.0),
            corner(1.0, 0.0, 0.0),
            corner(1.0, 1.0, 0.0),
            corner(-1.0, 1.0, 0.0),
        ];
        let high = [
            corner(-1.0, 0.0, 0.5),
            corner(1.0, 0.0, 0.5),
            corner(1.0, 1.0, 0.5),
            corner(-1.0, 1.0, 0.5),
        ];
        parts
            .made
            .solid(low, high, shade(wood, 0.6), Color::srgb(0.84, 0.88, 0.95));
        for end in [-1.0f32, 1.0] {
            let gable = |z: f32, y: f32| frame.point(Vec3::new(end * x, y, z));
            let normal = frame.point(Vec3::X * end) - frame.point(Vec3::ZERO);
            parts.made.quad(
                [
                    gable(0.0, tall + 2.0),
                    gable(side * z, tall + 2.0),
                    gable(0.0, ridge),
                    gable(0.0, ridge),
                ],
                normal,
                wood,
            );
        }
    }
    parts.made.block(
        &frame,
        Vec3::new(x * 0.3, ridge - 3.0, z * 0.3),
        Vec3::new(x * 0.3 + 1.5, ridge + 1.8, z * 0.3 + 1.5),
        CONCRETE,
    );
}

/// Two lines of cable cars over the circuit from one side to the other.
fn cable_cars(site: &mut Site) {
    let (min, max) = (site.min, site.max);
    let size = max - min;
    for (from, to) in [
        (
            min + size * Vec2::new(0.12, -0.12),
            min + size * Vec2::new(0.42, 1.15),
        ),
        (
            min + size * Vec2::new(0.95, -0.15),
            min + size * Vec2::new(0.62, 1.12),
        ),
    ] {
        let along = (to - from).normalize();
        let long = from.distance(to);
        let mut posts: Vec<Vec3> = Vec::new();
        let count = (long / 170.0).round().max(2.0) as usize;
        for index in 0..=count {
            let mut at = from.lerp(to, index as f32 / count as f32);
            // Beside the road rather than in it.
            for shift in 0..12 {
                let near = site.near(at);
                if near.gap > 10.0 {
                    break;
                }
                at += along
                    * 12.0
                    * if shift % 2 == 0 {
                        shift as f32
                    } else {
                        -(shift as f32)
                    };
            }
            if site.near(at).gap < 6.0 {
                continue;
            }
            let floor = site.floor(at);
            let top = (site.near(at).height + 46.0).max(floor + 40.0);
            let foot = Vec3::new(at.x, floor - 4.0, at.y);
            lattice(
                &mut site.parts.made,
                foot,
                foot.with_y(top),
                7.0,
                2.4,
                7.0,
                0.5,
                STEEL,
            );
            let side = Vec3::new(-along.y, 0.0, along.x);
            site.parts.made.bar(
                &WORLD(),
                foot.with_y(top) - side * 6.0,
                foot.with_y(top) + side * 6.0,
                1.1,
                ORANGE,
            );
            posts.push(foot.with_y(top));
        }
        let side = Vec3::new(-along.y, 0.0, along.x) * 5.4;
        for pair in posts.windows(2) {
            for (turn, edge) in [(0.35f32, side), (0.7, -side)] {
                let sag = pair[0].distance(pair[1]) * 0.035;
                cable(
                    &mut site.parts.made,
                    pair[0] + edge,
                    pair[1] + edge,
                    sag,
                    0.13,
                    DARK,
                );
                let hung =
                    pair[0].lerp(pair[1], turn) + edge - Vec3::Y * sag * 4.0 * turn * (1.0 - turn);
                let frame = Frame::new(hung, Vec3::new(along.x, 0.0, along.y), side.normalize());
                let parts = &mut site.parts;
                parts
                    .made
                    .bar(&frame, Vec3::ZERO, Vec3::new(0.0, -4.0, 0.0), 0.3, STEEL);
                parts.made.bevelled_block(
                    &frame,
                    Vec3::new(-3.4, -5.0, -2.0),
                    Vec3::new(3.4, -4.0, 2.0),
                    0.3,
                    ORANGE,
                );
                parts.neon.block(
                    &frame,
                    Vec3::new(-3.0, -7.0, -1.8),
                    Vec3::new(3.0, -5.0, 1.8),
                    shade(LAMP, 0.55),
                );
                parts.made.bevelled_block(
                    &frame,
                    Vec3::new(-3.4, -8.6, -2.0),
                    Vec3::new(3.4, -7.0, 2.0),
                    0.3,
                    ORANGE,
                );
            }
        }
    }
}

/// Slender arches over the road, their belly lit.
pub fn banners(site: &mut Site, every: f32, from: f32) {
    for distance in site.along(every, from) {
        let shape = |share: f32| {
            let angle = PI * share;
            (
                angle.cos() * 1.12,
                FOOT + (CLEAR + 9.0 - FOOT) * angle.sin().powf(0.6),
            )
        };
        let points = hoop(site, distance, 26, shape);
        site.parts.made.finish(0.3, 0.4);
        pipe(&mut site.parts.made, &points, 1.0, 8, PALE);
        let (frame, _) = site.frame(distance);
        let along = frame.point(Vec3::X) - frame.point(Vec3::ZERO);
        for off in [-2.6f32, 2.6] {
            let beside: Vec<Vec3> = points
                .iter()
                .map(|at| *at + along * off - Vec3::Y * 0.8)
                .collect();
            pipe(&mut site.parts.made, &beside, 0.4, 6, STEEL);
        }
        site.parts.made.finish(0.5, 0.0);
        let light = shade(zone_neon(site.track, distance), 1.9);
        let belly: Vec<Vec3> = points.iter().map(|at| *at - Vec3::Y * 1.1).collect();
        pipe(&mut site.parts.neon, &belly, 0.22, 4, light);
    }
}

/// A valley under a great dam: the lake over it, the falls down its spillways, pylons and pipes.
pub fn dam(site: &mut Site) -> Surfaces {
    let grass = Color::srgb(0.3, 0.37, 0.29);
    let rock = Color::srgb(0.42, 0.44, 0.49);
    site.road(&Paint {
        road: Color::srgb(0.25, 0.275, 0.33),
        faint: Color::srgb(0.5, 0.54, 0.6),
        barrier: CONCRETE,
        stripe: ORANGE,
        edge: PALE,
        dark: DARK,
        plates: 0.1,
    });
    let bounds = (site.min, site.max);
    // The dam closes the valley along the side its road is highest on.
    let wall_x = site.min.x - 190.0;
    let crest = site.highest + 46.0;
    let foot = site.lowest - 26.0;
    site.terrain(
        18.0,
        380.0,
        4.5,
        18.0,
        0.8,
        |at, road, gap| {
            let off = (at - at.clamp(bounds.0, bounds.1)).length();
            let hills = rough(at, 210.0, 4) * 66.0 * smooth(0.0, 90.0, gap);
            // The valley's flanks, along the way the water goes.
            let flank = (at.y - at.y.clamp(bounds.0.y, bounds.1.y)).abs();
            let sides = smooth(40.0, 620.0, flank) * (230.0 + 240.0 * ridges(at, 800.0));
            let far = smooth(700.0, 1600.0, off) * ridges(at + 90.0, 1100.0) * 420.0;
            let mut height = road - 8.0 + hills + sides + far;
            if at.x < wall_x + 60.0 {
                height = height.lerp(
                    (foot - 14.0).max(sides + foot),
                    smooth(wall_x + 60.0, wall_x - 10.0, at.x),
                );
            }
            height
        },
        |at, slope, _| {
            let patch = 0.5 + 0.5 * noise(Vec2::new(at.x, at.z) / 52.0);
            blend(
                rock,
                blend(grass, Color::srgb(0.4, 0.4, 0.3), patch),
                smooth(0.72, 0.9, slope),
            )
        },
    );
    let water = site.lowest - 14.0;
    site.water(water, Color::srgb(0.07, 0.2, 0.25));
    great_wall(site, wall_x, crest, foot);
    site.columns(70.0, 2.8, |site, at| site.floor(at), CONCRETE);
    site.lamps(110.0, 11.0, SLATE, LAMP_COLD);

    let mut dice = Dice::new(0xDA3);
    let pine = Conifer {
        tip: Color::srgb(0.3, 0.46, 0.36),
        deep: Color::srgb(0.09, 0.18, 0.17),
        ..snowy_pine()
    };
    for place in site.places(0x91E, 30.0, 10.0, 260.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at);
        if floor < water + 1.0 || place.at.x < wall_x + 90.0 {
            continue;
        }
        let at = Vec3::new(place.at.x, floor, place.at.y);
        if noise(place.at / 130.0) > -0.05 && dice.below(4) > 0 {
            let tall = dice.range(14.0, 32.0);
            let near = place.gap < 60.0;
            let kind = Conifer {
                trunk: tall * 0.024,
                wide: (tall * 0.24).min(place.gap - 2.0),
                tiers: if near { 9 } else { 6 },
                boughs: if near { 8 } else { 6 },
                ..pine
            };
            conifer(&mut site.parts, at, tall, &kind, &mut dice);
        } else if dice.below(4) == 0 {
            let size = dice.range(1.6, 7.0);
            boulder(
                &mut site.parts.wild,
                at,
                Vec3::new(1.2, 0.8, 1.0) * size,
                &mut dice,
                rock,
            );
        }
    }
    site.stand_away(0.0);
    cliffs(site, &pine);
    pylons(site);
    penstocks(site);
    // Turbine halls down in the valley.
    for place in site.places(0x4A11, 260.0, 40.0, 150.0) {
        site.stand_away(place.gap);
        let turn = dice.range(0.0, TAU);
        let frame = standing(
            Vec3::new(place.at.x, site.floor(place.at), place.at.y),
            turn,
        );
        tower(
            &mut site.parts,
            &frame,
            Vec2::new(26.0, 11.0),
            15.0,
            CONCRETE,
            STEEL,
        );
        for bay in 0..3 {
            let x = -16.0 + bay as f32 * 16.0;
            dome(
                &mut site.parts.made,
                frame.point(Vec3::new(x, 16.0, 0.0)),
                5.6,
                3.4,
                16,
                TEAL,
            );
        }
    }
    site.stand_away(0.0);
    banners(site, 900.0, 420.0);
    Surfaces {
        road_finish: Vec3::new(0.3, 0.95, 0.16),
        grain: 1.4,
        beds: 0.4,
        cover: grass,
        covered: 0.5,
        windows: 0.6,
        waves: Vec4::new(0.09, 20.0, 1.0, 0.0),
        ..default()
    }
}

/// The dam: a curved wall from one flank of the valley to the other, its towers, its falls.
fn great_wall(site: &mut Site, wall_x: f32, crest: f32, foot: f32) {
    let middle = site.middle().y;
    let half = (site.max.y - site.min.y) / 2.0 + 420.0;
    const PIECES: usize = 60;
    // Bowed toward the lake, battered down to its foot.
    let line = |share: f32, up: f32| {
        let across = 2.0 * share - 1.0;
        let bow = 130.0 * (1.0 - across * across);
        let batter = 62.0 * (1.0 - up).powf(1.7);
        Vec3::new(
            wall_x - 40.0 - bow + batter,
            foot.lerp(crest, up),
            middle + across * half,
        )
    };
    let parts = &mut site.parts;
    for piece in 0..PIECES {
        let (a, b) = (
            piece as f32 / PIECES as f32,
            (piece + 1) as f32 / PIECES as f32,
        );
        const BEDS: usize = 9;
        for bed in 0..BEDS {
            let (low, high) = (bed as f32 / BEDS as f32, (bed + 1) as f32 / BEDS as f32);
            let tone = |up: f32| shade(CONCRETE, 0.74 + 0.36 * up);
            let quad = [line(a, low), line(b, low), line(b, high), line(a, high)];
            let normal = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalize();
            let normal = if normal.x < 0.0 { -normal } else { normal };
            parts
                .wild
                .quad_shaded(quad, normal, [tone(low), tone(low), tone(high), tone(high)]);
        }
        // The crest, its parapet, its lamps.
        let (p, q) = (line(a, 1.0), line(b, 1.0));
        let back = Vec3::X * -16.0;
        parts.made.solid(
            [p, q, q + back, p + back],
            [p, q, q + back, p + back].map(|at| at + Vec3::Y * 4.0),
            STEEL,
            PALE,
        );
        if piece % 2 == 0 {
            parts.neon.block(
                &standing(p + Vec3::new(-1.0, 7.0, 0.0), 0.0),
                Vec3::splat(-0.8),
                Vec3::splat(0.8),
                LAMP_COLD,
            );
            parts.made.bar(
                &WORLD(),
                p + Vec3::Y * 3.0 - Vec3::X,
                p + Vec3::Y * 7.0 - Vec3::X,
                0.4,
                DARK,
            );
        }
        // Buttresses.
        if piece % 5 == 0 {
            for step in 0..6 {
                let (low, high) = (step as f32 / 6.0, (step + 1) as f32 / 6.0);
                let out = |up: f32| line(a, up) + Vec3::X * 7.0;
                let side = Vec3::Z * 3.4;
                let ring = |up: f32| {
                    [
                        out(up) - side,
                        out(up) + side,
                        line(a, up) + side,
                        line(a, up) - side,
                    ]
                };
                parts
                    .made
                    .solid(ring(low), ring(high), shade(CONCRETE, 0.8), CONCRETE);
            }
        }
    }
    // Four falls, white at the crest, in a cloud at the foot.
    for fall in 0..4 {
        let share = 0.32 + 0.12 * fall as f32;
        let wide = 0.012;
        const STEPS: usize = 14;
        for step in 0..STEPS {
            let (high, low) = (
                0.97 - 0.97 * step as f32 / STEPS as f32,
                0.97 - 0.97 * (step + 1) as f32 / STEPS as f32,
            );
            let out = |up: f32| Vec3::X * (5.0 + 16.0 * (1.0 - up));
            let at = |side: f32, up: f32| {
                let spread = wide * (1.0 + 0.5 * (1.0 - up));
                line(share + side * spread, up) + out(up)
            };
            for (strand, light) in [(0.0, 0.62), (0.5, 0.5)] {
                let edge = |side: f32| -1.0 + strand + side;
                parts.glow.quad_shaded(
                    [
                        at(edge(0.0), high),
                        at(edge(0.75), high),
                        at(edge(1.0), low),
                        at(edge(0.0) - 0.1, low),
                    ],
                    Vec3::X,
                    [Color::srgb(light, light * 1.04, light * 1.1); 4],
                );
            }
        }
        let foot = line(share, 0.0) + Vec3::X * 24.0;
        for puff in 0..5 {
            smoke(
                &mut parts.glow,
                foot + Vec3::new(
                    puff as f32 * 7.0,
                    6.0 + puff as f32 * 2.0,
                    (puff as f32 - 2.0) * 9.0,
                ),
                26.0,
                Color::srgb(0.24, 0.27, 0.3),
            );
        }
        let frame = standing(line(share, 1.0) + Vec3::new(-7.0, 4.0, 0.0), 0.0);
        tower(parts, &frame, Vec2::new(7.0, 9.0), 24.0, CONCRETE, ORANGE);
    }
    // The lake behind it, higher than everything.
    let reach = site.look.far;
    parts.water.quad(
        [
            Vec3::new(wall_x - 40.0, crest - 5.0, middle - half),
            Vec3::new(wall_x - 40.0, crest - 5.0, middle + half),
            Vec3::new(wall_x - reach, crest - 5.0, middle + half * 2.0),
            Vec3::new(wall_x - reach, crest - 5.0, middle - half * 2.0),
        ],
        Vec3::Y,
        Color::srgb(0.07, 0.2, 0.25),
    );
}

/// Cliffs near the road, a river falling from each into its own mist, a rainbow across it.
fn cliffs(site: &mut Site, pine: &Conifer) {
    let rock = Color::srgb(0.4, 0.42, 0.47);
    let mut dice = Dice::new(0xCA5C);
    // The rocks of a row, this far apart, this far off the road.
    const ROCKS: usize = 9;
    const APART: f32 = 13.0;
    const OFF: f32 = 40.0;
    for (index, distance) in site.along(430.0, 120.0).into_iter().enumerate() {
        let point = site.track.point_at(distance);
        let flat = |at: Vec3| Vec2::new(at.x, at.z);
        let first = if index % 2 == 0 { 1.0 } else { -1.0 };
        let mut stand = None;
        for side in [first, -first] {
            let lateral = side * (point.half_width + OFF);
            let base = site.beside(&point, lateral, 0.0);
            let toward = (site.beside(&point, lateral - side, 0.0) - base)
                .with_y(0.0)
                .normalize();
            let along = Vec3::Y.cross(toward);
            let half = ROCKS as f32 / 2.0 * APART;
            // No other road where it stands or behind it.
            let free = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|part| {
                [0.0, -24.0].iter().all(|back| {
                    site.near(flat(base + along * half * *part + toward * *back))
                        .gap
                        > 21.0
                })
            });
            if free {
                stand = Some((base, toward, along));
                break;
            }
        }
        let Some((base, toward, along)) = stand else {
            continue;
        };
        site.stand_away(OFF - 14.0);
        let tall = dice.range(44.0, 70.0);
        let falls = ROCKS / 2;
        for rock_index in 0..ROCKS {
            let across = rock_index as f32 - falls as f32;
            let fall = rock_index == falls;
            let share = 1.0 - 0.13 * across.abs();
            for (back, higher) in [(0.0, 0.8_f32), (-17.0, 1.06)] {
                let at = base
                    + along * (across * APART + dice.range(-2.0, 2.0) * f32::from(!fall))
                    + toward * (back - if fall { 5.0 } else { 0.0 });
                let floor = site.floor(flat(at)).min(base.y);
                let wide = if fall { 10.0 } else { dice.range(10.0, 14.0) };
                let higher = if fall { higher.max(0.98) } else { higher };
                let up = (tall * share * higher * dice.range(0.92, 1.08)).max(8.0);
                let tone = shade(rock, dice.range(0.85, 1.12));
                boulder(
                    &mut site.parts.wild,
                    at.with_y(floor - 3.0),
                    Vec3::new(wide, up, wide),
                    &mut dice,
                    tone,
                );
                if back < 0.0 && !fall && dice.below(2) == 0 {
                    let high = dice.range(9.0, 16.0);
                    let kind = Conifer {
                        trunk: high * 0.024,
                        wide: high * 0.24,
                        tiers: 6,
                        boughs: 6,
                        ..*pine
                    };
                    let top = at.with_y(floor + up * 0.9 - 3.0);
                    conifer(&mut site.parts, top, high, &kind, &mut dice);
                }
            }
        }
        // The water: from over the lip, out, and down, in strands of its own white.
        let foot = site.floor(flat(base + toward * 12.0));
        let lip = foot + tall * 0.8;
        let path = |down: f32| {
            let out = 1.0 + 11.0 * down.min(0.25).sqrt() * 2.0 + 3.0 * down;
            base.with_y(lip + (foot - 1.0 - lip) * down * down.max(0.35)) + toward * out
        };
        const STRANDS: usize = 9;
        const STEPS: usize = 9;
        for strand in 0..STRANDS {
            let middle = (strand as f32 + 0.5) / STRANDS as f32 * 2.0 - 1.0;
            let light = dice.range(0.3, 0.8) * (1.0 - 0.35 * middle * middle);
            let (wide, end) = (dice.range(0.7, 1.5), dice.range(0.9, 1.0));
            for step in 0..STEPS {
                let (a, b) = (
                    step as f32 / STEPS as f32 * end,
                    (step + 1) as f32 / STEPS as f32 * end,
                );
                let edge = |side: f32, down: f32| {
                    path(down) + along * (middle * (5.0 + 3.0 * down) + side * wide)
                };
                let seen = |down: f32| {
                    let light = light * smooth(0.0, 0.12, down) * (0.75 + 0.5 * down);
                    Color::srgb(light * 0.9, light, light * 1.06)
                };
                site.parts.glow.quad_shaded(
                    [edge(-1.0, a), edge(1.0, a), edge(1.0, b), edge(-1.0, b)],
                    toward,
                    [seen(a), seen(a), seen(b), seen(b)],
                );
            }
        }
        let spray = base.with_y(foot) + toward * 15.0;
        for puff in 0..6 {
            let across = puff as f32 - 2.5;
            smoke(
                &mut site.parts.glow,
                spray + along * across * 6.0 + Vec3::Y * (5.0 - across.abs()),
                dice.range(9.0, 15.0),
                Color::srgb(0.26, 0.29, 0.32),
            );
        }
        // The rainbow in the spray.
        let bands = [
            Color::srgb(0.15, 0.02, 0.02),
            Color::srgb(0.15, 0.08, 0.01),
            Color::srgb(0.13, 0.13, 0.02),
            Color::srgb(0.02, 0.13, 0.05),
            Color::srgb(0.02, 0.07, 0.16),
            Color::srgb(0.08, 0.03, 0.14),
        ];
        const ARCS: usize = 16;
        for (band, light) in bands.into_iter().enumerate() {
            let at = |arc: usize, edge: f32| {
                let turn = PI * arc as f32 / ARCS as f32;
                let wide = 27.0 - (band as f32 + edge) * 1.1;
                spray + toward * 2.0 + (along * turn.cos() + Vec3::Y * turn.sin()) * wide
            };
            for arc in 0..ARCS {
                site.parts.glow.quad_shaded(
                    [
                        at(arc, 0.0),
                        at(arc + 1, 0.0),
                        at(arc + 1, 1.0),
                        at(arc, 1.0),
                    ],
                    toward,
                    [light; 4],
                );
            }
        }
    }
    site.stand_away(0.0);
}

/// Power lines striding across the valley.
fn pylons(site: &mut Site) {
    let (min, max) = (site.min, site.max);
    let size = max - min;
    for (from, to) in [
        (
            min + size * Vec2::new(-0.05, 0.3),
            min + size * Vec2::new(1.15, 0.62),
        ),
        (
            min + size * Vec2::new(-0.05, 0.42),
            min + size * Vec2::new(1.15, 0.74),
        ),
    ] {
        let along = (to - from).normalize();
        let side = Vec3::new(-along.y, 0.0, along.x);
        let count = (from.distance(to) / 210.0).round() as usize;
        let mut tops: Vec<Vec3> = Vec::new();
        for index in 0..=count {
            let mut at = from.lerp(to, index as f32 / count as f32);
            for _ in 0..6 {
                if site.near(at).gap > 14.0 {
                    break;
                }
                at += along * 22.0;
            }
            if site.near(at).gap < 9.0 {
                continue;
            }
            let foot = Vec3::new(at.x, site.floor(at) - 2.0, at.y);
            let top = foot.with_y((foot.y + 58.0).max(site.near(at).height + 52.0));
            let made = &mut site.parts.made;
            lattice(made, foot, top, 11.0, 1.8, 8.0, 0.55, STEEL);
            for (down, wide) in [(3.0, 9.0), (12.0, 13.0)] {
                let arm = top - Vec3::Y * down;
                lattice(
                    made,
                    arm - side * wide,
                    arm + side * wide,
                    1.0,
                    1.0,
                    3.0,
                    0.28,
                    STEEL,
                );
            }
            site.parts.neon.block(
                &standing(top, 0.0),
                Vec3::splat(-0.7),
                Vec3::splat(0.7),
                RED_LIGHT,
            );
            tops.push(top);
        }
        for pair in tops.windows(2) {
            for (down, wide) in [(3.0, 9.0), (12.0, 13.0)] {
                for edge in [-wide, wide] {
                    let off = side * edge - Vec3::Y * (down + 1.5);
                    cable(
                        &mut site.parts.made,
                        pair[0] + off,
                        pair[1] + off,
                        pair[0].distance(pair[1]) * 0.05,
                        0.12,
                        DARK,
                    );
                }
            }
        }
    }
}

/// Great pipes beside the road, coming down from the lake.
fn penstocks(site: &mut Site) {
    for start in site.along(1300.0, 260.0) {
        let mut runs: Vec<Vec<Vec3>> = vec![Vec::new(); 2];
        for step in 0..26 {
            let point = site.track.point_at(start + step as f32 * 12.0);
            for (index, run) in runs.iter_mut().enumerate() {
                let lateral = point.half_width + 20.0 + index as f32 * 9.0;
                let at = site.beside(&point, lateral, 0.0);
                let near = site.near(Vec2::new(at.x, at.z));
                if near.gap > 14.0 {
                    run.push(at + Vec3::Y * -1.0);
                }
            }
        }
        for run in runs {
            pipe(&mut site.parts.made, &run, 3.2, 14, TEAL);
            for at in run.iter().step_by(3) {
                let floor = site.floor(Vec2::new(at.x, at.z));
                let frame = standing(at.with_y(floor - 2.0), 0.0);
                site.parts.made.block(
                    &frame,
                    Vec3::new(-1.4, 0.0, -3.8),
                    Vec3::new(1.4, (at.y - floor).max(1.0), 3.8),
                    CONCRETE,
                );
            }
        }
    }
}
