//! PHANTOM, made again in v1.0.0-rc.81 (the user's word on 2026-12-26: "Refais la voiture
//! "phantom""): an endurance racer for the night. A wide blunt nose under one line of light, fenders
//! standing over the deck, a drop of a canopy running back into a fin along its spine, and a wing
//! across the whole tail over two slots of fire.
//!
//! It was a needle of a nose under a tall hunched cabin, with two horns for fins.

use super::coach::{Rib, blade, rib, tube};
use super::*;

pub(super) const PHANTOM: Design = Design {
    body: &[
        section(-2.24, 0.98, 0.37, 0.62),
        section(-1.95, 1.06, 0.31, 0.66),
        section(-1.00, 1.00, 0.27, 0.66),
        section(0.20, 0.94, 0.26, 0.60),
        section(1.20, 0.94, 0.26, 0.52),
        section(2.05, 0.92, 0.27, 0.44),
        section(2.45, 0.80, 0.28, 0.39),
        section(2.60, 0.62, 0.30, 0.36),
    ],
    cabin: &[
        section(-1.75, 0.10, 0.62, 0.68),
        section(-1.00, 0.32, 0.64, 0.80),
        section(-0.20, 0.52, 0.62, 0.92),
        section(0.45, 0.54, 0.58, 0.91),
        section(1.00, 0.40, 0.53, 0.68),
        section(1.30, 0.22, 0.50, 0.53),
    ],
    axles: [axle(1.50, 1.18, 0.33, 0.21), axle(-1.42, 1.24, 0.36, 0.26)],
    wings: &[],
    fins: &[],
    nozzles: &[
        nozzle(-2.26, 0.49, -0.45, 0.30, 0.06),
        nozzle(-2.26, 0.49, 0.45, 0.30, 0.06),
    ],
    stripe: &[],
    light_bar: None,
};

/// The wing over the tail, one half of it, its tips turned down into the fenders.
const WING: [Rib; 4] = [
    rib(0.0, -2.32, -1.82, 1.22),
    rib(0.80, -2.32, -1.84, 1.23),
    rib(1.08, -2.32, -1.90, 1.19),
    rib(1.20, -2.32, -1.96, 1.06),
];

pub(super) fn hull(livery: &Livery, detail: Detail) -> Geometry {
    let coach = Coach::new(&PHANTOM, false);
    let mut geometry = Geometry::default();
    let g = &mut geometry;
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let fine = 1 + detail.car_refine;
    let paint = livery.body;
    coach.body(g, paint, detail);
    coach.cabin(g, paint, true, detail);
    let off = 0.008 + 0.02 / fine as f32;
    let [_, flank, _] = clear_of_wheels(&PHANTOM, &coach);
    for side in [-1.0f32, 1.0] {
        g.finish(CARBON.0, CARBON.1);
        // The nose's duct, one dark mouth either side of its keel, and the deck behind it black.
        coach.patch(
            g,
            (2.12, 2.44),
            [(0.35, 1.5), (0.35, 1.25)],
            side,
            off,
            UNDERSIDE,
        );
        // The front fender's louvers.
        for slat in 0..5 {
            let x = 1.24 + 0.1 * slat as f32;
            coach.patch(g, (x, x + 0.05), [(1.72, 2.2); 2], side, off, UNDERSIDE);
        }
        // The flank, hollowed dark from the front wheel to a scoop before the rear one.
        coach.patch(g, flank, [(3.3, 4.0), (2.95, 4.0)], side, off, GRAPHITE);
        coach.patch(
            g,
            (flank.0 + 0.02, flank.0 + 0.5),
            [(2.1, 3.0), (2.5, 2.7)],
            side,
            off + 0.012,
            UNDERSIDE,
        );
        // The engine's cover: slats down either side of the spine.
        for slat in 0..6 {
            let x = -1.86 + 0.14 * slat as f32;
            coach.patch(g, (x, x + 0.07), [(0.45, 1.25); 2], side, off, UNDERSIDE);
        }
        // The door's lines.
        for x in [flank.0 + 0.55, flank.1 - 0.12] {
            coach.patch(g, (x, x + 0.014), [(1.5, 3.2); 2], side, off, UNDERSIDE);
        }
        g.finish(PAINT.0, PAINT.1);
        // A blade of paint standing off the sill.
        g.solid(
            [
                Vec3::new(flank.0 + 0.05, 0.27, side * 1.02),
                Vec3::new(flank.1 - 0.05, 0.27, side * 1.0),
                Vec3::new(flank.1 - 0.05, 0.27, side * 1.16),
                Vec3::new(flank.0 + 0.05, 0.27, side * 1.22),
            ],
            [
                Vec3::new(flank.0 + 0.05, 0.31, side * 1.02),
                Vec3::new(flank.1 - 0.05, 0.31, side * 1.0),
                Vec3::new(flank.1 - 0.05, 0.31, side * 1.14),
                Vec3::new(flank.0 + 0.05, 0.31, side * 1.2),
            ],
            paint,
            paint,
        );
        blade(
            g,
            &WING
                .map(|rib| Rib {
                    z: rib.z * side,
                    ..rib
                })
                .into_iter()
                .collect::<Vec<_>>(),
            0.05,
            4 * fine,
            GRAPHITE,
        );
        // Its end plate, down to the fender.
        g.solid(
            [
                Vec3::new(-2.22, 0.92, side * 1.17),
                Vec3::new(-1.72, 0.96, side * 1.17),
                Vec3::new(-1.72, 0.96, side * 1.2),
                Vec3::new(-2.22, 0.92, side * 1.2),
            ],
            [
                Vec3::new(-2.33, 1.13, side * 1.185),
                Vec3::new(-1.98, 1.13, side * 1.185),
                Vec3::new(-1.98, 1.13, side * 1.21),
                Vec3::new(-2.33, 1.13, side * 1.21),
            ],
            paint,
            paint,
        );
        // Two canards ahead of the front wheel.
        g.finish(CARBON.0, CARBON.1);
        for (x, y) in [(2.02, 0.5), (2.1, 0.4)] {
            let z = coach.at(x, 3.0, 1.0).z - 0.04;
            let ring = |y: f32| {
                [
                    Vec3::new(x + 0.2, y - 0.05, side * (z - 0.06)),
                    Vec3::new(x - 0.12, y + 0.02, side * z),
                    Vec3::new(x - 0.12, y + 0.05, side * (z + 0.13)),
                    Vec3::new(x + 0.04, y + 0.0, side * (z + 0.1)),
                ]
            };
            g.solid(ring(y), ring(y + 0.014), GRAPHITE, GRAPHITE);
        }
        mirror(g, &frame, &PHANTOM, livery, side);
    }
    // The fin along the spine, from the canopy's crown to the wing.
    g.finish(PAINT.0, PAINT.1);
    let fin = |x: f32, low: f32, high: f32, half: f32| {
        vec![
            Vec3::new(x, low, -half),
            Vec3::new(x, high, -half * 0.35),
            Vec3::new(x, high, half * 0.35),
            Vec3::new(x, low, half),
        ]
    };
    tube(
        g,
        &[
            fin(-0.35, 1.05, 1.13, 0.02),
            fin(-0.70, 0.98, 1.25, 0.035),
            fin(-1.20, 0.85, 1.34, 0.04),
            fin(-1.80, 0.78, 1.38, 0.035),
            fin(-2.24, 0.78, 1.38, 0.015),
        ],
        |_, _| paint,
    );
    g.finish(CARBON.0, CARBON.1);
    splitter(g, &coach, &PHANTOM);
    diffuser(g, &coach, 7);
    nozzle_rings(g, &PHANTOM, detail);
    geometry
}

pub(super) fn lights(livery: &Livery, detail: Detail) -> Geometry {
    let coach = Coach::new(&PHANTOM, false);
    let mut geometry = Geometry::default();
    let g = &mut geometry;
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let accent = Color::LinearRgba(livery.accent);
    let (white, red) = (Color::LinearRgba(HEADLIGHT), Color::LinearRgba(TAIL_LIGHT));
    for nozzle in PHANTOM.nozzles {
        nozzle_light(g, nozzle);
    }
    let off = 0.014 + 0.02 / (1 + detail.car_refine) as f32;
    let [_, flank, _] = clear_of_wheels(&PHANTOM, &coach);
    for side in [-1.0f32, 1.0] {
        // One line of light across the nose, and three claws up each fender.
        coach.patch(g, (2.5, 2.535), [(0.0, 2.3); 2], side, off, white);
        for claw in 0..3 {
            let x = 2.0 + 0.09 * claw as f32;
            coach.patch(g, (x, x + 0.045), [(1.75, 2.3); 2], side, off, white);
        }
        coach.patch(g, flank, [(3.22, 3.3), (2.87, 2.95)], side, off, accent);
        // The wing's leading edge.
        g.bar(
            &frame,
            Vec3::new(-1.825, 1.185, side * 0.06),
            Vec3::new(-1.845, 1.195, side * 0.8),
            0.022,
            accent,
        );
        // The tail, one red line from edge to edge, turned down at its ends.
        g.bar(
            &frame,
            Vec3::new(-2.255, 0.715, 0.0),
            Vec3::new(-2.255, 0.715, side * 0.92),
            0.035,
            red,
        );
        g.bar(
            &frame,
            Vec3::new(-2.255, 0.715, side * 0.92),
            Vec3::new(-2.255, 0.52, side * 0.97),
            0.035,
            red,
        );
    }
    // The fin's edge.
    g.bar(
        &frame,
        Vec3::new(-1.2, 1.35, 0.0),
        Vec3::new(-1.8, 1.39, 0.0),
        0.02,
        accent,
    );
    geometry
}
