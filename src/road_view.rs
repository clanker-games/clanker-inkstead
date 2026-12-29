//! How roads are drawn, and the road that is being drawn. A road is a strip of ink
//! with a narrower strip of its own color on it. All the ink is drawn before any of
//! the color, so where roads meet, at any angle, the ink is only round the outside.

use engine::prelude::*;

use crate::build::Build;
use crate::ground::{Slab, nearest};
use crate::roads::{Road, RoadSize, runs};
use crate::town::{House, Town};
use crate::view::{KEYS, casing, chance, either, fill};
use crate::{CANVAS, Tuning, World};

/// How far from the middle of its line a road strays, and how long it goes one way.
const STRAY: f32 = 4.5;
const STRETCH: f32 = 92.0;
/// The ink at a road's side, in units, and at the least in pixels of the canvas.
const INK: f32 = 3.0;
const INK_PIXELS: f32 = 0.6;

/// The heights of the ink, of the colors from the narrowest road's up, of what is
/// drawn on them, and of what marks the ground for the player.
const INK_AT: f32 = 0.3;
// So near one another that the ink of a road's far side is not hidden by its color.
const COLOR_AT: [f32; 3] = [0.34, 0.38, 0.42];
const MARKS_AT: f32 = 0.5;
const GHOST_AT: f32 = 3.0;

/// How high the glass round a house is, over the most of its roof.
const DOOM_HIGH: f32 = 250.0;

const SOUND_ROAD: Color = Color::hex(0x3f_4a_78);

struct Look {
    end_ink: &'static str,
    end: &'static str,
    /// What is drawn on it, how much of its width that takes, and how far one is from
    /// the next.
    marks: &'static str,
    marks_wide: f32,
    marks_every: f32,
}

const fn look(size: RoadSize) -> Look {
    let (end, marks, marks_wide, marks_every) = match size {
        RoadSize::Path => ("end_path", "marks_path", 40.0, 90.0),
        RoadSize::Lane => ("end_lane", "marks_lane", 100.0, 120.0),
        RoadSize::Street => ("end_street", "marks_street", 134.0, 72.0),
    };
    Look {
        end_ink: "end_ink",
        end,
        marks,
        marks_wide,
        marks_every,
    }
}

/// The places a road goes through: straight from end to end but for a hand's stray.
fn line(road: &Road) -> Vec<Vec2> {
    let (way, long) = ((road.to - road.from).normalized(), road.length());
    let count = (long / STRETCH).round().max(1.0) as u32;
    (0..=count)
        .map(|k| {
            if k == 0 {
                road.from
            } else if k == count {
                road.to
            } else {
                let stray = either(road.id, 40 + k) * STRAY;
                road.from + way * (long * k as f32 / count as f32) + way.perpendicular() * stray
            }
        })
        .collect()
}

/// One strip along `points`, its top at `top`.
fn strip(points: &[Vec2], wide: f32, top: f32, color: Color, id: u32, d: &mut DrawList) {
    let way = |k: usize| (points[k + 1] - points[k]).normalized();
    // How much longer the two strips at a bend are, so that their outer corners meet.
    let bend = |k: usize| {
        if k == 0 || k + 1 == points.len() {
            return 0.0;
        }
        let (a, b) = (way(k - 1), way(k));
        wide / 2.0 * a.perpendicular().dot(b).abs() / (1.0 + a.dot(b)) + 0.5
    };
    for k in 0..points.len() - 1 {
        let (from, to) = (points[k] - way(k) * bend(k), points[k + 1] + way(k) * bend(k + 1));
        let slab = Slab::between(from, to, wide);
        d.block(slab.at.at_height(top - 0.1), vec3(slab.half.x * 2.0, wide, 0.2), color)
            .turn(slab.along.angle())
            .no_shadow()
            .tag("road", id);
    }
}

pub fn draw(town: &Town, ink_unit: f32, d: &mut DrawList) {
    let ink = INK.max(INK_PIXELS * ink_unit);
    // Whole, and not in the pieces others cut them to, so that a road stays as it is
    // drawn when another meets it.
    let whole = runs(&town.roads);
    let lines: Vec<(&Road, Vec<Vec2>)> = whole.iter().map(|road| (road, line(road))).collect();
    let ends = |name: &'static str, road: &Road, wide: f32, top: f32, d: &mut DrawList| {
        for end in [road.from, road.to] {
            d.solid(name, end.at_height(top))
                .scale(wide / 200.0)
                .no_shadow()
                .tag("road", road.id);
        }
    };
    for (road, points) in &lines {
        strip(points, road.width, INK_AT, casing(), road.id, d);
    }
    for (road, _) in &lines {
        ends(look(road.size).end_ink, road, road.width, INK_AT, d);
    }
    for (size, top) in RoadSize::ALL.into_iter().zip(COLOR_AT) {
        let of_size = || lines.iter().filter(|(road, _)| road.size == size);
        for (road, points) in of_size() {
            strip(points, road.width - 2.0 * ink, top, fill(size), road.id, d);
        }
        for (road, _) in of_size() {
            ends(look(size).end, road, road.width - 2.0 * ink, top, d);
        }
    }
    for size in RoadSize::ALL {
        let look = look(size);
        for (road, _) in lines.iter().filter(|(road, _)| road.size == size) {
            let (way, long) = ((road.to - road.from).normalized(), road.length());
            let count = (long / look.marks_every) as u32;
            for k in 0..count {
                let at = road.from + way * (long * (k as f32 + 0.5) / count as f32);
                // None where another road goes over it, which a smaller one does not.
                let crossed = whole.iter().any(|other| {
                    let far = at.distance(nearest(other.from, other.to, at));
                    other.id != road.id
                        && other.size as u8 >= road.size as u8
                        && far < other.width / 2.0 + look.marks_every * 0.6
                });
                if crossed {
                    continue;
                }
                // Half of them the other way round, so that no two in a row are alike.
                let turned = if chance(road.id, 90 + k) < 0.5 {
                    std::f32::consts::PI
                } else {
                    0.0
                };
                d.solid(look.marks, at.at_height(MARKS_AT))
                    .turn(way.angle() + turned)
                    .scale(road.width / look.marks_wide * 0.86)
                    .no_shadow()
                    .tag("road", road.id);
            }
        }
    }
}

/// A sheet of colored glass over some ground.
fn mark(slab: &Slab, color: Color, cover: f32, kind: &'static str, id: u32, d: &mut DrawList) {
    let size = (slab.half * 2.0).at_height(1.0);
    d.block(slab.at.at_height(GHOST_AT), size, color)
        .turn(slab.along.angle())
        .glass(cover)
        .tag(kind, id);
}

/// Red glass round a house that would go.
fn doom(house: &House, d: &mut DrawList) {
    let slab = house.slab().grown(6.0);
    let size = (slab.half * 2.0).at_height(DOOM_HIGH * house.scale);
    d.block(slab.at.at_height(size.z / 2.0), size, KEYS)
        .turn(slab.along.angle())
        .glass(0.4)
        .tag("doomed", house.id);
}

/// The outline of what `draw_hand` marks, over the houses that hide it.
pub fn draw_outline(world: &World, camera: &Camera3, d: &mut DrawList) {
    let (build, town) = (&world.build, &world.town);
    if let Some(plan) = build.plan(town, &world.tuning) {
        let color = if plan.refusal.is_some() { KEYS } else { SOUND_ROAD };
        if plan.from != plan.to {
            outline(&around(&plan.slab(), plan.open), color, camera, d);
        }
    } else if let Some((at, width)) = build.start(town, &world.tuning) {
        let dot = Slab::between(at, at + vec2(0.01, 0.0), width);
        outline(&around(&dot, [true, true]), SOUND_ROAD, camera, d);
    }
    if let Some(road) = build.doomed(town).and_then(|id| town.roads.iter().find(|road| road.id == id)) {
        let open = [road.from, road.to]
            .map(|end| !town.roads.iter().any(|other| other.id != road.id && other.ends_at(end)));
        outline(&around(&road.slab(), open), KEYS, camera, d);
    }
}

/// The points round a strip of road, whose open ends are round.
fn around(slab: &Slab, open: [bool; 2]) -> Vec<Vec2> {
    let (along, aside) = (slab.along * slab.half.x, slab.along.perpendicular() * slab.half.y);
    let mut points = Vec::new();
    for (side, open) in [(1.0, open[1]), (-1.0, open[0])] {
        let end = slab.at + along * side;
        // Along one side to the end, by steps, for a part of it can be behind the camera.
        let steps = (slab.half.x * 2.0 / 40.0).ceil().max(1.0) as u32;
        for k in 0..steps {
            let back = 2.0 * (1.0 - k as f32 / steps as f32);
            points.push(end - aside * side - along * (side * back));
        }
        for k in 0..=12 {
            let (sin, cos) = trig::sin_cos(std::f32::consts::PI * (k as f32 / 12.0));
            let out = if open { slab.along * (slab.half.y * sin * side) } else { Vec2::ZERO };
            points.push(end - aside * (side * cos) + out);
        }
    }
    points
}

/// A line round `points` of the ground, where the camera has them.
fn outline(points: &[Vec2], color: Color, camera: &Camera3, d: &mut DrawList) {
    let near = |at: &Vec2| at.x.abs() < 4000.0 && at.y.abs() < 4000.0;
    let mut runs: Vec<Vec<Vec2>> = vec![Vec::new()];
    for point in points.iter().chain(points.first()) {
        match camera.project(point.at_height(GHOST_AT), CANVAS).filter(near) {
            Some(at) => runs.last_mut().expect("begun with one").push(at),
            None => runs.push(Vec::new()),
        }
    }
    for run in runs.iter().filter(|run| run.len() > 1) {
        d.stroke(run, 1.2, color).tag("outline", 0);
    }
}

/// What the player's hand is about to do: the road as it would lie, the houses that
/// would go, or the piece of road that would.
pub fn draw_hand(world: &World, build: &Build, tuning: &Tuning, d: &mut DrawList) {
    let town = &world.town;
    let dot = |at: Vec2, wide: f32, d: &mut DrawList| {
        d.solid("end_ghost", at.at_height(GHOST_AT + 0.6))
            .scale(wide / 200.0)
            .glass(0.6)
            .tag("ghost", 1);
    };
    if let Some(plan) = build.plan(town, tuning) {
        let color = if plan.refusal.is_some() { KEYS } else { SOUND_ROAD };
        if plan.from != plan.to {
            mark(&plan.slab(), color, 0.5, "ghost", 0, d);
        }
        if plan.refusal.is_none() {
            for house in town.in_the_way(&plan) {
                doom(house, d);
            }
        }
        dot(plan.from, plan.width * 0.4, d);
        dot(plan.to, plan.width * 0.4, d);
    }
    if let Some((at, width)) = build.start(town, tuning) {
        dot(at, width, d);
    }
    if let Some(road) = build.doomed(town).and_then(|id| town.roads.iter().find(|road| road.id == id)) {
        mark(&road.slab(), KEYS, 0.55, "ghost", 0, d);
        for house in town.left_by(road.id) {
            doom(house, d);
        }
    }
}
