//! The river: where it runs, what it keeps off, and where a road that crosses it has a
//! bridge. A bridge is no thing of its own: it is there while a road goes over.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::Line;
use crate::ground::{Slab, from_middle, grown};
use crate::roads::{Plan, Refusal, Road, RoadSize, Way};
use crate::view::green_edge;

/// From bank to bank.
pub const WATER: f32 = 210.0;
/// From the water to where a road can end or meet another. It is so much that a road of
/// any size can go on from there, with its round end clear of the water.
const SHORE: f32 = 110.0;
/// From the water to the nearest side of a road that does not cross.
const BANK: f32 = 24.0;
/// The most a road that crosses goes along the river, as the cosine between them: it is
/// at more than 50 degrees to it.
const SLANT: f32 = 0.64;
/// How far a bridge goes on past the water at each end.
const FOOT: f32 = 34.0;
/// How long a piece of a bridge's wall is.
pub const PIECE: f32 = 72.0;
const STEP: f32 = 90.0;

/// How it runs, from past one edge of the green to past another, if there is one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct River(Option<Line>);

/// The stretch of a road that is over the water, by how far along the road it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bridge {
    pub from: f32,
    pub to: f32,
}

impl River {
    /// One that winds over the green and is near none of what stands on `kept`.
    pub fn new(kept: &[Slab], rng: &mut Rng) -> River {
        let mut far = rng.range_f32(600.0, 850.0);
        loop {
            let out = Vec2::from_angle(rng.range_f32(0.0, TAU));
            let along = out.perpendicular();
            let (one, other) = (rng.range_f32(0.0, TAU), rng.range_f32(0.0, TAU));
            let at = |k: i32| {
                let t = k as f32 * STEP;
                let sway = 120.0 * trig::sin(t / 560.0 + one) + 45.0 * trig::sin(t / 260.0 + other);
                out * (far + sway) + along * t
            };
            // From where it is nearest the middle, both ways to the edge, and on, so that
            // both its banks are past it.
            let reach = |way: i32| (0..80).find(|&k| from_middle(at(way * k)) > green_edge(at(way * k))).unwrap_or(80) + 2;
            let (low, high) = (-reach(-1), reach(1));
            let river = River(Some(Line((low..=high).map(at).collect())));
            let clear = kept.iter().flat_map(Slab::corners).all(|corner| river.off(corner) > WATER / 2.0 + 110.0);
            if clear && high - low > 20 {
                return river;
            }
            far += 25.0;
        }
    }

    pub fn line(&self) -> Option<&Line> {
        self.0.as_ref()
    }

    /// How far a place is from the middle of it.
    pub fn off(&self, place: Vec2) -> f32 {
        self.line().map_or(f32::INFINITY, |line| line.off(place))
    }

    /// The ground it has, with `more` on either side.
    pub fn slabs(&self, more: f32) -> Vec<Slab> {
        self.line().map_or(Vec::new(), |line| line.slabs(WATER + 2.0 * more, [0.0; 2]))
    }

    pub fn wets(&self, slab: &Slab) -> bool {
        self.slabs(0.0).iter().any(|water| water.near(slab) && water.overlaps(slab))
    }

    /// Why a road cannot be laid for the water, among the `roads` that are there: it ends
    /// by it, runs along it, crosses it at too great a slant, or meets another over it.
    pub fn refuses(&self, plan: &Plan, roads: &[Road]) -> Option<Refusal> {
        let river = self.line()?;
        let line = plan.curve.line();
        let half = plan.width / 2.0;
        let near = WATER / 2.0 + SHORE.max(BANK + half);
        if [line.from(), line.to()].iter().any(|&end| river.off(end) < near) {
            return Some(Refusal::InWater);
        }
        let crossings = line.crossings(river);
        let slanted = |&(_, on, far): &(Vec2, f32, f32)| line.at(on).1.dot(river.at(far).1).abs() > SLANT;
        if crossings.iter().any(slanted) {
            return Some(Refusal::AlongWater);
        }
        if plan.cuts.iter().any(|cut| river.off(cut.at) < WATER / 2.0) {
            return Some(Refusal::Close);
        }
        // Near the water it is only on its way over, and meets no other.
        let over = near / (1.0 - SLANT * SLANT).sqrt() + 40.0;
        let long = line.length();
        let count = (long / 25.0).ceil() as u32;
        let strays = (0..=count).map(|k| long * k as f32 / count as f32).any(|along| {
            river.off(line.at(along).0) < near && crossings.iter().all(|(_, on, _)| (along - on).abs() > over)
        });
        if strays || plan.cuts.iter().any(|cut| river.off(cut.at) < near) {
            return Some(Refusal::NearWater);
        }
        // Two bridges that begin at one place do not run into one another.
        let wet = |line: &Line, width: f32| -> Vec<Vec2> {
            let bridges = self.bridges(line, width);
            let edges = bridges.iter().flat_map(|bridge| bridge.edges(line, width)).flatten();
            edges.filter(|&at| river.off(at) < WATER / 2.0 + 10.0).collect()
        };
        let on = |edges: &[Vec2], line: &Line, half: f32| edges.iter().any(|&at| line.off(at) < half - 3.0);
        let edges = wet(&line, plan.width);
        let meets = roads.iter().any(|road| {
            let other = road.line();
            // Most are nowhere near, and that is quicker to tell.
            let by = half + road.width / 2.0;
            let far = !grown(line.bounds(), by).overlaps(other.bounds()) || line.apart(&other) >= by;
            !far && (on(&edges, &other, road.width / 2.0) || on(&wet(&other, road.width), &line, half))
        });
        meets.then_some(Refusal::Close)
    }

    /// The bridges of a road that goes along `line`: each as long as any of the road is
    /// over the water, and its foot on either bank.
    pub fn bridges(&self, line: &Line, width: f32) -> Vec<Bridge> {
        let Some(river) = self.line() else { return Vec::new() };
        let long = line.length();
        let mut bridges: Vec<Bridge> = Vec::new();
        for (_, on, far) in line.crossings(river) {
            // Only the river near by is looked at.
            let at = (far / STEP) as usize;
            let near = Line(river.0[at.saturating_sub(6)..(at + 7).min(river.0.len())].to_vec());
            let dry = |along: f32| {
                let (at, way) = line.at(along);
                let aside = way.perpendicular() * (width / 2.0);
                [at, at + aside, at - aside].iter().all(|&at| near.off(at) >= WATER / 2.0)
            };
            let end = |way: f32| {
                let mut along = on;
                while (0.0..=long).contains(&along) && !dry(along) {
                    along += way * 6.0;
                }
                (along + way * FOOT).clamp(0.0, long)
            };
            let bridge = Bridge { from: end(-1.0), to: end(1.0) };
            match bridges.last_mut() {
                Some(last) if last.to >= bridge.from => last.to = last.to.max(bridge.to),
                _ => bridges.push(bridge),
            }
        }
        bridges
    }

    /// The walls of every bridge, each by the ends of its pieces, with the water on the
    /// side that is to the right of the way they go. There is none where another road
    /// comes onto the bridge.
    pub fn walls(&self, roads: &[Way]) -> Vec<(RoadSize, Vec<Vec2>)> {
        let mut walls = Vec::new();
        for (k, road) in roads.iter().enumerate() {
            for bridge in self.bridges(&road.line, road.width) {
                let middle = road.line.at((bridge.from + bridge.to) / 2.0).0;
                let reach = bridge.to - bridge.from + road.width;
                let others: Vec<&Way> = (roads.iter().enumerate())
                    .filter(|(other, way)| *other != k && way.line.off(middle) < reach + way.width / 2.0)
                    .map(|(_, way)| way)
                    .collect();
                let clear = |at: &Vec2| others.iter().all(|way| way.line.off(*at) > way.width / 2.0 + 5.0);
                for edge in bridge.edges(&road.line, road.width + 2.0) {
                    for run in edge.split(|at| !clear(at)).filter(|run| run.len() > 4) {
                        let run = Line(run.to_vec());
                        let count = (run.length() / PIECE).round().max(1.0) as u32;
                        let joint = |k: u32| run.at(run.length() * k as f32 / count as f32).0;
                        walls.push((road.size, (0..=count).map(joint).collect()));
                    }
                }
            }
        }
        walls
    }

    /// The ground that bridges take from what stands beside a road, whose doors their
    /// walls would shut.
    pub fn feet(&self, roads: &[Way], more: f32) -> Vec<Slab> {
        let feet = |road: &Way| -> Vec<Slab> {
            let bridges = self.bridges(&road.line, road.width);
            let part = |bridge: &Bridge| {
                let count = ((bridge.to - bridge.from) / 40.0).ceil() as u32;
                let place = |k: u32| road.line.at(bridge.from + (bridge.to - bridge.from) * k as f32 / count as f32).0;
                Line((0..=count).map(place).collect()).slabs(road.width + 2.0 * more, [0.0; 2])
            };
            bridges.iter().flat_map(part).collect()
        };
        roads.iter().flat_map(feet).collect()
    }
}

impl Bridge {
    /// Places along its two sides, the one to the right first, each with the water on
    /// the right of the way it goes.
    fn edges(&self, line: &Line, width: f32) -> [Vec<Vec2>; 2] {
        let count = ((self.to - self.from) / 6.0).ceil().max(1.0) as u32;
        let side = |side: f32| -> Vec<Vec2> {
            let place = |k: u32| {
                let (at, way) = line.at(self.from + (self.to - self.from) * k as f32 / count as f32);
                at + way.perpendicular() * (side * width / 2.0)
            };
            (0..=count).map(place).collect()
        };
        let mut left = side(-1.0);
        left.reverse();
        [side(1.0), left]
    }
}
