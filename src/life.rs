//! The animals and the boats: what is by a building or a field of its kind, and moves a
//! little. No rule reads them and they are no state: where each is goes by the town's
//! clock, so they stand still while it does.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;

use crate::field_view;
use crate::fields::Crop;
use crate::homes::Kind;
use crate::river::WATER;
use crate::town::{GROWING, House, Town};
use crate::view::{chance, either};

/// One of them: its mesh, its place, its turn, its scale and what it is by.
#[derive(Clone, Debug, PartialEq)]
pub struct Creature {
    pub name: &'static str,
    pub at: Vec3,
    pub turn: f32,
    pub scale: f32,
    pub by: u32,
}

/// The water's own height, over its waves.
const WATER_AT: f32 = 0.6;
/// How far along the river a swan or a boat goes, both ways from its middle.
const SWIMS: f32 = 95.0;
const ROWS: f32 = 150.0;
/// The half of a boat, and a little more.
const BOAT: f32 = 52.0;
/// The swans, from one to the next.
const SWANS: f32 = 850.0;

/// To and fro between two places, with a rest at each: where it is and the way it looks.
fn grazes(clock: u32, id: u32, from: Vec2, to: Vec2) -> (Vec2, f32) {
    let long = 1100.0 + 900.0 * chance(id, 80);
    let share = (clock as f32 / long + chance(id, 81)).fract();
    // A third of the time it walks, there and back.
    let far = match share {
        ..0.33 => 0.0,
        ..0.5 => (share - 0.33) / 0.17,
        ..0.83 => 1.0,
        _ => (1.0 - share) / 0.17,
    };
    // It turns as it sets out, over a tenth of its rest.
    let way = (to - from).angle();
    let round = match share {
        ..0.30 => 1.0,
        ..0.33 => (0.33 - share) / 0.03,
        ..0.80 => 0.0,
        ..0.83 => (share - 0.80) / 0.03,
        _ => 1.0,
    };
    (from + (to - from) * far, way + round * PI)
}

/// Round a place on the water, along the river `long` and across it `wide`.
fn swims(town: &Town, id: u32, along: f32, aside: f32, (long, wide): (f32, f32), speed: f32) -> Option<(Vec2, f32)> {
    let line = town.river.line()?;
    if along < long || along + long > line.length() {
        return None;
    }
    let at = |angle: f32| {
        // On a narrow round it lingers at the ends, where it comes about.
        let angle = if wide < 20.0 { angle - 0.42 * trig::sin(2.0 * angle) } else { angle };
        let (sin, cos) = trig::sin_cos(angle);
        // The river's line is of straight pieces: one goes by it as it is over some way.
        let far = along + long * cos;
        let on = |ahead: f32| line.at((far + ahead).clamp(0.0, line.length())).0;
        let (before, after) = (on(-70.0), on(70.0));
        (before + after) * 0.5 + (after - before).normalized().perpendicular() * (aside + wide * sin)
    };
    // Not under a bridge, and not beyond the green.
    let clear = [0.0, PI / 2.0, PI].map(at).into_iter().all(|at| {
        town.roads.iter().all(|road| road.line().off(at) > road.width / 2.0 + 75.0)
            && crate::ground::from_middle(at) < crate::view::green_edge(at) - 60.0
    });
    let angle = (town.clock as f32 * speed / long + chance(id, 82) * TAU) % TAU;
    let (here, next) = (at(angle), at(angle + 0.02));
    clear.then(|| (here, (next - here).angle()))
}

/// A place in a building's own frame, in the world's.
fn by(house: &House, x: f32, y: f32) -> Vec2 {
    let front = house.front();
    house.at + (front.perpendicular() * -x + front * y) * house.scale
}

pub fn creatures(town: &Town) -> Vec<Creature> {
    let mut all = Vec::new();
    let clock = town.clock;
    let mut put = |name, (at, turn): (Vec2, f32), height: f32, scale: f32, by: u32| {
        all.push(Creature { name, at: at.at_height(height), turn, scale, by });
    };
    for house in town.houses.iter().filter(|house| house.age == GROWING) {
        let id = house.id * 16;
        let mut walks = |k: u32, name, from: (f32, f32), to: (f32, f32)| {
            let way = grazes(clock, id + k, by(house, from.0, from.1), by(house, to.0, to.1));
            put(name, way, 0.6, 1.0, house.id);
        };
        match house.kind {
            // Down the lanes between the trees.
            Kind::Orchard => {
                walks(0, "pig", (-100.0, -44.0), (60.0, -44.0));
                walks(1, "goose", (-90.0, 40.0), (-10.0, 44.0));
                walks(2, "goose", (-70.0, 52.0), (20.0, 40.0));
                if chance(id, 83) < 0.5 {
                    walks(3, "pig", (44.0, -100.0), (44.0, 20.0));
                }
            }
            Kind::Inn => {
                walks(0, "hen", (-15.0, 100.0), (30.0, 112.0));
                walks(1, "hen", (20.0, 74.0), (-10.0, 112.0));
            }
            // At the end of the stalls, where nobody stands.
            Kind::Market => walks(0, "dog", (148.0, 105.0), (148.0, 40.0)),
            // Waiting for its shoes.
            Kind::Smithy => put("horse", (by(house, -72.0, 82.0), house.front().angle() + PI / 2.0), 0.6, 1.0, house.id),
            Kind::Square => {
                let angle = (clock as f32 * 0.0045 + chance(id, 84) * TAU) % TAU;
                let out = Vec2::from_angle(angle);
                put("dog", (house.at + out * 92.0, angle + PI / 2.0), 1.6, 1.0, house.id);
            }
            Kind::Fishery => {
                let Some(line) = town.river.line() else { continue };
                let (at, along) = line.nearest(house.at);
                // By the other bank, clear of the jetty.
                let side = (house.at - at).dot(line.at(along).1.perpendicular()).signum();
                // Two that are near each other share the water between them.
                let next = (town.houses.iter())
                    .filter(|other| other.kind == Kind::Fishery && other.id != house.id)
                    .map(|other| (line.nearest(other.at).1 - along).abs())
                    .fold(f32::INFINITY, f32::min);
                let rows = ROWS.min(next / 2.0 - BOAT);
                if let Some(way) = swims(town, id, along, -side * 54.0, (rows, 8.0), 0.3).filter(|_| rows > 20.0) {
                    put("rowboat", way, WATER_AT, 1.0, house.id);
                }
            }
            _ => {}
        }
    }
    // On the stubble, once all of the wheat is in.
    for field in town.fields.iter().filter(|field| field.crop == Crop::Wheat && field.wide >= 3 && field.deep >= 3) {
        let share = field_view::grazed(field, clock);
        if share <= 0.0 {
            continue;
        }
        let half = field.slab().half - vec2(45.0, 45.0);
        let many = (field.wide * field.deep / 9).clamp(1, 5);
        for k in 0..many {
            let id = field.id * 16 + k;
            let at = |salt: u32| vec2(half.x * either(id, salt), half.y * either(id, salt + 1));
            let (from, step) = (at(85), at(87) * 0.35);
            let to = vec2((from.x + step.x).clamp(-half.x, half.x), (from.y + step.y).clamp(-half.y, half.y));
            let (along, front) = (field.slab().along, field.front());
            let place = |at: Vec2| field.at + along * at.x + front * at.y;
            let name = if k == 3 { "cow" } else { "sheep" };
            if from.distance(to) > 8.0 {
                put(name, grazes(clock, id, place(from), place(to)), 3.0, share, field.id);
            }
        }
    }
    let Some(line) = town.river.line() else { return all };
    let works: Vec<Vec2> = (town.houses.iter())
        .filter(|house| matches!(house.kind, Kind::Watermill | Kind::Fishery))
        .map(|house| house.at)
        .collect();
    for k in 0..(line.length() / SWANS) as u32 {
        let along = (k as f32 + 0.5) * SWANS + 200.0 * either(k, 89);
        // Clear of a wheel and of a boat.
        if works.iter().any(|works| works.distance(line.at(along).0) < WATER + ROWS + SWIMS) {
            continue;
        }
        // The second of a pair is behind the first.
        for (n, lag) in [0.0, 60.0].into_iter().enumerate().take(if chance(k, 90) < 0.6 { 2 } else { 1 }) {
            if let Some(way) = swims(town, k, along - lag, 0.0, (SWIMS, 42.0), 0.11) {
                put("swan", way, WATER_AT, if n == 0 { 1.0 } else { 0.9 }, k);
            }
        }
    }
    all
}

pub fn draw(town: &Town, d: &mut DrawList) {
    let mut all = creatures(town);
    // Those of one mesh are drawn at once.
    all.sort_by_key(|creature| creature.name);
    for Creature { name, at, turn, scale, by } in all {
        let solid = d.solid(name, at).turn(turn).scale(scale);
        let solid = if at.z == WATER_AT { solid.no_shadow() } else { solid };
        solid.tag("creature", by);
    }
}
