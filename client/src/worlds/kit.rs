//! What the worlds are built with: where the road is, places to stand things clear of it, the
//! ground under it, and the shapes nearly everything is made of.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use racing_sim::track::{Track, TrackPoint};

use super::{Look, Parts};
use crate::dice::Dice;
use crate::geometry::{Frame, Geometry};
use crate::track::course::{self, Onto, Paint};
use crate::track::{SLAB, WALL_HEIGHT, WALL_THICKNESS};
use crate::world;

/// What every world has of these, so they are one family.
pub const STEEL: Color = Color::srgb(0.3, 0.35, 0.43);
pub const SLATE: Color = Color::srgb(0.2, 0.24, 0.32);
pub const DARK: Color = Color::srgb(0.1, 0.115, 0.15);
pub const PALE: Color = Color::srgb(0.76, 0.8, 0.86);
pub const CONCRETE: Color = Color::srgb(0.5, 0.53, 0.58);
pub const ORANGE: Color = Color::srgb(0.92, 0.44, 0.12);
pub const TEAL: Color = Color::srgb(0.12, 0.42, 0.52);
pub const NAVY: Color = Color::srgb(0.12, 0.2, 0.36);
pub const RUST: Color = Color::srgb(0.6, 0.28, 0.18);
pub const LAMP: Color = Color::linear_rgb(2.2, 1.35, 0.6);
pub const LAMP_COLD: Color = Color::linear_rgb(0.9, 1.7, 2.3);
pub const RED_LIGHT: Color = Color::linear_rgb(2.4, 0.25, 0.18);

/// How far apart the places the road is known by stand along the lap, in meters.
const SPOT: f32 = 14.0;

/// The road here and there along the lap, seen from above, in the world's `x` and `z`.
struct Spot {
    at: Vec2,
    half: f32,
    /// The lowest edge of the road.
    low: f32,
    middle: f32,
}

/// The road as seen from somewhere beside it.
#[derive(Debug, Clone, Copy)]
pub struct Near {
    /// Meters from its edge, negative over it.
    pub gap: f32,
    /// How high it is there.
    pub height: f32,
}

pub struct Site<'a> {
    pub track: &'a Track,
    pub look: &'a Look,
    pub parts: Parts,
    spots: Vec<Spot>,
    /// The corners of the ground the road covers.
    pub min: Vec2,
    pub max: Vec2,
    pub lowest: f32,
    pub highest: f32,
    pub ground: Option<Ground>,
}

/// A place beside the road.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub at: Vec2,
    pub gap: f32,
    /// The height of the nearest road.
    pub road: f32,
}

impl<'a> Site<'a> {
    pub fn new(track: &'a Track, look: &'a Look) -> Self {
        let count = (track.length() / SPOT).ceil() as usize;
        let spots: Vec<Spot> = (0..count)
            .map(|index| {
                let point = track.point_at(track.length() * index as f32 / count as f32);
                let edge = |side: f32| track.height_beside(&point, side * point.half_width);
                let at = world::position(point.position, 0.0);
                Spot {
                    at: Vec2::new(at.x, at.z),
                    half: point.half_width,
                    low: edge(1.0).min(edge(-1.0)),
                    middle: point.height,
                }
            })
            .collect();
        let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
        for spot in &spots {
            min = min.min(spot.at - spot.half);
            max = max.max(spot.at + spot.half);
            lowest = lowest.min(spot.low);
            highest = highest.max(spot.middle);
        }
        Self {
            track,
            look,
            parts: Parts::default(),
            spots,
            min,
            max,
            lowest,
            highest,
            ground: None,
        }
    }

    pub fn middle(&self) -> Vec2 {
        (self.min + self.max) / 2.0
    }

    /// What is built from now on stands `gap` meters from the road, and is drawn no finer than that
    /// shows; zero again for what goes by the road.
    pub fn stand_away(&mut self, gap: f32) {
        let parts = &mut self.parts;
        for geometry in [
            &mut parts.made,
            &mut parts.windowed,
            &mut parts.wild,
            &mut parts.leaves,
            &mut parts.neon,
            &mut parts.glow,
        ] {
            geometry.stand_away(gap);
        }
    }

    /// The nearest road to `at`.
    pub fn near(&self, at: Vec2) -> Near {
        let mut near = Near {
            gap: f32::MAX,
            height: 0.0,
        };
        for spot in &self.spots {
            let gap = spot.at.distance(at) - spot.half;
            if gap < near.gap {
                near = Near {
                    gap,
                    height: spot.middle,
                };
            }
        }
        near
    }

    /// Places `apart` meters from each other or so, their gap to the road between `from` and `to`,
    /// always the same for a circuit and a `seed`.
    pub fn places(&self, seed: u64, apart: f32, from: f32, to: f32) -> Vec<Place> {
        let mut dice = Dice::new(seed);
        let (min, max) = (self.min - to, self.max + to);
        let (columns, rows) = (
            ((max.x - min.x) / apart) as usize + 1,
            ((max.y - min.y) / apart) as usize + 1,
        );
        let mut places = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let shift = Vec2::new(dice.range(0.1, 0.9), dice.range(0.1, 0.9));
                let at = min + (Vec2::new(column as f32, row as f32) + shift) * apart;
                let near = self.near(at);
                if near.gap >= from && near.gap <= to {
                    places.push(Place {
                        at,
                        gap: near.gap,
                        road: near.height,
                    });
                }
            }
        }
        places
    }

    /// The ground's height at `at`, the lowest road's without a ground.
    pub fn floor(&self, at: Vec2) -> f32 {
        self.ground
            .as_ref()
            .map_or(self.lowest, |ground| ground.height(at))
    }

    /// The world's place `lateral` meters to the left of the road's middle, `above` it.
    pub fn at(&self, distance: f32, lateral: f32, above: f32) -> Vec3 {
        let point = self.track.point_at(distance);
        self.beside(&point, lateral, above)
    }

    pub fn beside(&self, point: &TrackPoint, lateral: f32, above: f32) -> Vec3 {
        world::position(
            point.position + point.direction.perp() * lateral,
            self.track.height_beside(point, lateral) + above,
        )
    }

    /// A frame standing on the middle of the road: `x` along it, `z` to its left, level with its
    /// highest edge.
    pub fn frame(&self, distance: f32) -> (Frame, f32) {
        let point = self.track.point_at(distance);
        let edge = |side: f32| self.track.height_beside(&point, side * point.half_width);
        (
            Frame::new(
                world::position(point.position, edge(1.0).max(edge(-1.0))),
                world::direction(point.direction),
                world::direction(point.direction.perp()),
            ),
            point.half_width + WALL_THICKNESS,
        )
    }

    /// Builds the circuit.
    pub fn road(&mut self, paint: &Paint) {
        let parts = &mut self.parts;
        course::course(
            &mut Onto {
                road: &mut parts.road,
                plain: &mut parts.made,
                neon: &mut parts.neon,
                glow: &mut parts.glow,
            },
            self.track,
            paint,
        );
        course::signs(&mut parts.made, self.track, paint);
    }

    /// Every `every` meters along the lap, off the gaps.
    pub fn along(&self, every: f32, from: f32) -> Vec<f32> {
        let count = (self.track.length() / every).round().max(1.0);
        (0..count as usize)
            .map(|index| from + index as f32 * self.track.length() / count)
            .filter(|at| {
                [-12.0, 0.0, 12.0]
                    .iter()
                    .all(|off| !self.track.in_gap(at + off))
            })
            .collect()
    }

    /// Whether a column under the road at `at` would come up through a road below it.
    pub fn over_another(&self, distance: f32, lateral: f32) -> bool {
        let at = self.at(distance, lateral, 0.0);
        self.spots.iter().any(|spot| {
            spot.at.distance(Vec2::new(at.x, at.z)) < spot.half + 6.0 && spot.middle < at.y - 9.0
        })
    }

    /// What holds the road up: pairs of columns every `every` meters down to `foot`, under a beam.
    pub fn columns(
        &mut self,
        every: f32,
        wide: f32,
        foot: impl Fn(&Self, Vec2) -> f32,
        color: Color,
    ) {
        for distance in self.along(every, 9.0) {
            let (frame, half) = self.frame(distance);
            let point = self.track.point_at(distance);
            if [-0.6, 0.0, 0.6]
                .iter()
                .any(|share| self.over_another(distance, share * half))
            {
                continue;
            }
            for side in [-0.6f32, 0.6] {
                let top = self.beside(&point, side * half, -SLAB);
                let low = foot(self, Vec2::new(top.x, top.z)) - 3.0;
                if low > top.y {
                    continue;
                }
                cylinder(
                    &mut self.parts.made,
                    Vec3::new(top.x, low, top.z),
                    top,
                    wide,
                    wide * 0.8,
                    10,
                    shade(color, 0.7),
                    color,
                );
                cylinder(
                    &mut self.parts.made,
                    top - Vec3::Y * 3.0,
                    top + Vec3::Y * 0.1,
                    wide * 0.8,
                    wide * 1.7,
                    10,
                    color,
                    color,
                );
            }
            let _ = frame;
        }
    }

    /// Lamps along both barriers, a cone of light under each.
    pub fn lamps(&mut self, every: f32, tall: f32, post: Color, lamp: Color) {
        for (index, distance) in self.along(every, every / 2.0).into_iter().enumerate() {
            let side = if index % 2 == 0 { 1.0f32 } else { -1.0 };
            let point = self.track.point_at(distance);
            if self.track.breached(distance, side) || self.track.plate_at(distance, side).is_some()
            {
                continue;
            }
            let half = point.half_width;
            let foot = self.beside(&point, side * (half + 1.3), -SLAB);
            let frame = Frame::new(
                foot,
                world::direction(point.direction),
                world::direction(point.direction.perp() * -side),
            );
            let made = &mut self.parts.made;
            tapered(made, &frame, Vec3::ZERO, tall, 0.34, 0.16, post);
            made.bar(
                &frame,
                Vec3::new(0.0, tall - 0.2, 0.0),
                Vec3::new(0.0, tall + 0.7, 4.4),
                0.2,
                post,
            );
            made.bevelled_block(
                &frame,
                Vec3::new(-0.8, tall + 0.5, 3.4),
                Vec3::new(0.8, tall + 0.95, 6.0),
                0.12,
                post,
            );
            self.parts.neon.block(
                &frame,
                Vec3::new(-0.6, tall + 0.4, 3.6),
                Vec3::new(0.6, tall + 0.52, 5.8),
                lamp,
            );
            let light = shade(lamp, 0.09);
            cone(
                &mut self.parts.glow,
                frame.point(Vec3::new(0.0, tall + 0.4, 4.7)),
                frame.point(Vec3::new(0.0, SLAB + 0.1, 8.0)),
                0.7,
                6.0,
                light,
            );
        }
    }

    /// The ground, `natural` telling how high it would be without the road and `rise` how steeply
    /// it may climb from the road's side; never less than `under` meters below it. `paint` colors
    /// it from its place, its slope (1 flat, 0 upright) and its gap to the road.
    #[allow(clippy::too_many_arguments)]
    pub fn terrain(
        &mut self,
        cell: f32,
        reach: f32,
        under: f32,
        margin: f32,
        rise: f32,
        natural: impl Fn(Vec2, f32, f32) -> f32,
        paint: impl Fn(Vec3, f32, f32) -> Color,
    ) {
        let lines = |min: f32, max: f32| {
            let count = ((max - min + 2.0 * reach) / cell).ceil() as usize;
            let mut lines: Vec<f32> = (0..=count)
                .map(|index| min - reach + index as f32 * cell)
                .collect();
            let mut step = cell;
            let (mut low, mut high) = (lines[0], lines[count]);
            while high < max + reach + self.look.far {
                step *= 1.32;
                low -= step;
                high += step;
                lines.insert(0, low);
                lines.push(high);
            }
            lines
        };
        let (xs, zs) = (lines(self.min.x, self.max.x), lines(self.min.y, self.max.y));
        let mut heights = Vec::with_capacity(xs.len() * zs.len());
        let mut gaps = Vec::with_capacity(xs.len() * zs.len());
        for z in &zs {
            for x in &xs {
                let at = Vec2::new(*x, *z);
                // The road's height all around, the nearest counting most, and how high the
                // ground may be under every stretch of it.
                let (mut sum, mut weights, mut most, mut gap) = (0.0, 0.0, f32::MAX, f32::MAX);
                for spot in &self.spots {
                    let off = (spot.at.distance(at) - spot.half).max(0.0);
                    let weight = 1.0 / (off + 12.0).powi(3);
                    sum += spot.middle * weight;
                    weights += weight;
                    most = most.min(spot.low - SLAB - under + rise * (off - margin).max(0.0));
                    gap = gap.min(off);
                }
                heights.push(natural(at, sum / weights, gap).min(most));
                gaps.push(gap);
            }
        }
        let ground = Ground { xs, zs, heights };
        ground.build(&mut self.parts.wild, &gaps, paint);
        self.ground = Some(ground);
    }

    /// A sheet of water, or of fire, at `height`.
    pub fn water(&mut self, height: f32, color: Color) {
        let reach = self.look.far * 1.5;
        let (min, max) = (self.min - reach, self.max + reach);
        // In pieces, so none is so large that its waves lose their places.
        let pieces = 12;
        let at = |column: usize, row: usize| {
            let share = Vec2::new(column as f32, row as f32) / pieces as f32;
            let at = min + (max - min) * share;
            Vec3::new(at.x, height, at.y)
        };
        for row in 0..pieces {
            for column in 0..pieces {
                self.parts.water.quad(
                    [
                        at(column, row),
                        at(column + 1, row),
                        at(column + 1, row + 1),
                        at(column, row + 1),
                    ],
                    Vec3::Y,
                    color,
                );
            }
        }
    }
}

/// The ground: heights on a grid, finer near the road.
pub struct Ground {
    xs: Vec<f32>,
    zs: Vec<f32>,
    heights: Vec<f32>,
}

impl Ground {
    fn get(&self, column: usize, row: usize) -> f32 {
        self.heights[row * self.xs.len() + column]
    }

    pub fn height(&self, at: Vec2) -> f32 {
        let find = |lines: &[f32], value: f32| {
            let next = lines
                .partition_point(|line| *line <= value)
                .clamp(1, lines.len() - 1);
            let share = (value - lines[next - 1]) / (lines[next] - lines[next - 1]);
            (next - 1, share.clamp(0.0, 1.0))
        };
        let ((column, u), (row, v)) = (find(&self.xs, at.x), find(&self.zs, at.y));
        let low = self.get(column, row).lerp(self.get(column + 1, row), u);
        let high = self
            .get(column, row + 1)
            .lerp(self.get(column + 1, row + 1), u);
        low.lerp(high, v)
    }

    fn normal(&self, column: usize, row: usize) -> Vec3 {
        let (left, right) = (
            column.saturating_sub(1),
            (column + 1).min(self.xs.len() - 1),
        );
        let (near, far) = (row.saturating_sub(1), (row + 1).min(self.zs.len() - 1));
        let dx = (self.get(right, row) - self.get(left, row)) / (self.xs[right] - self.xs[left]);
        let dz = (self.get(column, far) - self.get(column, near)) / (self.zs[far] - self.zs[near]);
        Vec3::new(-dx, 1.0, -dz).normalize()
    }

    fn build(&self, wild: &mut Geometry, gaps: &[f32], paint: impl Fn(Vec3, f32, f32) -> Color) {
        for row in 0..self.zs.len() - 1 {
            for column in 0..self.xs.len() - 1 {
                let corner = |dx: usize, dz: usize| {
                    let (column, row) = (column + dx, row + dz);
                    let at = Vec3::new(self.xs[column], self.get(column, row), self.zs[row]);
                    let normal = self.normal(column, row);
                    let gap = gaps[row * self.xs.len() + column];
                    (at, normal, paint(at, normal.y, gap))
                };
                let corners = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                wild.facet(
                    corners.map(|(at, _, _)| at),
                    corners.map(|(_, normal, _)| normal),
                    corners.map(|(_, _, color)| color),
                );
            }
        }
    }
}

/// Smooth noise around 0, about 1 at most, one hill to a unit.
pub fn noise(at: Vec2) -> f32 {
    let cell = at.floor();
    let share = at - cell;
    let ease = share * share * (Vec2::splat(3.0) - 2.0 * share);
    let roll = |dx: f32, dz: f32| {
        let seed = (cell.x + dx) as i64 as u64 ^ ((cell.y + dz) as i64 as u64).rotate_left(32);
        Dice::new(seed.wrapping_mul(0x9E37_79B9)).range(-1.0, 1.0)
    };
    let low = roll(0.0, 0.0).lerp(roll(1.0, 0.0), ease.x);
    let high = roll(0.0, 1.0).lerp(roll(1.0, 1.0), ease.x);
    low.lerp(high, ease.y)
}

/// Noise at several sizes, the largest `size` meters.
pub fn rough(at: Vec2, size: f32, octaves: usize) -> f32 {
    let (mut sum, mut share, mut scale) = (0.0, 0.5, 1.0 / size);
    for octave in 0..octaves {
        sum += share * noise(at * scale + octave as f32 * 17.3);
        share *= 0.5;
        scale *= 2.07;
    }
    sum
}

/// `color` with `by` of its light.
pub fn shade(color: Color, by: f32) -> Color {
    let linear = color.to_linear();
    Color::linear_rgb(linear.red * by, linear.green * by, linear.blue * by)
}

pub fn blend(from: Color, to: Color, share: f32) -> Color {
    let (from, to) = (from.to_linear(), to.to_linear());
    let share = share.clamp(0.0, 1.0);
    Color::LinearRgba(from * (1.0 - share) + to * share)
}

/// A frame standing at `at`, turned by `turn` radians.
pub fn standing(at: Vec3, turn: f32) -> Frame {
    let along = Vec3::new(turn.cos(), 0.0, turn.sin());
    Frame::new(at, along, Vec3::Y.cross(along))
}

/// Two directions square to `axis` and to each other.
fn around(axis: Vec3) -> (Vec3, Vec3) {
    let side = if axis.y.abs() < 0.95 {
        axis.cross(Vec3::Y).normalize()
    } else {
        axis.cross(Vec3::X).normalize()
    };
    (side, side.cross(axis))
}

/// A round bar or a cut cone, smooth, its ends closed.
#[allow(clippy::too_many_arguments)]
pub fn cylinder(
    geometry: &mut Geometry,
    from: Vec3,
    to: Vec3,
    wide: f32,
    end: f32,
    sides: usize,
    low: Color,
    high: Color,
) {
    let sides = geometry.fewer(sides, wide.max(end));
    let closed = end > 0.05 && geometry.detail(end) > 0.35;
    let axis = (to - from).normalize_or(Vec3::Y);
    let (u, v) = around(axis);
    let slope = (wide - end) / from.distance(to).max(1e-3);
    let ring: Vec<Vec3> = (0..=sides)
        .map(|index| {
            let angle = TAU * (index % sides) as f32 / sides as f32;
            u * angle.cos() + v * angle.sin()
        })
        .collect();
    for pair in ring.windows(2) {
        let normal = |out: Vec3| (out + axis * slope).normalize();
        geometry.facet(
            [
                from + pair[0] * wide,
                from + pair[1] * wide,
                to + pair[1] * end,
                to + pair[0] * end,
            ],
            [
                normal(pair[0]),
                normal(pair[1]),
                normal(pair[1]),
                normal(pair[0]),
            ],
            [low, low, high, high],
        );
        if closed {
            geometry.quad(
                [
                    to,
                    to + pair[0] * end,
                    to + pair[1] * end,
                    to + pair[1] * end,
                ],
                axis,
                high,
            );
        }
    }
}

/// A post `tall` meters high standing in `frame` at `foot`.
pub fn tapered(
    geometry: &mut Geometry,
    frame: &Frame,
    foot: Vec3,
    tall: f32,
    wide: f32,
    end: f32,
    color: Color,
) {
    cylinder(
        geometry,
        frame.point(foot),
        frame.point(foot + Vec3::Y * tall),
        wide,
        end,
        8,
        color,
        color,
    );
}

/// A pipe or a cable through `points`.
pub fn pipe(geometry: &mut Geometry, points: &[Vec3], wide: f32, sides: usize, color: Color) {
    if points.len() < 2 {
        return;
    }
    let sides = geometry.fewer(sides, wide);
    let ring = |index: usize| {
        let axis = (points[(index + 1).min(points.len() - 1)] - points[index.saturating_sub(1)])
            .normalize_or(Vec3::X);
        let (u, v) = around(axis);
        (0..=sides)
            .map(|side| {
                let angle = TAU * (side % sides) as f32 / sides as f32;
                u * angle.cos() + v * angle.sin()
            })
            .collect::<Vec<_>>()
    };
    let mut before = ring(0);
    for index in 1..points.len() {
        let next = ring(index);
        let (a, b) = (points[index - 1], points[index]);
        for side in 0..sides {
            geometry.facet(
                [
                    a + before[side] * wide,
                    a + before[side + 1] * wide,
                    b + next[side + 1] * wide,
                    b + next[side] * wide,
                ],
                [before[side], before[side + 1], next[side + 1], next[side]],
                [color; 4],
            );
        }
        before = next;
    }
}

/// A cable hanging `sag` meters between two points.
pub fn cable(geometry: &mut Geometry, from: Vec3, to: Vec3, sag: f32, wide: f32, color: Color) {
    const PIECES: usize = 12;
    let points: Vec<Vec3> = (0..=PIECES)
        .map(|index| {
            let share = index as f32 / PIECES as f32;
            from.lerp(to, share) - Vec3::Y * sag * 4.0 * share * (1.0 - share)
        })
        .collect();
    pipe(geometry, &points, wide, 4, color);
}

/// Something round turned on a lathe, standing at `foot`: `profile` is how wide it is and how high
/// up, from the foot, `paint` its color at each of these.
pub fn turned(
    geometry: &mut Geometry,
    foot: Vec3,
    profile: &[(f32, f32)],
    sides: usize,
    paint: impl Fn(usize) -> Color,
) {
    let widest = profile.iter().fold(0.0f32, |most, (r, _)| most.max(*r));
    let sides = geometry.fewer(sides, widest);
    let slope = |index: usize| {
        let (a, b) = (
            profile[index.saturating_sub(1)],
            profile[(index + 1).min(profile.len() - 1)],
        );
        Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::X)
    };
    for step in 0..profile.len() - 1 {
        let ((r0, y0), (r1, y1)) = (profile[step], profile[step + 1]);
        let (n0, n1) = (slope(step), slope(step + 1));
        let (c0, c1) = (paint(step), paint(step + 1));
        for side in 0..sides {
            let out = |side: usize| {
                let angle = TAU * (side % sides) as f32 / sides as f32;
                Vec3::new(angle.cos(), 0.0, angle.sin())
            };
            let (a, b) = (out(side), out(side + 1));
            let normal = |out: Vec3, slope: Vec2| out * slope.x + Vec3::Y * slope.y;
            let at = |out: Vec3, r: f32, y: f32| foot + out * r + Vec3::Y * y;
            let mut corners = [at(a, r0, y0), at(b, r0, y0), at(b, r1, y1), at(a, r1, y1)];
            let mut normals = [normal(a, n0), normal(b, n0), normal(b, n1), normal(a, n1)];
            let mut colors = [c0, c0, c1, c1];
            if r0 < 1e-3 {
                corners.reverse();
                normals.reverse();
                colors.reverse();
            }
            geometry.facet(corners, normals, colors);
        }
    }
}

/// A half ball, or `share` of one, sitting at `foot`.
pub fn dome(geometry: &mut Geometry, foot: Vec3, wide: f32, tall: f32, sides: usize, color: Color) {
    let rings = (geometry.fewer(sides, wide) / 3).max(3);
    let profile: Vec<(f32, f32)> = (0..=rings)
        .map(|ring| {
            let angle = PI / 2.0 * ring as f32 / rings as f32;
            (wide * angle.cos(), tall * angle.sin())
        })
        .collect();
    turned(geometry, foot, &profile, sides, |_| color);
}

/// A boulder: a ball pushed about, flat-faced, darker underneath.
pub fn boulder(geometry: &mut Geometry, at: Vec3, size: Vec3, dice: &mut Dice, color: Color) {
    let (rings, turns) = (geometry.fewer(6, size.x), geometry.fewer(9, size.x));
    let shift = Vec2::new(dice.range(0.0, 900.0), dice.range(0.0, 900.0));
    let place = |ring: usize, side: usize| {
        let (up, turn) = (
            PI * (ring as f32 / rings as f32 - 0.5),
            TAU * (side % turns) as f32 / turns as f32,
        );
        let out = Vec3::new(up.cos() * turn.cos(), up.sin(), up.cos() * turn.sin());
        let push = if ring == 0 || ring == rings {
            1.0
        } else {
            1.0 + 0.42 * noise(shift + Vec2::new(ring as f32 * 1.31, (side % turns) as f32 * 1.73))
        };
        at + out * push * size
    };
    for ring in 0..rings {
        let tone = |ring: usize| shade(color, 0.55 + 0.5 * ring as f32 / rings as f32);
        for side in 0..turns {
            let (mut corners, mut tones) = (
                [
                    place(ring, side),
                    place(ring, side + 1),
                    place(ring + 1, side + 1),
                    place(ring + 1, side),
                ],
                [tone(ring), tone(ring), tone(ring + 1), tone(ring + 1)],
            );
            // At the foot the first two corners are one: the other pair tells the way it faces.
            if ring == 0 {
                corners.reverse();
                tones.reverse();
            }
            geometry.quad_facing_away_shaded(corners, at, tones);
        }
    }
}

/// A mountain's peak, flat-faced: ridges running down from its point, gullies between them, `rock`
/// at its foot and `snow` higher up.
pub fn peak(
    geometry: &mut Geometry,
    foot: Vec3,
    wide: f32,
    tall: f32,
    dice: &mut Dice,
    (rock, snow): (Color, Color),
) {
    const RINGS: usize = 6;
    const SIDES: usize = 14;
    let shift = Vec2::new(dice.range(0.0, 900.0), dice.range(0.0, 900.0));
    let lean = Vec3::new(dice.range(-0.12, 0.12), 0.0, dice.range(-0.12, 0.12)) * wide;
    let place = |ring: usize, side: usize| {
        let (side, up) = (side % SIDES, ring as f32 / RINGS as f32);
        let turn = TAU * side as f32 / SIDES as f32;
        let ridge = if side.is_multiple_of(2) { 1.0 } else { 0.78 };
        let rough = noise(shift + Vec2::new(ring as f32 * 1.7, side as f32 * 1.3));
        let out = wide * (1.0 - up).powf(0.92) * ridge * (1.0 + 0.45 * rough);
        let rise = tall * (up + 0.09 * rough * f32::from(u8::from(ring != RINGS)));
        foot + lean * up + Vec3::new(turn.cos() * out, rise, turn.sin() * out)
    };
    for ring in 0..RINGS {
        let tone = |ring: usize| blend(rock, snow, (ring as f32 - 1.0) / 2.0);
        for side in 0..SIDES {
            let corners = [
                place(ring, side),
                place(ring, side + 1),
                place(ring + 1, side + 1),
                place(ring + 1, side),
            ];
            geometry.quad_facing_away_shaded(
                corners,
                foot + Vec3::Y * tall * 0.2,
                [tone(ring), tone(ring), tone(ring + 1), tone(ring + 1)],
            );
        }
    }
}

/// A spire of crystal or of ice leaning a little.
pub fn crystal(
    geometry: &mut Geometry,
    foot: Vec3,
    wide: f32,
    tall: f32,
    dice: &mut Dice,
    low: Color,
    high: Color,
) {
    let sides = 5 + dice.below(3);
    let lean = Vec3::new(dice.range(-0.25, 0.25), 1.0, dice.range(-0.25, 0.25)) * tall;
    let turn = dice.range(0.0, TAU);
    let rolls: Vec<f32> = (0..sides).map(|_| dice.range(0.7, 1.25)).collect();
    let ring = |share: f32, wide: f32| -> Vec<Vec3> {
        (0..sides)
            .map(|side| {
                let angle = turn + TAU * side as f32 / sides as f32;
                foot + lean * share + Vec3::new(angle.cos(), 0.0, angle.sin()) * wide * rolls[side]
            })
            .collect()
    };
    let cut = dice.range(0.55, 0.8);
    let tip = vec![
        foot + lean + Vec3::new(dice.range(-0.2, 0.2), 0.0, dice.range(-0.2, 0.2)) * wide;
        sides
    ];
    let shoulder = blend(low, high, 0.6);
    geometry.prism(&ring(-0.05, wide), &ring(cut, wide * 0.72), low, shoulder);
    geometry.prism(&ring(cut, wide * 0.72), &tip, shoulder, high);
}

/// A lattice beam: four chords and the bars between them.
#[allow(clippy::too_many_arguments)]
pub fn lattice(
    geometry: &mut Geometry,
    from: Vec3,
    to: Vec3,
    wide: f32,
    end: f32,
    bay: f32,
    bar: f32,
    color: Color,
) {
    let axis = (to - from).normalize_or(Vec3::X);
    let (u, v) = around(axis);
    let corner = |share: f32, index: usize| {
        let (a, b) = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)][index % 4];
        from.lerp(to, share) + (u * a + v * b) * wide.lerp(end, share)
    };
    let world = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let bay = bay / geometry.detail(wide.max(end));
    let bays = (from.distance(to) / bay).round().max(1.0) as usize;
    for index in 0..4 {
        geometry.bar(&world, corner(0.0, index), corner(1.0, index), bar, color);
    }
    for step in 0..bays {
        let (a, b) = (step as f32 / bays as f32, (step + 1) as f32 / bays as f32);
        for index in 0..4 {
            let (near, far) = if step % 2 == 0 {
                (index, index + 1)
            } else {
                (index + 1, index)
            };
            geometry.bar(&world, corner(a, near), corner(b, far), bar * 0.6, color);
        }
    }
}

/// The finish that tells `glow.wgsl` a shell around a light, or around smoke, from light lying on
/// something.
const SHELL: f32 = 2.0;

/// Light spreading from `from` to `to`, gone at its end.
pub fn cone(glow: &mut Geometry, from: Vec3, to: Vec3, wide: f32, end: f32, light: Color) {
    const SIDES: usize = 14;
    let axis = (to - from).normalize_or(Vec3::NEG_Y);
    let (u, v) = around(axis);
    // A wide one comes out of the air: it has no lamp to start at.
    let start = if wide > 3.0 { 0.0 } else { 1.0 };
    let rings = [(0.0, start), (0.16, 0.9), (1.0, 0.0)];
    glow.finish(SHELL, 0.0);
    for pair in rings.windows(2) {
        let [(near, bright), (far, dim)] = [pair[0], pair[1]];
        for side in 0..SIDES {
            let out = |side: usize| {
                let angle = TAU * side as f32 / SIDES as f32;
                u * angle.cos() + v * angle.sin()
            };
            let at =
                |share: f32, out: Vec3| from.lerp(to, share) + out * (wide + (end - wide) * share);
            let (a, b) = (out(side), out(side + 1));
            glow.facet(
                [at(near, a), at(near, b), at(far, b), at(far, a)],
                [a, b, b, a],
                [bright, bright, dim, dim].map(|seen| light.with_alpha(seen)),
            );
        }
    }
    glow.finish(0.0, 0.0);
}

/// A soft spot of light seen from anywhere: three discs across each other, each as bright as it
/// faces the eye, which adds up to the same from everywhere.
pub fn halo(glow: &mut Geometry, at: Vec3, wide: f32, light: Color) {
    glow.finish(SHELL, 0.0);
    discs(glow, at, wide, light);
    glow.finish(0.0, 0.0);
}

/// A cloud of smoke or spray, lit by `light`.
pub fn smoke(glow: &mut Geometry, at: Vec3, wide: f32, light: Color) {
    glow.finish(SHELL, 1.0);
    discs(glow, at, wide, light);
    glow.finish(0.0, 0.0);
}

fn discs(glow: &mut Geometry, at: Vec3, wide: f32, light: Color) {
    const SIDES: usize = 14;
    for (u, v) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
        for side in 0..SIDES / 2 {
            let out = |side: usize| {
                let angle = TAU * side as f32 / SIDES as f32;
                at + (u * angle.cos() + v * angle.sin()) * wide
            };
            let at_side = 2 * side;
            glow.quad_shaded(
                [at, out(at_side), out(at_side + 1), out(at_side + 2)],
                u.cross(v),
                [1.0, 0.0, 0.0, 0.0].map(|seen| light.with_alpha(seen)),
            );
        }
    }
}

/// A building with rows of windows, its corners and its roof trimmed.
pub fn tower(site: &mut Parts, frame: &Frame, half: Vec2, tall: f32, wall: Color, trim: Color) {
    site.windowed.block(
        frame,
        Vec3::new(-half.x, -6.0, -half.y),
        Vec3::new(half.x, tall, half.y),
        wall,
    );
    let edge = 0.7;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let at = Vec2::new(x * half.x, z * half.y);
        site.made.block(
            frame,
            Vec3::new(at.x - edge, -6.0, at.y - edge),
            Vec3::new(at.x + edge, tall + 1.2, at.y + edge),
            trim,
        );
    }
    site.made.block(
        frame,
        Vec3::new(-half.x - 0.5, tall, -half.y - 0.5),
        Vec3::new(half.x + 0.5, tall + 1.0, half.y + 0.5),
        trim,
    );
}

/// An arch across the road at `distance`: `shape` gives, from 0 on the left to 1 on the right, a
/// place across the road (a share of its half width) and a height.
pub fn hoop(
    site: &Site,
    distance: f32,
    pieces: usize,
    shape: impl Fn(f32) -> (f32, f32),
) -> Vec<Vec3> {
    let (frame, half) = site.frame(distance);
    (0..=pieces)
        .map(|piece| {
            let (across, up) = shape(piece as f32 / pieces as f32);
            frame.point(Vec3::new(0.0, up, across * half))
        })
        .collect()
}

/// How far over the road nothing may hang: higher than a hop goes.
pub const CLEAR: f32 = 18.0;
pub const FOOT: f32 = -SLAB - WALL_HEIGHT;

/// How a conifer is made: its trunk's width at the foot, where up its height the crown starts, how
/// wide the crown is, its tiers and the boughs in each.
#[derive(Debug, Clone, Copy)]
pub struct Conifer {
    pub trunk: f32,
    pub bare: f32,
    pub wide: f32,
    pub tiers: usize,
    pub boughs: usize,
    pub bark: Color,
    /// The green in the shade of the crown, at the tips of its boughs, and what lies on them.
    pub deep: Color,
    pub tip: Color,
}

/// One bough: a leaf in two pieces, from `from` out along `out`, `long` meters, hanging at its tip.
#[allow(clippy::too_many_arguments)]
pub fn bough(
    leaves: &mut Geometry,
    from: Vec3,
    out: Vec3,
    long: f32,
    wide: f32,
    lift: f32,
    droop: f32,
    deep: Color,
    tip: Color,
) {
    let side = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let elbow = from + out * long * 0.55 + Vec3::Y * lift;
    let end = from + out * long - Vec3::Y * droop;
    let up = |tilt: f32| (Vec3::Y + out * 0.55 + side * tilt).normalize();
    let half = wide / 2.0;
    if leaves.detail(wide) < 0.75 {
        // Seen from afar, its two halves are flat.
        for turn in [-1.0f32, 1.0] {
            let edge = elbow + side * turn * half;
            leaves.facet(
                [from, edge, end, end],
                [up(0.0), up(turn * 0.8), up(0.0), up(0.0)],
                [deep, blend(deep, tip, 0.5), tip, tip],
            );
        }
        return;
    }
    let ridge = Vec3::Y * wide * 0.16;
    for turn in [-1.0f32, 1.0] {
        let edge = elbow + side * turn * half - ridge;
        leaves.facet(
            [from, from + side * turn * half * 0.35, edge, elbow],
            [up(0.0), up(turn * 0.8), up(turn * 0.8), up(0.0)],
            [deep, deep, blend(deep, tip, 0.45), blend(deep, tip, 0.6)],
        );
        leaves.facet(
            [elbow, edge, end, end],
            [up(0.0), up(turn * 0.8), up(turn * 0.3), up(0.0)],
            [blend(deep, tip, 0.6), blend(deep, tip, 0.45), tip, tip],
        );
    }
}

/// A conifer `tall` meters high standing at `at`.
pub fn conifer(parts: &mut Parts, at: Vec3, tall: f32, kind: &Conifer, dice: &mut Dice) {
    let Conifer {
        trunk,
        bare,
        wide,
        tiers,
        boughs,
        bark,
        deep,
        tip,
    } = *kind;
    let (tiers, boughs) = (
        parts.leaves.fewer(tiers, wide * 1.5).max(3),
        parts.leaves.fewer(boughs, wide * 1.5),
    );
    let foot = shade(bark, 0.55);
    if parts.wild.detail(trunk) < 0.4 {
        // A thin one far off: a stick of one color.
        turned(
            &mut parts.wild,
            at - Vec3::Y * trunk,
            &[(trunk * 1.2, 0.0), (trunk * 0.1, tall * 0.98)],
            5,
            |_| bark,
        );
    } else {
        turned(
            &mut parts.wild,
            at - Vec3::Y * trunk,
            &[
                (trunk * 1.9, 0.0),
                (trunk * 1.25, trunk * 2.0),
                (trunk, tall * 0.12 + trunk * 2.0),
                (trunk * 0.72, tall * 0.55),
                (trunk * 0.08, tall * 0.98),
            ],
            if trunk > 2.0 { 12 } else { 6 },
            |step| if step == 0 { foot } else { bark },
        );
    }
    let turn = dice.range(0.0, TAU);
    for tier in 0..tiers {
        let share = tier as f32 / tiers as f32;
        let height = tall * (bare + (0.97 - bare) * share);
        // Fullest a little over its lowest boughs.
        let full = (1.0 - share).powf(0.8) * (0.72 + 0.28 * (share * 9.0).min(1.0));
        for index in 0..boughs {
            let angle = turn
                + TAU * (index as f32 + 0.5 * (tier % 2) as f32) / boughs as f32
                + dice.range(-0.16, 0.16);
            let long = wide * (full + 0.06) * dice.range(0.78, 1.16);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let start = at + Vec3::Y * (height + dice.range(-0.4, 0.4) * tall / tiers as f32 * 0.5);
            let tone = dice.range(0.82, 1.18);
            bough(
                &mut parts.leaves,
                start,
                out,
                long,
                long * 0.9 * 6.5 / boughs as f32,
                long * 0.1,
                long * dice.range(0.24, 0.44),
                shade(deep, tone),
                shade(tip, tone),
            );
        }
    }
}

/// A tuft of fronds on the ground.
pub fn fern(parts: &mut Parts, at: Vec3, size: f32, dice: &mut Dice, deep: Color, tip: Color) {
    let count = parts.leaves.fewer(7 + dice.below(4), size);
    let turn = dice.range(0.0, TAU);
    for index in 0..count {
        let angle = turn + TAU * index as f32 / count as f32 + dice.range(-0.2, 0.2);
        bough(
            &mut parts.leaves,
            at,
            Vec3::new(angle.cos(), 0.0, angle.sin()),
            size * dice.range(0.8, 1.2),
            size * 0.42,
            size * 0.55,
            size * -0.08,
            deep,
            tip,
        );
    }
}

/// A rope or steel walkway between two platforms, its rails and its hangers.
pub fn walkway(
    parts: &mut Parts,
    from: Vec3,
    to: Vec3,
    wide: f32,
    sag: f32,
    deck: Color,
    rope: Color,
) {
    let along = (to - from).with_y(0.0).normalize_or(Vec3::X);
    let side = along.cross(Vec3::Y) * wide / 2.0;
    let pieces = (from.distance(to) / 3.0).ceil().max(2.0) as usize;
    let at = |piece: usize| {
        let share = piece as f32 / pieces as f32;
        from.lerp(to, share) - Vec3::Y * sag * 4.0 * share * (1.0 - share)
    };
    let world = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    for piece in 0..pieces {
        let (a, b) = (at(piece), at(piece + 1));
        let inner = a.lerp(b, 0.06);
        parts.leaves.quad(
            [inner - side, b - side, b + side, inner + side],
            Vec3::Y,
            deck,
        );
        for edge in [side, -side] {
            parts
                .made
                .bar(&world, a + edge, a + edge + Vec3::Y * 1.3, 0.12, rope);
            parts.made.bar(
                &world,
                a + edge + Vec3::Y * 1.3,
                b + edge + Vec3::Y * 1.3,
                0.12,
                rope,
            );
        }
    }
}

/// A horn, a branch or a whale: round all along `points`, `wide` telling how much from 0 at its
/// foot to 1 at its tip, `paint` its color there.
pub fn horn(
    geometry: &mut Geometry,
    points: &[Vec3],
    wide: impl Fn(f32) -> f32,
    sides: usize,
    paint: impl Fn(f32) -> Color,
) {
    let sides = geometry.fewer(sides, (wide)(0.0).max((wide)(0.5)));
    let last = points.len() - 1;
    let ring = |index: usize| -> Vec<(Vec3, Vec3)> {
        let axis =
            (points[(index + 1).min(last)] - points[index.saturating_sub(1)]).normalize_or(Vec3::X);
        let (u, v) = around(axis);
        let share = index as f32 / last as f32;
        let r = wide(share);
        (0..=sides)
            .map(|side| {
                let angle = TAU * (side % sides) as f32 / sides as f32;
                let out = u * angle.cos() + v * angle.sin();
                (points[index] + out * r, out)
            })
            .collect()
    };
    let mut before = ring(0);
    for index in 1..=last {
        let next = ring(index);
        let (low, high) = (
            paint((index - 1) as f32 / last as f32),
            paint(index as f32 / last as f32),
        );
        for side in 0..sides {
            let (a, b, c, d) = (before[side], before[side + 1], next[side + 1], next[side]);
            if wide((index - 1) as f32 / last as f32) < 1e-3 {
                geometry.facet(
                    [d.0, c.0, b.0, a.0],
                    [d.1, c.1, b.1, a.1],
                    [high, high, low, low],
                );
            } else {
                geometry.facet(
                    [a.0, b.0, c.0, d.0],
                    [a.1, b.1, c.1, d.1],
                    [low, low, high, high],
                );
            }
        }
        before = next;
    }
}

/// A sphere or an egg of `size` in each way, smooth.
pub fn egg(geometry: &mut Geometry, at: Vec3, size: Vec3, sides: usize, low: Color, high: Color) {
    let sides = geometry.fewer(sides, size.x).max(6);
    let rings = sides / 2;
    let place = |ring: usize, side: usize| {
        let up = PI * (ring as f32 / rings as f32 - 0.5);
        let turn = TAU * (side % sides) as f32 / sides as f32;
        Vec3::new(up.cos() * turn.cos(), up.sin(), up.cos() * turn.sin())
    };
    for ring in 0..rings {
        for side in 0..sides {
            let outs = if ring == 0 {
                [
                    place(1, side),
                    place(1, side + 1),
                    place(0, side),
                    place(0, side),
                ]
            } else {
                [
                    place(ring, side),
                    place(ring, side + 1),
                    place(ring + 1, side + 1),
                    place(ring + 1, side),
                ]
            };
            geometry.facet(
                outs.map(|out| at + out * size),
                outs.map(|out| (out / size).normalize()),
                outs.map(|out| blend(low, high, 0.5 + 0.5 * out.y)),
            );
        }
    }
}

/// A portal over the road: two posts and a lattice between them, lit under its beam.
pub fn portal(site: &mut Site, distance: f32, post: Color, beam: Color, light: Color) {
    let (frame, half) = site.frame(distance);
    let reach = half + 3.0;
    let top = CLEAR + 4.0;
    let parts = &mut site.parts;
    for side in [-1.0f32, 1.0] {
        let z = side * reach;
        parts.made.bevelled_block(
            &frame,
            Vec3::new(-1.8, FOOT * 3.0, z - 1.8),
            Vec3::new(1.8, top + 6.0, z + 1.8),
            0.4,
            post,
        );
        parts.made.bevelled_block(
            &frame,
            Vec3::new(-2.6, FOOT * 3.0, z - 2.6),
            Vec3::new(2.6, 3.4, z + 2.6),
            0.4,
            DARK,
        );
        parts.neon.block(
            &frame,
            Vec3::new(-1.95, 5.0, z - 0.2),
            Vec3::new(1.95, top - 1.0, z + 0.2),
            light,
        );
    }
    let end = |side: f32| frame.point(Vec3::new(0.0, top + 2.6, side * reach));
    lattice(
        &mut parts.made,
        end(-1.0),
        end(1.0),
        4.4,
        4.4,
        5.6,
        0.6,
        beam,
    );
    parts.neon.block(
        &frame,
        Vec3::new(-0.3, top - 0.1, 3.0 - reach),
        Vec3::new(0.3, top + 0.2, reach - 3.0),
        light,
    );
}
