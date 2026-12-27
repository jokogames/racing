//! The worlds people built all of: the avenues after the rain and the foundry on the lava.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::Surfaces;
use super::kit::*;
use crate::dice::Dice;
use crate::geometry::Frame;
use crate::palette::zone_neon;
use crate::track::course::Paint;

const WORLD: fn() -> Frame = || Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);

/// A city after the rain: avenues square to each other, towers in terraces, bridges between them,
/// trees along the road, everything lit twice, once in the ground.
pub fn city(site: &mut Site) -> Surfaces {
    let walls = [
        SLATE,
        Color::srgb(0.26, 0.28, 0.34),
        Color::srgb(0.17, 0.22, 0.32),
        Color::srgb(0.34, 0.33, 0.37),
        Color::srgb(0.15, 0.27, 0.34),
    ];
    site.road(&Paint {
        road: Color::srgb(0.17, 0.185, 0.23),
        faint: Color::srgb(0.5, 0.54, 0.62),
        barrier: Color::srgb(0.2, 0.24, 0.34),
        stripe: Color::srgb(0.66, 0.7, 0.8),
        edge: STEEL,
        dark: DARK,
        plates: 0.0,
    });
    let ground = site.lowest - 2.2;
    site.water(ground, Color::srgb(0.1, 0.11, 0.14));
    site.columns(44.0, 2.4, |_, _| ground, CONCRETE);
    site.lamps(64.0, 10.0, DARK, LAMP);
    let mut dice = Dice::new(0xC177);
    const CELL: f32 = 78.0;
    let (min, max) = (site.min - 460.0, site.max + 460.0);
    let (columns, rows) = (
        ((max.x - min.x) / CELL) as usize,
        ((max.y - min.y) / CELL) as usize,
    );
    for row in 0..rows {
        for column in 0..columns {
            let middle = min + (Vec2::new(column as f32, row as f32) + 0.5) * CELL;
            let near = site.near(middle);
            let half = ((near.gap - 8.0) / 1.42).min(28.0);
            if half < 7.0 {
                continue;
            }
            site.stand_away(near.gap);
            let at = Vec3::new(middle.x, ground, middle.y);
            let frame = standing(at, 0.0);
            // A raised pavement under every block.
            site.parts.made.bevelled_block(
                &frame,
                Vec3::new(-half - 2.0, -1.0, -half - 2.0),
                Vec3::new(half + 2.0, 0.7, half + 2.0),
                0.2,
                Color::srgb(0.24, 0.26, 0.31),
            );
            let quarter = noise(middle / 520.0);
            if quarter < -0.42 && near.gap < 200.0 {
                garden(site, &frame, half, &mut dice);
                continue;
            }
            // The tallest stand back from the road.
            let tall = (34.0 + 150.0 * (0.5 + quarter).max(0.0) * dice.range(0.35, 1.0))
                * if near.gap < 60.0 { 0.62 } else { 1.0 };
            high_rise(
                site,
                &frame,
                half,
                tall,
                walls[dice.below(walls.len())],
                near.gap < 120.0,
                &mut dice,
            );
        }
    }
    site.stand_away(0.0);
    for distance in site.along(690.0, 380.0) {
        skybridge(site, distance, &mut dice);
    }
    for distance in site.along(420.0, 170.0) {
        let light = shade(zone_neon(site.track, distance), 1.9);
        portal(site, distance, Color::srgb(0.2, 0.22, 0.28), STEEL, light);
    }
    monorail(site, ground);
    // Trees between the road and the pavements.
    for place in site.places(0x72EE, 21.0, 4.0, 7.5) {
        site.stand_away(place.gap);
        let kind = Conifer {
            trunk: 0.32,
            bare: 0.34,
            wide: 3.2,
            tiers: 5,
            boughs: 7,
            bark: Color::srgb(0.2, 0.16, 0.17),
            deep: Color::srgb(0.07, 0.16, 0.18),
            tip: Color::srgb(0.24, 0.42, 0.38),
        };
        let tall = dice.range(6.0, 9.0);
        conifer(
            &mut site.parts,
            Vec3::new(place.at.x, ground, place.at.y),
            tall,
            &kind,
            &mut dice,
        );
    }
    site.stand_away(0.0);
    // What flies between the towers, in lanes.
    for place in site.places(0xF1E5, 62.0, -60.0, 330.0) {
        site.stand_away(place.gap);
        let lane = (dice.below(3) as f32) * 24.0;
        let at = Vec3::new(place.at.x, place.road + 58.0 + lane, place.at.y);
        let turn = if dice.below(2) == 0 { 0.0 } else { PI / 2.0 };
        let frame = standing(at, turn);
        site.parts.made.bevelled_block(
            &frame,
            Vec3::new(-2.6, -0.6, -1.1),
            Vec3::new(2.6, 0.7, 1.1),
            0.4,
            DARK,
        );
        site.parts.neon.block(
            &frame,
            Vec3::new(2.5, -0.3, -0.9),
            Vec3::new(2.7, 0.1, 0.9),
            LAMP_COLD,
        );
        site.parts.neon.block(
            &frame,
            Vec3::new(-2.7, -0.3, -0.9),
            Vec3::new(-2.5, 0.1, 0.9),
            RED_LIGHT,
        );
    }
    site.stand_away(0.0);
    super::sea::skyline(site, 900.0, ground, 260.0, &mut dice);
    Surfaces {
        road_finish: Vec3::new(0.12, 1.0, 0.42),
        wet: 0.5,
        windows: 0.55,
        waves: Vec4::new(0.012, 9.0, 0.8, 0.0),
        water_rough: 0.1,
        ..default()
    }
}

/// A tower in terraces: a lit ground floor, set back as it goes up, its crown and its signs.
fn high_rise(
    site: &mut Site,
    frame: &Frame,
    half: f32,
    tall: f32,
    wall: Color,
    near: bool,
    dice: &mut Dice,
) {
    let trim = shade(wall, 1.5);
    let light = site.look.neons[dice.below(3)];
    let parts = &mut site.parts;
    let mut size = Vec2::new(half * dice.range(0.82, 1.0), half * dice.range(0.82, 1.0));
    // The ground floor, glass and light under a canopy.
    parts.made.block(
        frame,
        Vec3::new(-size.x, 0.0, -size.y),
        Vec3::new(size.x, 7.0, size.y),
        DARK,
    );
    if near {
        parts.neon.block(
            frame,
            Vec3::new(-size.x + 1.5, 1.2, -size.y - 0.1),
            Vec3::new(size.x - 1.5, 5.0, size.y + 0.1),
            shade(LAMP, 0.4),
        );
        parts.neon.block(
            frame,
            Vec3::new(-size.x - 0.1, 1.2, -size.y + 1.5),
            Vec3::new(size.x + 0.1, 5.0, size.y - 1.5),
            shade(LAMP, 0.4),
        );
        for post in 0..5 {
            let share = post as f32 / 4.0 * 2.0 - 1.0;
            parts.made.block(
                frame,
                Vec3::new(share * size.x - 0.5, 0.0, -size.y - 0.5),
                Vec3::new(share * size.x + 0.5, 7.0, size.y + 0.5),
                trim,
            );
            parts.made.block(
                frame,
                Vec3::new(-size.x - 0.5, 0.0, share * size.y - 0.5),
                Vec3::new(size.x + 0.5, 7.0, share * size.y + 0.5),
                trim,
            );
        }
    }
    parts.made.block(
        frame,
        Vec3::new(-size.x - 1.6, 6.4, -size.y - 1.6),
        Vec3::new(size.x + 1.6, 7.4, size.y + 1.6),
        trim,
    );
    let mut low = 7.4;
    let steps = 1 + dice.below(3);
    for step in 0..=steps {
        let high = if step == steps {
            tall
        } else {
            low + (tall - low) * dice.range(0.35, 0.65)
        };
        parts.windowed.block(
            frame,
            Vec3::new(-size.x, low, -size.y),
            Vec3::new(size.x, high, size.y),
            wall,
        );
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = Vec2::new(x * size.x, z * size.y);
            parts.made.block(
                frame,
                Vec3::new(at.x - 0.7, low, at.y - 0.7),
                Vec3::new(at.x + 0.7, high + 1.4, at.y + 0.7),
                trim,
            );
        }
        parts.made.block(
            frame,
            Vec3::new(-size.x - 0.6, high, -size.y - 0.6),
            Vec3::new(size.x + 0.6, high + 1.1, size.y + 0.6),
            trim,
        );
        if step == steps || dice.below(3) == 0 {
            // A line of light under the eave.
            parts.neon.block(
                frame,
                Vec3::new(-size.x - 0.7, high - 0.7, -size.y - 0.7),
                Vec3::new(size.x + 0.7, high - 0.1, size.y + 0.7),
                shade(light, 1.5),
            );
        }
        low = high + 1.1;
        if step < steps {
            size *= dice.range(0.66, 0.86);
        }
    }
    if near && dice.below(2) == 0 {
        // A sign up one side.
        let (from, to) = (14.0, (tall * 0.55).clamp(20.0, 46.0));
        let side = if dice.below(2) == 0 { 1.0f32 } else { -1.0 };
        let z = side * half;
        let (z0, z1) = (z.min(z + side * 3.4), z.max(z + side * 3.4));
        parts.made.bevelled_block(
            frame,
            Vec3::new(-0.7, from, z0),
            Vec3::new(0.7, to, z1),
            0.2,
            DARK,
        );
        let color = site.look.neons[dice.below(3)];
        let parts = &mut site.parts;
        let bands = ((to - from) / 4.4) as usize;
        for band in 0..bands {
            let y = from + 1.0 + band as f32 * 4.4;
            let share = [0.55, 1.0, 0.75, 0.35][(band + dice.below(2)) % 4];
            let middle = (z0 + z1) / 2.0;
            let wide = 1.3 * share;
            parts.neon.block(
                frame,
                Vec3::new(-0.8, y, middle - wide),
                Vec3::new(0.8, y + 0.7, middle + wide),
                shade(color, 1.8),
            );
            parts.neon.block(
                frame,
                Vec3::new(-0.8, y + 1.3, middle - 0.35),
                Vec3::new(0.8, y + 3.2, middle + 0.35),
                shade(color, 1.2),
            );
        }
    }
    // Machines on the roof, a mast on the tallest.
    for _ in 0..3 {
        let (x, z) = (
            dice.range(-0.6, 0.6) * size.x,
            dice.range(-0.6, 0.6) * size.y,
        );
        let unit = Vec3::new(
            dice.range(1.5, 4.0),
            dice.range(2.0, 4.5),
            dice.range(1.5, 3.5),
        );
        parts_block(site, frame, Vec3::new(x, low, z), unit);
    }
    if tall > 110.0 {
        let foot = frame.point(Vec3::new(0.0, low, 0.0));
        lattice(
            &mut site.parts.made,
            foot,
            foot + Vec3::Y * 34.0,
            3.4,
            0.8,
            3.8,
            0.3,
            STEEL,
        );
        site.parts.neon.block(
            &standing(foot + Vec3::Y * 34.6, 0.0),
            Vec3::splat(-0.8),
            Vec3::splat(0.8),
            RED_LIGHT,
        );
    }
}

fn parts_block(site: &mut Site, frame: &Frame, at: Vec3, size: Vec3) {
    site.parts.made.bevelled_block(
        frame,
        at - Vec3::new(size.x, 0.2, size.z),
        at + size,
        0.3,
        STEEL,
    );
}

/// A square with its pond, its trees and its lights.
fn garden(site: &mut Site, frame: &Frame, half: f32, dice: &mut Dice) {
    let parts = &mut site.parts;
    parts.wild.block(
        frame,
        Vec3::new(-half, 0.0, -half),
        Vec3::new(half, 1.2, half),
        Color::srgb(0.12, 0.2, 0.18),
    );
    for _ in 0..(half * 0.7) as usize {
        let at = frame.point(Vec3::new(
            dice.range(-0.9, 0.9) * half,
            1.0,
            dice.range(-0.9, 0.9) * half,
        ));
        let tall = dice.range(8.0, 15.0);
        let kind = Conifer {
            trunk: tall * 0.04,
            bare: 0.3,
            wide: tall * 0.38,
            tiers: 6,
            boughs: 7,
            bark: Color::srgb(0.2, 0.16, 0.17),
            deep: Color::srgb(0.07, 0.17, 0.18),
            tip: Color::srgb(0.26, 0.46, 0.4),
        };
        conifer(parts, at, tall, &kind, dice);
    }
    for _ in 0..5 {
        let at = frame.point(Vec3::new(
            dice.range(-0.8, 0.8) * half,
            1.2,
            dice.range(-0.8, 0.8) * half,
        ));
        cylinder(
            &mut parts.made,
            at,
            at + Vec3::Y * 3.4,
            0.16,
            0.12,
            6,
            DARK,
            DARK,
        );
        parts.neon.block(
            &standing(at + Vec3::Y * 3.8, 0.0),
            Vec3::splat(-0.4),
            Vec3::splat(0.4),
            LAMP,
        );
        halo(&mut parts.glow, at + Vec3::Y * 3.8, 6.0, shade(LAMP, 0.15));
    }
}

/// A building thrown across the avenue, from one tower to another.
fn skybridge(site: &mut Site, distance: f32, dice: &mut Dice) {
    let (frame, half) = site.frame(distance);
    let reach = half + 13.0;
    let (low, high) = (CLEAR + 8.0, CLEAR + 24.0);
    for side in [-1.0f32, 1.0] {
        let foot = frame.point(Vec3::new(0.0, 0.0, side * reach));
        let near = site.near(Vec2::new(foot.x, foot.z));
        if near.gap < 11.0 {
            return;
        }
    }
    let light = shade(zone_neon(site.track, distance), 1.8);
    let wall = SLATE;
    let parts = &mut site.parts;
    for side in [-1.0f32, 1.0] {
        let z = side * reach;
        parts.windowed.block(
            &frame,
            Vec3::new(-9.0, -12.0, z - 7.0),
            Vec3::new(9.0, high + dice.range(14.0, 40.0), z + 7.0),
            wall,
        );
        for x in [-9.0f32, 9.0] {
            parts.made.block(
                &frame,
                Vec3::new(x - 0.6, -12.0, z - side * 7.0 - 0.6),
                Vec3::new(x + 0.6, high + 14.0, z - side * 7.0 + 0.6),
                PALE,
            );
        }
    }
    parts.windowed.block(
        &frame,
        Vec3::new(-7.0, low, -reach),
        Vec3::new(7.0, high, reach),
        wall,
    );
    for (y, color) in [(low - 1.0, STEEL), (high, PALE)] {
        parts.made.block(
            &frame,
            Vec3::new(-8.0, y, -reach),
            Vec3::new(8.0, y + 1.2, reach),
            color,
        );
    }
    for x in [-7.6f32, 7.6] {
        parts.neon.block(
            &frame,
            Vec3::new(x - 0.3, low - 1.3, -reach + 7.0),
            Vec3::new(x + 0.3, low - 0.9, reach - 7.0),
            light,
        );
    }
}

/// A rail over the pavements, its trains lit.
fn monorail(site: &mut Site, ground: f32) {
    let step = 14.0;
    let count = (site.track.length() / step) as usize;
    let mut run: Vec<Vec3> = Vec::new();
    let mut runs: Vec<Vec<Vec3>> = Vec::new();
    for index in 0..count {
        let point = site.track.point_at(index as f32 * step);
        let at = site.beside(&point, -point.half_width - 8.5, 15.0);
        let near = site.near(Vec2::new(at.x, at.z));
        if near.gap > 5.5 {
            run.push(at);
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    runs.push(run);
    for run in runs.iter().filter(|run| run.len() > 12) {
        pipe(&mut site.parts.made, run, 1.0, 6, CONCRETE);
        for (index, at) in run.iter().enumerate() {
            if index % 3 == 0 {
                cylinder(
                    &mut site.parts.made,
                    at.with_y(ground),
                    *at,
                    1.3,
                    0.9,
                    10,
                    CONCRETE,
                    CONCRETE,
                );
            }
            // A train of three cars now and then.
            if index % 46 < 3 && index + 1 < run.len() {
                let along = (run[index + 1] - *at).normalize();
                let frame =
                    Frame::new(*at + Vec3::Y * 1.0, along, along.cross(Vec3::Y).normalize());
                let parts = &mut site.parts;
                parts.made.bevelled_block(
                    &frame,
                    Vec3::new(0.4, 0.0, -1.9),
                    Vec3::new(step - 0.4, 4.4, 1.9),
                    0.7,
                    PALE,
                );
                parts.neon.block(
                    &frame,
                    Vec3::new(1.4, 1.8, -2.0),
                    Vec3::new(step - 1.4, 3.3, 2.0),
                    shade(LAMP, 0.7),
                );
            }
        }
    }
}

/// A foundry on a lake of lava, in the crater of what feeds it.
pub fn forge(site: &mut Site) -> Surfaces {
    let basalt = Color::srgb(0.17, 0.16, 0.19);
    let iron = Color::srgb(0.27, 0.27, 0.32);
    let fire = Color::linear_rgb(2.6, 0.9, 0.16);
    site.road(&Paint {
        road: Color::srgb(0.19, 0.195, 0.235),
        faint: Color::srgb(0.5, 0.46, 0.46),
        barrier: iron,
        stripe: ORANGE,
        edge: Color::srgb(0.5, 0.42, 0.38),
        dark: Color::srgb(0.08, 0.08, 0.1),
        plates: 0.26,
    });
    let bounds = (site.min, site.max);
    let level = site.lowest - 19.0;
    site.terrain(
        16.0,
        320.0,
        5.0,
        16.0,
        1.7,
        |at, road, gap| {
            let off = (at - at.clamp(bounds.0, bounds.1)).length();
            // Islands of rock in the fire, and the crater's wall all around.
            let isles = rough(at, 150.0, 4) * 105.0 * smooth_step(4.0, 60.0, gap);
            let wall =
                smooth_step(170.0, 520.0, off) * (150.0 + 260.0 * (0.5 + rough(at, 260.0, 3)));
            road.lerp(level, 0.55) - 12.0 + isles + wall
        },
        |at, slope, _| {
            // Warmed by the fire near it.
            let heat = 1.0 - smooth_step(0.0, 9.0, at.y - level);
            blend(
                shade(basalt, 0.8 + 0.4 * slope),
                Color::srgb(0.62, 0.2, 0.08),
                heat * 0.8,
            )
        },
    );
    site.water(level, Color::srgb(0.1, 0.045, 0.04));
    site.columns(58.0, 3.0, |site, at| site.floor(at).min(level), iron);
    site.lamps(84.0, 9.0, DARK, LAMP);
    let mut dice = Dice::new(0xF1E);
    for distance in site.along(390.0, 160.0) {
        let light = shade(zone_neon(site.track, distance), 1.9);
        portal(site, distance, iron, STEEL, light);
        // A ladle hung over the road.
        let (frame, half) = site.frame(distance + 0.01);
        let parts = &mut site.parts;
        let z = dice.range(-0.5, 0.5) * half;
        for dz in [-3.0f32, 3.0] {
            parts.made.bar(
                &frame,
                Vec3::new(0.0, CLEAR + 8.0, z + dz),
                Vec3::new(0.0, CLEAR + 18.0, z + dz),
                0.3,
                DARK,
            );
        }
    }
    for place in site.places(0xF0B6, 96.0, 24.0, 300.0) {
        site.stand_away(place.gap);
        let floor = site.floor(place.at).max(level - 6.0);
        let at = Vec3::new(place.at.x, floor, place.at.y);
        match dice.below(8) {
            0 | 1 => furnace(site, at, place.road, &mut dice, iron, fire),
            2 | 3 => chimneys(
                site,
                at,
                dice.range(70.0, 130.0) + place.road - floor,
                &mut dice,
                iron,
            ),
            4 => tanks(site, at, place.road, &mut dice),
            5 => {
                let turn = dice.range(0.0, TAU);
                let frame = standing(at.with_y(floor.max(place.road - 16.0)), turn);
                tower(
                    &mut site.parts,
                    &frame,
                    Vec2::new(17.0, 11.0),
                    dice.range(16.0, 32.0),
                    iron,
                    STEEL,
                );
                for vent in 0..3 {
                    let x = -10.0 + 10.0 * vent as f32;
                    site.parts.neon.block(
                        &frame,
                        Vec3::new(x - 2.4, 2.0, -11.2),
                        Vec3::new(x + 2.4, 7.0, 11.2),
                        shade(fire, 0.45),
                    );
                }
            }
            _ => {
                let size = dice.range(3.0, 11.0);
                boulder(
                    &mut site.parts.wild,
                    at,
                    Vec3::new(1.0, 1.3, 1.1) * size,
                    &mut dice,
                    basalt,
                );
            }
        }
    }
    site.stand_away(0.0);
    ducts(site, iron, fire);
    volcano(site, level, basalt, fire);
    Surfaces {
        road_finish: Vec3::new(0.26, 1.0, 0.2),
        grain: 1.7,
        beds: 0.3,
        windows: 0.75,
        waves: Vec4::new(0.02, 30.0, 0.2, 1.0),
        water_rough: 0.6,
        ..default()
    }
}

fn smooth_step(from: f32, to: f32, value: f32) -> f32 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// A blast furnace: a belly of iron in its frame, metal running out of its foot.
fn furnace(site: &mut Site, at: Vec3, road: f32, dice: &mut Dice, iron: Color, fire: Color) {
    let foot = at.with_y(at.y.max(road - 22.0));
    let size = dice.range(0.8, 1.25);
    let parts = &mut site.parts;
    cylinder(
        &mut parts.made,
        at - Vec3::Y * 12.0,
        foot,
        15.0 * size,
        14.0 * size,
        20,
        DARK,
        iron,
    );
    let profile = [
        (11.0, 0.0),
        (11.0, 8.0),
        (13.5, 16.0),
        (12.0, 26.0),
        (7.5, 40.0),
        (7.5, 47.0),
        (3.0, 52.0),
        (3.0, 60.0),
    ]
    .map(|(r, y)| (r * size, y * size));
    parts.made.finish(0.42, 0.4);
    turned(&mut parts.made, foot, &profile, 24, |step| {
        if step % 3 == 2 { RUST } else { iron }
    });
    for (y, r) in [(8.0, 11.4), (16.0, 13.9), (26.0, 12.4), (40.0, 8.0)] {
        cylinder(
            &mut parts.made,
            foot + Vec3::Y * (y - 0.5) * size,
            foot + Vec3::Y * (y + 0.5) * size,
            r * size,
            r * size,
            24,
            STEEL,
            STEEL,
        );
    }
    parts.made.finish(0.5, 0.0);
    // Its mouths, and what comes out of them.
    let turn = dice.range(0.0, TAU);
    for mouth in 0..6 {
        let angle = turn + TAU * mouth as f32 / 6.0;
        let frame = standing(foot, angle);
        parts.neon.block(
            &frame,
            Vec3::new(10.6, 1.6, -1.5) * size,
            Vec3::new(11.3, 5.0, 1.5) * size,
            fire,
        );
        parts.neon.block(
            &frame,
            Vec3::new(12.2, 14.0, -0.8) * size,
            Vec3::new(13.8, 15.2, 0.8) * size,
            shade(fire, 0.7),
        );
        cylinder(
            &mut parts.made,
            frame.point(Vec3::new(17.0, -8.0, 0.0) * size),
            frame.point(Vec3::new(17.0, 46.0, 0.0) * size),
            0.8 * size,
            0.8 * size,
            8,
            STEEL,
            STEEL,
        );
        parts.made.bar(
            &frame,
            Vec3::new(17.0, 44.0, 0.0) * size,
            Vec3::new(7.0, 46.0, 0.0) * size,
            0.9 * size,
            STEEL,
        );
        parts.made.bar(
            &frame,
            Vec3::new(17.0, 24.0, 0.0) * size,
            Vec3::new(12.0, 24.0, 0.0) * size,
            0.7 * size,
            STEEL,
        );
    }
    let frame = standing(foot, turn);
    let run: Vec<Vec3> = [
        (11.0, 1.4),
        (19.0, 1.0),
        (23.0, -1.0),
        (24.6, -9.0),
        (25.0, -24.0),
    ]
    .iter()
    .map(|(x, y)| frame.point(Vec3::new(*x, *y, 0.0) * size))
    .collect();
    horn(
        &mut parts.neon,
        &run,
        |share| (1.1 - 0.5 * share) * size,
        8,
        |_| fire,
    );
    halo(
        &mut parts.glow,
        foot + Vec3::Y * 3.0 * size,
        34.0 * size,
        Color::linear_rgb(0.3, 0.085, 0.015),
    );
    let top = foot + Vec3::Y * 60.0 * size;
    horn(
        &mut parts.neon,
        &[top, top + Vec3::Y * 4.0, top + Vec3::new(1.5, 9.0, 0.6)],
        |share| 2.4 * size * (1.0 - share) + 0.02,
        8,
        |share| blend(fire, Color::linear_rgb(1.2, 0.25, 0.04), share),
    );
    halo(
        &mut parts.glow,
        top + Vec3::Y * 4.0,
        22.0,
        Color::linear_rgb(0.34, 0.12, 0.03),
    );
}

/// Three chimneys in a row, banded, their mouths glowing.
fn chimneys(site: &mut Site, at: Vec3, tall: f32, dice: &mut Dice, iron: Color) {
    let turn = dice.range(0.0, TAU);
    let frame = standing(at, turn);
    let parts = &mut site.parts;
    for stack in 0..3 {
        let foot = frame.point(Vec3::new((stack as f32 - 1.0) * 15.0, -8.0, 0.0));
        let tall = tall * (1.0 - 0.13 * stack as f32);
        let wide = tall * 0.045;
        turned(
            &mut parts.made,
            foot,
            &[
                (wide * 1.5, 0.0),
                (wide * 1.1, tall * 0.2),
                (wide, tall * 0.9),
                (wide * 1.16, tall * 0.96),
                (wide * 1.16, tall),
            ],
            18,
            |_| iron,
        );
        for band in 0..2 {
            let y = tall * (0.78 + 0.1 * band as f32);
            cylinder(
                &mut parts.made,
                foot + Vec3::Y * y,
                foot + Vec3::Y * (y + tall * 0.035),
                wide * 1.07,
                wide * 1.07,
                18,
                ORANGE,
                ORANGE,
            );
        }
        let top = foot + Vec3::Y * tall;
        cylinder(
            &mut parts.neon,
            top,
            top + Vec3::Y * 0.2,
            wide,
            wide,
            14,
            Color::linear_rgb(1.8, 0.5, 0.1),
            Color::linear_rgb(1.8, 0.5, 0.1),
        );
        for puff in 0..4 {
            smoke(
                &mut parts.glow,
                top + Vec3::new(
                    puff as f32 * 5.0,
                    7.0 + puff as f32 * 11.0,
                    puff as f32 * 2.0,
                ),
                8.0 + puff as f32 * 6.0,
                Color::linear_rgb(0.16, 0.055, 0.03),
            );
        }
    }
    for y in [0.35, 0.6] {
        parts.made.bar(
            &frame,
            Vec3::new(-15.0, tall * y, 0.0),
            Vec3::new(15.0, tall * y, 0.0),
            1.2,
            STEEL,
        );
    }
}

/// Round tanks on their legs, a pipe from each to the next.
fn tanks(site: &mut Site, at: Vec3, road: f32, dice: &mut Dice) {
    let deck = at.y.max(road - 12.0);
    let frame = standing(at.with_y(deck), dice.range(0.0, TAU));
    let parts = &mut site.parts;
    for index in 0..3 {
        let x = (index as f32 - 1.0) * 21.0;
        let middle = frame.point(Vec3::new(x, 15.0, 0.0));
        parts.made.finish(0.28, 0.5);
        egg(&mut parts.made, middle, Vec3::splat(8.6), 24, STEEL, PALE);
        parts.made.finish(0.5, 0.0);
        cylinder(
            &mut parts.made,
            middle - Vec3::Y * 0.6,
            middle + Vec3::Y * 0.6,
            8.9,
            8.9,
            24,
            ORANGE,
            ORANGE,
        );
        for leg in 0..6 {
            let angle = TAU * leg as f32 / 6.0;
            let out = Vec3::new(angle.cos(), 0.0, angle.sin()) * 8.0;
            parts.made.bar(
                &WORLD(),
                middle + out,
                middle + out * 1.08 - Vec3::Y * (15.0 + deck - at.y + 8.0),
                0.8,
                STEEL,
            );
        }
        if index < 2 {
            parts.made.bar(
                &frame,
                Vec3::new(x, 25.0, 0.0),
                Vec3::new(x + 21.0, 25.0, 0.0),
                1.1,
                RUST,
            );
        }
        parts.made.bar(
            &frame,
            Vec3::new(x, 23.0, 0.0),
            Vec3::new(x, 25.0, 0.0),
            1.1,
            RUST,
        );
    }
}

/// Pipes along the road, and a channel of metal running beside them.
fn ducts(site: &mut Site, iron: Color, fire: Color) {
    for start in site.along(1000.0, 40.0) {
        for (index, (off, up, wide, color)) in [
            (9.0, 4.0, 1.5, RUST),
            (13.0, 5.5, 2.1, iron),
            (18.0, 1.0, 1.7, DARK),
        ]
        .into_iter()
        .enumerate()
        {
            let mut run = Vec::new();
            for step in 0..46 {
                let point = site.track.point_at(start + step as f32 * 10.0);
                let at = site.beside(&point, point.half_width + off, up);
                if site.near(Vec2::new(at.x, at.z)).gap < 5.0 {
                    break;
                }
                run.push(at);
            }
            pipe(&mut site.parts.made, &run, wide, 12, color);
            if index == 2 {
                let above: Vec<Vec3> = run.iter().map(|at| *at + Vec3::Y * 1.2).collect();
                pipe(&mut site.parts.neon, &above, 0.95, 6, fire);
            } else {
                for at in run.iter().step_by(4) {
                    let floor = site.floor(Vec2::new(at.x, at.z));
                    site.parts
                        .made
                        .bar(&WORLD(), *at, at.with_y(floor - 3.0), 1.0, STEEL);
                }
            }
        }
    }
}

/// What it all stands in the shadow of.
fn volcano(site: &mut Site, level: f32, basalt: Color, fire: Color) {
    let at = Vec3::new(site.middle().x, level, site.min.y - 900.0);
    const SIDES: usize = 40;
    let profile = [
        (760.0, 0.0),
        (560.0, 90.0),
        (380.0, 210.0),
        (240.0, 350.0),
        (150.0, 480.0),
        (118.0, 540.0),
        (92.0, 520.0),
        (0.0, 505.0),
    ];
    let place = |ring: usize, side: usize| {
        let (r, y) = profile[ring];
        let angle = TAU * (side % SIDES) as f32 / SIDES as f32;
        let out = Vec2::from_angle(angle);
        let push = 1.0 + 0.22 * noise(out * 3.0 + ring as f32 * 0.35);
        at + Vec3::new(
            out.x * r * push,
            y * (1.0 + 0.05 * noise(out * 5.0)),
            out.y * r * push,
        )
    };
    for ring in 0..profile.len() - 1 {
        for side in 0..SIDES {
            let color = if ring + 2 >= profile.len() {
                Color::srgb(0.7, 0.22, 0.08)
            } else {
                basalt
            };
            site.parts.wild.quad_facing_up(
                [
                    place(ring, side),
                    place(ring, side + 1),
                    place(ring + 1, side + 1),
                    place(ring + 1, side),
                ],
                color,
            );
        }
    }
    // Rivers of fire down its side toward the circuit.
    for river in 0..5 {
        let side = 6 + river * 2;
        let points: Vec<Vec3> = (0..6)
            .rev()
            .map(|ring| place(ring, side + (ring * river) % 2) + Vec3::Y * 3.0)
            .collect();
        horn(
            &mut site.parts.neon,
            &points,
            |share| 5.0 + 9.0 * share,
            6,
            |share| blend(fire, Color::linear_rgb(0.9, 0.16, 0.03), share),
        );
    }
    let top = at + Vec3::Y * 540.0;
    for puff in 0..6 {
        smoke(
            &mut site.parts.glow,
            top + Vec3::new(puff as f32 * 46.0, puff as f32 * 70.0, puff as f32 * 14.0),
            130.0 + puff as f32 * 50.0,
            Color::linear_rgb(0.34, 0.09, 0.03),
        );
    }
}
