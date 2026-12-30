//! The cars, as drawn: stylized cars of the future, built from flat-shaded triangles like
//! everything else in the game.
//!
//! Six to choose from in the garage, every one driving the same, since the handling is the
//! simulation's and the simulation knows nothing of looks. The first three are free, the others
//! won by playing (see `protocol::rewards`):
//!
//! - **COMET**: a rocket of a car, narrow, tapering to one big thruster, a single fin on its spine.
//! - **BOLT**: a muscle car, a long bonnet, broad shoulders, fat rear wheels and a big wing.
//! - **PULSE**: a compact, short and round, a bubble of a cabin, big wheels at its corners.
//! - **PHANTOM** (won): a hypercar, the lowest of all, its canopy forward, twin fins at the tail.
//! - **TITAN** (won): an off-roader, high on huge wheels, a light bar across its roof.
//! - **NOVA** (won): an open-wheel racer, a needle of a body, its wheels out on arms, two wings.
//!
//! They float above the road: their wheels are hover-wheels, discs ringed with neon whose lowest
//! point clears it by a fifth of a meter, and a soft shadow and colored light spilling out from
//! under the body say the car hovers. Thrusters glow at the back, their flames lengthening with
//! the speed and roaring out on a boost. The player picks the paint, which covers the body, and
//! the neon, which lines it, rings the wheels and lights the road under it (see [`PAINTS`],
//! [`NEONS`]); the neon and the thrusters are drawn brighter than white, so the bloom gives them
//! a halo.
//!
//! The models are written along `+x`, the direction of a zero heading, `y` up and `z` to the right,
//! their origin on the road under the middle of the car, where the simulation places it. They are
//! 4.2 to 5 m long and 2.2 to 2.8 m wide, about the 2.4 m circle the simulation collides.

use std::f32::consts::TAU;

use bevy::color::LinearRgba;
use bevy::prelude::*;
use racing_protocol::CarLook;

use crate::geometry::{Frame, Geometry};
use crate::quality::Detail;

mod coach;
mod mule;
mod nova;
mod phantom;

use coach::{CARBON, Coach, FOOT, METAL, PAINT, RUBBER, smooth_section, turned};

/// The cars, in the order the garage offers them and the wire numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CarModel {
    Comet,
    Bolt,
    Pulse,
    Phantom,
    Titan,
    Nova,
    /// The test hall's car, which everyone is drawn in there: not the garage's nor the wire's.
    Mule,
}

impl CarModel {
    pub const ALL: [Self; 6] = [
        Self::Comet,
        Self::Bolt,
        Self::Pulse,
        Self::Phantom,
        Self::Titan,
        Self::Nova,
    ];

    /// The car numbered `index` on the wire; an unknown one is the first.
    pub fn of(index: u8) -> Self {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .unwrap_or(Self::Comet)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Comet => "COMET",
            Self::Bolt => "BOLT",
            Self::Pulse => "PULSE",
            Self::Phantom => "PHANTOM",
            Self::Titan => "TITAN",
            Self::Nova => "NOVA",
            Self::Mule => "MULE",
        }
    }

    /// A line about it, for the garage.
    pub fn blurb(self) -> &'static str {
        match self {
            Self::Comet => "A rocket of a car, narrow, one fin, one big thruster.",
            Self::Bolt => "Broad shoulders, fat wheels and a big wing.",
            Self::Pulse => "Short and round, big wheels at its corners.",
            Self::Phantom => "An endurance racer, low and wide, a fin down its spine.",
            Self::Titan => "High on huge wheels, a light bar on its roof.",
            Self::Nova => "A single-seater, its halo over the canopy, two tall wings.",
            Self::Mule => "The test hall's own car.",
        }
    }

    fn design(self) -> &'static Design {
        match self {
            Self::Comet => &COMET,
            Self::Bolt => &BOLT,
            Self::Pulse => &PULSE,
            Self::Phantom => &phantom::PHANTOM,
            Self::Titan => &TITAN,
            Self::Nova => &nova::NOVA,
            Self::Mule => &mule::MULE,
        }
    }
}

/// The paints, in the order the wire numbers them, with their names: a palette of sixteen.
pub const PAINTS: [(&str, Color); 16] = [
    ("ORANGE", Color::srgb(0.95, 0.36, 0.08)),
    ("BLUE", Color::srgb(0.14, 0.36, 0.86)),
    ("CRIMSON", Color::srgb(0.78, 0.07, 0.12)),
    ("LIME", Color::srgb(0.45, 0.80, 0.12)),
    ("GOLD", Color::srgb(0.95, 0.70, 0.12)),
    ("VIOLET", Color::srgb(0.46, 0.18, 0.82)),
    ("TEAL", Color::srgb(0.05, 0.60, 0.60)),
    ("PEARL", Color::srgb(0.85, 0.86, 0.90)),
    ("ROSE", Color::srgb(0.95, 0.30, 0.60)),
    ("CARBON", Color::srgb(0.20, 0.21, 0.24)),
    ("SKY", Color::srgb(0.30, 0.65, 0.95)),
    ("MINT", Color::srgb(0.35, 0.90, 0.65)),
    ("CORAL", Color::srgb(1.00, 0.45, 0.35)),
    ("PLUM", Color::srgb(0.45, 0.12, 0.40)),
    ("SAND", Color::srgb(0.85, 0.72, 0.50)),
    ("JADE", Color::srgb(0.00, 0.42, 0.28)),
];

/// The neon colors, brighter than white so they bloom, with their names: a palette of twelve,
/// which the trails take their colors from too.
pub const NEONS: [(&str, LinearRgba); 12] = [
    ("ORANGE", LinearRgba::new(3.2, 0.95, 0.15, 1.0)),
    ("MAGENTA", LinearRgba::new(2.4, 0.35, 2.6, 1.0)),
    ("CYAN", LinearRgba::new(0.2, 2.4, 3.2, 1.0)),
    ("GREEN", LinearRgba::new(0.4, 3.0, 0.6, 1.0)),
    ("RED", LinearRgba::new(3.2, 0.25, 0.25, 1.0)),
    ("YELLOW", LinearRgba::new(3.0, 2.6, 0.3, 1.0)),
    ("PURPLE", LinearRgba::new(1.6, 0.5, 3.2, 1.0)),
    ("WHITE", LinearRgba::new(2.6, 2.6, 2.8, 1.0)),
    ("ICE", LinearRgba::new(1.2, 2.6, 3.2, 1.0)),
    ("LIME", LinearRgba::new(1.6, 3.2, 0.3, 1.0)),
    ("PINK", LinearRgba::new(3.2, 0.6, 1.6, 1.0)),
    ("AMBER", LinearRgba::new(3.2, 1.6, 0.2, 1.0)),
];

/// How a car is built and painted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Livery {
    pub model: CarModel,
    /// The body.
    pub body: Color,
    /// The neon lines along the body, the wheels' rings and the light under the car.
    pub accent: LinearRgba,
}

impl Livery {
    /// What a look on the wire draws, anything out of range brought back in.
    pub fn of(look: CarLook) -> Self {
        let look = look.checked();
        Self {
            model: CarModel::of(look.model),
            body: PAINTS[usize::from(look.paint)].1,
            accent: NEONS[usize::from(look.neon)].1,
        }
    }
}

/// The dark parts: the body's lower flanks, the wheels, the wings' undersides.
const GRAPHITE: Color = Color::srgb(0.075, 0.08, 0.095);
/// The underside, which the road never lights.
const UNDERSIDE: Color = Color::srgb(0.025, 0.025, 0.035);
/// The racing stripe.
const STRIPE: Color = Color::srgb(0.88, 0.88, 0.9);
/// The cabin's glass: dark, what it mirrors is the shader's (see `polish.rs`).
const GLASS: Color = Color::srgb(0.03, 0.05, 0.09);
/// The inside of a thruster, white hot and a little blue.
const THRUSTER: LinearRgba = LinearRgba::new(2.2, 2.9, 3.6, 1.0);
/// The headlights, a cold white, and the tail lights, red; both bloom.
const HEADLIGHT: LinearRgba = LinearRgba::new(3.2, 3.4, 3.8, 1.0);
const TAIL_LIGHT: LinearRgba = LinearRgba::new(3.0, 0.12, 0.2, 1.0);
/// A thruster's flame where it leaves the nozzle, fading to nothing at its tip.
const FLAME: LinearRgba = LinearRgba::new(0.28, 0.5, 1.5, 1.0);
/// And its white core.
const FLAME_CORE: LinearRgba = LinearRgba::new(0.7, 0.95, 1.5, 1.0);
/// A tire.
const TIRE: Color = Color::srgb(0.055, 0.055, 0.065);

/// A cross-section of a body or a cabin: where it stands along the car, how wide it is either
/// side of its middle, and how high its underside and its top are.
#[derive(Debug, Clone, Copy)]
struct Section {
    x: f32,
    half_width: f32,
    bottom: f32,
    top: f32,
}

/// How much taller every car is drawn than its numbers below say, from [`STRETCH_FROM`] up (since
/// v0.1.23, the user's word on 2026-11-24: "Donner de l'épaisseur à toutes les voitures, elles sont
/// trop plates"). Bodies, cabins, wings, fins, thrusters and light bars stretch; the wheels keep
/// their round size, so they still fit under a body whose underside barely moves.
const STRETCH: f32 = 1.4;
/// The height the stretch starts from: about the underside of every body.
const STRETCH_FROM: f32 = 0.25;

/// A height of the drawings below, stretched.
const fn lift(y: f32) -> f32 {
    STRETCH_FROM + (y - STRETCH_FROM) * STRETCH
}

const fn section(x: f32, half_width: f32, bottom: f32, top: f32) -> Section {
    Section {
        x,
        half_width,
        bottom: lift(bottom),
        top: lift(top),
    }
}

/// A thruster: where the middle of its mouth is, and its half width (along `z`) and half height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nozzle {
    pub at: Vec3,
    pub half: Vec2,
}

const fn nozzle(x: f32, y: f32, z: f32, half_z: f32, half_y: f32) -> Nozzle {
    Nozzle {
        at: Vec3::new(x, lift(y), z),
        half: Vec2::new(half_z, half_y * STRETCH),
    }
}

/// A pair of wheels, one either side: how far along the car, how far out from its middle their
/// outer faces are, their radius and their width.
#[derive(Debug, Clone, Copy)]
struct Axle {
    x: f32,
    out: f32,
    radius: f32,
    width: f32,
}

const fn axle(x: f32, out: f32, radius: f32, width: f32) -> Axle {
    Axle {
        x,
        out,
        radius,
        width,
    }
}

/// A wing across the car: from `back` to `front` along it, its top at `height`, reaching `span`
/// either side, and whether it stands on two struts from the body and has end plates.
#[derive(Debug, Clone, Copy)]
struct Wing {
    back: f32,
    front: f32,
    height: f32,
    span: f32,
    struts: bool,
    end_plates: bool,
}

/// Everything a car is built from.
struct Design {
    body: &'static [Section],
    cabin: &'static [Section],
    axles: [Axle; 2],
    wings: &'static [Wing],
    /// Fins standing at the tail, `z` out from the middle: (from, to, top) along `x` and up.
    fins: &'static [(f32, f32, f32, f32)],
    nozzles: &'static [Nozzle],
    /// The stripe's runs along the body's top, from and to along `x`.
    stripe: &'static [(f32, f32)],
    /// A bar of neon across the roof, from and to along `x` at this height.
    light_bar: Option<(f32, f32, f32)>,
}

/// Where the lowest point of every wheel is: the road is cleared, the car hovers.
const WHEEL_CLEARANCE: f32 = 0.22;

// Comet: a rocket of a car, a teardrop seen from above, narrow, its tail tapering to a round
// point round one big thruster, a single fin standing on its spine, small wheels; nothing like
// the Bolt's square shoulders and wing (since v1.0.0-rc4, the user's word: "La voiture comet et
// bolt se ressemblent trop"; it was a low coupé with a duck tail).
const COMET: Design = Design {
    body: &[
        section(-2.25, 0.30, 0.42, 0.66),
        section(-1.98, 0.56, 0.36, 0.74),
        section(-1.40, 0.76, 0.30, 0.78),
        section(-0.30, 0.82, 0.28, 0.74),
        section(0.90, 0.76, 0.28, 0.64),
        section(1.80, 0.52, 0.29, 0.52),
        section(2.40, 0.22, 0.31, 0.42),
        section(2.68, 0.04, 0.33, 0.38),
    ],
    cabin: &[
        section(-0.95, 0.38, 0.74, 0.80),
        section(-0.45, 0.50, 0.73, 1.06),
        section(0.35, 0.48, 0.70, 1.02),
        section(0.95, 0.30, 0.64, 0.70),
    ],
    axles: [axle(1.50, 0.98, 0.30, 0.22), axle(-1.35, 1.02, 0.32, 0.24)],
    wings: &[],
    fins: &[(-2.15, -1.05, 1.16, 0.0)],
    nozzles: &[nozzle(-2.27, 0.55, 0.0, 0.26, 0.14)],
    stripe: &[(-2.1, 2.5)],
    light_bar: None,
};

// Bolt: a muscle car, a long bonnet, broad shoulders, fat rear wheels and a big wing.
const BOLT: Design = Design {
    body: &[
        section(-2.25, 0.92, 0.36, 0.84),
        section(-1.80, 1.12, 0.30, 0.90),
        section(-0.80, 1.06, 0.29, 0.84),
        section(0.60, 1.00, 0.29, 0.82),
        section(1.90, 0.92, 0.30, 0.74),
        section(2.45, 0.56, 0.32, 0.56),
        section(2.65, 0.06, 0.36, 0.44),
    ],
    cabin: &[
        section(-1.75, 0.56, 0.82, 0.88),
        section(-1.30, 0.70, 0.83, 1.12),
        section(-0.35, 0.66, 0.80, 1.10),
        section(0.30, 0.50, 0.76, 0.82),
    ],
    axles: [axle(1.55, 1.10, 0.36, 0.28), axle(-1.40, 1.24, 0.42, 0.40)],
    wings: &[Wing {
        back: -2.24,
        front: -1.80,
        height: 1.16,
        span: 1.15,
        struts: true,
        end_plates: true,
    }],
    fins: &[],
    nozzles: &[
        nozzle(-2.27, 0.58, -0.50, 0.22, 0.12),
        nozzle(-2.27, 0.58, 0.50, 0.22, 0.12),
    ],
    stripe: &[(-2.2, -1.85), (0.4, 2.5)],
    light_bar: None,
};

// Pulse: a compact, short and round, a bubble of a cabin, big wheels at its corners.
const PULSE: Design = Design {
    body: &[
        section(-2.00, 0.80, 0.40, 0.80),
        section(-1.70, 1.02, 0.32, 0.92),
        section(-0.40, 1.04, 0.30, 0.90),
        section(1.10, 0.98, 0.31, 0.80),
        section(1.95, 0.70, 0.34, 0.62),
        section(2.25, 0.08, 0.40, 0.50),
    ],
    cabin: &[
        section(-1.45, 0.56, 0.86, 0.92),
        section(-1.00, 0.76, 0.87, 1.16),
        section(0.25, 0.74, 0.84, 1.15),
        section(1.05, 0.50, 0.74, 0.82),
    ],
    axles: [axle(1.35, 1.16, 0.40, 0.32), axle(-1.30, 1.16, 0.40, 0.32)],
    wings: &[],
    fins: &[],
    nozzles: &[nozzle(-2.02, 0.60, 0.0, 0.42, 0.11)],
    stripe: &[(-1.95, -1.6), (1.15, 2.1)],
    light_bar: None,
};

// Titan: an off-roader, high on huge wheels, a light bar across its roof.
const TITAN: Design = Design {
    body: &[
        section(-2.15, 0.92, 0.52, 0.90),
        section(-1.85, 1.04, 0.46, 0.96),
        section(-0.40, 1.02, 0.45, 0.94),
        section(1.20, 0.98, 0.46, 0.88),
        section(2.00, 0.88, 0.50, 0.80),
        section(2.30, 0.10, 0.56, 0.66),
    ],
    cabin: &[
        section(-1.55, 0.72, 0.90, 0.96),
        section(-1.20, 0.82, 0.91, 1.14),
        section(0.30, 0.80, 0.88, 1.13),
        section(0.95, 0.62, 0.84, 0.92),
    ],
    axles: [axle(1.40, 1.30, 0.48, 0.40), axle(-1.35, 1.30, 0.48, 0.40)],
    wings: &[],
    fins: &[],
    nozzles: &[
        nozzle(-2.17, 0.72, -0.45, 0.20, 0.10),
        nozzle(-2.17, 0.72, 0.45, 0.20, 0.10),
    ],
    stripe: &[(1.25, 2.15)],
    light_bar: Some((-0.15, 0.15, 1.16)),
};

/// Where a car's thrusters are, whose flames are drawn from them.
pub fn nozzles(model: CarModel) -> &'static [Nozzle] {
    model.design().nozzles
}

/// The points round a wheel's disc, `z` across the car, as world points of the car.
fn wheel_ring(axle: &Axle, z: f32, radius: f32, sides: usize) -> Vec<Vec3> {
    let center_y = WHEEL_CLEARANCE + axle.radius;
    (0..sides)
        .map(|index| {
            // A flat side at the bottom, so the lowest point is the clearance all along it.
            let angle = (index as f32 + 0.5) / sides as f32 * TAU;
            let corner = radius / (std::f32::consts::PI / sides as f32).cos();
            Vec3::new(
                axle.x + corner * angle.sin(),
                center_y - corner * angle.cos(),
                z,
            )
        })
        .collect()
}

/// Paint on the rims and the thrusters' mouths: bare metal.
const RIM: Color = Color::srgb(0.66, 0.68, 0.72);
const STEEL: Color = Color::srgb(0.34, 0.36, 0.4);

/// The lengths of a car's flank with no wheel in them, from tail to nose, as `(from, to)`.
fn clear_of_wheels(design: &Design, coach: &Coach) -> [(f32, f32); 3] {
    let [front, rear] = design.axles;
    let arch = |axle: &Axle| axle.radius + 0.1;
    [
        (coach.tail() + 0.02, rear.x - arch(&rear)),
        (rear.x + arch(&rear), front.x - arch(&front)),
        (front.x + arch(&front), coach.nose() - 0.12),
    ]
}

/// A wing across the car, on struts or set on the body, with end plates or not: a true wing's
/// profile, round in front and thin behind.
fn wing(g: &mut Geometry, frame: &Frame, wing: &Wing, livery: &Livery, body: &[Section]) {
    /// The profile, as shares of its depth and meters up from its top line.
    const PROFILE: [(f32, f32); 10] = [
        (0.0, 0.0),
        (0.35, -0.004),
        (0.7, -0.012),
        (0.9, -0.03),
        (0.98, -0.05),
        (1.0, -0.07),
        (0.96, -0.085),
        (0.75, -0.085),
        (0.4, -0.05),
        (0.0, -0.014),
    ];
    let height = lift(wing.height);
    let depth = wing.front - wing.back;
    for (index, (x, y)) in PROFILE.iter().enumerate() {
        let (next_x, next_y) = PROFILE[(index + 1) % PROFILE.len()];
        let at = |x: f32, y: f32, z: f32| Vec3::new(wing.back + depth * x, height + y, z);
        let (color, finish) = if index < 4 {
            (livery.body, PAINT)
        } else {
            (GRAPHITE, CARBON)
        };
        g.finish(finish.0, finish.1);
        g.quad_facing_away(
            [
                at(*x, *y, -wing.span),
                at(*x, *y, wing.span),
                at(next_x, next_y, wing.span),
                at(next_x, next_y, -wing.span),
            ],
            at(0.55, -0.045, 0.0),
            color,
        );
    }
    g.finish(CARBON.0, CARBON.1);
    if wing.struts {
        for z in [-0.45f32, 0.45] {
            let x = (wing.back + wing.front) / 2.0;
            let root = smooth_section(body, x).top - 0.08;
            // Leaning back from the deck to the wing.
            let foot = |dx: f32, z: f32| Vec3::new(x + 0.12 + dx, root, z);
            let head = |dx: f32, z: f32| Vec3::new(x + dx, height - 0.05, z);
            let ring = |at: &dyn Fn(f32, f32) -> Vec3, half: f32| {
                [
                    at(-half, z - 0.02),
                    at(half, z - 0.02),
                    at(half, z + 0.02),
                    at(-half, z + 0.02),
                ]
            };
            g.solid(ring(&foot, 0.15), ring(&head, 0.09), GRAPHITE, GRAPHITE);
        }
    }
    if wing.end_plates {
        for side in [-1.0f32, 1.0] {
            let z = side * wing.span;
            g.bevelled_block(
                frame,
                Vec3::new(wing.back - 0.03, height - 0.2, z - 0.022),
                Vec3::new(wing.front + 0.03, height + 0.05, z + 0.022),
                0.012,
                livery.body,
            );
        }
    }
}

/// Everything of a car's body that takes the light: body, cabin, wings and fins. The wheels are
/// apart ([`wheel_geometry`]): the body rides on its suspension above them (see weight.rs).
///
/// Made again in v1.0.0-rc.76: one smooth skin with its fenders in it (see `coach.rs`), where the
/// body was a faceted loft with everything else set on it as boxes.
pub fn hull_geometry(livery: &Livery, detail: Detail) -> Geometry {
    match livery.model {
        CarModel::Mule => return mule::hull(livery, detail),
        CarModel::Phantom => return phantom::hull(livery, detail),
        CarModel::Nova => return nova::hull(livery, detail),
        _ => {}
    }
    let design = livery.model.design();
    let coach = Coach::new(design, false);
    let mut geometry = Geometry::default();
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let g = &mut geometry;
    coach.body(g, livery.body, detail);
    let canopy = livery.model == CarModel::Comet;
    coach.cabin(g, livery.body, canopy, detail);
    // Laid on a coarse skin, a piece needs to stand further off it.
    let off = 0.008 + 0.02 / (1 + detail.car_refine) as f32;
    let [_, flank, _] = clear_of_wheels(design, &coach);
    let cabin_front = design.cabin[design.cabin.len() - 1].x;
    let nose = coach.nose();
    for side in [-1.0f32, 1.0] {
        g.finish(PAINT.0, PAINT.1);
        for (from, to) in design.stripe {
            coach.patch(g, (*from, *to), [(0.0, 0.5); 2], side, off, STRIPE);
        }
        g.finish(CARBON.0, CARBON.1);
        // The sill, dark, down the flank between the wheels.
        coach.patch(g, flank, [(3.62, 4.0); 2], side, off, GRAPHITE);
        // An intake behind the front wheel, leaning back, and the door's two lines.
        let mouth = flank.1 - 0.12;
        coach.patch(
            g,
            (mouth - 0.42, mouth),
            [(2.8, 3.1), (2.5, 3.35)],
            side,
            off + 0.02,
            UNDERSIDE,
        );
        for x in [flank.0 + 0.12, mouth - 0.5] {
            coach.patch(g, (x, x + 0.014), [(1.6, 3.6); 2], side, off, UNDERSIDE);
        }
        // Slats over the front wheel, to let the air out of its arch.
        for slat in 0..4 {
            let x = design.axles[0].x - 0.16 + 0.09 * slat as f32;
            coach.patch(g, (x, x + 0.04), [(1.75, 2.15); 2], side, off, UNDERSIDE);
        }
        // Vents across the bonnet, either side of the stripe.
        for vent in 0..3 {
            let x = cabin_front + 0.22 + 0.11 * vent as f32;
            if x < nose - 0.5 {
                coach.patch(g, (x, x + 0.045), [(0.62, 1.2); 2], side, off, UNDERSIDE);
            }
        }
        // The shut line of the engine's cover.
        let x = design.cabin[0].x - 0.1;
        coach.patch(g, (x, x + 0.014), [(0.0, 1.9); 2], side, off, UNDERSIDE);
        mirror(g, &frame, design, livery, side);
    }
    for wing_design in design.wings {
        wing(g, &frame, wing_design, livery, design.body);
    }
    g.finish(PAINT.0, PAINT.1);
    for &(from, to, top, z) in design.fins {
        // Swept back: its top stands behind its foot.
        let root = smooth_section(design.body, (from + to) / 2.0).top - 0.14;
        let ring = |from: f32, to: f32, y: f32, half: f32| {
            [
                Vec3::new(from, y, z - half),
                Vec3::new(to, y, z - half * 0.4),
                Vec3::new(to, y, z + half * 0.4),
                Vec3::new(from, y, z + half),
            ]
        };
        g.solid(
            ring(from, to, root, 0.04),
            ring(from, from + (to - from) * 0.45, lift(top), 0.016),
            livery.body,
            livery.body,
        );
    }
    g.finish(CARBON.0, CARBON.1);
    splitter(g, &coach, design);
    diffuser(g, &coach, 5);
    nozzle_rings(g, design, detail);
    geometry
}

/// The fins under the tail, letting the air out from under the car.
fn diffuser(g: &mut Geometry, coach: &Coach, fins: usize) {
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let tail = coach.tail();
    let under = smooth_section(coach.design.body, tail + 0.3);
    for fin in 0..fins {
        let z = under.half_width * 0.75 * (2.0 * fin as f32 / (fins - 1) as f32 - 1.0);
        g.block(
            &frame,
            Vec3::new(tail + 0.03, under.bottom - 0.09, z - 0.012),
            Vec3::new(tail + 0.6, under.bottom + 0.02, z + 0.012),
            GRAPHITE,
        );
    }
}

/// A ring of steel round each thruster's mouth.
fn nozzle_rings(g: &mut Geometry, design: &Design, detail: Detail) {
    g.finish(METAL.0, METAL.1);
    for nozzle in design.nozzles {
        turned(
            g,
            (detail.wheel_sides * 3 / 2).max(10),
            &[
                (-0.1, 1.2),
                (0.02, 1.2),
                (0.035, 1.14),
                (0.03, 1.05),
                (-0.06, 0.94),
            ],
            true,
            |along, out, angle| mouth(nozzle, along, out, angle),
            |_| STEEL,
        );
    }
}

/// A point round a thruster's axis, `along` it behind the mouth and `out` from it, in multiples of
/// the mouth's own size.
fn mouth(nozzle: &Nozzle, along: f32, out: f32, angle: f32) -> Vec3 {
    let Nozzle { at, half } = *nozzle;
    Vec3::new(
        at.x - along,
        at.y + half.y * out * angle.cos(),
        at.z + half.x * out * angle.sin(),
    )
}

/// A mirror on its stalk, at one of the cabin's front corners.
fn mirror(g: &mut Geometry, frame: &Frame, design: &Design, livery: &Livery, side: f32) {
    let pillar = design.cabin[design.cabin.len() - 2];
    let y = smooth_section(design.body, pillar.x).top + 0.08;
    let (root, tip) = (
        side * (pillar.half_width * 0.85),
        side * (pillar.half_width + 0.18),
    );
    g.bar(
        frame,
        Vec3::new(pillar.x + 0.04, y - 0.02, root),
        Vec3::new(pillar.x, y + 0.02, tip),
        0.026,
        GRAPHITE,
    );
    g.bevelled_block(
        frame,
        Vec3::new(pillar.x - 0.05, y - 0.02, tip),
        Vec3::new(pillar.x + 0.07, y + 0.08, tip + side * 0.15),
        0.025,
        livery.body,
    );
}

/// The blade under the nose, a little wider than it.
fn splitter(g: &mut Geometry, coach: &Coach, design: &Design) {
    const PIECES: usize = 8;
    let (from, to) = (coach.nose() - 0.8, coach.nose() - 0.06);
    let from = from.max(design.axles[0].x + design.axles[0].radius + 0.1);
    let edge = |index: usize| {
        let x = from + (to - from) * index as f32 / PIECES as f32;
        let half = coach.at(x, FOOT, 1.0).z + 0.05;
        (x, half, smooth_section(design.body, x).bottom)
    };
    for piece in 0..PIECES {
        let ((x0, half0, y0), (x1, half1, y1)) = (edge(piece), edge(piece + 1));
        let ring = |lift: f32| {
            [
                Vec3::new(x0, y0 + lift, -half0),
                Vec3::new(x1, y1 + lift, -half1),
                Vec3::new(x1, y1 + lift, half1),
                Vec3::new(x0, y0 + lift, half0),
            ]
        };
        g.solid(ring(-0.035), ring(0.005), GRAPHITE, GRAPHITE);
    }
}

/// The four hover-wheels, apart from the body: they stay on the road while the body rides its
/// suspension above them (since v1.0.0-rc.44, see weight.rs).
///
/// Each is a mesh of its own since v0.85.1 (the user's word "Les roues ne tournent pas"), written
/// about its hub, so it can turn there and steer (see `wheels.rs`): this is the one at `place`.
pub fn wheel_geometry(livery: &Livery, place: &WheelPlace, detail: Detail) -> Geometry {
    let mut geometry = Geometry::default();
    if livery.model == CarModel::Mule {
        mule::wheel(&mut geometry, &place.axle, place.side, detail);
    } else {
        wheel(&mut geometry, &place.axle, place.side, detail);
    }
    geometry.moved(-place.hub);
    geometry
}

/// Where one wheel of a car stands.
#[derive(Debug, Clone, Copy)]
pub struct WheelPlace {
    /// The middle of the wheel, which it turns about, in the car.
    pub hub: Vec3,
    pub radius: f32,
    /// On the front axle: it steers.
    pub front: bool,
    axle: Axle,
    /// -1 on the left, 1 on the right.
    side: f32,
}

/// A car's four wheels, always in the same order.
pub fn wheel_places(model: CarModel) -> [WheelPlace; 4] {
    let axles = &model.design().axles;
    let ahead = axles[0].x.max(axles[1].x);
    [(0, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0)].map(|(index, side)| {
        let axle = axles[index];
        WheelPlace {
            hub: Vec3::new(
                axle.x,
                WHEEL_CLEARANCE + axle.radius,
                side * (axle.out - axle.width / 2.0),
            ),
            radius: axle.radius,
            front: axle.x == ahead,
            axle,
            side,
        }
    })
}

/// The bars across a tire's tread, lighter than it: what shows it turning from behind, where the
/// chase camera is. Few enough that a turning wheel never seems to turn backward (`wheels.rs`).
const TREADS: usize = 6;
const TREAD: Color = Color::srgb(0.2, 0.21, 0.24);

/// One wheel: a tire with rounded shoulders, a deep rim, five pairs of spokes and a hub.
fn wheel(g: &mut Geometry, axle: &Axle, side: f32, detail: Detail) {
    let (radius, width) = (axle.radius, axle.width);
    let sides = (detail.wheel_sides * 2).max(14);
    // Along the axle from the wheel's inner face outward, and out from the axle.
    let place = |along: f32, out: f32, angle: f32| {
        Vec3::new(
            axle.x + out * radius * angle.sin(),
            WHEEL_CLEARANCE + radius + out * radius * angle.cos(),
            side * (axle.out - width + along * width),
        )
    };
    g.finish(RUBBER.0, RUBBER.1);
    turned(
        g,
        sides,
        &[
            (0.0, 0.0),
            (0.0, 0.86),
            (0.05, 0.96),
            (0.18, 1.0),
            (0.82, 1.0),
            (0.95, 0.96),
            (1.0, 0.87),
            (0.98, 0.76),
        ],
        false,
        place,
        |_| TIRE,
    );
    let hub = place(0.5, 0.0, 0.0);
    for tread in 0..TREADS {
        let angle = tread as f32 / TREADS as f32 * TAU;
        g.quad_facing_away(
            [
                place(0.2, 1.012, angle - 0.1),
                place(0.8, 1.012, angle - 0.1),
                place(0.8, 1.012, angle + 0.1),
                place(0.2, 1.012, angle + 0.1),
            ],
            hub,
            TREAD,
        );
    }
    g.finish(METAL.0, METAL.1);
    turned(
        g,
        sides,
        &[(0.98, 0.76), (0.99, 0.72), (0.9, 0.69), (0.45, 0.66)],
        true,
        place,
        |_| RIM,
    );
    g.finish(CARBON.0, CARBON.1);
    turned(g, sides, &[(0.45, 0.66), (0.4, 0.0)], true, place, |_| {
        GRAPHITE
    });
    g.finish(METAL.0, METAL.1);
    for spoke in 0..10 {
        // In pairs, meeting at the hub.
        let pair = (spoke / 2) as f32 / 5.0 * TAU;
        let lean = if spoke % 2 == 0 { -0.17 } else { 0.17 };
        let ring = |along: f32, half: f32| {
            let (hub, rim) = (pair + lean * 0.6, pair + lean);
            [
                place(along - 0.05, 0.1, hub - half * 4.0),
                place(along - 0.05, 0.1, hub + half * 4.0),
                place(along + 0.12, 0.7, rim + half),
                place(along + 0.12, 0.7, rim - half),
            ]
        };
        g.solid(ring(0.55, 0.06), ring(0.78, 0.04), RIM, RIM);
    }
    turned(
        g,
        10,
        &[(0.5, 0.17), (0.84, 0.16), (0.9, 0.1), (0.9, 0.0)],
        true,
        place,
        |_| STEEL,
    );
}

/// The ring of neon round a wheel's rim, on its outer face, drawn unlit and brighter than white,
/// written about the hub as [`wheel_geometry`]. Cut in three arcs since v0.85.1: whole, nothing of
/// it showed the wheel turning.
pub fn wheel_light_geometry(livery: &Livery, place: &WheelPlace, detail: Detail) -> Geometry {
    let sides = (detail.wheel_sides * 2).max(14);
    let accent = Color::LinearRgba(livery.accent);
    let axle = &place.axle;
    let mut geometry = Geometry::default();
    let z = place.side * (axle.out + 0.006);
    let outer = wheel_ring(axle, z, axle.radius * 0.84, sides);
    let inner = wheel_ring(axle, z, axle.radius * 0.76, sides);
    let center = Vec3::new(axle.x, WHEEL_CLEARANCE + axle.radius, 0.0);
    for index in 0..sides {
        // The last fifth of each third is left dark.
        if (index as f32 + 0.5) / sides as f32 * 3.0 % 1.0 > 0.8 {
            continue;
        }
        let next = (index + 1) % sides;
        geometry.quad_facing_away(
            [outer[index], outer[next], inner[next], inner[index]],
            center,
            accent,
        );
    }
    geometry.moved(-place.hub);
    geometry
}

/// A thruster's glowing mouth, set in its ring: white hot in the middle, blue at its edge.
fn nozzle_light(g: &mut Geometry, nozzle: &Nozzle) {
    const HEAT: [LinearRgba; 4] = [
        LinearRgba::new(0.08, 0.3, 1.5, 1.0),
        LinearRgba::new(0.3, 0.8, 2.6, 1.0),
        THRUSTER,
        LinearRgba::new(3.2, 3.5, 3.8, 1.0),
    ];
    turned(
        g,
        20,
        &[(0.015, 0.98), (0.01, 0.7), (0.005, 0.4), (0.0, 0.0)],
        true,
        |along, out, angle| mouth(nozzle, along, out, angle),
        |step| Color::LinearRgba(HEAT[step]),
    );
}

/// The parts of the body that shine by themselves: the thrusters' insides, the neon line along
/// each flank and the light bar, drawn unlit and brighter than white. The wheels' rings are apart
/// ([`wheel_light_geometry`]).
pub fn lights_geometry(livery: &Livery, detail: Detail) -> Geometry {
    match livery.model {
        CarModel::Mule => return mule::lights(livery, detail),
        CarModel::Phantom => return phantom::lights(livery, detail),
        CarModel::Nova => return nova::lights(livery, detail),
        _ => {}
    }
    let design = livery.model.design();
    let coach = Coach::new(design, false);
    let mut geometry = Geometry::default();
    let frame = Frame::new(Vec3::ZERO, Vec3::X, Vec3::Z);
    let accent = Color::LinearRgba(livery.accent);
    let g = &mut geometry;
    for nozzle in design.nozzles {
        nozzle_light(g, nozzle);
    }
    let off = 0.014 + 0.02 / (1 + detail.car_refine) as f32;
    let (tail, nose) = (coach.tail(), coach.nose());
    let [_, flank, _] = clear_of_wheels(design, &coach);
    let end = smooth_section(design.body, tail);
    let tail_y = end.bottom + 0.84 * (end.top - end.bottom);
    for side in [-1.0f32, 1.0] {
        coach.patch(g, flank, [(3.54, 3.64); 2], side, off, accent);
        // A headlight raked along the nose, a daylight line under it, and the tail's lamp.
        let headlight = Color::LinearRgba(HEADLIGHT);
        coach.patch(
            g,
            (nose - 0.72, nose - 0.34),
            [(1.85, 2.15), (1.75, 1.9)],
            side,
            off,
            headlight,
        );
        coach.patch(
            g,
            (nose - 0.6, nose - 0.2),
            [(2.9, 3.0); 2],
            side,
            off,
            accent,
        );
        g.bar(
            &frame,
            Vec3::new(tail - 0.012, tail_y, side * end.half_width * 0.12),
            Vec3::new(tail - 0.012, tail_y, side * end.half_width * 0.86),
            0.045,
            Color::LinearRgba(TAIL_LIGHT),
        );
    }
    if let Some((from, to, height)) = design.light_bar {
        let height = lift(height);
        g.block(
            &frame,
            Vec3::new(from, height - 0.03, -0.62),
            Vec3::new(to, height + 0.03, 0.62),
            accent,
        );
    }
    geometry
}

/// A car's outline on the road, as an oval: half its length and half its width, about the same for
/// every car.
/// The light and the shadow under the car are drawn in multiples of it.
const FOOTPRINT: Vec2 = Vec2::new(2.25, 1.35);

/// Around the oval the light and the shadow are drawn as, in this many steps: enough that its
/// rim never shows a corner.
const OVAL_STEPS: usize = 24;

/// Concentric ovals on the road under the car, from its middle outward: each ring is a size, in
/// multiples of [`FOOTPRINT`], and the color everything at that size takes, blended between rings.
/// A first ring of size 0 is the middle itself. The road may curve away under a flat shape on a
/// banked turn, so whatever is drawn this way fades to nothing at its rim, where it would sink.
fn oval_rings(height: f32, rings: &[(f32, Color)]) -> Geometry {
    let mut geometry = Geometry::default();
    let point = |size: f32, step: usize| {
        let angle = step as f32 / OVAL_STEPS as f32 * std::f32::consts::TAU;
        let at = FOOTPRINT * size * Vec2::new(angle.cos(), angle.sin());
        Vec3::new(at.x, height, at.y)
    };
    for pair in rings.windows(2) {
        let ((inner, inner_color), (outer, outer_color)) = (pair[0], pair[1]);
        for step in 0..OVAL_STEPS {
            geometry.quad_shaded(
                [
                    point(inner, step),
                    point(inner, step + 1),
                    point(outer, step + 1),
                    point(outer, step),
                ],
                Vec3::Y,
                [inner_color, inner_color, outer_color, outer_color],
            );
        }
    }
    geometry
}

/// The light the car throws on the road under it, added to whatever it falls on. It spills out
/// from under the hull's edge: none in the middle, which the hull hides and the shadow darkens,
/// most of it just outside the hull's outline, and none a meter and a half beyond.
///
/// It used to be a rectangle as wide as the car and a half, evenly lit to its middle: from the
/// chase camera a slab of muddy orange, wider than the car, whose straight edge cut across a
/// banked road.
pub fn under_glow_geometry(livery: &Livery) -> Geometry {
    let glow = |share: f32| {
        Color::LinearRgba(LinearRgba::new(
            livery.accent.red * share,
            livery.accent.green * share,
            livery.accent.blue * share,
            1.0,
        ))
    };
    oval_rings(
        0.11,
        &[
            (0.7, glow(0.0)),
            (1.0, glow(GLOW)),
            (1.25, glow(GLOW * 0.4)),
            (1.6, glow(0.0)),
        ],
    )
}

/// How much of a livery's neon the light under the car is at its brightest, just outside the hull.
const GLOW: f32 = 0.06;

/// The shadow under the car: a dark oval, darkest under the middle of the hull and fading out by
/// the hull's edge, laid over the road with its own transparency (see `race.rs`). The moon casts
/// a shadow of the car too, but it is nearly overhead and dim against the night's ambient, so the
/// car hovered over nothing; this is what sits it over the road, the way a hovercraft's air
/// cushion would darken what it presses on.
pub fn shadow_geometry() -> Geometry {
    let shade = |alpha: f32| Color::LinearRgba(LinearRgba::new(0.0, 0.0, 0.0, alpha));
    oval_rings(
        0.09,
        &[
            (0.0, shade(SHADOW)),
            (0.55, shade(SHADOW)),
            (0.9, shade(SHADOW * 0.55)),
            (1.15, shade(0.0)),
        ],
    )
}

/// How dark the shadow is at its darkest, from 0 to 1.
const SHADOW: f32 = 0.7;

/// One thruster's flame, one meter long and pointing back from the origin, its mouth a circle
/// of radius one: the entity it hangs from stands at the nozzle, scales it across to the nozzle's
/// size and along `x` to the length the speed calls for (see [`flame_scale`]). A sheath of blue
/// round a white core, fading to nothing at the tip, added to what is behind it.
pub fn flame_geometry() -> Geometry {
    let mut geometry = Geometry::default();
    let sheath: [(f32, f32); 6] = [
        (0.0, 0.92),
        (0.12, 1.0),
        (0.35, 0.82),
        (0.6, 0.55),
        (0.82, 0.28),
        (1.0, 0.0),
    ];
    let core: [(f32, f32); 4] = [(0.0, 0.6), (0.2, 0.5), (0.42, 0.24), (0.62, 0.0)];
    for (profile, color) in [(&sheath[..], FLAME), (&core[..], FLAME_CORE)] {
        let last = profile[profile.len() - 1].0;
        turned(
            &mut geometry,
            16,
            profile,
            false,
            |along, out, angle| Vec3::new(-along, out * angle.cos(), out * angle.sin()),
            |step| {
                let left = 1.0 - profile[step].0 / last;
                Color::LinearRgba((color * left.powf(1.3)).with_alpha(1.0))
            },
        );
    }
    geometry
}

/// Where a nozzle's flame hangs from: just behind its mouth.
pub fn flame_origin(nozzle: &Nozzle) -> Vec3 {
    nozzle.at - Vec3::X * 0.02
}

/// How a nozzle's flame is scaled across: a little inside its mouth.
pub fn flame_scale(nozzle: &Nozzle, length: f32) -> Vec3 {
    Vec3::new(length, nozzle.half.y * 0.9, nozzle.half.x * 0.9)
}

/// How long a car's flames are, in meters: a short blue tongue at rest, longer with the speed, and
/// roaring out on a boost. `flicker` is from -1 to 1, a different one every frame.
pub fn flame_length(speed_share: f32, boosting: bool, flicker: f32) -> f32 {
    let steady = 0.3 + 0.6 * speed_share.clamp(0.0, 1.3);
    let roar = if boosting { 0.85 } else { 0.0 };
    (steady + roar) * (1.0 + 0.08 * flicker.clamp(-1.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(geometry: &Geometry) -> (Vec3, Vec3) {
        geometry.positions().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(min, max), point| (min.min(point), max.max(point)),
        )
    }

    fn livery(model: CarModel) -> Livery {
        Livery {
            model,
            body: PAINTS[0].1,
            accent: NEONS[1].1,
        }
    }

    /// The four wheels where they stand on the car, their lights with them.
    pub(super) fn all_wheels(livery: &Livery, detail: Detail) -> Geometry {
        let mut all = Geometry::default();
        for place in &wheel_places(livery.model) {
            for mut part in [
                wheel_geometry(livery, place, detail),
                wheel_light_geometry(livery, place, detail),
            ] {
                part.moved(place.hub);
                all.append(part);
            }
        }
        all
    }

    /// Every wheel is written about its hub, or it would swing round it as it turns.
    #[test]
    fn a_wheel_turns_about_its_middle() {
        for model in CarModel::ALL {
            let places = wheel_places(model);
            assert_eq!(places.iter().filter(|place| place.front).count(), 2);
            for place in &places {
                let wheel = wheel_geometry(&livery(model), place, Detail::STANDARD);
                let (min, max) = bounds(&wheel);
                let middle = (min + max) / 2.0;
                assert!(middle.length() < 0.03, "{model:?} {middle}");
                assert!(max.y < place.radius * 1.03, "{model:?} {max}");
            }
        }
    }

    /// Every car is about as big as what the simulation collides, it hovers clear of the road, and
    /// its nose points forward.
    #[test]
    fn every_car_is_the_size_of_its_collisions_and_hovers() {
        for model in CarModel::ALL {
            let hull = hull_geometry(&livery(model), Detail::STANDARD);
            let (hull_min, hull_max) = bounds(&hull);
            let (wheels_min, wheels_max) = bounds(&all_wheels(&livery(model), Detail::STANDARD));
            let (min, max) = (hull_min.min(wheels_min), hull_max.max(wheels_max));
            assert!(max.x > 2.1 && max.x < 2.75, "{model:?} {max}");
            assert!(min.x > -2.36, "{model:?} {min}");
            assert!(max.z < 1.65 && min.z > -1.65, "{model:?} {min} {max}");
            assert!(
                min.y > 0.2,
                "{model:?}: the underside clears the road: {min}"
            );
            // Stretched since v0.1.23: taller, not flat.
            assert!(max.y > 1.3 && max.y < 1.65, "{model:?} {max}");
            // The front of the nose is within the car's middle: a needle on some, blunt on
            // the Titan, a wide bow on the Phantom.
            let tip = hull.positions().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
            assert!(tip.z.abs() < 0.65, "{model:?} {tip}");
        }
    }

    /// Every car's thrusters are at the back, and the flames hang behind them.
    #[test]
    fn the_thrusters_are_at_the_tail() {
        for model in CarModel::ALL {
            let (min, _) = bounds(&hull_geometry(&livery(model), Detail::STANDARD));
            for nozzle in nozzles(model) {
                assert!(nozzle.at.x - min.x < 0.8, "{model:?} {nozzle:?} {min}");
                assert!(flame_origin(nozzle).x < nozzle.at.x);
            }
        }
    }

    /// The skin of every car is turned outward, so none of it is missing from any side.
    #[test]
    fn every_skin_faces_outward() {
        for model in CarModel::ALL {
            let mut skin = Geometry::default();
            Coach::new(model.design(), model == CarModel::Nova).cabin(
                &mut skin,
                PAINTS[0].1,
                false,
                Detail::STANDARD,
            );
            for (at, normal) in skin.positions().zip(skin.normals()) {
                let out = Vec3::new(0.0, normal.y.max(0.0), at.z * normal.z);
                assert!(out.y + out.z > 0.0, "{model:?} {at} {normal}");
            }
        }
    }

    #[test]
    fn every_car_stays_light_to_draw() {
        for model in CarModel::ALL {
            let livery = livery(model);
            let triangles = hull_geometry(&livery, Detail::STANDARD).triangles()
                + lights_geometry(&livery, Detail::STANDARD).triangles()
                + all_wheels(&livery, Detail::STANDARD).triangles()
                + under_glow_geometry(&livery).triangles()
                + shadow_geometry().triangles()
                + flame_geometry().triangles() * nozzles(model).len();
            // Since v1.0.0-rc.76 smooth all over: about a hundred thousand for a full grid of eight,
            // less than the same version took off the hall.
            assert!(triangles < 15000, "{model:?} {triangles}");
        }
    }

    /// The levels cut the same car into fewer or more polygons: the coarsest is cheaper than the
    /// standard one, the finest dearer, and still affordable for a grid of eight.
    #[test]
    fn the_levels_cut_the_cars_finer_or_coarser() {
        for model in CarModel::ALL {
            let livery = livery(model);
            let count = |detail: Detail| {
                hull_geometry(&livery, detail).triangles()
                    + lights_geometry(&livery, detail).triangles()
                    + all_wheels(&livery, detail).triangles()
            };
            let (coarse, standard, fine) = (
                count(Detail::VERY_LOW),
                count(Detail::STANDARD),
                count(Detail::ULTRA),
            );
            assert!(
                coarse < standard && standard < fine,
                "{model:?} {coarse} {standard} {fine}"
            );
            assert!(fine < 32000, "{model:?} {fine}");
            // The same size whatever the level: a coarse car is no smaller a target to see.
            let (low_min, low_max) = bounds(&hull_geometry(&livery, Detail::VERY_LOW));
            let (high_min, high_max) = bounds(&hull_geometry(&livery, Detail::ULTRA));
            assert!(
                (low_min - high_min).length() < 0.1,
                "{model:?} {low_min} {high_min}"
            );
            assert!(
                (low_max - high_max).length() < 0.1,
                "{model:?} {low_max} {high_max}"
            );
        }
    }

    /// The neon and the thrusters are brighter than white, so they bloom; the hull is not, whatever
    /// its paint.
    #[test]
    fn the_lights_glow_and_the_hull_does_not() {
        let brightest = |geometry: Geometry| {
            geometry
                .colors()
                .map(|[r, g, b, _]| r.max(g).max(b))
                .fold(0.0f32, f32::max)
        };
        for model in CarModel::ALL {
            for paint in 0..PAINTS.len() {
                let livery = Livery::of(CarLook {
                    model: model as u8,
                    paint: paint as u8,
                    neon: 0,
                    mark_style: 1,
                    mark_glow: 2,
                    horn: 0,
                    turbo: 0,
                    mark_color: 3,
                    turbo_color: 5,
                });
                assert!(brightest(hull_geometry(&livery, Detail::STANDARD)) <= 1.0);
            }
            for neon in 0..NEONS.len() {
                let livery = Livery::of(CarLook {
                    model: model as u8,
                    paint: 0,
                    neon: neon as u8,
                    mark_style: 1,
                    mark_glow: 2,
                    horn: 0,
                    turbo: 0,
                    mark_color: 3,
                    turbo_color: 5,
                });
                assert!(
                    brightest(lights_geometry(&livery, Detail::STANDARD)) > 2.0,
                    "{model:?} {neon}"
                );
                assert!(
                    brightest(wheel_light_geometry(
                        &livery,
                        &wheel_places(model)[0],
                        Detail::STANDARD
                    )) > 2.0,
                    "{model:?} {neon}"
                );
            }
        }
    }

    /// The lists match what the wire allows, and every look on it draws.
    #[test]
    fn every_look_on_the_wire_draws() {
        use racing_protocol::{CAR_MODELS, CAR_NEONS, CAR_PAINTS};
        assert_eq!(CarModel::ALL.len(), usize::from(CAR_MODELS));
        assert_eq!(PAINTS.len(), usize::from(CAR_PAINTS));
        assert_eq!(NEONS.len(), usize::from(CAR_NEONS));
        for (index, model) in CarModel::ALL.into_iter().enumerate() {
            assert_eq!(CarModel::of(index as u8), model);
        }
        let wild = Livery::of(CarLook {
            model: 200,
            paint: 200,
            neon: 200,
            mark_style: 1,
            mark_glow: 2,
            horn: 0,
            turbo: 0,
            mark_color: 3,
            turbo_color: 5,
        });
        assert!(CarModel::ALL.contains(&wild.model));
    }

    /// The light and the shadow under the car are ovals around it, fading to nothing at their rim,
    /// where a banked road could curve up through them; the light is brightest at the hull's edge,
    /// not in its middle, and is never a lit sheet that blooms.
    #[test]
    fn the_light_and_the_shadow_under_the_car_fade_out_at_their_rims() {
        let reach = |geometry: &Geometry| {
            geometry
                .positions()
                .map(|point| (point.x / FOOTPRINT.x).hypot(point.z / FOOTPRINT.y))
                .fold(0.0f32, f32::max)
        };
        let glow = under_glow_geometry(&livery(CarModel::Comet));
        let shadow = shadow_geometry();
        // Round: every point of the rim is as far out, in the oval's own measure.
        for geometry in [&glow, &shadow] {
            let rim = reach(geometry);
            let colors: Vec<_> = geometry.colors().collect();
            for (point, color) in geometry.positions().zip(colors) {
                let out = (point.x / FOOTPRINT.x).hypot(point.z / FOOTPRINT.y);
                if (out - rim).abs() < 1e-3 {
                    assert!(
                        color
                            .iter()
                            .all(|&channel| channel == 0.0 || channel == 1.0)
                    );
                    assert!(color[3] == 0.0 || color[..3] == [0.0; 3], "{color:?}");
                }
            }
        }
        assert!(reach(&glow) < 1.7 && reach(&shadow) < 1.2);
        // Brightest at the hull's edge, dim in the middle, and nowhere near blooming.
        let brightness_at = |size: f32| {
            glow.positions()
                .zip(glow.colors())
                .filter(|(point, _)| {
                    ((point.x / FOOTPRINT.x).hypot(point.z / FOOTPRINT.y) - size).abs() < 1e-3
                })
                .map(|(_, [r, g, b, _])| r.max(g).max(b))
                .fold(0.0f32, f32::max)
        };
        assert_eq!(brightness_at(0.7), 0.0);
        assert!(brightness_at(1.0) < 0.5);
    }

    #[test]
    fn the_flames_grow_with_the_speed_and_roar_on_a_boost() {
        let resting = flame_length(0.0, false, 0.0);
        let cruising = flame_length(1.0, false, 0.0);
        let boosting = flame_length(1.0, true, 0.0);
        assert!(resting > 0.2 && resting < cruising && cruising < boosting);
        assert!(boosting > 1.8 * cruising);
        assert!((flame_length(1.0, false, 1.0) / cruising - 1.08).abs() < 1e-4);
    }
}
