//! How roads are drawn, and the road that is being drawn. A road is a strip of ink
//! with a narrower strip of its own color on it. All the ink is drawn before any of
//! the color, so where roads meet, at any angle, the ink is only round the outside.

use engine::prelude::*;

use crate::build::Build;
use crate::curve::Line;
use crate::ground::{Slab, from_middle, grown};
use crate::needs::{Building, Walks};
use crate::river::{PIECE, WATER};
use crate::roads::{RoadSize, Way, ways};
use crate::site::{Site, Unfit};
use crate::town::{GROWING, House, Town};
use crate::view::{KEYS, casing, chance, either, fill, green_edge, green_rim};
use crate::{CANVAS, Tuning, World, house_view, ledger};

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
/// The heights of the river's ink, its shallows, its water and the waves on it: under
/// those of roads, which go over it.
const RIVER_AT: [f32; 4] = [0.08, 0.13, 0.18, 0.22];
const SHALLOWS: Color = Color::hex(0xa9_c4_c4);
const DEEP: Color = Color::hex(0x8f_b2_bb);
/// What is as the page is once the sun is on it.
const PAGE_LIT: Color = Color::hex(0xed_df_ba);
const GHOST_AT: f32 = 3.0;

const SOUND_ROAD: Color = Color::hex(0x3f_4a_78);
/// How much of the ground the wash over a road that is drawn hides, of 255.
const WASH: u8 = 115;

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

/// The places a road is drawn through: along its line, but for a hand's stray, which
/// goes by how far along they are, so that it is the same wherever the road is cut.
fn hand_drawn(road: &Way) -> Vec<Vec2> {
    let long = road.line.length();
    let knots = (long / STRETCH).round().max(1.0);
    let knot = |k: f32| {
        if k <= 0.0 || k >= knots { 0.0 } else { either(road.id, 40 + k as u32) * STRAY }
    };
    let stray = |far: f32| {
        let place = far / long * knots;
        let (low, part) = (place.floor(), place - place.floor());
        knot(low) * (1.0 - part) + knot(low + 1.0) * part
    };
    let mut points = vec![road.line.from()];
    let mut before = 0.0;
    for (a, b) in road.line.steps() {
        let (step, aside) = (a.distance(b), (b - a).normalized().perpendicular());
        let parts = (step / STRETCH).round().max(1.0) as u32;
        for k in 1..=parts {
            let far = step * k as f32 / parts as f32;
            points.push(a + (b - a) * (k as f32 / parts as f32) + aside * stray(before + far));
        }
        before += step;
    }
    points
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

/// The river, and at the sides of the roads that go over it what makes them bridges.
pub fn draw_river(town: &Town, ink_unit: f32, d: &mut DrawList) {
    let Some(river) = town.river.line() else { return };
    let ink = 2.0 * INK.max(INK_PIXELS * ink_unit);
    let bends = &river.0;
    let roads = ways(&town.roads);
    let widths = [WATER + ink, WATER, WATER - 44.0];
    for ((wide, top), color) in widths.into_iter().zip(RIVER_AT).zip([casing(), SHALLOWS, DEEP]) {
        strip(bends, wide, top, color, RIVER, d);
    }
    mouths(river, d);
    let every = 118.0;
    for k in 0..(river.length() / every) as u32 {
        let (at, way) = river.at(every * (k as f32 + 0.5) + 30.0 * either(RIVER, 200 + k));
        let at = at + way.perpendicular() * (either(RIVER, 400 + k) * (WATER / 2.0 - 62.0));
        // Ink is seen through what lies close over it: none is under a bridge.
        let under = |road: &Way| road.line.off(at) < road.width / 2.0 + 51.0;
        if roads.iter().any(under) || from_middle(at) > green_edge(at) - 60.0 {
            continue;
        }
        // They go to and fro a little with the wind.
        let at = at + way * (9.0 * trig::sin(town.wind + chance(RIVER, k) * std::f32::consts::TAU));
        d.solid("marks_river", at.at_height(RIVER_AT[3]))
            .turn(way.angle())
            .no_shadow()
            .tag("river", k);
    }
    for (k, (size, joints)) in town.river.walls(&roads).into_iter().enumerate() {
        let name = if size == RoadSize::Path { "rail" } else { "parapet" };
        for ends in joints.windows(2) {
            let along = ends[1] - ends[0];
            d.solid(name, ((ends[0] + ends[1]) * 0.5).at_height(0.3))
                .turn(along.angle())
                .scale(along.length() / PIECE)
                .tag("bridge", k as u32);
        }
    }
}

/// The page beyond the green, laid over the ends of the river, so that it stops where
/// the green does.
fn mouths(river: &Line, d: &mut DrawList) {
    const OVER: f32 = 560.0;
    let rim: Vec<Vec2> = green_rim().collect();
    let count = rim.len();
    let way = |k: usize| (rim[(k + 1) % count] - rim[k % count]).normalized();
    // On past a corner where the green is no wider for it.
    let past = |k: usize| if way(k + count - 1).perpendicular().dot(way(k)) > 0.0 { OVER / 2.0 } else { 0.0 };
    for k in 0..count {
        let (from, to) = (rim[k], rim[(k + 1) % count]);
        let near = |end: Vec2| Line(vec![from, to]).off(end) < OVER;
        if !near(river.from()) && !near(river.to()) {
            continue;
        }
        let out = way(k).perpendicular() * (-OVER / 2.0);
        let slab = Slab::between(from + out - way(k) * past(k), to + out + way(k) * past(k + 1), OVER);
        d.block(slab.at.at_height(RIVER_AT[2] - 0.08), vec3(slab.half.x * 2.0, OVER, 0.2), PAGE_LIT)
            .turn(slab.along.angle())
            .no_shadow()
            .tag("page", k as u32);
    }
}

/// What the chances of the river's waves go by.
const RIVER: u32 = 7;

pub fn draw(town: &Town, ink_unit: f32, d: &mut DrawList) {
    let ink = INK.max(INK_PIXELS * ink_unit);
    // Whole, and not in the pieces others cut them to, so that a road stays as it is
    // drawn when another meets it.
    let whole = ways(&town.roads);
    let lines: Vec<(&Way, Vec<Vec2>)> = whole.iter().map(|road| (road, hand_drawn(road))).collect();
    let ends = |name: &'static str, road: &Way, wide: f32, top: f32, d: &mut DrawList| {
        for end in [road.line.from(), road.line.to()] {
            // One on the side of another is under it, and its round would show beyond.
            let under = whole.iter().any(|other| {
                let line = &other.line;
                other.width >= road.width
                    && end != line.from()
                    && end != line.to()
                    && grown(line.bounds(), 1.0).contains(end)
                    && line.off(end) < 0.5
            });
            if under {
                continue;
            }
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
        for road in whole.iter().filter(|road| road.size == size) {
            // The others that can go over it, and how near them no mark is.
            let over: Vec<(&Way, f32, Rect)> = (whole.iter())
                .filter(|other| other.id != road.id && other.size >= size)
                .map(|other| {
                    let near = other.width / 2.0 + look.marks_every * 0.6;
                    (other, near, grown(other.line.bounds(), near))
                })
                .collect();
            let long = road.line.length();
            let count = (long / look.marks_every) as u32;
            for k in 0..count {
                let far = long * (k as f32 + 0.5) / count as f32;
                let (at, way) = road.line.at(far);
                // They are flat sheets, and as long as this. On a tight bend the ends of
                // a path's are off it, and a street's are over one another.
                let sheet = look.marks_every / 2.0;
                let turn = road.line.at(far - sheet).1.dot(road.line.at(far + sheet).1);
                let left_out = match size {
                    RoadSize::Path => turn < 0.7,
                    RoadSize::Lane => false,
                    RoadSize::Street => turn < 0.945 && k % 2 == 1,
                };
                // None where another road goes over it, which a smaller one does not.
                let crossed = (over.iter())
                    .any(|(other, near, bounds)| bounds.contains(at) && other.line.off(at) < *near);
                if crossed || left_out {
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

/// Red glass round a house that would go.
fn doom(house: &House, d: &mut DrawList) {
    let slab = house.slab().grown(6.0);
    let size = (slab.half * 2.0).at_height(house.kind.high() * house.scale);
    d.block(slab.at.at_height(size.z / 2.0), size, KEYS)
        .turn(slab.along.angle())
        .glass(0.4)
        .tag("doomed", house.id);
}

/// The road that is drawn, or the one that would go: a wash of color with a line round
/// it, over the houses that hide it. One sheet, since many in a row would show where
/// they meet at a bend.
pub fn draw_outline(world: &World, camera: &Camera3, d: &mut DrawList) {
    let (build, town) = (&world.build, &world.town);
    if let Some(plan) = build.plan(town, &world.tuning) {
        let color = if plan.refusal.is_some() { KEYS } else { SOUND_ROAD };
        if plan.curve.from != plan.curve.to {
            outline(&around(&plan.curve.line(), plan.width, plan.round), color, camera, d);
        }
    } else if let Some((at, width)) = build.start(town, &world.tuning) {
        let dot = Line(vec![at, at + vec2(0.01, 0.0)]);
        outline(&around(&dot, width, [true, true]), SOUND_ROAD, camera, d);
    }
    if let Some(road) = build.doomed(town).and_then(|id| town.roads.iter().find(|road| road.id == id)) {
        outline(&around(&road.line(), road.width, road.round(&town.roads)), KEYS, camera, d);
    }
    if let Some(house) = build.doomed_building(town) {
        outline(&house.slab().corners(), KEYS, camera, d);
    }
    if let Some(field) = build.doomed_field(town).and_then(|id| town.fields.iter().find(|field| field.id == id)) {
        outline(&field.slab().corners(), KEYS, camera, d);
    }
    if let Some(patch) = build.shown_patch(town, &world.tuning) {
        let color = if patch.unfit.is_some() { KEYS } else { SOUND_ROAD };
        outline(&patch.field.slab().corners(), color, camera, d);
        if patch.unfit != Some(Unfit::NoRoad) {
            outline(&patch.field.track().corners(), color, camera, d);
        }
    }
}

/// The ground a building would take, and how far along the roads people walk to it.
pub fn draw_site(world: &World, site: &Site, camera: &Camera3, d: &mut DrawList) {
    let [a, b, c, e] = site.house.slab().corners();
    if site.unfit.is_some() {
        outline(&[a, b, c, e], KEYS, camera, d);
    } else {
        draw_reach(world, &site.house, camera, d);
        // No wash, which would hide the building in it.
        trail(&[a, b, c, e, a], 1.6, SOUND_ROAD, camera, d);
        if let Some(track) = site.house.track() {
            outline(&track.corners(), SOUND_ROAD, camera, d);
        }
    }
}

/// How far along the roads people walk to a building.
pub fn draw_reach(world: &World, house: &House, camera: &Camera3, d: &mut DrawList) {
    let Some(building) = Building::of(house.kind) else {
        return;
    };
    let walks = Walks::new(&world.town.roads, &world.tuning);
    let Some(door) = walks.door(house) else {
        return;
    };
    for walk in walks.within(door, world.tuning.building(building).reach) {
        trail(&walk, 4.0, ledger::color(building.gives()).with_alpha(210), camera, d);
    }
}

/// The points round a strip of road, whose open ends are round.
fn around(line: &Line, width: f32, open: [bool; 2]) -> Vec<Vec2> {
    let (long, half) = (line.length(), width / 2.0);
    // By steps, for a part of it can be behind the camera.
    let count = (long / 40.0).ceil().max(1.0) as u32;
    let mut points = Vec::new();
    for (side, open) in [(1.0, open[1]), (-1.0, open[0])] {
        for k in 0..=count {
            let far = long * k as f32 / count as f32;
            let (at, way) = line.at(if side > 0.0 { far } else { long - far });
            points.push(at - way.perpendicular() * (half * side));
        }
        if open {
            let (at, way) = line.at(if side > 0.0 { long } else { 0.0 });
            for k in 1..12 {
                let (sin, cos) = trig::sin_cos(std::f32::consts::PI * (k as f32 / 12.0));
                points.push(at + way * (half * sin * side) - way.perpendicular() * (half * cos * side));
            }
        }
    }
    points
}

/// `color` laid thinly on the ground within `points`, what of it is before the camera.
fn wash(points: &[Vec2], color: Color, camera: &Camera3, d: &mut DrawList) {
    let ahead = camera.at - camera.from;
    let depth = |at: Vec2| (at.at_height(GHOST_AT) - camera.from).dot(ahead) / ahead.length() - 60.0;
    let mut kept = Vec::new();
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (from, to) = (depth(a), depth(b));
        if from >= 0.0 {
            kept.push(a);
        }
        if (from < 0.0) != (to < 0.0) {
            kept.push(a + (b - a) * (from / (from - to)));
        }
    }
    let on = |at: &Vec2| camera.project(at.at_height(GHOST_AT), CANVAS);
    let seen: Vec<Vec2> = kept.iter().filter_map(on).collect();
    d.polygon(&seen, color.with_alpha(WASH)).tag("ghost", 0);
}

/// A wash within `points` of the ground and a line round them, where the camera has
/// them.
fn outline(points: &[Vec2], color: Color, camera: &Camera3, d: &mut DrawList) {
    wash(points, color, camera, d);
    let closed: Vec<Vec2> = points.iter().chain(points.first()).copied().collect();
    trail(&closed, 1.2, color, camera, d);
}

/// A line along places on the ground, where the camera has them.
fn trail(points: &[Vec2], wide: f32, color: Color, camera: &Camera3, d: &mut DrawList) {
    let near = |at: &Vec2| at.x.abs() < 4000.0 && at.y.abs() < 4000.0;
    let mut runs: Vec<Vec<Vec2>> = vec![Vec::new()];
    for point in points {
        match camera.project(point.at_height(GHOST_AT), CANVAS).filter(near) {
            Some(at) => runs.last_mut().expect("begun with one").push(at),
            None => runs.push(Vec::new()),
        }
    }
    for run in runs.iter().filter(|run| run.len() > 1) {
        d.stroke(run, wide, color).tag("outline", 0);
    }
}

/// What the player's hand is about to do, but for the road itself: the ends of the one
/// that is drawn, and the houses that would go.
pub fn draw_hand(world: &World, build: &Build, tuning: &Tuning, d: &mut DrawList) {
    let town = &world.town;
    let dot = |at: Vec2, wide: f32, d: &mut DrawList| {
        d.solid("end_ghost", at.at_height(GHOST_AT + 0.6))
            .scale(wide / 200.0)
            .glass(0.6)
            .tag("ghost", 1);
    };
    if let Some(plan) = build.plan(town, tuning) {
        if plan.refusal.is_none() {
            for house in town.in_the_way(&plan) {
                doom(house, d);
            }
        }
        dot(plan.curve.from, plan.width * 0.4, d);
        dot(plan.curve.to, plan.width * 0.4, d);
    }
    if let Some((at, width)) = build.start(town, tuning) {
        dot(at, width, d);
    }
    if let Some(site) = build.shown_site(town, tuning) {
        if site.unfit.is_none() {
            for house in town.houses.iter().filter(|house| site.gone.contains(&house.id)) {
                doom(house, d);
            }
            let stood = House {
                age: GROWING,
                ..site.house
            };
            house_view::draw_houses(&[stood], town.wind, d);
        } else {
            doom(&site.house, d);
        }
    }
    if let Some(house) = build.doomed_building(town) {
        doom(house, d);
    }
    if let Some(road) = build.doomed(town).and_then(|id| town.roads.iter().find(|road| road.id == id)) {
        for house in town.left_by(road.id) {
            doom(house, d);
        }
    }
    if let Some(patch) = build.shown_patch(town, &world.tuning).filter(|patch| patch.unfit.is_none()) {
        for house in town.houses.iter().filter(|house| patch.gone.contains(&house.id)) {
            doom(house, d);
        }
    }
}
