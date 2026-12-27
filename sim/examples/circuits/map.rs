//! A map of a circuit, seen from above: the road from blue at its lowest to red at its highest,
//! its gates white, its gaps left out.

use glam::{DVec2, Vec2};
use racing_sim::track::{Segment, Track, TrackDescription};

const SIDE: usize = 640;

pub fn draw(description: &TrackDescription, track: Option<&Track>, path: &str) {
    // A circuit refused is still drawn, flat, so what is wrong with it can be seen.
    let points: Vec<(Vec2, f32, f32, f32)> = match track {
        Some(track) => track
            .points()
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let at = index as f32 * track.spacing();
                (point.position, point.half_width, point.height, at)
            })
            .collect(),
        None => outline(description),
    };
    let (mut min, mut max) = (Vec2::MAX, Vec2::MIN);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for (at, _, height, _) in &points {
        (min, max) = (min.min(*at), max.max(*at));
        (low, high) = (low.min(*height), high.max(*height));
    }
    let scale = (SIDE as f32 - 60.0) / (max - min).max_element();
    let mut pixels = vec![[18u8, 20, 28]; SIDE * SIDE];
    let mut disc = |at: Vec2, radius: f32, color: [u8; 3]| {
        let middle = (at - min) * scale + Vec2::splat(30.0);
        let reach = radius * scale;
        for y in (middle.y - reach) as i32..=(middle.y + reach) as i32 {
            for x in (middle.x - reach) as i32..=(middle.x + reach) as i32 {
                let inside = Vec2::new(x as f32, y as f32).distance(middle) <= reach;
                if inside && x >= 0 && y >= 0 && (x as usize) < SIDE && (y as usize) < SIDE {
                    pixels[(SIDE - 1 - y as usize) * SIDE + x as usize] = color;
                }
            }
        }
    };
    let mut order: Vec<_> = points.iter().collect();
    order.sort_by(|a, b| a.2.total_cmp(&b.2));
    for (at, half, height, distance) in order {
        let share = (height - low) / (high - low).max(1.0);
        let gap = description
            .gaps
            .iter()
            .any(|gap| (distance - gap.at).rem_euclid(1e6) < gap.length);
        let color = if gap {
            [70, 70, 80]
        } else {
            [
                (60.0 + 190.0 * share) as u8,
                120,
                (230.0 - 170.0 * share) as u8,
            ]
        };
        disc(*at, *half, color);
    }
    for gate in description.checkpoints.iter().chain([&0.0]) {
        if let Some((at, ..)) = points.iter().find(|(.., distance)| distance >= gate) {
            disc(*at, 14.0 / scale.max(0.01) * 0.4, [255, 255, 255]);
        }
    }
    if let Some((at, ..)) = points.get(60) {
        disc(*at, 5.0 / scale, [40, 255, 120]);
    }
    let mut file = format!("P6\n{SIDE} {SIDE}\n255\n").into_bytes();
    file.extend(pixels.iter().flatten());
    std::fs::write(path, file).unwrap();
}

fn outline(description: &TrackDescription) -> Vec<(Vec2, f32, f32, f32)> {
    let (mut at, mut heading, mut distance) = (DVec2::ZERO, 0.0f64, 0.0f32);
    let mut points = Vec::new();
    for segment in &description.segments {
        let long = segment.length();
        let turn = match segment {
            Segment::Straight { .. } => 0.0,
            Segment::Turn { angle, .. } => f64::from(angle.to_radians()),
        };
        let steps = (long / 4.0).ceil() as usize;
        for _ in 0..steps {
            points.push((at.as_vec2(), description.width / 2.0, 0.0, distance));
            heading += turn / steps as f64;
            at += DVec2::from_angle(heading) * f64::from(long) / steps as f64;
            distance += long / steps as f32;
        }
    }
    points
}
