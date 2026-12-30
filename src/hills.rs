//! The hills: crags in ridges, where nothing is built and roads go round. A quarry is cut
//! into the foot of one, and a windmill near them has more wind.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ground::{Slab, from_middle};
use crate::roads::{Plan, Refusal, Road};
use crate::town::HOUSE_REACH;

/// How far the foot of one goes from its middle, at a scale of 1.
const FOOT: f32 = 190.0;
/// How many shapes of them there are.
pub const SHAPES: u32 = 4;
/// The room between the foot of one and a road.
const ROOM: f32 = 8.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hill {
    pub at: Vec2,
    pub shape: u32,
    pub turn: f32,
    pub scale: f32,
}

impl Hill {
    pub fn reach(&self) -> f32 {
        FOOT * self.scale
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hills(pub Vec<Hill>);

impl Hills {
    /// A few ridges, clear of the middle of the green and of `keeps_off`.
    pub fn new(keeps_off: impl Fn(Vec2) -> f32, rng: &mut Rng) -> Hills {
        let mut hills: Vec<Hill> = Vec::new();
        let ridges = 2 + rng.index(2);
        let mut made = 0;
        for _ in 0..80 {
            if made == ridges {
                break;
            }
            let out = Vec2::from_angle(rng.range_f32(0.0, TAU));
            let far = rng.range_f32(1250.0, 2150.0);
            let mut way = out.angle() + PI / 2.0 + rng.range_f32(-0.7, 0.7);
            let bends = rng.range_f32(-0.35, 0.35);
            let count = 3 + rng.index(4);
            let mut at = out * far;
            let mut ridge: Vec<Hill> = Vec::new();
            for k in 0..count {
                // Highest in its middle.
                let middle = 1.0 - ((k as f32 + 0.5) / count as f32 - 0.5).abs();
                let scale = (0.62 + 0.75 * middle) * rng.range_f32(0.85, 1.1);
                let hill = Hill {
                    at,
                    shape: rng.index(SHAPES as usize) as u32,
                    turn: rng.range_f32(0.0, TAU),
                    scale,
                };
                let clear = keeps_off(at) > hill.reach() + 60.0
                    && at.length() > 980.0 + hill.reach()
                    && from_middle(at) < HOUSE_REACH + 40.0
                    && hills.iter().all(|other| other.at.distance(at) > other.reach() + hill.reach() + 320.0);
                if clear {
                    ridge.push(hill);
                }
                way += bends;
                at += Vec2::from_angle(way) * (FOOT * scale * 1.02);
            }
            if ridge.len() > 1 {
                hills.append(&mut ridge);
                made += 1;
            }
        }
        Hills(hills)
    }

    /// How far a place is from the foot of the nearest, below nought within it.
    pub fn off(&self, place: Vec2) -> f32 {
        self.0.iter().fold(f32::INFINITY, |least, hill| least.min(hill.at.distance(place) - hill.reach()))
    }

    /// Whether any of `slab` is on one.
    pub fn hold(&self, slab: &Slab) -> bool {
        self.0.iter().any(|hill| {
            let to = hill.at - slab.at;
            let (x, y) = (to.dot(slab.along).abs(), to.dot(slab.along.perpendicular()).abs());
            vec2((x - slab.half.x).max(0.0), (y - slab.half.y).max(0.0)).length() < hill.reach()
        })
    }

    /// Slabs that cover them, for what is laid out by those.
    pub fn slabs(&self, more: f32) -> Vec<Slab> {
        let turned = |hill: &Hill, k: u32| Slab {
            at: hill.at,
            along: Vec2::from_angle(k as f32 * PI / 6.0),
            half: vec2(1.0, 0.27) * (hill.reach() + more),
        };
        self.0.iter().flat_map(|hill| (0..6).map(move |k| turned(hill, k))).collect()
    }

    pub fn refuses(&self, plan: &Plan) -> Option<Refusal> {
        let line = plan.curve.line();
        let near = |hill: &Hill| line.off(hill.at) < hill.reach() + plan.width / 2.0 + ROOM;
        self.0.iter().any(near).then_some(Refusal::OnHill)
    }

    /// The foot of the hill nearest `place`: where it is and the way out from it.
    pub fn foot_by(&self, place: Vec2) -> Option<(Vec2, Vec2)> {
        let hill = self.0.iter().min_by(|a, b| {
            let off = |hill: &Hill| hill.at.distance(place) - hill.reach();
            off(a).total_cmp(&off(b))
        })?;
        let out = (place - hill.at).normalized();
        let out = if out == Vec2::ZERO { vec2(0.0, 1.0) } else { out };
        Some((hill.at + out * hill.reach(), out))
    }
}

/// Whether a track from a door to its road, less its end there, is clear of every road.
pub fn is_clear_of(roads: &[Road], track: &Slab) -> bool {
    let hits = |road: &Road| road.footing(roads, 0.0).iter().any(|slab| slab.near(track) && slab.overlaps(track));
    !roads.iter().any(hits)
}
