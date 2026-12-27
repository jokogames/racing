//! The sky, the light and the air of each world.
//!
//! Tone mapping is off: a surface's color is its own times the light on it, and what goes past 1
//! glows. The horizon is always the color of the air, so the ground melts into the sky. The skies
//! are of one family, deep blue overhead over a horizon between slate, rose and teal.

use bevy::prelude::*;
use racing_sim::track::Theme;

use crate::motes::Air;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub theme: Theme,
    pub sky: SkyLook,
    /// The color far things fade into, and how fast.
    pub air: Color,
    pub density: f32,
    /// The light that comes from everywhere.
    pub ambient: Color,
    pub ambient_light: f32,
    /// Where the sun, or the moon, stands; its color, how much it lights and how bright it glints.
    pub sun: Vec3,
    pub sunlight: Color,
    pub sun_lux: f32,
    pub glint: f32,
    /// What is brighter than this glows.
    pub bloom: f32,
    /// How far the camera sees, in meters.
    pub far: f32,
    /// How bright the light of the deep plays.
    pub caustics: f32,
    /// What floats or falls in it.
    pub motes: Option<Air>,
    /// The colors its zones wear, from one checkpoint to the next.
    pub neons: [Color; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyLook {
    pub high: Color,
    /// How soon the sky overhead comes, going up: under 1 soon, over 1 late.
    pub climb: f32,
    pub under: Color,
    /// How much of the air's color what lies under the horizon keeps in a mirror.
    pub under_seen: f32,
    /// Whether the sky goes on under the horizon.
    pub space: bool,
    pub stars: f32,
    /// Half the width of the sun, in degrees, and how strong its halo is.
    pub sun_size: f32,
    pub halo: f32,
    pub cloud: Color,
    pub cover: f32,
    pub aurora: Color,
    pub aurora_light: f32,
    pub planet: Vec3,
    /// Half its width in degrees.
    pub planet_size: f32,
}

const CYAN: Color = Color::srgb(0.1, 0.72, 1.0);
const AMBER: Color = Color::srgb(1.0, 0.58, 0.16);
const ICE: Color = Color::srgb(0.45, 0.92, 1.0);
const CORAL: Color = Color::srgb(1.0, 0.36, 0.3);
const VIOLET: Color = Color::srgb(0.58, 0.42, 1.0);
const MINT: Color = Color::srgb(0.2, 1.0, 0.76);

/// Dust in the light, what most of the airs start from.
const DUST: Air = Air {
    color: Color::srgb(1.0, 0.9, 0.74),
    seen: 0.4,
    drift: Vec3::new(0.7, 0.12, 0.4),
    sway: 0.8,
    size: 0.03,
    long: 0.0,
    within: 70.0,
    twinkle: 0.7,
};

/// What the worlds share until one says otherwise.
const PLAIN: Look = Look {
    theme: Theme::Harbor,
    sky: SkyLook {
        high: Color::srgb(0.13, 0.22, 0.42),
        climb: 0.55,
        under: Color::srgb(0.2, 0.26, 0.34),
        under_seen: 0.35,
        space: false,
        stars: 0.0,
        sun_size: 1.6,
        halo: 1.0,
        cloud: Color::srgb(0.5, 0.55, 0.66),
        cover: 0.5,
        aurora: Color::BLACK,
        aurora_light: 0.0,
        planet: Vec3::ZERO,
        planet_size: 0.0,
    },
    air: Color::srgb(0.6, 0.66, 0.74),
    density: 0.001,
    ambient: Color::srgb(0.75, 0.86, 1.0),
    ambient_light: 620.0,
    sun: Vec3::new(0.5, 0.35, -0.6),
    sunlight: Color::srgb(1.0, 0.82, 0.62),
    sun_lux: 5200.0,
    glint: 1.0,
    bloom: 1.1,
    far: 1900.0,
    caustics: 0.0,
    motes: None,
    neons: [CYAN, AMBER, ICE],
};

/// The look of `theme`; the city at night and the test hall have their own ways (`ambience.rs`).
pub fn look(theme: Theme) -> Option<Look> {
    let mut look = match theme {
        Theme::Night | Theme::Lab => return None,
        // The sun going down behind the cranes.
        Theme::Harbor => Look {
            sky: SkyLook {
                high: Color::srgb(0.13, 0.2, 0.42),
                under: Color::srgb(0.2, 0.22, 0.32),
                cloud: Color::srgb(0.5, 0.42, 0.52),
                cover: 0.55,
                stars: 0.12,
                ..PLAIN.sky
            },
            air: Color::srgb(0.8, 0.56, 0.5),
            sun: Vec3::new(0.7, 0.13, -0.5),
            sunlight: Color::srgb(1.0, 0.66, 0.4),
            sun_lux: 5600.0,
            motes: Some(Air {
                color: Color::srgb(1.0, 0.8, 0.62),
                seen: 0.35,
                ..DUST
            }),
            neons: [CYAN, AMBER, CORAL],
            ..PLAIN
        },
        // A morning's mist between the trunks.
        Theme::Forest => Look {
            sky: SkyLook {
                high: Color::srgb(0.2, 0.36, 0.5),
                under: Color::srgb(0.18, 0.28, 0.28),
                cover: 0.3,
                halo: 1.6,
                ..PLAIN.sky
            },
            air: Color::srgb(0.52, 0.66, 0.68),
            density: 0.0024,
            ambient: Color::srgb(0.72, 0.92, 0.95),
            ambient_light: 560.0,
            sun: Vec3::new(-0.6, 0.42, -0.5),
            sunlight: Color::srgb(1.0, 0.88, 0.62),
            sun_lux: 6400.0,
            motes: Some(Air {
                color: Color::linear_rgb(1.7, 1.5, 0.6),
                seen: 0.8,
                sway: 1.6,
                size: 0.04,
                twinkle: 1.0,
                ..DUST
            }),
            neons: [AMBER, MINT, CYAN],
            far: 1200.0,
            ..PLAIN
        },
        // Late in the day, the rock keeping its warmth.
        Theme::Canyon => Look {
            sky: SkyLook {
                high: Color::srgb(0.16, 0.3, 0.52),
                under: Color::srgb(0.4, 0.28, 0.26),
                cover: 0.35,
                cloud: Color::srgb(0.72, 0.6, 0.62),
                ..PLAIN.sky
            },
            air: Color::srgb(0.78, 0.64, 0.58),
            density: 0.0011,
            ambient: Color::srgb(0.84, 0.86, 1.0),
            ambient_light: 600.0,
            sun: Vec3::new(0.4, 0.5, 0.65),
            sunlight: Color::srgb(1.0, 0.84, 0.64),
            sun_lux: 7600.0,
            motes: Some(Air {
                color: Color::srgb(1.0, 0.82, 0.62),
                seen: 0.45,
                drift: Vec3::new(5.0, 0.3, 2.0),
                ..DUST
            }),
            neons: [AMBER, CYAN, CORAL],
            ..PLAIN
        },
        // The longest night, lit from above.
        Theme::Ice => Look {
            sky: SkyLook {
                high: Color::srgb(0.03, 0.06, 0.16),
                climb: 0.4,
                under: Color::srgb(0.1, 0.18, 0.26),
                stars: 1.0,
                sun_size: 1.0,
                halo: 0.5,
                cover: 0.0,
                aurora: Color::srgb(0.12, 0.95, 0.66),
                aurora_light: 1.0,
                ..PLAIN.sky
            },
            air: Color::srgb(0.2, 0.36, 0.48),
            density: 0.0009,
            ambient: Color::srgb(0.55, 0.86, 1.0),
            ambient_light: 620.0,
            sun: Vec3::new(-0.5, 0.5, 0.6),
            sunlight: Color::srgb(0.72, 0.88, 1.0),
            sun_lux: 3000.0,
            motes: Some(Air {
                color: Color::srgb(0.8, 0.95, 1.0),
                seen: 0.7,
                drift: Vec3::new(3.0, -1.2, 1.5),
                size: 0.035,
                ..DUST
            }),
            neons: [ICE, VIOLET, MINT],
            ..PLAIN
        },
        // High noon over a sea of clouds.
        Theme::Sky => Look {
            sky: SkyLook {
                high: Color::srgb(0.12, 0.3, 0.62),
                climb: 0.6,
                under: Color::srgb(0.7, 0.74, 0.84),
                under_seen: 0.8,
                cover: 0.28,
                cloud: Color::srgb(0.84, 0.86, 0.94),
                ..PLAIN.sky
            },
            air: Color::srgb(0.76, 0.76, 0.84),
            density: 0.00075,
            ambient: Color::srgb(0.84, 0.92, 1.0),
            ambient_light: 760.0,
            sun: Vec3::new(0.5, 0.4, 0.62),
            sunlight: Color::srgb(1.0, 0.88, 0.7),
            sun_lux: 7000.0,
            motes: Some(Air {
                color: Color::srgb(1.0, 0.98, 0.94),
                seen: 0.3,
                drift: Vec3::new(6.0, 0.4, 3.0),
                ..DUST
            }),
            neons: [CYAN, AMBER, ICE],
            ..PLAIN
        },
        // After the rain, every light twice.
        Theme::City => Look {
            sky: SkyLook {
                high: Color::srgb(0.035, 0.05, 0.14),
                climb: 0.45,
                under: Color::srgb(0.06, 0.08, 0.14),
                stars: 0.35,
                sun_size: 1.4,
                halo: 0.4,
                cover: 0.45,
                cloud: Color::srgb(0.14, 0.16, 0.28),
                ..PLAIN.sky
            },
            air: Color::srgb(0.22, 0.24, 0.38),
            density: 0.0013,
            ambient: Color::srgb(0.6, 0.74, 1.0),
            ambient_light: 480.0,
            sun: Vec3::new(-0.3, 0.6, -0.6),
            sunlight: Color::srgb(0.72, 0.82, 1.0),
            sun_lux: 2400.0,
            motes: Some(Air {
                color: Color::srgb(0.62, 0.74, 1.0),
                seen: 0.28,
                drift: Vec3::new(1.0, -17.0, 0.6),
                sway: 0.0,
                size: 0.012,
                long: 0.45,
                twinkle: 0.0,
                ..DUST
            }),
            neons: [CYAN, VIOLET, AMBER],
            ..PLAIN
        },
        // Lit from below.
        Theme::Forge => Look {
            sky: SkyLook {
                high: Color::srgb(0.06, 0.07, 0.13),
                climb: 0.5,
                under: Color::srgb(0.4, 0.14, 0.06),
                under_seen: 1.3,
                stars: 0.2,
                sun_size: 0.1,
                halo: 0.0,
                cover: 0.7,
                cloud: Color::srgb(0.2, 0.13, 0.15),
                ..PLAIN.sky
            },
            air: Color::srgb(0.36, 0.22, 0.22),
            density: 0.0014,
            ambient: Color::srgb(1.0, 0.72, 0.6),
            ambient_light: 520.0,
            sun: Vec3::new(0.3, 0.8, 0.5),
            sunlight: Color::srgb(0.66, 0.78, 1.0),
            sun_lux: 2800.0,
            motes: Some(Air {
                color: Color::linear_rgb(3.2, 0.95, 0.2),
                seen: 0.9,
                drift: Vec3::new(1.4, 3.6, 0.8),
                sway: 1.4,
                size: 0.045,
                ..DUST
            }),
            neons: [AMBER, CORAL, CYAN],
            ..PLAIN
        },
        // A clear morning in the mountains.
        Theme::Dam => Look {
            sky: SkyLook {
                high: Color::srgb(0.12, 0.28, 0.52),
                under: Color::srgb(0.3, 0.38, 0.44),
                cover: 0.45,
                cloud: Color::srgb(0.72, 0.76, 0.84),
                ..PLAIN.sky
            },
            air: Color::srgb(0.62, 0.72, 0.8),
            density: 0.0009,
            ambient_light: 640.0,
            sun: Vec3::new(-0.62, 0.42, 0.5),
            sunlight: Color::srgb(1.0, 0.9, 0.74),
            sun_lux: 7200.0,
            motes: Some(Air {
                color: Color::srgb(0.88, 0.95, 1.0),
                seen: 0.35,
                drift: Vec3::new(1.4, -0.5, 1.0),
                ..DUST
            }),
            neons: [CYAN, AMBER, MINT],
            ..PLAIN
        },
        // What is left of the day under eighty meters of water.
        Theme::Abyss => Look {
            sky: SkyLook {
                high: Color::srgb(0.14, 0.52, 0.66),
                climb: 1.3,
                under: Color::srgb(0.02, 0.1, 0.17),
                sun_size: 0.1,
                halo: 1.0,
                cover: 0.0,
                ..PLAIN.sky
            },
            air: Color::srgb(0.07, 0.28, 0.4),
            density: 0.0025,
            ambient: Color::srgb(0.5, 0.9, 1.0),
            ambient_light: 560.0,
            sun: Vec3::new(0.12, 1.0, 0.16),
            sunlight: Color::srgb(0.55, 0.95, 1.0),
            sun_lux: 3600.0,
            caustics: 0.34,
            motes: Some(Air {
                color: Color::srgb(0.7, 0.96, 1.0),
                seen: 0.5,
                drift: Vec3::new(0.2, 1.3, 0.1),
                sway: 0.6,
                size: 0.055,
                within: 60.0,
                twinkle: 0.4,
                ..DUST
            }),
            neons: [ICE, AMBER, MINT],
            far: 1200.0,
            ..PLAIN
        },
        // Sunrise around the planet's edge.
        Theme::Orbit => Look {
            sky: SkyLook {
                high: Color::srgb(0.012, 0.016, 0.04),
                climb: 1.0,
                under: Color::BLACK,
                under_seen: 1.0,
                space: true,
                stars: 1.0,
                sun_size: 1.3,
                halo: 0.8,
                cover: 0.0,
                planet: Vec3::new(-0.55, -0.42, -0.72),
                planet_size: 46.0,
                ..PLAIN.sky
            },
            air: Color::srgb(0.02, 0.028, 0.06),
            density: 0.0002,
            ambient: Color::srgb(0.62, 0.8, 1.0),
            ambient_light: 420.0,
            sun: Vec3::new(0.1, 0.34, -0.9),
            sunlight: Color::srgb(1.0, 0.94, 0.84),
            sun_lux: 7600.0,
            glint: 0.8,
            neons: [CYAN, AMBER, ICE],
            far: 3400.0,
            ..PLAIN
        },
        // The worst of it.
        Theme::Storm => Look {
            sky: SkyLook {
                high: Color::srgb(0.09, 0.13, 0.2),
                climb: 0.7,
                under: Color::srgb(0.12, 0.17, 0.22),
                under_seen: 0.45,
                sun_size: 0.1,
                halo: 0.5,
                cover: 0.95,
                cloud: Color::srgb(0.2, 0.24, 0.3),
                ..PLAIN.sky
            },
            air: Color::srgb(0.34, 0.41, 0.48),
            density: 0.0014,
            ambient: Color::srgb(0.7, 0.86, 1.0),
            ambient_light: 560.0,
            sun: Vec3::new(0.5, 0.3, 0.7),
            sunlight: Color::srgb(0.86, 0.9, 1.0),
            sun_lux: 3000.0,
            glint: 0.4,
            motes: Some(Air {
                color: Color::srgb(0.78, 0.86, 0.96),
                seen: 0.42,
                drift: Vec3::new(13.0, -30.0, 7.0),
                sway: 0.0,
                size: 0.014,
                long: 0.9,
                within: 55.0,
                twinkle: 0.0,
            }),
            neons: [AMBER, CYAN, CORAL],
            ..PLAIN
        },
        // First light on the snow.
        Theme::Summit => Look {
            sky: SkyLook {
                high: Color::srgb(0.1, 0.2, 0.46),
                under: Color::srgb(0.42, 0.46, 0.6),
                under_seen: 0.7,
                cover: 0.4,
                cloud: Color::srgb(0.7, 0.64, 0.76),
                stars: 0.1,
                ..PLAIN.sky
            },
            air: Color::srgb(0.74, 0.66, 0.74),
            density: 0.0009,
            ambient: Color::srgb(0.72, 0.82, 1.0),
            ambient_light: 620.0,
            sun: Vec3::new(0.62, 0.24, 0.56),
            sunlight: Color::srgb(1.0, 0.76, 0.56),
            sun_lux: 5600.0,
            motes: Some(Air {
                color: Color::srgb(1.0, 0.98, 1.0),
                seen: 0.85,
                drift: Vec3::new(4.0, -2.4, 2.0),
                sway: 1.0,
                size: 0.045,
                twinkle: 0.0,
                ..DUST
            }),
            neons: [CORAL, CYAN, AMBER],
            ..PLAIN
        },
    };
    look.theme = theme;
    Some(look)
}

/// How bright the lightning over the storm is `seconds` into the game, from 0 to 1. `dome.wgsl`
/// says the same of the sky.
pub fn lightning(seconds: f32) -> f32 {
    let turn = (seconds / LIGHTNING_EVERY).floor();
    let roll = (turn * 0.6180339).fract();
    let since = seconds - turn * LIGHTNING_EVERY - roll * 0.6 * LIGHTNING_EVERY;
    if since < 0.0 {
        return 0.0;
    }
    (-since * 6.0).exp() * (0.65 + 0.35 * (since * 60.0).cos())
}

/// How often it strikes, in seconds.
const LIGHTNING_EVERY: f32 = 5.0;
