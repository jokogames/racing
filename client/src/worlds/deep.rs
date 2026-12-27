//! The world under the sea: domes on the bottom, ribs of a glass tube, reefs, what swims by.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::Surfaces;
use super::kit::*;
use crate::dice::Dice;
use crate::geometry::{Frame, Geometry};
use crate::palette::zone_neon;
use crate::track::course::Paint;

const WORLD: fn() -> Frame = || Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);

pub fn abyss(site: &mut Site) -> Surfaces {
    let sand = Color::srgb(0.44, 0.47, 0.46);
    let rock = Color::srgb(0.25, 0.32, 0.38);
    site.road(&Paint {
        road: Color::srgb(0.21, 0.27, 0.34),
        faint: Color::srgb(0.44, 0.58, 0.64),
        barrier: Color::srgb(0.16, 0.44, 0.5),
        stripe: ORANGE,
        edge: PALE,
        dark: Color::srgb(0.07, 0.12, 0.17),
        plates: 0.16,
    });
    let bounds = (site.min, site.max);
    site.terrain(
        20.0,
        320.0,
        5.0,
        15.0,
        1.1,
        |at, road, gap| {
            let off = (at - at.clamp(bounds.0, bounds.1)).length();
            let near = ((gap - 6.0) / 90.0).clamp(0.0, 1.0);
            let dunes = rough(at, 120.0, 3) * 20.0;
            let cliffs = (rough(at + 800.0, 240.0, 4) - 0.05).max(0.0) * 210.0 * near;
            let shelf = (off / 900.0).clamp(0.0, 1.0) * 160.0;
            road - 16.0 + dunes + cliffs + shelf
        },
        |at, slope, _| {
            let patch = 0.5 + 0.5 * noise(Vec2::new(at.x, at.z) / 40.0);
            blend(
                rock,
                shade(sand, 0.8 + 0.3 * patch),
                ((slope - 0.7) / 0.22).clamp(0.0, 1.0),
            )
        },
    );
    site.columns(
        60.0,
        2.6,
        |site, at| site.floor(at),
        Color::srgb(0.3, 0.42, 0.48),
    );
    site.lamps(104.0, 9.0, Color::srgb(0.12, 0.2, 0.26), LAMP);
    let mut dice = Dice::new(0xABE5);
    tube(site);
    for place in site.places(0xD0E5, 200.0, 40.0, 260.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at);
        let wide = (place.gap * 0.6).clamp(20.0, 54.0) * dice.range(0.7, 1.0);
        habitat(
            site,
            Vec3::new(place.at.x, floor.max(place.road - 26.0), place.at.y),
            floor,
            wide,
            &mut dice,
        );
    }
    site.stand_away(0.0);
    // The reefs, thick near the road.
    let corals = [
        Color::srgb(0.92, 0.46, 0.38),
        Color::srgb(0.94, 0.66, 0.34),
        Color::srgb(0.56, 0.42, 0.8),
        Color::srgb(0.22, 0.66, 0.66),
        Color::srgb(0.84, 0.4, 0.58),
    ];
    for place in site.places(0xC0AA, 17.5, 5.0, 66.0) {
        site.stand_away(place.gap);
        let at = Vec3::new(place.at.x, site.floor(place.at) - 0.4, place.at.y);
        let paint = corals[dice.below(corals.len())];
        match dice.below(9) {
            0 | 1 => branch(
                &mut site.parts.wild,
                at,
                Vec3::Y,
                dice.range(3.0, 6.5),
                0.55,
                3,
                &mut dice,
                paint,
            ),
            2 => {
                // A brain coral, or a sponge.
                let size = dice.range(1.4, 4.4);
                egg(
                    &mut site.parts.wild,
                    at,
                    Vec3::new(size, size * 0.8, size),
                    11,
                    shade(paint, 0.4),
                    paint,
                );
            }
            3 | 4 => kelp(site, at, dice.range(16.0, 40.0), &mut dice),
            5 => fern(
                &mut site.parts,
                at,
                dice.range(2.0, 4.6),
                &mut dice,
                shade(paint, 0.4),
                paint,
            ),
            6 => {
                for vase in 0..4 {
                    let off = Vec3::new(dice.range(-2.4, 2.4), 0.0, dice.range(-2.4, 2.4));
                    let (tall, wide) = (dice.range(2.4, 6.0), dice.range(0.5, 1.1));
                    turned(
                        &mut site.parts.leaves,
                        at + off,
                        &[
                            (wide * 0.4, 0.0),
                            (wide * 0.7, tall * 0.5),
                            (wide * 1.3, tall),
                        ],
                        10,
                        |step| shade(paint, 0.4 + 0.3 * step as f32 + 0.02 * vase as f32),
                    );
                }
            }
            7 => {
                let size = dice.range(2.0, 7.0);
                boulder(
                    &mut site.parts.wild,
                    at,
                    Vec3::new(1.2, 0.9, 1.0) * size,
                    &mut dice,
                    rock,
                );
            }
            _ => {}
        }
    }
    site.stand_away(0.0);
    // Pillars of rock, some with a vent smoking light.
    for place in site.places(0x9171, 120.0, 34.0, 400.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at);
        let at = Vec3::new(place.at.x, floor, place.at.y);
        let (wide, tall) = (dice.range(7.0, 15.0), dice.range(36.0, 100.0));
        let lean = Vec3::new(dice.range(-9.0, 9.0), 0.0, dice.range(-9.0, 9.0));
        let shift = dice.range(0.0, 99.0);
        let points: Vec<Vec3> = (0..=9)
            .map(|step| at - Vec3::Y * 4.0 + (Vec3::Y * tall + lean) * step as f32 / 9.0)
            .collect();
        horn(
            &mut site.parts.wild,
            &points,
            |share| {
                wide * (1.0 - 0.66 * share) * (1.0 + 0.3 * noise(Vec2::new(share * 7.0, shift)))
            },
            13,
            |share| blend(rock, shade(rock, 1.5), share),
        );
        if dice.below(3) == 0 {
            let top = points[9];
            cone(
                &mut site.parts.glow,
                top,
                top + Vec3::Y * 60.0 + lean,
                wide * 0.3,
                15.0,
                Color::srgb(0.2, 0.4, 0.42),
            );
        }
    }
    site.stand_away(0.0);
    for place in site.places(0x1E11, 90.0, -30.0, 210.0) {
        if dice.below(3) == 0 {
            continue;
        }
        let at = Vec3::new(place.at.x, place.road + dice.range(24.0, 66.0), place.at.y);
        jelly(site, at, dice.range(2.2, 6.5), &mut dice);
    }
    let mut swimmers = site.places(0x3A1E, 420.0, -60.0, 240.0);
    swimmers.truncate(7);
    for place in swimmers {
        site.stand_away(place.gap);
        let at = Vec3::new(place.at.x, place.road + dice.range(52.0, 84.0), place.at.y);
        whale(site, at, dice.range(0.0, TAU), dice.range(0.8, 1.3));
    }
    site.stand_away(0.0);
    for place in site.places(0x5B, 360.0, 30.0, 170.0) {
        let at = Vec3::new(place.at.x, place.road + dice.range(6.0, 30.0), place.at.y);
        submarine(site, at, dice.range(0.0, TAU), &mut dice);
    }
    // The day, coming down in shafts.
    for place in site.places(0x5AF7, 110.0, -60.0, 260.0) {
        site.stand_away(place.gap);
        let top = Vec3::new(place.at.x, place.road + 170.0, place.at.y);
        let light = shade(Color::srgb(0.4, 0.8, 0.9), dice.range(0.05, 0.13));
        cone(
            &mut site.parts.glow,
            top,
            top - Vec3::Y * 165.0 + Vec3::new(20.0, 0.0, 26.0),
            7.0,
            17.0,
            light,
        );
    }
    site.stand_away(0.0);
    Surfaces {
        road_finish: Vec3::new(0.3, 0.8, 0.16),
        grain: 1.3,
        cover: sand,
        covered: 0.4,
        windows: 0.95,
        ..default()
    }
}

/// The ribs of a tube around the road, tied by rails of light, in stretches.
fn tube(site: &mut Site) {
    let white = Color::srgb(0.62, 0.74, 0.8);
    let rib = |site: &Site, distance: f32| {
        hoop(site, distance, 22, |share| {
            let angle = PI * share;
            (
                angle.cos() * 1.13,
                FOOT + (CLEAR + 13.0 - FOOT) * angle.sin().powf(0.62),
            )
        })
    };
    for start in site.along(900.0, 180.0) {
        const RIBS: usize = 17;
        let ribs: Vec<Option<Vec<Vec3>>> = (0..RIBS)
            .map(|index| {
                let distance = start + index as f32 * 22.0;
                (!site.track.in_gap(distance)).then(|| rib(site, distance))
            })
            .collect();
        let light = shade(zone_neon(site.track, start), 1.6);
        for points in ribs.iter().flatten() {
            site.parts.made.finish(0.25, 0.3);
            pipe(&mut site.parts.made, points, 0.8, 6, white);
            site.parts.made.finish(0.5, 0.0);
            let belly: Vec<Vec3> = points.iter().map(|at| *at - Vec3::Y * 0.85).collect();
            pipe(&mut site.parts.neon, &belly, 0.15, 4, light);
        }
        for pair in ribs.windows(2) {
            let (Some(a), Some(b)) = (&pair[0], &pair[1]) else {
                continue;
            };
            for tie in [3, 7, 11, 15, 19] {
                site.parts.made.bar(&WORLD(), a[tie], b[tie], 0.5, white);
            }
            // Panes, seen by the light they hold.
            for pane in 4..18 {
                let edge = Color::srgb(0.05, 0.1, 0.12);
                site.parts.glow.quad_shaded(
                    [a[pane], a[pane + 1], b[pane + 1], b[pane]],
                    Vec3::Y,
                    [
                        edge,
                        Color::srgb(0.02, 0.05, 0.065),
                        edge,
                        Color::srgb(0.02, 0.05, 0.065),
                    ],
                );
            }
        }
    }
}

/// A dome people live in: a lit town of three floors under its ribs.
fn habitat(site: &mut Site, at: Vec3, floor: f32, wide: f32, dice: &mut Dice) {
    let white = Color::srgb(0.6, 0.72, 0.78);
    let parts = &mut site.parts;
    cylinder(
        &mut parts.made,
        at.with_y(floor - 8.0),
        at,
        wide * 0.8,
        wide * 1.06,
        28,
        SLATE,
        STEEL,
    );
    cylinder(
        &mut parts.made,
        at,
        at + Vec3::Y * 2.0,
        wide * 1.08,
        wide * 1.08,
        28,
        ORANGE,
        white,
    );
    let ground = at + Vec3::Y * 2.0;
    for ring in 0..3 {
        let r = wide * (0.72 - 0.24 * ring as f32);
        let tall = wide * (0.16 + 0.2 * ring as f32);
        cylinder(
            &mut parts.windowed,
            ground,
            ground + Vec3::Y * tall,
            r,
            r * 0.96,
            20,
            SLATE,
            SLATE,
        );
        cylinder(
            &mut parts.made,
            ground + Vec3::Y * tall,
            ground + Vec3::Y * (tall + 0.9),
            r * 1.03,
            r * 1.03,
            20,
            white,
            white,
        );
    }
    for tree in 0..9 {
        let off = Vec2::from_angle(TAU * tree as f32 / 9.0) * wide * 0.84;
        fern(
            parts,
            ground + Vec3::new(off.x, 0.0, off.y),
            wide * 0.1,
            dice,
            Color::srgb(0.08, 0.24, 0.2),
            Color::srgb(0.3, 0.6, 0.42),
        );
    }
    parts.made.finish(0.25, 0.3);
    let arc = |turn: f32, up: f32| {
        ground
            + Vec3::new(
                turn.cos() * up.cos(),
                up.sin() * 0.86,
                turn.sin() * up.cos(),
            ) * wide
    };
    // Fewer pieces for those that stand far off.
    let (up, round) = if parts.made.detail(wide) < 0.9 {
        (5, 16)
    } else {
        (9, 30)
    };
    for rib in 0..10 {
        let turn = TAU * rib as f32 / 10.0;
        let points: Vec<Vec3> = (0..=up)
            .map(|step| arc(turn, PI / 2.0 * step as f32 / up as f32))
            .collect();
        pipe(&mut parts.made, &points, wide * 0.013, 5, white);
    }
    for high in [0.45f32, 0.95] {
        let points: Vec<Vec3> = (0..=round)
            .map(|step| arc(TAU * step as f32 / round as f32, high))
            .collect();
        pipe(&mut parts.made, &points, wide * 0.01, 4, white);
    }
    parts.made.finish(0.5, 0.0);
    // The glass, thicker to the eye at its edge than it is in front.
    for side in 0..20 {
        for step in 0..6 {
            let at = |side: usize, step: usize| {
                arc(TAU * side as f32 / 20.0, PI / 2.0 * step as f32 / 6.0)
            };
            let light = |step: usize| {
                Color::srgb(0.03, 0.07, 0.085)
                    .mix(&Color::srgb(0.1, 0.17, 0.19), 1.0 - step as f32 / 6.0)
            };
            parts.glow.quad_shaded(
                [
                    at(side, step),
                    at(side + 1, step),
                    at(side + 1, step + 1),
                    at(side, step + 1),
                ],
                Vec3::Y,
                [light(step), light(step), light(step + 1), light(step + 1)],
            );
        }
    }
    halo(
        &mut parts.glow,
        ground + Vec3::Y * wide * 0.4,
        wide * 0.95,
        shade(LAMP, 0.05),
    );
    let top = ground + Vec3::Y * wide * 0.86;
    cylinder(
        &mut parts.made,
        top - Vec3::Y,
        top + Vec3::Y * 3.0,
        wide * 0.09,
        wide * 0.05,
        12,
        ORANGE,
        ORANGE,
    );
    parts.neon.block(
        &standing(top + Vec3::Y * 3.6, 0.0),
        Vec3::splat(-0.7),
        Vec3::splat(0.7),
        RED_LIGHT,
    );
}

/// A branch of coral, parting in two or three until nothing is left.
#[allow(clippy::too_many_arguments)]
fn branch(
    geometry: &mut Geometry,
    from: Vec3,
    along: Vec3,
    long: f32,
    wide: f32,
    forks: usize,
    dice: &mut Dice,
    paint: Color,
) {
    let to = from + along * long * 0.5;
    let low = shade(paint, 0.35 + 0.16 * (3 - forks) as f32);
    let high = shade(paint, 0.55 + 0.18 * (3 - forks) as f32);
    cylinder(geometry, from, to, wide, wide * 0.68, 6, low, high);
    if forks == 0
        || (forks == 1 && geometry.detail(2.5) < 0.8)
        || (forks == 2 && geometry.detail(2.5) < 0.6)
    {
        return;
    }
    for _ in 0..2 + dice.below(2) {
        let bend = Vec3::new(
            dice.range(-0.8, 0.8),
            dice.range(0.1, 0.5),
            dice.range(-0.8, 0.8),
        );
        branch(
            geometry,
            to,
            (along + bend).normalize(),
            long * 0.72,
            wide * 0.66,
            forks - 1,
            dice,
            paint,
        );
    }
}

/// Weed reaching for the light, swaying one way.
fn kelp(site: &mut Site, at: Vec3, tall: f32, dice: &mut Dice) {
    let (deep, tip) = (Color::srgb(0.06, 0.18, 0.15), Color::srgb(0.36, 0.5, 0.28));
    // Farther from the road, fewer stems and larger leaves.
    let (stems, steps, leaves) = if site.parts.leaves.detail(4.0) > 0.85 {
        (4, 9, 10)
    } else {
        (3, 5, 7)
    };
    for _ in 0..stems {
        let foot = at + Vec3::new(dice.range(-2.0, 2.0), 0.0, dice.range(-2.0, 2.0));
        let (tall, phase) = (tall * dice.range(0.6, 1.0), dice.range(0.0, TAU));
        let place = |share: f32| {
            foot + Vec3::new(
                (share * 5.0 + phase).sin() * 1.3 + 3.0 * share * share,
                share * tall,
                (share * 4.0 + phase).cos() * 1.1,
            )
        };
        let points: Vec<Vec3> = (0..=steps)
            .map(|step| place(step as f32 / steps as f32))
            .collect();
        pipe(&mut site.parts.leaves, &points, 0.13, 4, deep);
        for leaf in 1..leaves {
            let share = leaf as f32 / leaves as f32;
            let angle = phase + leaf as f32 * 2.4;
            bough(
                &mut site.parts.leaves,
                place(share),
                Vec3::new(angle.cos(), 0.0, angle.sin()),
                3.2,
                if leaves == 10 { 0.9 } else { 1.2 },
                1.0,
                -1.6,
                deep,
                tip,
            );
        }
    }
}

/// A jellyfish, all light.
fn jelly(site: &mut Site, at: Vec3, size: f32, dice: &mut Dice) {
    let color = [
        site.look.neons[0],
        Color::srgb(0.6, 0.45, 1.0),
        Color::srgb(1.0, 0.5, 0.55),
    ][dice.below(3)];
    let bell = [
        (0.0, 0.8),
        (0.45, 0.72),
        (0.82, 0.42),
        (1.0, 0.0),
        (0.86, -0.12),
        (0.5, 0.0),
    ];
    let parts = &mut site.parts;
    for step in 0..bell.len() - 1 {
        for side in 0..14 {
            let place = |side: usize, step: usize| {
                let (angle, (r, y)) = (TAU * side as f32 / 14.0, bell[step]);
                let frill = if step == 3 {
                    1.0 + 0.09 * (side % 2) as f32
                } else {
                    1.0
                };
                at + Vec3::new(angle.cos() * r * frill, y, angle.sin() * r * frill) * size
            };
            let light = |step: usize| shade(color, [0.1, 0.12, 0.22, 0.6, 0.3, 0.05][step]);
            parts.glow.quad_shaded(
                [
                    place(side, step),
                    place(side + 1, step),
                    place(side + 1, step + 1),
                    place(side, step + 1),
                ],
                Vec3::Y,
                [light(step), light(step), light(step + 1), light(step + 1)],
            );
        }
    }
    egg(
        &mut parts.neon,
        at + Vec3::Y * size * 0.3,
        Vec3::new(0.24, 0.2, 0.24) * size,
        10,
        color,
        shade(color, 1.6),
    );
    for arm in 0..9 {
        let angle = TAU * arm as f32 / 9.0;
        let (long, phase) = (size * dice.range(2.0, 4.2), dice.range(0.0, TAU));
        let across = Vec3::new(-angle.sin(), 0.0, angle.cos()) * size * 0.05;
        let place = |share: f32| {
            let r = size * (0.62 - 0.2 * share);
            at + Vec3::new(
                angle.cos() * r + (share * 6.0 + phase).sin() * size * 0.16,
                -share * long,
                angle.sin() * r + (share * 5.0 + phase).cos() * size * 0.16,
            )
        };
        for piece in 0..6 {
            let (a, b) = (piece as f32 / 6.0, (piece + 1) as f32 / 6.0);
            let light = |share: f32| shade(color, 0.5 * (1.0 - share));
            parts.glow.quad_shaded(
                [
                    place(a) - across,
                    place(a) + across,
                    place(b) + across,
                    place(b) - across,
                ],
                Vec3::Y,
                [light(a), light(a), light(b), light(b)],
            );
        }
    }
}

/// A whale passing overhead.
fn whale(site: &mut Site, at: Vec3, turn: f32, size: f32) {
    let frame = standing(at, turn);
    let (back, belly) = (Color::srgb(0.15, 0.26, 0.36), Color::srgb(0.55, 0.66, 0.72));
    let spine: Vec<Vec3> = (0..=16)
        .map(|step| {
            let share = step as f32 / 16.0;
            frame.point(
                Vec3::new(
                    18.0 - 40.0 * share,
                    1.6 * (share * 3.4).sin() + 3.0 * share * share,
                    0.0,
                ) * size,
            )
        })
        .collect();
    let wide = |share: f32| {
        size * (5.4
            * (1.0 - (1.0 - (share / 0.32).min(1.0)).powi(2)).sqrt()
            * (1.0 - ((share - 0.32) / 0.68).clamp(0.0, 1.0)).powf(0.8)
            + 0.35)
    };
    let parts = &mut site.parts;
    horn(&mut parts.made, &spine, wide, 18, |_| back);
    let under: Vec<Vec3> = spine[1..10]
        .iter()
        .map(|at| *at - Vec3::Y * 0.9 * size)
        .collect();
    horn(
        &mut parts.made,
        &under,
        |share| wide(0.06 + share * 0.5) * 0.93,
        18,
        |_| belly,
    );
    let tail = spine[16];
    let axis =
        |x: f32, y: f32, z: f32| frame.point(Vec3::new(x, y, z) * size) - frame.point(Vec3::ZERO);
    for side in [-1.0f32, 1.0] {
        let quad = |points: [Vec3; 4], parts: &mut super::Parts| {
            let normal = (points[1] - points[0])
                .cross(points[2] - points[0])
                .normalize_or(Vec3::Y);
            parts
                .leaves
                .quad(points, if normal.y < 0.0 { -normal } else { normal }, back);
        };
        quad(
            [
                tail + axis(2.0, 0.0, 0.0),
                tail + axis(-1.0, 0.6, side * 4.0),
                tail + axis(-4.4, 1.6, side * 6.6),
                tail + axis(-1.6, 0.4, 0.0),
            ],
            parts,
        );
        let root = spine[5];
        quad(
            [
                root + axis(1.6, -2.4, side * 3.6),
                root + axis(-1.4, -2.6, side * 3.6),
                root + axis(-7.0, -5.0, side * 12.0),
                root + axis(-4.0, -4.6, side * 12.4),
            ],
            parts,
        );
    }
}

/// A small submarine and its beam.
fn submarine(site: &mut Site, at: Vec3, turn: f32, dice: &mut Dice) {
    let paint = [ORANGE, Color::srgb(0.86, 0.7, 0.3), PALE][dice.below(3)];
    let frame = standing(at, turn);
    let parts = &mut site.parts;
    let spine: Vec<Vec3> = (0..=10)
        .map(|step| frame.point(Vec3::new(8.0 - 16.0 * step as f32 / 10.0, 0.0, 0.0)))
        .collect();
    parts.made.finish(0.25, 0.2);
    horn(
        &mut parts.made,
        &spine,
        |share| {
            2.7 * (1.0 - (2.0 * share - 0.9).abs().min(1.0).powf(2.6))
                .max(0.02)
                .powf(0.5)
        },
        18,
        |_| paint,
    );
    parts.made.finish(0.5, 0.0);
    egg(
        &mut parts.neon,
        frame.point(Vec3::new(6.2, 0.3, 0.0)),
        Vec3::splat(1.7),
        14,
        shade(LAMP_COLD, 0.3),
        shade(LAMP_COLD, 0.7),
    );
    parts.made.bevelled_block(
        &frame,
        Vec3::new(-2.0, 2.2, -0.9),
        Vec3::new(1.6, 5.0, 0.9),
        0.4,
        paint,
    );
    parts.made.bar(
        &frame,
        Vec3::new(-0.6, 5.0, 0.0),
        Vec3::new(-0.6, 7.6, 0.0),
        0.24,
        DARK,
    );
    for (y, z) in [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)] {
        parts.made.bar(
            &frame,
            Vec3::new(-6.4, y * 0.2, z * 0.2),
            Vec3::new(-8.2, y, z),
            0.7,
            DARK,
        );
    }
    cylinder(
        &mut parts.made,
        frame.point(Vec3::new(-8.0, 0.0, 0.0)),
        frame.point(Vec3::new(-9.4, 0.0, 0.0)),
        1.7,
        1.7,
        14,
        DARK,
        STEEL,
    );
    let nose = frame.point(Vec3::new(8.0, -0.6, 0.0));
    cone(
        &mut parts.glow,
        nose,
        frame.point(Vec3::new(70.0, -14.0, 0.0)),
        0.8,
        13.0,
        shade(LAMP_COLD, 0.14),
    );
}
