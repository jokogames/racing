//! NOVA, made again in v1.0.0-rc.81 (the user's word on 2026-12-26: "Refais la voiture "nova""): a
//! single-seater. A long nose over a wing of two blades, a canopy under its halo, a scoop over the
//! driver, pods swelling out behind the front wheels and drawn in at the tail, fat wheels on
//! wishbones, and a tall wing of two blades behind.
//!
//! It was a thin spindle with flat planks for wings, its wheels too small for it.

use super::coach::{Rib, blade, pipe, rib, squircle, tube};
use super::*;

pub(super) const NOVA: Design = Design {
    body: &[
        section(-2.12, 0.24, 0.36, 0.62),
        section(-1.70, 0.36, 0.31, 0.76),
        section(-0.90, 0.46, 0.29, 0.84),
        section(-0.10, 0.48, 0.29, 0.80),
        section(0.70, 0.40, 0.30, 0.68),
        section(1.60, 0.27, 0.33, 0.55),
        section(2.35, 0.17, 0.36, 0.46),
        section(2.62, 0.09, 0.38, 0.42),
    ],
    cabin: &[
        section(-0.75, 0.22, 0.80, 0.90),
        section(-0.35, 0.31, 0.80, 0.98),
        section(0.15, 0.30, 0.76, 0.95),
        section(0.60, 0.20, 0.69, 0.78),
        section(0.85, 0.08, 0.66, 0.68),
    ],
    axles: [axle(1.62, 1.28, 0.38, 0.36), axle(-1.42, 1.36, 0.43, 0.48)],
    wings: &[],
    fins: &[],
    nozzles: &[nozzle(-2.14, 0.51, 0.0, 0.21, 0.13)],
    stripe: &[(0.95, 2.45)],
    light_bar: None,
};

/// The front wing's two blades, one half of each.
const FRONT: [Rib; 4] = [
    rib(0.0, 2.26, 2.68, 0.36),
    rib(0.35, 2.22, 2.66, 0.35),
    rib(0.90, 2.12, 2.50, 0.32),
    rib(1.28, 2.04, 2.36, 0.34),
];
const FLAP: [Rib; 3] = [
    rib(0.26, 2.06, 2.28, 0.43),
    rib(0.85, 2.00, 2.22, 0.45),
    rib(1.28, 1.98, 2.16, 0.42),
];

/// A pod: where along the car, how far out its middle is, how high, and half its width and height.
const POD: [(f32, f32, f32, f32, f32); 7] = [
    (0.62, 0.70, 0.62, 0.25, 0.20),
    (0.45, 0.70, 0.61, 0.29, 0.235),
    (0.00, 0.68, 0.59, 0.31, 0.25),
    (-0.50, 0.62, 0.56, 0.28, 0.235),
    (-1.00, 0.48, 0.53, 0.20, 0.20),
    (-1.50, 0.32, 0.51, 0.13, 0.16),
    (-1.95, 0.20, 0.50, 0.07, 0.10),
];

fn half(ribs: &[Rib], side: f32) -> Vec<Rib> {
    ribs.iter()
        .map(|rib| Rib {
            z: rib.z * side,
            ..*rib
        })
        .collect()
}

pub(super) fn hull(livery: &Livery, detail: Detail) -> Geometry {
    let coach = Coach::new(&NOVA, true);
    let mut geometry = Geometry::default();
    let g = &mut geometry;
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let fine = 1 + detail.car_refine;
    let paint = livery.body;
    coach.body(g, paint, detail);
    coach.cabin(g, paint, true, detail);
    let off = 0.008 + 0.02 / fine as f32;
    // The floor, a plank from behind the front wheels to between the rear ones.
    g.finish(CARBON.0, CARBON.1);
    let floor = [
        (0.85, 0.42),
        (0.62, 0.98),
        (-0.70, 1.02),
        (-0.86, 0.82),
        (-2.05, 0.78),
    ];
    let outline = |y: f32| -> Vec<Vec3> {
        let edge = |side: f32| floor.iter().map(move |(x, z)| Vec3::new(*x, y, side * z));
        edge(1.0).chain(edge(-1.0).rev()).collect()
    };
    g.prism(&outline(0.25), &outline(0.285), GRAPHITE, GRAPHITE);
    let sides = 8 + 4 * detail.car_refine;
    for side in [-1.0f32, 1.0] {
        g.finish(PAINT.0, PAINT.1);
        for (from, to) in NOVA.stripe {
            coach.patch(
                g,
                (*from, *to),
                [(0.0, 0.62), (0.0, 0.9)],
                side,
                off,
                STRIPE,
            );
        }
        // The pods, their mouths dark.
        let rings: Vec<Vec<Vec3>> = POD
            .iter()
            .map(|(x, z, y, wide, tall)| {
                squircle(
                    Vec3::new(*x, *y, side * z),
                    Vec2::new(*wide, *tall),
                    3.2,
                    sides,
                )
            })
            .collect();
        tube(g, &rings, |_, _| paint);
        g.finish(CARBON.0, CARBON.1);
        let (x, z, y, wide, tall) = POD[0];
        let mouth = |x: f32, share: f32| {
            squircle(
                Vec3::new(x, y, side * z),
                Vec2::new(wide, tall) * share,
                3.2,
                sides,
            )
        };
        tube(g, &[mouth(x, 0.84), mouth(x + 0.006, 0.8)], |_, _| {
            UNDERSIDE
        });
        // Gills down the pod's top.
        for gill in 0..4 {
            let x = -0.42 + 0.14 * gill as f32;
            g.block(
                &frame,
                Vec3::new(x, 0.8, side * 0.56),
                Vec3::new(x + 0.06, 0.846, side * 0.78),
                UNDERSIDE,
            );
        }
        // The arms out to each wheel: a wishbone above and one below, and the rod between them.
        for (index, axle) in NOVA.axles.iter().enumerate() {
            let hub = WHEEL_CLEARANCE + axle.radius;
            let face = side * (axle.out - axle.width + 0.03);
            let root = side * [0.2, 0.26][index];
            for (up, spread) in [(0.13, 0.3), (-0.15, 0.34)] {
                for way in [-1.0f32, 1.0] {
                    g.bar(
                        &frame,
                        Vec3::new(axle.x + way * spread, hub + up * 0.6 + 0.02, root),
                        Vec3::new(axle.x, hub + up, face),
                        0.04,
                        GRAPHITE,
                    );
                }
            }
            g.bar(
                &frame,
                Vec3::new(axle.x - 0.04, hub + 0.2, root),
                Vec3::new(axle.x, hub - 0.13, face),
                0.032,
                GRAPHITE,
            );
        }
        // The front wing, its end plate and the flap over it.
        g.finish(PAINT.0, PAINT.1);
        blade(g, &half(&FRONT, side), 0.045, 4 * fine, paint);
        blade(g, &half(&FLAP, side), 0.03, 3 * fine, STRIPE);
        plate(
            g,
            side * 1.28,
            [(1.95, 0.27), (2.42, 0.27), (2.34, 0.44), (1.95, 0.6)],
            paint,
        );
        // The rear one.
        blade(
            g,
            &half(
                &[rib(0.0, -2.24, -1.84, 1.40), rib(0.96, -2.24, -1.86, 1.40)],
                side,
            ),
            0.06,
            fine,
            paint,
        );
        blade(
            g,
            &half(
                &[rib(0.0, -2.33, -2.13, 1.52), rib(0.96, -2.33, -2.13, 1.52)],
                side,
            ),
            0.035,
            fine,
            STRIPE,
        );
        plate(
            g,
            side * 0.96,
            [(-2.2, 0.86), (-1.88, 0.9), (-1.76, 1.5), (-2.34, 1.56)],
            paint,
        );
        g.finish(CARBON.0, CARBON.1);
        // Its neck, up from the tail and over.
        pipe(
            g,
            &[
                Vec3::new(-1.62, 0.9, side * 0.12),
                Vec3::new(-1.68, 1.2, side * 0.13),
                Vec3::new(-1.78, 1.42, side * 0.13),
                Vec3::new(-1.98, 1.43, side * 0.13),
            ],
            0.028,
            6,
            GRAPHITE,
        );
        // The blade low behind the wheels.
        blade(
            g,
            &half(
                &[rib(0.0, -2.26, -2.06, 0.9), rib(0.96, -2.24, -2.04, 0.93)],
                side,
            ),
            0.03,
            fine,
            GRAPHITE,
        );
        // The two struts the nose stands on.
        g.block(
            &frame,
            Vec3::new(2.3, 0.33, side * 0.09),
            Vec3::new(2.52, 0.46, side * 0.12),
            GRAPHITE,
        );
        // The mirrors, out on the pods' shoulders.
        g.bar(
            &frame,
            Vec3::new(0.42, 1.0, side * 0.36),
            Vec3::new(0.44, 1.06, side * 0.6),
            0.022,
            GRAPHITE,
        );
        g.bevelled_block(
            &frame,
            Vec3::new(0.4, 1.02, side * 0.58),
            Vec3::new(0.5, 1.11, side * 0.76),
            0.02,
            paint,
        );
    }
    // The scoop over the driver, running back as the engine's cover to a fin.
    g.finish(PAINT.0, PAINT.1);
    let cover: Vec<Vec<Vec3>> = [
        (-0.48, 1.30, 0.16, 0.14),
        (-0.62, 1.29, 0.18, 0.165),
        (-1.00, 1.20, 0.17, 0.19),
        (-1.45, 1.06, 0.11, 0.21),
        (-1.90, 0.94, 0.045, 0.2),
    ]
    .iter()
    .map(|(x, y, wide, tall)| squircle(Vec3::new(*x, *y, 0.0), Vec2::new(*wide, *tall), 2.4, sides))
    .collect();
    tube(g, &cover, |_, _| paint);
    g.finish(CARBON.0, CARBON.1);
    let intake = |x: f32, share: f32| {
        squircle(
            Vec3::new(x, 1.30, 0.0),
            Vec2::new(0.16, 0.14) * share,
            2.4,
            sides,
        )
    };
    tube(g, &[intake(-0.48, 0.84), intake(-0.474, 0.8)], |_, _| {
        UNDERSIDE
    });
    // The halo: round the canopy, on one post ahead of the driver.
    pipe(g, &halo(3 * fine), 0.036, 4 + 2 * fine.min(3), GRAPHITE);
    pipe(
        g,
        &[
            Vec3::new(0.78, 1.18, 0.0),
            Vec3::new(0.90, 1.02, 0.0),
            Vec3::new(1.00, 0.84, 0.0),
        ],
        0.026,
        6,
        GRAPHITE,
    );
    diffuser(g, &coach, 5);
    nozzle_rings(g, &NOVA, detail);
    geometry
}

/// The halo's hoop, from one shoulder round the front to the other.
fn halo(steps: usize) -> Vec<Vec3> {
    (0..=2 * steps)
        .map(|step| {
            let angle = (step as f32 / steps as f32 - 1.0) * 1.75;
            let ahead = angle.cos();
            Vec3::new(-0.02 + 0.8 * ahead, 1.24 - 0.06 * ahead, 0.40 * angle.sin())
        })
        .collect()
}

/// A flat plate standing along the car, `z` out from its middle, through these corners `(x, y)`.
fn plate(g: &mut Geometry, z: f32, corners: [(f32, f32); 4], color: Color) {
    let face = |z: f32| corners.map(|(x, y)| Vec3::new(x, y, z));
    g.solid(face(z - 0.014), face(z + 0.014), color, color);
}

pub(super) fn lights(livery: &Livery, detail: Detail) -> Geometry {
    let coach = Coach::new(&NOVA, true);
    let mut geometry = Geometry::default();
    let g = &mut geometry;
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let accent = Color::LinearRgba(livery.accent);
    let (white, red) = (Color::LinearRgba(HEADLIGHT), Color::LinearRgba(TAIL_LIGHT));
    for nozzle in NOVA.nozzles {
        nozzle_light(g, nozzle);
    }
    let off = 0.014 + 0.02 / (1 + detail.car_refine) as f32;
    for side in [-1.0f32, 1.0] {
        // Two eyes down the nose.
        coach.patch(g, (1.75, 2.3), [(2.0, 2.5), (2.1, 2.3)], side, off, white);
        // The neon: along the floor's edge, up the wings' plates, round the halo.
        let edge = [(0.62, 0.99), (-0.70, 1.03), (-0.86, 0.83)];
        for pair in edge.windows(2) {
            g.bar(
                &frame,
                Vec3::new(pair[0].0, 0.268, side * pair[0].1),
                Vec3::new(pair[1].0, 0.268, side * pair[1].1),
                0.03,
                accent,
            );
        }
        g.bar(
            &frame,
            Vec3::new(1.95, 0.6, side * 1.28),
            Vec3::new(2.34, 0.44, side * 1.28),
            0.026,
            accent,
        );
        // The rear lamps, up the back of the plates.
        g.bar(
            &frame,
            Vec3::new(-2.21, 0.92, side * 0.96),
            Vec3::new(-2.335, 1.5, side * 0.96),
            0.035,
            red,
        );
    }
    g.block(
        &frame,
        Vec3::new(-2.17, 0.79, -0.07),
        Vec3::new(-2.12, 0.86, 0.07),
        red,
    );
    let hoop: Vec<Vec3> = halo(4 * (1 + detail.car_refine))
        .into_iter()
        .map(|at| at + Vec3::Y * 0.034)
        .collect();
    pipe(g, &hoop, 0.011, 4, accent);
    geometry
}
