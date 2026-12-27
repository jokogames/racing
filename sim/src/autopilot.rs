//! A driver that follows the road at full speed. It proves a circuit can be driven in tests, lets
//! the client drive on its own for unattended checks, and takes over a car once its player has
//! finished the race, while the others come in. It is not an opponent AI.
//!
//! It drives in one of two [`Style`]s: gripping all the way, or drifting through the turns, which
//! also measures what drifting gains on a track. And it drives with a [`Personality`]: a line of its
//! own across the road, weaving from one side toward the other, how far ahead it looks, how eager
//! it is to drift and to fire its turbo. Without one, the neutral driver the tests measure
//! circuits with follows the centerline; every car on a track gets one of its own, so a field of
//! them spreads out instead of following each other down the middle.

pub mod hopper;

use std::f32::consts::TAU;

use std::collections::VecDeque;

use glam::Vec2;

use super::car::{Car, CarInput, CarTuning};
use super::race::Progress;
use super::track::Track;
use super::{TICK_RATE, TICK_SECONDS};

/// The target point is this far ahead along the centerline, plus the distance covered in
/// [`LOOK_AHEAD_TIME`]. Looking further ahead at speed smooths the line.
const LOOK_AHEAD_DISTANCE: f32 = 6.0;
const LOOK_AHEAD_TIME: f32 = 0.5;

/// How far ahead the pursuit reads the car's own rotation, in seconds. Without it, a car whose
/// rotation gathers and dies slowly is steered past its line and back, from wall to wall once the
/// driver sees it a few ticks late: at 0.2, the drifting lap of the skyway six ticks late touches
/// a wall for 4 ticks where it did for 97.
const YAW_LEAD: f32 = 0.2;

/// Full lock for this many radians between the heading and the target.
const FULL_LOCK_ANGLE: f32 = 0.25;

/// A drifting autopilot looks at how much the centerline turns over the next
/// [`DRIFT_LOOK_AHEAD`] meters, and taps the drift button into a turn of more than
/// [`DRIFT_START_TURN`] radians.
const DRIFT_LOOK_AHEAD: f32 = 16.0;
const DRIFT_START_TURN: f32 = 0.25;
/// And how far at speed, in seconds (since v1.0.0-rc.83): at 155 m/s, 16 m of any bend a car that
/// fast can take hardly turn, and the autopilot never drifted.
const DRIFT_LOOK_AHEAD_SECONDS: f32 = 0.42;

/// A press of the drift button needs the stick turned at least this far toward the turn, or it
/// starts nothing.
const DRIFT_PRESS_STEER: f32 = 0.5;

/// A drift aims closer than [`LOOK_AHEAD_TIME`]: at drifting speeds, a target that far away cuts
/// through the inside of a hairpin.
const DRIFT_LOOK_AHEAD_TIME: f32 = 0.3;

/// How long the drifting autopilot keeps the drift button down into a turn that asks for it, in
/// seconds: the button brakes, so it slows into the turn and lets go.
const DRIFT_BRAKE_TIME: f32 = 0.2;

/// The drifting autopilot fires its turbo where the centerline turns by less than
/// [`TURBO_STRAIGHT`] radians all along the next stretch, looked at every
/// [`TURBO_LOOK_AHEAD_STEP`] meters.
const TURBO_LOOK_AHEAD_STEP: f32 = 15.0;
const TURBO_LOOK_AHEAD_STEPS: usize = 4;
/// Or as far as the car goes in this many seconds, if that is further (since v1.0.0-rc.83).
const TURBO_LOOK_AHEAD_SECONDS: f32 = 0.27;
const TURBO_STRAIGHT: f32 = 0.3;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    /// Never touches the drift button. It still drifts when it turns hard enough to break away,
    /// but it never tightens a drift, and a drift ends as soon as it straightens.
    #[default]
    Grip,
    /// Taps the drift button into the turns, and holds it a moment to brake into the tight ones. Straightening out of the turn ends the drift,
    /// which pays its boost. It fires the turbo its drifts fill where the road runs straight.
    Drift,
}

/// How one autopilot drives, as against another: what makes a field of them spread out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Personality {
    /// Where its line runs across the road, as a share of the room either side of the centerline
    /// it keeps clear of the walls: 0 down the middle, positive to the left.
    pub line: f32,
    /// How far its line weaves either side of that, as a share of the same room, and how long one
    /// weave is along the road, in meters, starting `phase` radians into it.
    pub weave: f32,
    pub weave_length: f32,
    pub phase: f32,
    /// How far ahead it looks, as a share of the neutral driver's.
    pub look_ahead: f32,
    /// How sharp a turn ahead must be for it to drift, as a share of the neutral driver's: below 1,
    /// it drifts into gentler turns.
    pub drift_threshold: f32,
    /// How straight the road ahead must be for it to fire its turbo, as a share of the neutral
    /// driver's: above 1, it fires on bends a careful driver would wait out.
    pub turbo_nerve: f32,
}

impl Default for Personality {
    /// The neutral driver: down the centerline, as the tests measure circuits.
    fn default() -> Self {
        Self {
            line: 0.0,
            weave: 0.0,
            weave_length: 400.0,
            phase: 0.0,
            look_ahead: 1.0,
            drift_threshold: 1.0,
            turbo_nerve: 1.0,
        }
    }
}

/// How much of the road's half width either side of the centerline a line may use, beyond the
/// car's own size: what keeps a weaving line off the walls.
const LINE_MARGIN: f32 = 4.5;

impl Personality {
    /// A personality of its own for `seed`, the same every time for the same seed: a car keeps
    /// its manner from lap to lap and from the server to a client's screen.
    pub fn of(seed: u32) -> Self {
        // Each number drawn from the seed by a different mixing, so they do not move together.
        let draw = |salt: u32| {
            let mut x = seed.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
            x ^= x >> 16;
            x = x.wrapping_mul(0x7FEB_352D);
            x ^= x >> 15;
            x = x.wrapping_mul(0x846C_A68B);
            x ^= x >> 16;
            x as f32 / u32::MAX as f32
        };
        let between = |salt: u32, low: f32, high: f32| low + (high - low) * draw(salt);
        Self {
            line: between(1, -0.4, 0.4),
            weave: between(2, 0.08, 0.28),
            weave_length: between(3, 220.0, 520.0),
            phase: between(4, 0.0, TAU),
            look_ahead: between(5, 0.85, 1.2),
            drift_threshold: between(6, 0.75, 1.35),
            turbo_nerve: between(7, 0.8, 1.6),
        }
    }

    /// How far left of the centerline this driver's line runs `distance` meters along the lap,
    /// in meters, on a road `half_width` meters from the centerline to either wall there.
    pub fn offset(&self, distance: f32, half_width: f32) -> f32 {
        let room = (half_width - LINE_MARGIN).max(0.0);
        let wave = (TAU * distance / self.weave_length + self.phase).sin();
        ((self.line + self.weave * wave) * room).clamp(-room, room)
    }
}

pub fn drive(car: &Car, track: &Track) -> CarInput {
    drive_as(&Personality::default(), car, track)
}

/// [`drive`], with a personality.
pub fn drive_as(personality: &Personality, car: &Car, track: &Track) -> CarInput {
    let jump = jumps(car, track);
    CarInput::new(true, pursue(personality, car, track, LOOK_AHEAD_TIME))
        .with_jump(jump)
        .with_thrust(jump)
}

/// Seconds of travel before a gap's lip the autopilot presses the jump: early enough that a
/// client seeing its car a few ticks late still leaves the road before the lip.
const JUMP_LEAD: f32 = 0.2;

/// Whether the autopilot holds the jump and the thrust: pressed a little before a gap's lip, and
/// held across the gap, so the thruster, lit at the top of the hop, carries it over whatever the
/// gap's length.
fn jumps(car: &Car, track: &Track) -> bool {
    let here = track.project_near(car.position, car.road).distance;
    let speed = car.velocity.length().max(1.0);
    let lead = speed * JUMP_LEAD + 1.0;
    let length = track.length();
    track.gaps().iter().any(|gap| {
        let to_lip = (gap.at - here).rem_euclid(length);
        let past_lip = (here - gap.at).rem_euclid(length);
        if car.altitude == 0.0 {
            to_lip < lead
        } else {
            to_lip < lead || past_lip < gap.length + 2.0
        }
    })
}

/// The stick that points the car at a spot of its line ahead, `look_ahead_time` seconds of travel
/// away: full lock for [`FULL_LOCK_ANGLE`] between the heading and the spot, and more than full
/// lock, beyond 1, when that is not enough. A drift steers its travel with the same stick as a
/// gripping car steers its nose, on a radius of the same kind, so the one pursuit drives both.
fn pursue(personality: &Personality, car: &Car, track: &Track, look_ahead_time: f32) -> f32 {
    let here = track.project_near(car.position, car.road);
    let look_ahead =
        (LOOK_AHEAD_DISTANCE + car.velocity.length() * look_ahead_time) * personality.look_ahead;
    let ahead = here.distance + look_ahead;
    let point = track.point_at(ahead);
    let offset = personality.offset(ahead, track.half_width_at(ahead.rem_euclid(track.length())));
    // The direction is a unit tangent, so its perpendicular is the left of the road.
    let target = point.position + point.direction.perp() * offset;
    // Positive when the target is on the left; steering is right positive.
    let angle = car.forward().angle_to(target - car.position);
    // A heavy car keeps turning after the stick lets go: aim from where the rotation under way
    // will have taken the nose a moment from now, rather than from where it points.
    let angle = angle - car.yaw_rate * YAW_LEAD;
    -angle / FULL_LOCK_ANGLE
}

/// [`drive`] in a given style.
///
/// Drifting decides from the road ahead: a tap of the button with the stick into a turn that is
/// coming throws the car into a drift, the pursuit then steers the drift's curve, and the button
/// stays down a moment, braking, where the turn is tight. Coming out of the
/// turn, the stick straightens, the body comes back into line and the drift pays its boost.
pub fn drive_in_style(style: Style, car: &Car, track: &Track) -> CarInput {
    drive_in_style_as(style, &Personality::default(), car, track)
}

/// [`drive_in_style`], with a personality.
pub fn drive_in_style_as(
    style: Style,
    personality: &Personality,
    car: &Car,
    track: &Track,
) -> CarInput {
    if style == Style::Grip {
        return drive_as(personality, car, track);
    }
    let jump = jumps(car, track);
    drift_through_turns(personality, car, track)
        .with_turbo(fires_turbo(personality, car, track))
        .with_jump(jump)
        .with_thrust(jump)
}

/// Whether to press the turbo button now: with a charge to spend, out of a drift, and with the
/// road ahead straight enough to take the speed. A press, not a hold, like the drift's.
fn fires_turbo(personality: &Personality, car: &Car, track: &Track) -> bool {
    if car.turbo < 1.0 || car.turbo_button || car.is_boosting() || car.is_drifting() {
        return false;
    }
    let here = track.project_near(car.position, car.road).distance;
    let now = track.point_at(here).direction;
    let step_long = TURBO_LOOK_AHEAD_STEP.max(TURBO_LOOK_AHEAD_SECONDS * car.velocity.length());
    (1..=TURBO_LOOK_AHEAD_STEPS).all(|step| {
        let ahead = track.point_at(here + step as f32 * step_long);
        now.angle_to(ahead.direction).abs() < TURBO_STRAIGHT * personality.turbo_nerve
    })
}

fn drift_through_turns(personality: &Personality, car: &Car, track: &Track) -> CarInput {
    if gap_within(car, track, GAP_STRAIGHT) {
        // Lined up for a gap, the car lands where it pointed when it left the road: no drift is
        // started this close to one, and one under way is straightened out of: the stick never
        // points into it, so the body comes back into line and the drift ends, but it may still
        // point against it, which turns the drift's travel back toward the road. Centered, as
        // until v0.1.61, the travel ran straight on at whatever angle the drift had it, and a
        // car driving on late information took off 10 to 40 degrees across the gap.
        if car.is_drifting() {
            let steer = pursue(personality, car, track, DRIFT_LOOK_AHEAD_TIME);
            let into = steer * f32::from(car.drift);
            let steer = if into > 0.0 { 0.0 } else { steer };
            return CarInput::new(true, steer)
                .with_jump(jumps(car, track))
                .with_thrust(jumps(car, track));
        }
        return drive_as(personality, car, track);
    }
    if car.is_drifting() {
        let steer = pursue(personality, car, track, DRIFT_LOOK_AHEAD_TIME);
        // Into the drift is toward its side, which is the sign of `drift` for the stick.
        // Held through the kick of a drift thrown into, too: the stick catching the kick would
        // otherwise end the drift it began.
        // Once down, it stays down a little past where it went down (since v1.0.0-rc6): a stick
        // wavering at the threshold would let the button go and press it again, and every new
        // press in a drift is now a jolt the autopilot does not mean.
        // Since v1.0.0-rc.60 the button brakes hard: held from the press that threw the drift, for
        // DRIFT_BRAKE_TIME at most, and never pressed again in the same drift.
        let into = steer * f32::from(car.drift);
        let braking = car.drift_button && into > 0.7 && car.drift_held < DRIFT_BRAKE_TIME;
        let holding = braking || car.kick != 0.0;
        return CarInput::new(true, steer).with_drift(holding);
    }
    let input = drive_as(personality, car, track);
    // Positive when the road turns left. A left turn is a drift to the left, side -1.
    let turn = turn_ahead(car, track);
    let side = if turn > 0.0 { -1.0 } else { 1.0 };
    if turn.abs() > DRIFT_START_TURN * personality.drift_threshold && input.steer() * side >= 0.0 {
        // A press, not a hold: the button goes down only if it was up, so a press that came too
        // early to start anything is let go of and made again.
        let steer = side * input.steer().abs().max(DRIFT_PRESS_STEER);
        CarInput::new(true, steer).with_drift(!car.drift_button)
    } else {
        input
    }
}

/// How far before a gap's lip the autopilot stops drifting, in meters: a drift held into the air
/// keeps its travel there, and one taken in at an angle flies off the road. 90 until v0.1.61:
/// a drift begun just short of it was not over by the lip at top speed.
const GAP_STRAIGHT: f32 = 150.0;

/// Whether a gap's lip lies less than `meters` ahead of the car along the road.
fn gap_within(car: &Car, track: &Track, meters: f32) -> bool {
    let here = track.project_near(car.position, car.road).distance;
    track
        .gaps()
        .iter()
        .any(|gap| (gap.at - here).rem_euclid(track.length()) < meters)
}

/// How much the centerline turns over the next [`DRIFT_LOOK_AHEAD`] meters, in radians, positive
/// to the left.
fn turn_ahead(car: &Car, track: &Track) -> f32 {
    let reach = DRIFT_LOOK_AHEAD.max(DRIFT_LOOK_AHEAD_SECONDS * car.velocity.length());
    let here = track.project_near(car.position, car.road).distance;
    let now = track.point_at(here).direction;
    let ahead = track.point_at(here + reach).direction;
    now.angle_to(ahead)
}

/// Seconds after leaving the road the bunny hop pilot dodges: almost at once, so the barrel roll
/// has the whole flight to go round.
pub const HOP_DODGE: f32 = 0.05;
/// Seconds after leaving the road between which it holds the thrust: a short burst once the roll
/// is nearly round, lighting the thruster at once (no jump held with it) to stretch the flight
/// enough for the roll to finish before the road.
pub const HOP_THRUST: (f32, f32) = (0.28, 0.38);
/// How far the stick tilts the car to its right with the Air Roll, held through the whole flight,
/// and how far it is pushed forward, the nose down: the car lands on its front right wheel.
pub const HOP_TILT: f32 = 0.9;
pub const HOP_PITCH: f32 = 1.0;
/// The tilt and the nose, in degrees, at which it lets the stick go: the Air Roll turning the car
/// for as long as it is held (since v1.0.0-rc.69), it is held only until the car is there.
pub const HOP_TILTED: f32 = 45.0;
pub const HOP_NOSE: f32 = 18.0;
/// Landed on its wheel, the car rides it until wheel_time has only this left, in seconds, before
/// it jumps again: long enough to be seen standing on it, never so long it runs out.
pub const HOP_JUMP_WHEEL: f32 = 0.15;
/// The side the drift is thrown to: left, so the car's nose points left of its travel, its right
/// side leading, and the barrel roll and the tilt go right, the way it travels (since
/// v1.0.0-rc.68, the user's word "on doit atterrir [...] sur la roue avant droite" and the roll
/// having turned "dans le mauvais sens").
const HOP_SIDE: f32 = -1.0;

/// How far across the road, in meters, the hop pilot first moves the car, gripping with the stick
/// at [`HOP_ASIDE_STEER`], to the side the drift is thrown to: turning away and drifting back then
/// carry it about as far across the other way.
pub const HOP_ASIDE: f32 = 25.0;
pub const HOP_ASIDE_STEER: f32 = 0.3;
/// The most the travel turns from the road's direction, in degrees, moving across.
pub const HOP_ASIDE_ANGLE: f32 = 8.0;
/// How far the hop pilot then turns the car's travel away from the road's direction, in degrees,
/// gripping, with the stick at [`HOP_AWAY_STEER`]: what the drift thrown back the other way then
/// turns back through while the body swings out across it.
pub const HOP_AWAY: f32 = 35.0;
pub const HOP_AWAY_STEER: f32 = 0.6;
/// How far into the drift the stick is turned: part way, so the travel comes back round slowly
/// enough for the body, swinging out at `drift_swing_rate`, to get far across it first.
pub const HOP_ANGLE_STEER: f32 = 0.75;
/// The travel's angle off the road, in degrees, at which the drifting car jumps, for every meter
/// it is across the road: on the side it was turned away to, it jumps once the travel points that
/// much back toward the middle, which the line held through the hops then keeps; at most
/// [`HOP_AIM`].
/// 0.03 since v1.0.0-rc.74 (0.1): at the speed of rc.73 the line held drifted the car into a wall
/// after four hops.
pub const HOP_AIM_PER_METER: f32 = 0.03;
pub const HOP_AIM: f32 = 3.0;
/// The fastest a car starts a chain, in m/s: faster, turning away carries it too far across.
pub const HOP_LINE_UP_SPEED: f32 = 171.0;

/// Where a [`BunnyHop`] is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HopStage {
    /// Gripping, the car moved across the road to the side the drift will be thrown to.
    #[default]
    Aside,
    /// Gripping, the travel turned away from the road's direction to the other side.
    Away,
    /// A drift thrown to the other side, the button held: the travel turns back toward the road
    /// while the body swings out across it.
    Angle,
    /// The hops, the drift button held throughout.
    Hop,
}

/// A pilot chaining bunny hops down a straight, Rocket Racing's way (since v1.0.0-rc.66, the
/// user's word "on doit d'avoir drifter pour se mettre en biais, vérouiller en maintenant la
/// touche de drift, jump, tonneau, puis air roll pour atterir sur une roue, et ainsi de suite"):
/// the car moved across the road ([`HOP_ASIDE`]) and turned away from its direction
/// ([`HOP_AWAY`]), then thrown into a drift back the other way,
/// the drift button held from then on, so the body swings out across the travel and stays there;
/// once the travel points nearly down the road again ([`HOP_AIM`]), the jump, the dodge
/// [`HOP_DODGE`] after it (the barrel roll, which throws the car on along its travel), a short
/// burst of thrust ([`HOP_THRUST`]), the car tilted with the Air Roll to land on its front right
/// wheel, and the jump pressed again on the very tick it touches the road. Held
/// in the air and on the one wheel, the drift button keeps the car's line and its angle, the
/// stick only tilting it. `flat` makes the same moves without the tilt, landing on its four
/// wheels: what the hop costs then. Whoever drives it starts it ([`BunnyHop::start`]) on a
/// straight, pointing down it. It reads only the car and the road, its time in the air included,
/// so a client asking it every frame rather than every tick presses the same.
#[derive(Debug, Clone, Copy, Default)]
pub struct BunnyHop {
    pub flat: bool,
    pub stage: HopStage,
    /// The side the drift is thrown to: 1 right, -1 left; the travel is first turned the other way.
    side: f32,
    /// Whether to fire a charge of turbo with the first jump, until it is firing.
    turbo: bool,
}

impl BunnyHop {
    pub fn new(flat: bool) -> Self {
        Self {
            flat,
            stage: HopStage::Aside,
            side: HOP_SIDE,
            turbo: false,
        }
    }

    /// Starts a chain from the car as it is. With `turbo`, a charge of turbo is fired with the
    /// first jump.
    pub fn start(&mut self, turbo: bool) {
        self.turbo = turbo;
        self.side = HOP_SIDE;
        self.stage = HopStage::Aside;
    }

    /// What to press for the car as it is.
    pub fn input(&mut self, car: &Car, track: &Track) -> CarInput {
        let side = self.side;
        // The travel's angle off the road, measured toward the side it is turned away to: left,
        // positive, for a drift thrown to the right.
        let away = || side * travel_off_road(car, track).to_degrees();
        let across = side * track.project_near(car.position, car.road).lateral;
        if self.stage == HopStage::Aside && across <= -HOP_ASIDE {
            self.stage = HopStage::Away;
        }
        if self.stage == HopStage::Away && away() >= HOP_AWAY {
            self.stage = HopStage::Angle;
        }
        // Over to the side it was turned away to, it jumps later, heading back.
        let aim = (-across * HOP_AIM_PER_METER).clamp(-HOP_AIM, HOP_AIM);
        if self.stage == HopStage::Angle && car.is_drifting() && away() <= aim {
            self.stage = HopStage::Hop;
        }
        if car.turbo_boost > 0.0 || car.turbo < 1.0 {
            self.turbo = false;
        }
        let turbo = self.turbo && self.stage == HopStage::Hop;
        match self.stage {
            // Steering right is a positive stick: away to the left is against the drift's side.
            // Turned toward the drift's side only so far, then held there.
            HopStage::Aside if away() > -HOP_ASIDE_ANGLE => {
                CarInput::new(true, side * HOP_ASIDE_STEER)
            }
            HopStage::Aside => CarInput::new(true, 0.0),
            HopStage::Away => CarInput::new(true, -side * HOP_AWAY_STEER),
            HopStage::Angle => CarInput::new(true, side * HOP_ANGLE_STEER).with_drift(true),
            HopStage::Hop if car.is_airborne() => {
                let flown = car.airtime;
                // The dodge first, the stick at rest so it throws the car on along its travel and
                // rolls it the way it travels, to the right; then the Air Roll, the stick to the
                // right and forward until the car is over on its right side and its nose down,
                // which it then keeps. Landing flat, no Air Roll. The drift button held, the stick
                // does nothing else, in the air or on the one wheel, so one arriving late on the
                // road changes nothing.
                let rolling = !self.flat && car.dodged;
                let tilting = rolling && -side * car.tilt.to_degrees() < HOP_TILTED;
                let pitching = rolling && car.nose.to_degrees() < HOP_NOSE;
                let steer = if tilting { -side * HOP_TILT } else { 0.0 };
                // Pressed only just after take-off: held into a landing a client sees late, a dash
                // with the stick turned would throw the car across the road. The stick forward,
                // along the travel: at rest the dodge only rolls the car on the spot (since
                // v1.0.0-rc.71).
                let dashing = (HOP_DODGE..HOP_DODGE * 4.0).contains(&flown) && !car.dodged;
                let pitch = if pitching || dashing { HOP_PITCH } else { 0.0 };
                CarInput::new(true, steer)
                    .with_drift(true)
                    .with_air_roll(rolling, pitch)
                    .with_dash(dashing)
                    .with_thrust((HOP_THRUST.0..HOP_THRUST.1).contains(&flown))
            }
            HopStage::Hop => CarInput::new(true, 0.0)
                .with_drift(true)
                .with_jump(!car.jump_button && car.wheel <= HOP_JUMP_WHEEL)
                .with_turbo(turbo),
        }
    }

    /// Whether the road runs straight for `meters` ahead of the car, within a degree.
    pub fn straight_ahead(car: &Car, track: &Track, meters: f32) -> bool {
        let here = track.project_near(car.position, car.road).distance;
        let now = track.point_at(here).direction;
        (1..=(meters / 25.0).ceil() as usize).all(|step| {
            let ahead = track.point_at(here + step as f32 * 25.0).direction;
            now.angle_to(ahead).abs() < 1f32.to_radians()
        })
    }

    /// Whether the car is ready to start hopping: on a straight of `meters`, near the middle of the
    /// road, travelling and pointing along it within a few tenths of a degree, no faster than
    /// [`HOP_LINE_UP_SPEED`] and not boosting, so turning away and drifting back take the room they
    /// are measured to and the line it then holds in the air keeps it off the walls.
    pub fn lined_up(car: &Car, track: &Track, meters: f32) -> bool {
        let projection = track.project_near(car.position, car.road);
        let along = track.point_at(projection.distance).direction;
        let off = |direction: Vec2| along.angle_to(direction).abs();
        Self::straight_ahead(car, track, meters)
            && !car.is_drifting()
            && !car.is_airborne()
            && projection.lateral.abs() < track.half_width_at(projection.distance) * 0.25
            && car.velocity.length() > 1.0
            && car.velocity.length() < HOP_LINE_UP_SPEED
            && !car.is_boosting()
            && off(car.velocity) < 0.4f32.to_radians()
            && off(Vec2::from_angle(car.heading)) < 0.4f32.to_radians()
    }
}

/// How much straight road the bunny hop run wants ahead to start hopping, and how much it stops
/// with, in meters.
pub const HOP_START: f32 = 900.0;
pub const HOP_STOP: f32 = 270.0;
/// The hops stop this far from a wall, in meters, should the line they hold drift toward it.
const HOP_WALL_MARGIN: f32 = 10.0;
/// How far from the middle the slalom that fills the turbo swings, in meters, and how far the
/// stick is turned for it.
const SLALOM_WIDTH: f32 = 18.0;
const SLALOM_STEER: f32 = 0.6;
/// The slalom starts only this fast, in m/s, and with the car pointing down the road within this
/// many degrees: slower, the drift button only brakes; turned further, the autopilot brings it
/// back first.
const SLALOM_SPEED: f32 = 108.0;
/// How much more straight than [`HOP_START`] the slalom leaves itself, in meters: past it the car
/// lines up and hops without a turbo (900 since v1.0.0-rc.71, 500 before; 2200 since v1.0.0-rc.74,
/// the slalom otherwise eating half of the longer straights of rc.73).
const SLALOM_ROOM: f32 = 2200.0;
const SLALOM_ANGLE: f32 = 30.0;

/// How far the car points from the road's direction, in radians, positive to the left.
fn heading_off_road(car: &Car, track: &Track) -> f32 {
    road_direction(car, track).angle_to(Vec2::from_angle(car.heading))
}

/// How far the car travels from the road's direction, in radians, positive to the left.
fn travel_off_road(car: &Car, track: &Track) -> f32 {
    road_direction(car, track).angle_to(car.velocity)
}

fn road_direction(car: &Car, track: &Track) -> Vec2 {
    track
        .point_at(track.project_near(car.position, car.road).distance)
        .direction
}

/// Where a [`BunnyHopRun`] is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HopPhase {
    /// The autopilot, firing no turbo of its own; early down a straight with no charge of turbo,
    /// a slalom of drifts across the middle to fill one.
    #[default]
    Driving,
    /// Lined up on a straight with a charge of turbo: the hops of [`BunnyHop`], the turbo fired
    /// with the first jump, to the straight's end.
    Hopping,
    /// A plate ahead on the wall: over to it, a jump, the air dodge onto it, a moment pressed
    /// there, a jump off it and a dash away along the stick (since v1.0.0-rc.71).
    Plate,
}

/// Where the plate move of a [`BunnyHopRun`] is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PlateStage {
    /// On the road, steered over to [`PLATE_LINE`] from the plate's wall.
    #[default]
    Over,
    /// In the air, the dodge toward the plate pressed.
    Up,
    /// Pressed on the plate.
    On,
    /// Jumped off it, a dash away along the stick, until the road.
    Off,
}

/// How far ahead of a plate the run starts moving over to it, in meters along the road, how far
/// from its wall it lines the car up, in meters, and how far along the plate it jumps.
/// 400 since v1.0.0-rc.74 (220), the car 1.8 times faster coming to it.
pub const PLATE_AHEAD: f32 = 400.0;
/// How fast the car is going when the first chain starts off the grid, in m/s.
pub const HOP_FROM_GRID: f32 = 72.0;
pub const PLATE_LINE: f32 = 16.0;
pub const PLATE_JUMP: f32 = 15.0;
/// How long the car stays pressed on the plate before it jumps off, in seconds.
pub const PLATE_HANG: f32 = 0.7;
/// The stretch of a longer plate the run dodges onto: its last this many meters, so a wall
/// plated down a whole straight leaves the hops before it (since v1.0.0-rc.73).
pub const PLATE_TARGET: f32 = 500.0;

/// The part of plate the run dodges onto (see [PLATE_TARGET]).
fn aimed(plate: &super::track::Plate) -> super::track::Plate {
    let skipped = (plate.length - PLATE_TARGET).max(0.0);
    super::track::Plate {
        at: plate.at + skipped,
        length: plate.length - skipped,
        ..*plate
    }
}

/// A lap of the autopilot that bunny hops down every straight it can (`--bunny-hop`): it fills a
/// charge of turbo in a slalom of drifts, lines up on a straight, then hops with [`BunnyHop`],
/// angled by its drift and firing the turbo with the first jump, until the straight runs out.
#[derive(Debug, Clone, Copy, Default)]
pub struct BunnyHopRun {
    pub pilot: BunnyHop,
    pub phase: HopPhase,
    /// The side the slalom drifts to: 1 right, -1 left.
    side: f32,
    /// Landings while hopping, and how many of them on one wheel, for whoever watches it.
    pub landings: u32,
    pub on_wheel: u32,
    was_airborne: bool,
    /// Chains started; none needs a charge of turbo, fired with the first jump when there is one
    /// (since v1.0.0-rc.71, so the hops start from the grid).
    chains: u32,
    pub plate_stage: PlateStage,
    /// Meters along the lap where the plate being dodged onto begins, so it is done once.
    plate_at: Option<f32>,
}

impl BunnyHopRun {
    pub fn new(flat: bool) -> Self {
        Self {
            pilot: BunnyHop::new(flat),
            phase: HopPhase::Driving,
            side: 1.0,
            landings: 0,
            on_wheel: 0,
            was_airborne: false,
            chains: 0,
            plate_stage: PlateStage::Over,
            plate_at: None,
        }
    }

    /// What to press, given what the autopilot would.
    pub fn input(&mut self, car: &Car, track: &Track, autopilot: CarInput) -> CarInput {
        let straight = BunnyHop::straight_ahead(car, track, HOP_STOP);
        let projection = track.project_near(car.position, car.road);
        let near_a_wall =
            projection.lateral.abs() > track.half_width_at(projection.distance) - HOP_WALL_MARGIN;
        if self.phase != HopPhase::Plate
            && let Some(plate) = plate_ahead(track, projection.distance)
            && self.plate_at != Some(plate.at)
        {
            self.phase = HopPhase::Plate;
            self.plate_stage = PlateStage::Over;
            self.plate_at = Some(plate.at);
        }
        if self.phase == HopPhase::Plate {
            if let Some(input) = self.plate_input(car, track) {
                return input;
            }
            self.phase = HopPhase::Driving;
        }
        if !straight || near_a_wall {
            self.phase = HopPhase::Driving;
        } else if self.phase == HopPhase::Driving
            && (BunnyHop::lined_up(car, track, HOP_START)
                // Off the grid, at once: the start's boost and all (since v1.0.0-rc.71).
                || (self.chains == 0
                    && car.velocity.length() > HOP_FROM_GRID
                    && BunnyHop::straight_ahead(car, track, HOP_START)
                    && !car.is_airborne()
                    && !car.is_drifting()))
        {
            self.phase = HopPhase::Hopping;
            self.chains += 1;
            self.pilot.start(car.turbo >= 1.0);
        }
        if self.phase == HopPhase::Hopping && self.was_airborne && !car.is_airborne() {
            self.landings += 1;
            self.on_wheel += u32::from(car.wheel > 0.0);
        }
        self.was_airborne = car.is_airborne();
        match self.phase {
            // Leaving room down the straight to come back to the middle and hop.
            HopPhase::Driving
                if car.turbo < 1.0
                    && self.chains > 0
                    && car.velocity.length() > SLALOM_SPEED
                    && heading_off_road(car, track).abs() < SLALOM_ANGLE.to_radians()
                    && BunnyHop::straight_ahead(car, track, HOP_START + SLALOM_ROOM) =>
            {
                // Lateral is positive to the left and the stick to the right: drifting right
                // until well right of the middle, then left until well left of it.
                let lateral = track.project_near(car.position, car.road).lateral;
                if self.side * lateral < -SLALOM_WIDTH {
                    self.side = -self.side;
                }
                CarInput::new(true, self.side * SLALOM_STEER).with_drift(true)
            }
            HopPhase::Driving => autopilot.with_turbo(false),
            HopPhase::Hopping | HopPhase::Plate => self.pilot.input(car, track),
        }
    }

    /// The plate move, or `None` once it is over and the run goes on.
    fn plate_input(&mut self, car: &Car, track: &Track) -> Option<CarInput> {
        let plate = track
            .plates()
            .iter()
            .map(aimed)
            .find(|plate| Some(plate.at) == self.plate_at)?;
        let projection = track.project_near(car.position, car.road);
        let along = (projection.distance - plate.at).rem_euclid(track.length());
        let before = along > track.length() / 2.0;
        let past = !before && along > plate.length;
        // Lateral is positive to the left: the plate's wall, and the line held from it.
        let wall = if plate.side == super::track::scenery::Side::Left {
            1.0
        } else {
            -1.0
        };
        let line = wall * (track.half_width_at(projection.distance) - PLATE_LINE);
        // Toward the plate is a stick to the right for a plate on the right.
        let toward = -wall;
        match self.plate_stage {
            PlateStage::Over if past => return None,
            // Coming down from a hop: level, onto the four wheels.
            PlateStage::Over if car.is_airborne() => return Some(CarInput::new(true, 0.0)),
            PlateStage::Over => {
                // Steered over to the line, gripping, straightened along the road.
                let off = heading_off_road(car, track);
                let steer = ((projection.lateral - line) * 0.04 + off * 2.5).clamp(-0.6, 0.6);
                let ready = !before
                    && along > PLATE_JUMP
                    && along < plate.length / 2.0
                    && (projection.lateral - line).abs() < 8.0;
                if !ready {
                    return Some(CarInput::new(true, steer));
                }
                self.plate_stage = PlateStage::Up;
            }
            PlateStage::Up if car.plated => self.plate_stage = PlateStage::On,
            // Missed it and back on the road: the run goes on.
            PlateStage::Up if !car.is_airborne() && car.dodged => return None,
            PlateStage::On if !car.plated => self.plate_stage = PlateStage::Off,
            PlateStage::Off if !car.is_airborne() => return None,
            _ => {}
        }
        Some(match self.plate_stage {
            // The jump, then the ray along the stick to the plate's side: onto it.
            PlateStage::Up => CarInput::new(true, toward)
                .with_jump(!car.is_airborne())
                .with_dash(car.is_airborne() && car.airtime > 0.08),
            // Pressed there for a moment, then a jump off it.
            PlateStage::On => CarInput::new(true, 0.0)
                .with_jump(car.pressed > 0.0 && car.pressed < super::car::PLATE_PRESS - PLATE_HANG),
            // Off it, the dash along the stick, forward and away from the plate.
            PlateStage::Off => CarInput::new(true, -toward * 0.5)
                .with_air_roll(false, 1.0)
                .with_dash(car.airtime > 0.12 && !car.dodged),
            PlateStage::Over => CarInput::new(true, 0.0),
        })
    }
}

/// The plate whose start lies within [`PLATE_AHEAD`] ahead of `distance` along the lap, if any.
fn plate_ahead(track: &Track, distance: f32) -> Option<super::track::Plate> {
    track
        .plates()
        .iter()
        .map(aimed)
        .find(|plate| (plate.at - distance).rem_euclid(track.length()) < PLATE_AHEAD)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LapReport {
    /// Time to drive one full lap length from the first grid slot, if it did within the limit.
    pub lap_time: Option<f32>,
    /// Ticks spent touching a wall.
    pub wall_ticks: u32,
    /// Drifts started, the longest one in seconds, and ticks spent drifting and boosting.
    pub drifts: u32,
    pub longest_drift: f32,
    pub drift_ticks: u32,
    pub boost_ticks: u32,
    /// Charges of turbo fired.
    pub turbos: u32,
    pub top_speed: f32,
    /// Times the car fell through a gap and came back at a checkpoint.
    pub falls: u32,
}

/// Lets the autopilot drive one lap from the first grid slot, in `style`.
///
/// The autopilot decides from the car as it was `delay_ticks` ticks earlier, like a client that
/// only sees the car once the server's snapshot has arrived and been interpolated.
pub fn drive_lap(
    track: &Track,
    tuning: &CarTuning,
    style: Style,
    time_limit: f32,
    delay_ticks: usize,
) -> LapReport {
    drive_lap_as(
        track,
        tuning,
        style,
        &Personality::default(),
        time_limit,
        delay_ticks,
    )
}

/// [`drive_lap`], with a personality.
pub fn drive_lap_as(
    track: &Track,
    tuning: &CarTuning,
    style: Style,
    personality: &Personality,
    time_limit: f32,
    delay_ticks: usize,
) -> LapReport {
    let mut car = Car::on_grid(track, 0);
    let mut seen = VecDeque::from(vec![car; delay_ticks + 1]);
    let mut progress = Progress::of(track, &car);
    let mut report = LapReport {
        lap_time: None,
        wall_ticks: 0,
        drifts: 0,
        longest_drift: 0.0,
        drift_ticks: 0,
        boost_ticks: 0,
        turbos: 0,
        top_speed: 0.0,
        falls: 0,
    };
    let mut drift_start = None;

    for tick in 1..=(time_limit * TICK_RATE as f32) as u32 {
        let input = drive_in_style_as(style, personality, &seen[0], track);
        let firing = car.turbo_boost > 0.0;
        car.step(input, tuning, track);
        report.turbos += u32::from(car.turbo_boost > 0.0 && !firing);
        seen.pop_front();
        seen.push_back(car);
        let projection = track.project_near(car.position, car.road);
        report.falls = u32::from(car.respawns);
        progress.update(track, &car);

        // The walls are where the road is narrowest around the car, so a bottleneck counts.
        let limit = track.half_width_at(projection.distance) - tuning.collision_radius;
        if projection.lateral.abs() >= limit - 1e-3 {
            report.wall_ticks += 1;
        }
        report.drift_ticks += u32::from(car.is_drifting());
        match (car.is_drifting(), drift_start) {
            (true, None) => {
                report.drifts += 1;
                drift_start = Some(tick);
            }
            (false, Some(start)) => {
                let seconds = (tick - start) as f32 * TICK_SECONDS;
                report.longest_drift = report.longest_drift.max(seconds);
                drift_start = None;
            }
            _ => {}
        }
        report.boost_ticks += u32::from(car.is_boosting());
        report.top_speed = report.top_speed.max(car.velocity.length());
        if progress.total() >= track.length() {
            report.lap_time = Some(tick as f32 * TICK_SECONDS);
            break;
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::test_support::{banked_oval, oval, tuning};

    #[test]
    fn autopilot_laps_an_oval_without_touching_the_walls() {
        let track = Track::build(&oval(120.0, 45.0, 25.0)).unwrap();
        let report = drive_lap(&track, &tuning(), Style::Grip, 60.0, 0);

        let lap_time = report.lap_time.expect("the lap was not completed");
        let average_speed = track.length() / lap_time;
        assert!(average_speed > 0.6 * tuning().top_speed, "{report:?}");
        assert_eq!(report.wall_ticks, 0, "{report:?}");
    }

    /// The client's autopilot sees the car through snapshots and interpolation, about five ticks
    /// late, and must still drive cleanly.
    #[test]
    fn autopilot_copes_with_the_client_delay() {
        let track = Track::build(&oval(120.0, 45.0, 25.0)).unwrap();
        for delay_ticks in [3, 6, 9] {
            let report = drive_lap(&track, &tuning(), Style::Grip, 60.0, delay_ticks);
            println!("delay {delay_ticks} ticks: {report:?}");
            let lap_time = report.lap_time.expect("the lap was not completed");
            let average_speed = track.length() / lap_time;
            assert!(average_speed > 0.6 * tuning().top_speed, "{report:?}");
            assert_eq!(report.wall_ticks, 0, "{report:?}");
        }
    }

    #[test]
    fn autopilot_laps_a_banked_oval_without_touching_the_walls() {
        let track = Track::build(&banked_oval(120.0, 45.0, 25.0, 30.0)).unwrap();
        let report = drive_lap(&track, &tuning(), Style::Grip, 60.0, 6);
        println!("banked: {report:?}");

        let lap_time = report.lap_time.expect("the lap was not completed");
        assert!(
            track.length() / lap_time > 0.6 * tuning().top_speed,
            "{report:?}"
        );
        assert_eq!(report.wall_ticks, 0, "{report:?}");
    }

    #[test]
    fn a_drifting_autopilot_laps_drifting_and_boosting() {
        let track = Track::build(&banked_oval(110.0, 38.0, 24.0, 30.0)).unwrap();
        let grip = drive_lap(&track, &tuning(), Style::Grip, 60.0, 0);
        let drift = drive_lap(&track, &tuning(), Style::Drift, 60.0, 0);
        println!(
            "grip:  {grip:?}
drift: {drift:?}"
        );

        assert!(drift.lap_time.is_some(), "{drift:?}");
        assert!(drift.drift_ticks > 0 && drift.boost_ticks > 0, "{drift:?}");
        // Gripping, it may still break away where the oval turns hardest, but the button is what
        // makes a lap of drifting.
        assert!(grip.drift_ticks < drift.drift_ticks, "{grip:?}");
    }

    /// Personalities are each their own, the same for the same seed, and keep their line inside
    /// the road whatever it weaves.
    #[test]
    fn personalities_differ_and_keep_off_the_walls() {
        assert_eq!(Personality::of(7), Personality::of(7));
        let lines: Vec<f32> = (0..8).map(|seed| Personality::of(seed).line).collect();
        let spread = lines.iter().cloned().fold(f32::MIN, f32::max)
            - lines.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread > 0.4, "{lines:?}");
        for seed in 0..50 {
            let personality = Personality::of(seed);
            for step in 0..200 {
                let offset = personality.offset(step as f32 * 7.0, 17.0);
                assert!(offset.abs() <= 17.0 - LINE_MARGIN + 1e-4, "{seed} {offset}");
            }
        }
        assert_eq!(Personality::default().offset(123.0, 17.0), 0.0);
    }

    /// A field of autopilots, each with its own personality, laps an oval on lines of their own
    /// rather than all down the middle, and none spends the lap on the walls.
    #[test]
    fn a_field_of_personalities_spreads_out_and_laps() {
        let track = Track::build(&banked_oval(110.0, 45.0, 24.0, 30.0)).unwrap();
        let mut laterals = Vec::new();
        for seed in 0..6 {
            let personality = Personality::of(seed);
            let report = drive_lap_as(&track, &tuning(), Style::Drift, &personality, 60.0, 0);
            assert!(report.lap_time.is_some(), "{seed}: {report:?}");
            assert!(report.wall_ticks < 30, "{seed}: {report:?}");
            // Where it is half a lap in.
            let mut car = Car::on_grid(&track, 0);
            for _ in 0..(TICK_RATE * 4) {
                let input = drive_in_style_as(Style::Grip, &personality, &car, &track);
                car.step(input, &tuning(), &track);
            }
            laterals.push(track.project_near(car.position, car.road).lateral);
        }
        let spread = laterals.iter().cloned().fold(f32::MIN, f32::max)
            - laterals.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread > 1.5, "{laterals:?}");
    }

    #[test]
    fn autopilot_steers_toward_the_centerline() {
        let track = Track::build(&oval(120.0, 45.0, 25.0)).unwrap();
        let mut car = Car::on_grid(&track, 0);
        car.position += Vec2::Y * 4.0;
        // Left of the centerline: steer right.
        assert!(drive(&car, &track).steer > 0);
    }

    /// What a tick of a full race costs, sixteen cars on the autopilot: run by hand with the path
    /// of a track file in `RACING_BENCH_TRACK`, `--ignored --nocapture`.
    #[test]
    #[ignore = "a measure, run by hand"]
    fn a_full_field_costs() {
        let Ok(path) = std::env::var("RACING_BENCH_TRACK") else {
            return;
        };
        let text = std::fs::read_to_string(path).unwrap();
        let track = Track::build(&ron::from_str(&text).unwrap()).unwrap();
        let tuning = tuning();
        let mut cars: Vec<Car> = (0..16).map(|slot| Car::on_grid(&track, slot)).collect();
        let started = std::time::Instant::now();
        let ticks = 1200;
        for _ in 0..ticks {
            for (index, car) in cars.iter_mut().enumerate() {
                let personality = Personality::of(index as u32);
                let input = drive_in_style_as(Style::Drift, &personality, car, &track);
                car.step(input, &tuning, &track);
            }
        }
        let tick = started.elapsed() / ticks;
        println!(
            "{} points, {tick:?} a tick for 16 cars",
            track.points().len()
        );
    }
}
