//! The coachwork: a car's body as one smooth skin, its fenders swelling out over the wheels and cut
//! open by their arches, with everything on it -- stripes, lamps, vents, glass -- laid on that same
//! skin, so nothing floats off it or sinks into it.
//!
//! A [`Design`]'s few sections give the lines the skin runs through. Across the car, five points
//! are worked out at every length: the middle of the deck, its edge, the crest of the fender, the
//! widest point of the flank and its foot; a curve through them is the skin (Catmull-Rom).

use super::*;

/// How a surface takes light: how rough it is, and how much of a metal.
pub(super) type Finish = (f32, f32);
pub(super) const PAINT: Finish = (0.22, 0.0);
pub(super) const GLAZED: Finish = (0.06, 0.0);
pub(super) const CARBON: Finish = (0.45, 0.0);
pub(super) const RUBBER: Finish = (0.85, 0.0);
pub(super) const METAL: Finish = (0.25, 1.0);

/// How far a wheel's arch stands off its tire, and the paint left over the arch.
const ARCH_GAP: f32 = 0.06;
const ARCH_PAINT: f32 = 0.1;

/// Across the skin, from the middle of the deck to the foot of the flank.
pub(super) const FOOT: f32 = 4.0;

pub(super) struct Coach<'a> {
    pub(super) design: &'a Design,
    open_wheels: bool,
}

/// A curve through `points` (each at its own `x`), never past the two it is between.
fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let last = points.len() - 1;
    let x = x.clamp(points[0].0, points[last].0);
    let index = points[1..last]
        .iter()
        .take_while(|point| point.0 <= x)
        .count();
    let slope = |a: usize, b: usize| (points[b].1 - points[a].1) / (points[b].0 - points[a].0);
    let tangent = |at: usize| {
        if at == 0 {
            slope(0, 1)
        } else if at == last {
            slope(last - 1, last)
        } else if slope(at - 1, at) * slope(at, at + 1) <= 0.0 {
            0.0
        } else {
            slope(at - 1, at + 1)
        }
    };
    let ((x0, y0), (x1, y1)) = (points[index], points[index + 1]);
    let long = x1 - x0;
    let t = (x - x0) / long;
    let (t2, t3) = (t * t, t * t * t);
    let value = (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * long * tangent(index)
        + (3.0 * t2 - 2.0 * t3) * y1
        + (t3 - t2) * long * tangent(index + 1);
    value.clamp(y0.min(y1), y0.max(y1))
}

/// The [`curve`] through one number of each section.
fn along(sections: &[Section], x: f32, read: impl Fn(&Section) -> f32) -> f32 {
    let points: Vec<(f32, f32)> = sections.iter().map(|s| (s.x, read(s))).collect();
    curve(&points, x)
}

pub(super) fn smooth_section(sections: &[Section], x: f32) -> Section {
    Section {
        x,
        half_width: along(sections, x, |s| s.half_width),
        bottom: along(sections, x, |s| s.bottom),
        top: along(sections, x, |s| s.top),
    }
}

fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl<'a> Coach<'a> {
    pub(super) fn new(design: &'a Design, open_wheels: bool) -> Self {
        Self {
            design,
            open_wheels,
        }
    }

    pub(super) fn tail(&self) -> f32 {
        self.design.body[0].x
    }

    pub(super) fn nose(&self) -> f32 {
        self.design.body[self.design.body.len() - 1].x
    }

    /// The wheel whose fender reaches `x`, and how much of it is there, from 0 to 1.
    fn fender(&self, x: f32) -> (&Axle, f32) {
        let share = |axle: &Axle| {
            let arch = axle.radius + ARCH_GAP;
            1.0 - smoothstep(((x - axle.x).abs() - arch * 0.6) / (arch * 1.5))
        };
        let [a, b] = &self.design.axles;
        let (near_a, near_b) = (share(a), share(b));
        let (axle, near) = if near_a > near_b {
            (a, near_a)
        } else {
            (b, near_b)
        };
        (axle, if self.open_wheels { 0.0 } else { near })
    }

    /// How high the arch of a wheel cuts into the flank at `x`, if it does.
    fn arch(&self, x: f32) -> Option<(f32, &Axle)> {
        let (axle, near) = self.fender(x);
        let (radius, off) = (axle.radius + ARCH_GAP, x - axle.x);
        (near > 0.0 && off.abs() < radius).then(|| {
            let middle = WHEEL_CLEARANCE + axle.radius;
            (middle + (radius * radius - off * off).sqrt(), axle)
        })
    }

    /// The five points the skin runs through at `x`, as `(z, y)`.
    fn frame(&self, x: f32) -> [Vec2; 5] {
        let body = smooth_section(self.design.body, x);
        let (axle, near) = self.fender(x);
        let tall = body.top - body.bottom;
        let over = WHEEL_CLEARANCE + 2.0 * axle.radius + ARCH_GAP + ARCH_PAINT;
        let crest = Vec2::new(
            mix(body.half_width * 0.84, axle.out - axle.width * 0.45, near),
            mix(
                body.top - tall * 0.1,
                over.max(body.top - tall * 0.12),
                near,
            ),
        );
        let foot_height = self.arch(x).map_or(body.bottom, |(height, _)| {
            height.max(body.bottom).min(crest.y - 0.05)
        });
        let foot = Vec2::new(
            mix(body.half_width * 0.93, axle.out + 0.02, near),
            foot_height,
        );
        let belt = Vec2::new(
            mix(body.half_width, axle.out + 0.04, near),
            mix(
                body.bottom + tall * 0.52,
                WHEEL_CLEARANCE + axle.radius * 1.75,
                near,
            )
            .clamp(mix(foot.y, crest.y, 0.35), mix(foot.y, crest.y, 0.75)),
        );
        let deck = body.half_width.min(crest.x) * 0.52;
        [
            Vec2::new(0.0, body.top),
            Vec2::new(deck, body.top - tall * 0.015),
            crest,
            belt,
            foot,
        ]
    }

    /// The point of the skin at `x`, `across` it from 0 on the middle of the deck to [`FOOT`], on
    /// the side given.
    pub(super) fn at(&self, x: f32, across: f32, side: f32) -> Vec3 {
        let points = self.frame(x);
        let index = (across.max(0.0) as usize).min(3);
        let t = across - index as f32;
        let mirrored = Vec2::new(-points[1].x, points[1].y);
        let before = if index == 0 {
            mirrored
        } else {
            points[index - 1]
        };
        let after = if index == 3 {
            2.0 * points[4] - points[3]
        } else {
            points[index + 2]
        };
        let (a, b) = (points[index], points[index + 1]);
        let bent = 0.5
            * (2.0 * a
                + (b - before) * t
                + (2.0 * before - 5.0 * a + 4.0 * b - after) * t * t
                + (3.0 * a - before - 3.0 * b + after) * t * t * t);
        // Rounder than straight, but never a bump past the widest point.
        let point = Vec2::new(bent.x.min(a.x.max(b.x)), bent.y.min(a.y.max(b.y) + 0.02));
        Vec3::new(x, point.y, side * point.x)
    }

    /// Where the skin is cut along the car, from tail to nose: evenly, closer over the wheels, and
    /// just either side of every arch's ends.
    fn stations(&self, detail: Detail) -> Vec<f32> {
        let (tail, nose) = (self.tail(), self.nose());
        let count = 8 + 9 * detail.car_refine;
        let mut stations: Vec<f32> = (0..=count)
            .map(|index| mix(tail, nose, index as f32 / count as f32))
            .collect();
        // The ends are the most curved.
        for index in 1..=detail.car_refine {
            let share = index as f32 / (detail.car_refine + 1) as f32;
            stations.push(nose - (nose - tail) / count as f32 * share * share);
        }
        if detail.car_refine == 0 {
            // Even the plainest car keeps the turn of its nose.
            stations.push(nose - 0.17);
        }
        if !self.open_wheels {
            for axle in &self.design.axles {
                let radius = axle.radius + ARCH_GAP;
                stations.retain(|x| (x - axle.x).abs() > radius + 0.02);
                let steps = 6 + 3 * detail.car_refine;
                for step in 0..=steps {
                    let angle = std::f32::consts::PI * step as f32 / steps as f32;
                    stations.push(axle.x - angle.cos() * (radius - 0.002));
                }
                stations.extend([axle.x - radius - 0.002, axle.x + radius + 0.002]);
            }
        }
        stations.retain(|x| (tail..=nose).contains(x));
        stations.sort_by(f32::total_cmp);
        stations
    }

    fn steps(detail: Detail) -> usize {
        (detail.car_refine * 2).max(1)
    }

    /// The skin itself, painted, its lowest band and its underside dark.
    pub(super) fn body(&self, g: &mut Geometry, paint: Color, detail: Detail) {
        let stations = self.stations(detail);
        let steps = Self::steps(detail) * 4;
        let across: Vec<f32> = (0..=steps)
            .map(|step| FOOT * step as f32 / steps as f32)
            .collect();
        for side in [-1.0f32, 1.0] {
            g.finish(PAINT.0, PAINT.1);
            let rows: Vec<Vec<Vec3>> = stations
                .iter()
                .map(|x| across.iter().map(|t| self.at(*x, *t, side)).collect())
                .collect();
            sheet(g, &rows, side, |_, _| paint);
            // What closes the skin from below: the lip of each arch and its lining, or the
            // underside.
            g.finish(CARBON.0, CARBON.1);
            for pair in stations.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|x| self.lining(x, side));
                let x = (pair[0] + pair[1]) / 2.0;
                let axle = self.fender(x).0;
                let height = smooth_section(self.design.body, x).top;
                let away = 0.4 * (x - axle.x).signum();
                for step in 0..3 {
                    let corners = [a[step], b[step], b[step + 1], a[step + 1]];
                    let inside = match step {
                        1 => Vec3::new(x, a[step].y, 0.0),
                        _ => Vec3::new(x + away, height, a[step].z * 0.8),
                    };
                    if corners[0].distance(corners[3]) + corners[1].distance(corners[2]) > 1e-4 {
                        g.quad_facing_away(corners, inside, UNDERSIDE);
                    }
                }
            }
        }
        // The tail is cut square: a dark panel, the thrusters and the lamps are set in it.
        g.finish(CARBON.0, CARBON.1);
        for (x, out) in [(self.tail(), Vec3::NEG_X), (self.nose(), Vec3::X)] {
            let body = smooth_section(self.design.body, x);
            for side in [-1.0f32, 1.0] {
                for pair in across.windows(2) {
                    let (a, b) = (self.at(x, pair[0], side), self.at(x, pair[1], side));
                    let foot = |z: f32| Vec3::new(x, body.bottom, z);
                    g.quad([a, b, foot(b.z), foot(a.z)], out, GRAPHITE);
                }
            }
        }
    }

    /// Under the foot of the flank at `x`: from it in to the wheel's inner side, down to the
    /// underside, and across to the middle.
    fn lining(&self, x: f32, side: f32) -> [Vec3; 4] {
        let foot = self.at(x, FOOT, side);
        let bottom = smooth_section(self.design.body, x).bottom;
        let inner = self.arch(x).map_or(foot.z.abs() * 0.96, |(_, axle)| {
            (axle.out - axle.width - 0.05).min(foot.z.abs())
        });
        let at = |z: f32, y: f32| Vec3::new(x, y, side * z);
        [
            foot,
            at(inner, foot.y),
            at(inner, bottom.min(foot.y)),
            at(0.0, bottom.min(foot.y)),
        ]
    }

    /// A piece laid on the skin: from one end to the other along the car, and across it, on one
    /// side; `lift` meters off it. The two ends can be across at different places, so it can lean.
    pub(super) fn patch(
        &self,
        g: &mut Geometry,
        (from, to): (f32, f32),
        ends: [(f32, f32); 2],
        side: f32,
        lift: f32,
        color: Color,
    ) {
        let long = (((to - from).abs() / 0.07).ceil() as usize).clamp(1, 40);
        let wide = ((ends[0].1 - ends[0].0).abs() / 0.12)
            .ceil()
            .clamp(1.0, 24.0) as usize;
        let rows: Vec<Vec<Vec3>> = (0..=long)
            .map(|row| {
                let share = row as f32 / long as f32;
                let x = mix(from, to, share);
                let (low, high) = (
                    mix(ends[0].0, ends[1].0, share),
                    mix(ends[0].1, ends[1].1, share),
                );
                (0..=wide)
                    .map(|step| {
                        let across = mix(low, high, step as f32 / wide as f32);
                        self.at(x, across, side) + self.normal(x, across, side) * lift
                    })
                    .collect()
            })
            .collect();
        sheet(g, &rows, side, |_, _| color);
    }

    /// Which way the skin faces there.
    fn normal(&self, x: f32, across: f32, side: f32) -> Vec3 {
        const STEP: f32 = 0.01;
        let x = x.clamp(self.tail() + STEP, self.nose() - STEP);
        let t = across.clamp(STEP, FOOT - STEP);
        let ahead = self.at(x + STEP, t, side) - self.at(x - STEP, t, side);
        let down = self.at(x, t + STEP, side) - self.at(x, t - STEP, side);
        (down.cross(ahead) * side).normalize_or(Vec3::Y)
    }

    /// The cabin: a bubble of dark glass, its roof painted over unless `canopy`, and the posts
    /// between its windows.
    pub(super) fn cabin(&self, g: &mut Geometry, paint: Color, canopy: bool, detail: Detail) {
        let cabin = self.design.cabin;
        let (back, front) = (cabin[0].x, cabin[cabin.len() - 1].x);
        let (long, steps) = (8 + 6 * detail.car_refine, 4 + 2 * Self::steps(detail));
        let point = |x: f32, share: f32, side: f32, off: f32| {
            let section = smooth_section(cabin, x);
            // Never a gap under the glass, wherever the deck is.
            let base = section.bottom.min(smooth_section(self.design.body, x).top) - 0.08;
            let angle = share * std::f32::consts::FRAC_PI_2;
            Vec3::new(
                x,
                base + (section.top - base + off) * angle.cos().max(0.0).powf(0.55),
                side * (section.half_width + off) * angle.sin().powf(0.8),
            )
        };
        let lay = |g: &mut Geometry, along: (f32, f32), across: (f32, f32), off, color| {
            for side in [-1.0f32, 1.0] {
                let rows: Vec<Vec<Vec3>> = (0..=long)
                    .map(|row| {
                        let x = mix(back, front, mix(along.0, along.1, row as f32 / long as f32));
                        (0..=steps)
                            .map(|step| {
                                let share = mix(across.0, across.1, step as f32 / steps as f32);
                                point(x, share, side, off)
                            })
                            .collect()
                    })
                    .collect();
                sheet(g, &rows, side, |_, _| color);
            }
        };
        g.finish(GLAZED.0, GLAZED.1);
        lay(g, (0.0, 1.0), (0.0, 1.0), 0.0, GLASS);
        g.finish(PAINT.0, PAINT.1);
        if canopy {
            lay(g, (0.02, 0.98), (0.0, 0.07), 0.012, paint);
            lay(g, (0.4, 0.44), (0.0, 1.0), 0.014, paint);
        } else {
            lay(g, (0.26, 0.68), (0.0, 0.52), 0.014, paint);
            lay(g, (0.38, 0.45), (0.5, 1.0), 0.014, paint);
        }
    }
}

/// A sheet of quads through `rows` of points, smooth across all of them, each quad in the color
/// `paint` gives it. Rows run toward the nose, points down one side of the car.
pub(super) fn sheet(
    g: &mut Geometry,
    rows: &[Vec<Vec3>],
    side: f32,
    paint: impl Fn(usize, usize) -> Color,
) {
    let wide = rows[0].len();
    let mut normals = vec![vec![Vec3::ZERO; wide]; rows.len()];
    for row in 0..rows.len() - 1 {
        for column in 0..wide - 1 {
            let ahead = rows[row + 1][column + 1] - rows[row][column];
            let down = rows[row][column + 1] - rows[row + 1][column];
            let facing = down.cross(ahead) * side;
            for (r, c) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                normals[row + r][column + c] += facing;
            }
        }
    }
    for row in 0..rows.len() - 1 {
        for column in 0..wide - 1 {
            let places = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(r, c)| (row + r, column + c));
            g.facet(
                places.map(|(r, c)| rows[r][c]),
                places.map(|(r, c)| normals[r][c].normalize_or(Vec3::Y)),
                [paint(row, column); 4],
            );
        }
    }
}

/// A shape turned round an axis: `profile` is how far along the axis and how far out from it, and
/// `place` puts such a point, turned by an angle, in the car. Each step of the profile is smooth
/// round the axis, and creased from the next where `creased`.
pub(super) fn turned(
    g: &mut Geometry,
    sides: usize,
    profile: &[(f32, f32)],
    creased: bool,
    place: impl Fn(f32, f32, f32) -> Vec3,
    color: impl Fn(usize) -> Color,
) {
    let slope = |from: usize| {
        let (a, b) = (profile[from], profile[from + 1]);
        Vec2::new(-(b.1 - a.1), b.0 - a.0).normalize_or_zero()
    };
    let last = profile.len() - 2;
    for step in 0..=last {
        let own = slope(step);
        let (mut from, mut to) = (own, own);
        if !creased {
            from = (own + slope(step.saturating_sub(1))).normalize_or(own);
            to = (own + slope((step + 1).min(last))).normalize_or(own);
        }
        for index in 0..sides {
            let [a, b] = [index, index + 1].map(|i| i as f32 / sides as f32 * TAU);
            let at = |end: usize, angle: f32| place(profile[end].0, profile[end].1, angle);
            // The way a normal of the profile points, once turned.
            let facing = |normal: Vec2, angle: f32| {
                (place(normal.x, normal.y, angle) - place(0.0, 0.0, angle)).normalize_or(Vec3::Y)
            };
            g.facet(
                [at(step, a), at(step, b), at(step + 1, b), at(step + 1, a)],
                [
                    facing(from, a),
                    facing(from, b),
                    facing(to, b),
                    facing(to, a),
                ],
                [color(step), color(step), color(step + 1), color(step + 1)],
            );
        }
    }
}

/// A closed skin through `rings` of points, smooth all over, its two ends capped flat: a pod, a
/// blade, a pipe. Every ring has as many points, and goes the same way round.
pub(super) fn tube(g: &mut Geometry, rings: &[Vec<Vec3>], color: impl Fn(usize, usize) -> Color) {
    let around = rings[0].len();
    let middle = |ring: &[Vec3]| ring.iter().copied().sum::<Vec3>() / ring.len() as f32;
    let middles: Vec<Vec3> = rings.iter().map(|ring| middle(ring)).collect();
    let mut normals = vec![vec![Vec3::ZERO; around]; rings.len()];
    let corners = |row: usize, column: usize| {
        let next = (column + 1) % around;
        [
            (row, column),
            (row, next),
            (row + 1, next),
            (row + 1, column),
        ]
    };
    for row in 0..rings.len() - 1 {
        for column in 0..around {
            let places = corners(row, column);
            let at = places.map(|(r, c)| rings[r][c]);
            let facing = (at[2] - at[0]).cross(at[3] - at[1]);
            let out =
                at.iter().copied().sum::<Vec3>() / 4.0 - (middles[row] + middles[row + 1]) / 2.0;
            let facing = if facing.dot(out) < 0.0 {
                -facing
            } else {
                facing
            };
            for (r, c) in places {
                normals[r][c] += facing;
            }
        }
    }
    for row in 0..rings.len() - 1 {
        for column in 0..around {
            let places = corners(row, column);
            g.facet(
                places.map(|(r, c)| rings[r][c]),
                places.map(|(r, c)| normals[r][c].normalize_or(Vec3::Y)),
                [color(row, column); 4],
            );
        }
    }
    let last = rings.len() - 1;
    for (end, other) in [(0, 1), (last, last - 1)] {
        for column in 0..around {
            let next = (column + 1) % around;
            g.quad_facing_away(
                [
                    middles[end],
                    rings[end][column],
                    rings[end][next],
                    rings[end][next],
                ],
                middles[other],
                color(end.min(last - 1), column),
            );
        }
    }
}

/// A rounded square round `at`, across the car: `half` of it along `z` and `y`, the squarer the
/// higher `square` (2 is an ellipse).
pub(super) fn squircle(at: Vec3, half: Vec2, square: f32, sides: usize) -> Vec<Vec3> {
    let power = |v: f32| v.signum() * v.abs().powf(2.0 / square);
    (0..sides)
        .map(|index| {
            let angle = (index as f32 + 0.5) / sides as f32 * TAU;
            at + Vec3::new(
                0.0,
                half.y * power(angle.sin()),
                half.x * power(angle.cos()),
            )
        })
        .collect()
}

/// A round pipe along `path`.
pub(super) fn pipe(g: &mut Geometry, path: &[Vec3], radius: f32, sides: usize, color: Color) {
    let rings: Vec<Vec<Vec3>> = (0..path.len())
        .map(|index| {
            let along = path[(index + 1).min(path.len() - 1)] - path[index.saturating_sub(1)];
            let along = along.normalize_or(Vec3::X);
            let side = along.cross(if along.y.abs() < 0.9 {
                Vec3::Y
            } else {
                Vec3::X
            });
            let side = side.normalize_or(Vec3::Z);
            let up = side.cross(along);
            (0..sides)
                .map(|step| {
                    let angle = step as f32 / sides as f32 * TAU;
                    path[index] + (side * angle.cos() + up * angle.sin()) * radius
                })
                .collect()
        })
        .collect();
    tube(g, &rings, |_, _| color);
}

/// Where a wing's blade passes: how far out from the middle of the car, from which `x` to which,
/// and how high its top is there.
#[derive(Clone, Copy)]
pub(super) struct Rib {
    pub z: f32,
    pub back: f32,
    pub front: f32,
    pub y: f32,
}

pub(super) const fn rib(z: f32, back: f32, front: f32, y: f32) -> Rib {
    Rib { z, back, front, y }
}

/// A wing's blade through `ribs`, round in front and thin behind, `top` above and dark under.
pub(super) fn blade(g: &mut Geometry, ribs: &[Rib], thick: f32, steps: usize, top: Color) {
    /// Shares of its depth from the back, and of its thickness down from the top.
    const PROFILE: [(f32, f32); 10] = [
        (0.0, 0.0),
        (0.35, 0.02),
        (0.7, 0.05),
        (0.92, 0.25),
        (1.0, 0.6),
        (0.95, 0.9),
        (0.75, 1.0),
        (0.45, 0.75),
        (0.2, 0.4),
        (0.0, 0.18),
    ];
    let read = |z: f32, of: fn(&Rib) -> f32| {
        curve(
            &ribs
                .iter()
                .map(|rib| (rib.z.abs(), of(rib)))
                .collect::<Vec<_>>(),
            z.abs(),
        )
    };
    let (from, to) = (ribs[0].z, ribs[ribs.len() - 1].z);
    let rings: Vec<Vec<Vec3>> = (0..=steps)
        .map(|step| {
            let z = mix(from, to, step as f32 / steps as f32);
            let (back, front) = (read(z, |rib| rib.back), read(z, |rib| rib.front));
            let y = read(z, |rib| rib.y);
            PROFILE
                .iter()
                .map(|(x, down)| Vec3::new(mix(back, front, *x), y - thick * down, z))
                .collect()
        })
        .collect();
    tube(
        g,
        &rings,
        |_, column| if column < 4 { top } else { GRAPHITE },
    );
}
