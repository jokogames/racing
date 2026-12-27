//! A circuit told bend after bend, and what closes it.

use std::fmt::Write;

use glam::{DMat3, DVec2, DVec3};
use racing_sim::track::scenery::Side;
use racing_sim::track::{
    Breach, Difficulty, Elevation, Gap, Narrows, Pad, Plate, Segment, Theme, TrackDescription,
    Widening,
};

#[derive(Clone, Copy)]
enum Move {
    Straight {
        length: f64,
    },
    Turn {
        angle: f64,
        radius: f64,
        ease: f64,
        banking: f64,
    },
}

/// Something standing on the lap: on which move, how far into it (a share of it), and how many
/// meters past that.
#[derive(Clone, Copy)]
struct Place {
    index: usize,
    share: f64,
    past: f64,
}

pub struct Circuit {
    pub key: String,
    about: &'static str,
    name: &'static str,
    theme: Theme,
    difficulty: Difficulty,
    width: f64,
    banking: f64,
    square: bool,
    moves: Vec<Move>,
    heights: Vec<(Place, f64)>,
    widths: Vec<(Place, f64)>,
    narrows: Vec<(Place, f64, f64)>,
    pads: Vec<(Place, f64)>,
    gaps: Vec<(Place, f64)>,
    gates: Vec<Place>,
    breaches: Vec<(Place, Place, Side)>,
    plates: Vec<(Place, Place, Side, f64)>,
}

impl Circuit {
    pub fn new(
        key: &str,
        name: &'static str,
        theme: Theme,
        difficulty: Difficulty,
        width: f64,
        about: &'static str,
    ) -> Self {
        Self {
            key: key.to_owned(),
            about,
            name,
            theme,
            difficulty,
            width,
            banking: 0.0,
            square: false,
            moves: Vec::new(),
            heights: Vec::new(),
            widths: Vec::new(),
            narrows: Vec::new(),
            pads: Vec::new(),
            gaps: Vec::new(),
            gates: Vec::new(),
            breaches: Vec::new(),
            plates: Vec::new(),
        }
    }

    /// Its bends keep the angles they are given: the corners of a city.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// The banking of the bends that follow, in degrees.
    pub fn bank(mut self, degrees: f64) -> Self {
        self.banking = degrees;
        self
    }

    pub fn straight(mut self, length: f64) -> Self {
        self.moves.push(Move::Straight { length });
        self
    }

    fn turn(mut self, angle: f64, radius: f64) -> Self {
        let ease = (0.45 * radius).clamp(50.0, 150.0).round();
        self.moves.push(Move::Turn {
            angle,
            radius,
            ease,
            banking: self.banking,
        });
        self
    }

    pub fn left(self, angle: f64, radius: f64) -> Self {
        self.turn(angle, radius)
    }

    pub fn right(self, angle: f64, radius: f64) -> Self {
        self.turn(-angle, radius)
    }

    fn place(&self, share: f64, past: f64) -> Place {
        Place {
            index: self.moves.len() - 1,
            share,
            past,
        }
    }

    /// The road's height at the end of the last move.
    pub fn height(mut self, height: f64) -> Self {
        let place = self.place(1.0, 0.0);
        self.heights.push((place, height));
        self
    }

    /// And in the middle of it.
    pub fn crest(mut self, height: f64) -> Self {
        let place = self.place(0.5, 0.0);
        self.heights.push((place, height));
        self
    }

    /// The road pinched to `width` over `length` meters in the middle of the last move.
    pub fn pinch(mut self, length: f64, width: f64) -> Self {
        let place = self.place(0.5, -length / 2.0);
        self.narrows.push((place, length, width));
        self
    }

    /// The road missing over `length` meters in the middle of the last move.
    pub fn gap(self, length: f64) -> Self {
        self.gap_at(0.5, length)
    }

    pub fn gap_at(mut self, share: f64, length: f64) -> Self {
        let place = self.place(share, -length / 2.0);
        self.gaps.push((place, length));
        self
    }

    /// A boost `lateral` meters left of the middle, half way down the last move.
    pub fn pad(mut self, lateral: f64) -> Self {
        let place = self.place(0.5, 0.0);
        self.pads.push((place, lateral));
        self
    }

    /// A gate at the start of the last move.
    pub fn gate(mut self) -> Self {
        let place = self.place(0.0, 0.0);
        self.gates.push(place);
        self
    }

    /// A gate half way down the last move.
    pub fn halfway(mut self) -> Self {
        let place = self.place(0.5, 0.0);
        self.gates.push(place);
        self
    }

    /// The wall missing on `side` all along the last move.
    pub fn open(mut self, side: Side) -> Self {
        let (from, to) = (self.place(0.0, 0.0), self.place(1.0, 0.0));
        self.breaches.push((from, to, side));
        self
    }

    /// A plate on the wall on `side` all along the last move.
    pub fn plate(mut self, side: Side, height: f64) -> Self {
        let (from, to) = (self.place(0.0, 0.0), self.place(1.0, 0.0));
        self.plates.push((from, to, side, height));
        self
    }

    /// Closes the lap, and answers its description and its file.
    pub fn solve(&mut self) -> (TrackDescription, String) {
        let first = self.moves.clone();
        let round = if turned(&first) > 0.0 { 360.0 } else { -360.0 };
        for _ in 0..400 {
            let off = missed(&self.moves, round);
            if off.length() < 1e-4 {
                break;
            }
            // How the end moves with each length, radius and angle, and how much each may give.
            let mut slopes = Vec::new();
            for index in 0..self.moves.len() {
                let mut moved = self.moves.clone();
                let mut slope = |moved: &[Move], knob: usize, give: f64| {
                    slopes.push((index, knob, missed(moved, round) - off, give));
                };
                match (&mut moved[index], first[index]) {
                    (Move::Straight { length }, _) => {
                        *length += 1.0;
                        slope(&moved, 0, 200.0);
                    }
                    (Move::Turn { .. }, Move::Turn { radius: at, .. }) => {
                        let nudge = |moved: &mut [Move], by: f64, more: f64| {
                            if let Move::Turn { radius, angle, .. } = &mut moved[index] {
                                *radius += by;
                                *angle += more;
                            }
                        };
                        nudge(&mut moved, 1.0, 0.0);
                        slope(&moved, 1, 0.08 * at);
                        nudge(&mut moved, -1.0, 1.0);
                        slope(&moved, 2, if self.square { 1e-6 } else { 9.0 });
                    }
                    _ => unreachable!(),
                }
            }
            let mut square = DMat3::ZERO;
            for (_, _, slope, give) in &slopes {
                square += DMat3::from_cols(*slope * slope.x, *slope * slope.y, *slope * slope.z)
                    * (give * give);
            }
            let pull = square.inverse() * off;
            for (index, knob, slope, give) in slopes {
                let by = -give * give * slope.dot(pull) * 0.7;
                match (&mut self.moves[index], first[index]) {
                    (Move::Straight { length }, Move::Straight { length: at }) => {
                        *length = (*length + by).max(0.6 * at).max(20.0);
                    }
                    (
                        Move::Turn { radius, angle, .. },
                        Move::Turn {
                            radius: at,
                            angle: turned,
                            ..
                        },
                    ) => {
                        if knob == 1 {
                            *radius = (*radius + by).clamp(0.85 * at, 1.5 * at);
                        } else {
                            *angle = (*angle + by).clamp(turned - 45.0, turned + 45.0);
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
        // Rounded as the file has them: the lap still closes well within the tolerance.
        let short = |value: &mut f64| *value = (*value * 1000.0).round() / 1000.0;
        let mut last = None;
        for (index, step) in self.moves.iter_mut().enumerate() {
            match step {
                Move::Straight { length } => short(length),
                Move::Turn { radius, angle, .. } => {
                    short(radius);
                    short(angle);
                    last = Some(index);
                }
            }
        }
        let rest = round - turned(&self.moves);
        if let Some(Move::Turn { angle, .. }) = last.map(|index| &mut self.moves[index]) {
            *angle += rest;
            short(angle);
        }
        let off = missed(&self.moves, round).length();
        if off > 0.4 {
            println!("{}: {off:.1} m short of closing", self.key);
        }
        self.write()
    }

    fn write(&self) -> (TrackDescription, String) {
        let mut starts = vec![0.0];
        for step in &self.moves {
            starts.push(starts.last().unwrap() + length_of(step));
        }
        let lap = *starts.last().unwrap();
        let at = |place: &Place| {
            let long = length_of(&self.moves[place.index]);
            let meters = starts[place.index] + long * place.share + place.past;
            ((meters.rem_euclid(lap) * 10.0).round() / 10.0) as f32
        };
        let mut heights: Vec<(f32, f64)> = self
            .heights
            .iter()
            .map(|(place, h)| (at(place), *h))
            .collect();
        heights.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut widths: Vec<(f32, f64)> = self
            .widths
            .iter()
            .map(|(place, w)| (at(place), *w))
            .collect();
        widths.sort_by(|a, b| a.0.total_cmp(&b.0));
        let run = |from: &Place, to: &Place| {
            let (from, to) = (at(from), at(to));
            (from, (to - from).rem_euclid(lap as f32))
        };
        let description = TrackDescription {
            name: self.name.to_owned(),
            width: self.width as f32,
            segments: self
                .moves
                .iter()
                .map(|step| match *step {
                    Move::Straight { length } => Segment::Straight {
                        length: length as f32,
                    },
                    Move::Turn {
                        angle,
                        radius,
                        ease,
                        banking,
                    } => Segment::Turn {
                        angle: angle as f32,
                        radius: radius as f32,
                        transition: eased(angle, radius, ease) as f32,
                        banking: banking as f32,
                    },
                })
                .collect(),
            elevation: heights
                .iter()
                .map(|(at, height)| Elevation {
                    at: *at,
                    height: *height as f32,
                })
                .collect(),
            widths: widths
                .iter()
                .map(|(at, width)| Widening {
                    at: *at,
                    width: *width as f32,
                    blend: 90.0,
                })
                .collect(),
            narrows: self
                .narrows
                .iter()
                .map(|(place, length, width)| Narrows {
                    at: at(place),
                    length: *length as f32,
                    width: *width as f32,
                    blend: 90.0,
                })
                .collect(),
            scenery: Vec::new(),
            pads: self
                .pads
                .iter()
                .map(|(place, lateral)| Pad {
                    at: at(place),
                    lateral: *lateral as f32,
                    length: 16.0,
                    width: 12.0,
                })
                .collect(),
            gaps: self
                .gaps
                .iter()
                .map(|(place, length)| Gap {
                    at: at(place),
                    length: *length as f32,
                })
                .collect(),
            checkpoints: self.gates.iter().map(at).collect(),
            breaches: self
                .breaches
                .iter()
                .map(|(from, to, side)| {
                    let (at, length) = run(from, to);
                    Breach {
                        at,
                        length,
                        side: *side,
                    }
                })
                .collect(),
            plates: self
                .plates
                .iter()
                .map(|(from, to, side, height)| {
                    let (at, length) = run(from, to);
                    Plate {
                        at,
                        length,
                        side: *side,
                        height: *height as f32,
                    }
                })
                .collect(),
            theme: self.theme,
            difficulty: Some(self.difficulty),
        };
        let text = self.text(&description, lap);
        (description, text)
    }

    fn text(&self, d: &TrackDescription, lap: f64) -> String {
        let mut text = String::new();
        let out = &mut text;
        let mut line = String::from("//");
        for word in self.about.split_whitespace() {
            if line.len() + word.len() > 98 {
                writeln!(out, "{line}").unwrap();
                line = String::from("//");
            }
            write!(line, " {word}").unwrap();
        }
        writeln!(out, "{line}").unwrap();
        writeln!(
            out,
            "//\n// {:.2} km round. Drawn by `sim/examples/circuits`, which is where to change it.",
            lap / 1000.0
        )
        .unwrap();
        writeln!(out, "(\n    name: {:?},", d.name).unwrap();
        writeln!(out, "    theme: {:?},", d.theme).unwrap();
        writeln!(out, "    difficulty: Some({:?}),", self.difficulty).unwrap();
        writeln!(out, "    width: {:?},", d.width).unwrap();
        let mut list = |name: &str, items: Vec<String>| {
            if !items.is_empty() {
                writeln!(out, "    {name}: [").unwrap();
                for item in items {
                    writeln!(out, "        {item},").unwrap();
                }
                writeln!(out, "    ],").unwrap();
            }
        };
        list(
            "segments",
            d.segments
                .iter()
                .map(|segment| match segment {
                    Segment::Straight { length } => format!("Straight(length: {length:?})"),
                    Segment::Turn {
                        angle,
                        radius,
                        transition,
                        banking,
                    } => format!(
                        "Turn(angle: {angle:?}, radius: {radius:?}, transition: {transition:?}, banking: {banking:?})"
                    ),
                })
                .collect(),
        );
        list(
            "elevation",
            d.elevation
                .iter()
                .map(|e| format!("(at: {:?}, height: {:?})", e.at, e.height))
                .collect(),
        );
        list(
            "widths",
            d.widths
                .iter()
                .map(|w| {
                    format!(
                        "(at: {:?}, width: {:?}, blend: {:?})",
                        w.at, w.width, w.blend
                    )
                })
                .collect(),
        );
        list(
            "narrows",
            d.narrows
                .iter()
                .map(|n| {
                    format!(
                        "(at: {:?}, length: {:?}, width: {:?}, blend: {:?})",
                        n.at, n.length, n.width, n.blend
                    )
                })
                .collect(),
        );
        list(
            "pads",
            d.pads
                .iter()
                .map(|p| {
                    format!(
                        "(at: {:?}, lateral: {:?}, length: {:?}, width: {:?})",
                        p.at, p.lateral, p.length, p.width
                    )
                })
                .collect(),
        );
        list(
            "gaps",
            d.gaps
                .iter()
                .map(|g| format!("(at: {:?}, length: {:?})", g.at, g.length))
                .collect(),
        );
        list(
            "checkpoints",
            d.checkpoints.iter().map(|at| format!("{at:?}")).collect(),
        );
        list(
            "breaches",
            d.breaches
                .iter()
                .map(|b| {
                    format!(
                        "(at: {:?}, length: {:?}, side: {:?})",
                        b.at, b.length, b.side
                    )
                })
                .collect(),
        );
        list(
            "plates",
            d.plates
                .iter()
                .map(|p| {
                    format!(
                        "(at: {:?}, length: {:?}, side: {:?}, height: {:?})",
                        p.at, p.length, p.side, p.height
                    )
                })
                .collect(),
        );
        text.push_str(")\n");
        text
    }
}

/// How long the road takes to turn into a bend: `ease`, or less in a bend too short for it.
fn eased(angle: f64, radius: f64, ease: f64) -> f64 {
    ease.min((0.48 * angle.abs().to_radians() * radius).floor())
}

fn length_of(step: &Move) -> f64 {
    match *step {
        Move::Straight { length } => length,
        Move::Turn {
            angle,
            radius,
            ease,
            ..
        } => angle.abs().to_radians() * radius + eased(angle, radius, ease),
    }
}

/// The degrees turned in all, to the left.
fn turned(moves: &[Move]) -> f64 {
    moves
        .iter()
        .map(|step| match step {
            Move::Turn { angle, .. } => *angle,
            Move::Straight { .. } => 0.0,
        })
        .sum()
}

/// How far the lap is from closing: its end from its start, and the degrees it turned too far.
fn missed(moves: &[Move], round: f64) -> DVec3 {
    end_of(moves).extend(turned(moves) - round)
}

/// Where the lap ends, from the line at the origin.
fn end_of(moves: &[Move]) -> DVec2 {
    let (mut at, mut heading) = (DVec2::ZERO, 0.0f64);
    let mut run = |length: f64, from: f64, to: f64| {
        let steps = (length / 2.0).ceil().max(1.0) as usize;
        let step = length / steps as f64;
        for index in 0..steps {
            let curve = |share: f64| from + (to - from) * share;
            let (a, b) = (
                curve(index as f64 / steps as f64),
                curve((index + 1) as f64 / steps as f64),
            );
            at += DVec2::from_angle(heading + step / 8.0 * (3.0 * a + b)) * step;
            heading += step / 2.0 * (a + b);
        }
    };
    for step in moves {
        match *step {
            Move::Straight { length } => run(length, 0.0, 0.0),
            Move::Turn {
                angle,
                radius,
                ease,
                ..
            } => {
                let curve = angle.signum() / radius;
                let ease = eased(angle, radius, ease);
                run(ease, 0.0, curve);
                run(angle.abs().to_radians() * radius - ease, curve, curve);
                run(ease, curve, 0.0);
            }
        }
    }
    at
}
