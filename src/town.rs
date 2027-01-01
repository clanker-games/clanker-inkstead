//! What stands: the roads, the houses along them and the trees, as plain data in the
//! state, and how houses come. How each is drawn is `view.rs`.
//!
//! The player draws roads and places a few buildings, and never a house. A house comes
//! by itself, one at a time, to a free plot beside a road that a well is in reach of,
//! with its front to it. Its families come one by one as their needs are met (`needs.rs`),
//! and stay: no more come to a house that lacks something, and those in it pay less gold
//! (`purse.rs`). That they leave when their needs are not met is a switch of the tuning,
//! `leaving`, which is off until the bad things are built.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::Line;
use crate::fields::{Field, Patch};
use crate::hills::Hills;
use crate::ground::{Slab, from_middle, grown};
use crate::homes::{DEEP, DEEP_WING, FRONTS, Kind, Room, Side};
use crate::needs::{Building, Door, Met, Need, Rank, Reach, Supply, Walks, Wants, better, families, supply};
use crate::purse::Purse;
use crate::roads::{self, LEAST, Plan, ROAD_REACH, Road, RoadSize, Way};
use crate::river::{River, WATER};
use crate::site::Site;
use crate::view::chance;
use crate::{Event, RoadTuning, Tuning};

/// How far from the middle of the green a corner of a house can be, and a tree.
pub const HOUSE_REACH: f32 = 2330.0;

/// The grass between a road's side and a house's eaves.
pub const VERGE: f32 = 10.0;
/// How wide the way is to a door or a field that is off its road.
pub const TRACK: f32 = 40.0;
/// How much nearer two houses' eaves can be than they are: a street's are crowded.
pub const CROWDED: f32 = 8.0;
/// How much farther than in a straight row a door can be from a road that bends.
const BACK: f32 = 24.0;
/// How far apart the places along a road are that are tried for a house.
const TRY: f32 = 12.0;

/// What a house's age comes to, from its first line to the last of its color, in
/// `build_time` seconds of `tuning.toml`.
pub const GROWING: u32 = 3600;
/// The part of it that a floor more takes.
pub const RAISING: u32 = 2400;
/// The steps from one sharing out of what the buildings give to the next.
const SHARE: u32 = 30;
/// The steps it is told for that the town is a village or a town.
const NEWS: u32 = 720;
/// The seconds from one look for free ground to the next in a town that has none.
const LOOK_AGAIN: f32 = 20.0;

/// A house: its foot, and the way its front faces, in radians from +y.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub id: u32,
    pub kind: Kind,
    pub at: Vec2,
    pub facing: f32,
    /// Of one that stands off its road, by the river or a hill, where its way meets it.
    pub gate: Option<Vec2>,
    /// How large it is, near 1.
    pub scale: f32,
    /// How far it is built, up to [`GROWING`]. In a save it has a name of its own, since in
    /// those of the first release `age` was in steps: a house of theirs is whole.
    #[serde(rename = "built", default = "whole")]
    pub age: u32,
    /// The families that live in it.
    pub families: u32,
    /// The needs that were met when they were last shared out.
    pub met: Met,
    /// Of each need, the id of the building it was met by, or 0.
    pub by: [u32; 5],
    /// How many kinds of comfort are in its reach.
    pub comforts: u32,
    /// The steps since its last change, or since its needs were met otherwise. Below
    /// nought its families have some patience left.
    pub since: i32,
    /// With all it needs and room for a family more, what there is too little of for it.
    pub held: Option<Need>,
    /// What the player paid for it, and when, by the town's clock.
    #[serde(default)]
    pub paid: u32,
    #[serde(default)]
    pub placed: u32,
}

fn whole() -> u32 {
    GROWING
}

impl House {
    pub fn new(id: u32, kind: Kind, at: Vec2) -> House {
        House {
            id,
            kind,
            at,
            facing: 0.0,
            gate: None,
            scale: 1.0,
            age: 0,
            families: 0,
            met: Met::default(),
            by: [0; 5],
            comforts: 0,
            since: 0,
            held: None,
            paid: 0,
            placed: 0,
        }
    }

    /// Whether it is a building that gives nothing yet, since it is still being built.
    pub fn is_begun(&self) -> bool {
        self.age < GROWING && Building::of(self.kind).is_some()
    }

    /// A place on the road before its door.
    pub fn door(&self) -> Vec2 {
        self.gate.unwrap_or_else(|| self.at + self.front() * (self.slab().half.y + VERGE + 20.0))
    }

    /// The way from its front to its road, of one that is off it.
    pub fn track(&self) -> Option<Slab> {
        let front = self.at + self.front() * self.slab().half.y;
        self.gate.map(|gate| Slab::between(front, gate, TRACK))
    }

    /// What it covers less a strip at its back, which at the river may be over the water.
    pub fn dry(&self) -> Slab {
        let slab = self.slab();
        let back = if self.gate.is_some() { 17.0 } else { 0.0 };
        Slab {
            at: slab.at + self.front() * back,
            half: vec2(slab.half.x, slab.half.y - back),
            ..slab
        }
    }

    /// The most families that can live in it, by the comforts in its reach too.
    pub fn room(&self) -> u32 {
        match self.kind.room() {
            0 => 0,
            room => room + better(self.comforts),
        }
    }

    /// Has what is shared out to it, and tells how many families that fills it to.
    fn is_given(&mut self, met: Met, by: [u32; 5], comforts: u32, wants: Wants) -> u32 {
        let before = self.met.keeps(self.room(), wants);
        let had = self.met.chapel && self.comforts > 0;
        (self.met, self.by, self.comforts) = (met, by, comforts);
        let keeps = met.keeps(self.room(), wants);
        // A change for the better or the worse takes its time from when it comes.
        if keeps != before || !had && met.chapel && comforts > 0 {
            self.since = 0;
        }
        keeps
    }

    /// How many times as long as another it takes to do a thing, so that a street does
    /// not do it all at once.
    fn pace(&self) -> f32 {
        0.7 + 0.6 * chance(self.id, 60)
    }

    /// The way its front looks.
    pub fn front(&self) -> Vec2 {
        Vec2::from_angle(self.facing + PI / 2.0)
    }

    /// What it covers of the ground, to its eaves.
    pub fn slab(&self) -> Slab {
        Slab {
            at: self.at,
            along: Vec2::from_angle(self.facing),
            half: self.kind.half() * self.scale,
        }
    }

    /// Whether a chapel makes it taller, now or once it is full.
    pub fn wants_chapel(&self) -> bool {
        matches!(self.kind, Kind::Home(home) if home.most > 2 && home.floors < home.most)
    }

    /// How far along the way from `from` to a place on the ground it is met, 0 to 1.
    fn met_by(&self, from: Vec3, to: Vec2) -> Option<f32> {
        let along = Vec2::from_angle(self.facing);
        let turned = |v: Vec2| vec2(v.dot(along), v.dot(self.front())) / self.scale;
        let (from_at, to_at) = (turned(from.ground() - self.at), turned(to - self.at));
        let high = from.z / self.scale;
        let hits = |&(middle, half, top): &(Vec2, Vec2, f32)| {
            let (mut first, mut last) = (0.0_f32, 1.0_f32);
            for (a, b, low, up) in [
                (from_at.x, to_at.x, middle.x - half.x, middle.x + half.x),
                (from_at.y, to_at.y, middle.y - half.y, middle.y + half.y),
                (high, 0.0, 0.0, top),
            ] {
                let by = b - a;
                if by.abs() < 1e-4 {
                    if a < low || a > up {
                        return None;
                    }
                    continue;
                }
                let (one, other) = ((low - a) / by, (up - a) / by);
                first = first.max(one.min(other));
                last = last.min(one.max(other));
            }
            (first <= last).then_some(first)
        };
        self.kind.bulk().iter().filter_map(hits).min_by(f32::total_cmp)
    }

    /// Whether its door is by `road`.
    fn fronts(&self, road: &Road) -> bool {
        self.by(&road.line(), road.width)
    }

    pub fn by(&self, line: &Line, width: f32) -> bool {
        let door = self.door();
        // The slabs of a bend leave slits between them on its outside, and the distance
        // alone does not go square past the ends.
        line.off(door) < width / 2.0 + 24.0
            || line.slabs(width + 48.0, [24.0; 2]).iter().any(|slab| slab.holds(door))
    }

    /// Whether it is of the row on a side of a road, -1 or 1.
    fn in_row(&self, road: &Way, side: f32) -> bool {
        if self.gate.is_some() {
            return false;
        }
        let (on, along) = road.line.nearest(self.at);
        let way = road.line.at(along).1;
        let out = (self.at - on).normalized();
        way.perpendicular().dot(out) * side > 0.0
            && out.dot(self.front()) < -0.97
            && self.by(&road.line, road.width)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub id: u32,
    pub at: Vec2,
    pub turn: f32,
    pub scale: f32,
    /// How light its leaves are: 0, 1 or 2.
    pub tone: u32,
}

/// A free place for a house that nobody comes to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wanting {
    pub at: Vec2,
    /// The way its front would face.
    pub facing: f32,
    /// The first of what it has not in reach, or what there is too little of there.
    pub need: Need,
}

impl Wanting {
    pub fn house(&self) -> House {
        House { facing: self.facing, ..House::new(0, Kind::Tiled, self.at) }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub ids: Ids,
    pub roads: Vec<Road>,
    pub houses: Vec<House>,
    pub trees: Vec<Tree>,
    pub river: River,
    pub hills: Hills,
    pub fields: Vec<Field>,
    /// The families the mills could feed with more grain than the fields bring them, of
    /// those mills that somebody in reach lacks bread by.
    pub hungry: u32,
    /// The houses without bread that no mill is in reach of.
    #[serde(default)]
    pub far_off: u32,
    /// The steps since it was founded.
    pub clock: u32,
    /// The steps to the next house.
    pub wait: u32,
    /// Whether no plot was free, with water in reach of it, when one was last looked for,
    /// and nothing has changed since that would make one so.
    pub full: bool,
    /// What it was for want of.
    pub barren: Option<Need>,
    /// Where that ground is, each place well apart from the others.
    pub wanting: Vec<Wanting>,
    pub rank: Rank,
    /// The steps for which it is still told that the town has grown to that.
    pub news: u32,
    /// The steps to the next sharing out of what the buildings give.
    pub share: u32,
    /// How far round the wind has turned the sails of a mill, in radians.
    pub wind: f32,
    #[serde(default)]
    pub purse: Purse,
}

/// A free plot beside a road: where its front is, the way to its road, and what room
/// a house has there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    /// The middle of its front.
    pub at: Vec2,
    pub to_road: Vec2,
    pub room: Room,
}

impl Plot {
    /// A house of a middling size there.
    fn house(&self) -> House {
        House {
            facing: trimmed(self.to_road.angle() - PI / 2.0),
            ..House::new(0, Kind::Tiled, self.ground(Kind::Tiled.half()).at)
        }
    }

    fn slab(&self) -> Slab {
        self.ground(vec2(self.room.wide, self.room.deep) * 0.5)
    }

    /// The side of it that another of the roads goes by, each a line and its width.
    fn corner(&self, roads: &[(Line, f32)]) -> Option<Side> {
        let along = self.to_road.perpendicular() * -1.0;
        let beside = |side: Side| {
            let aside = self.room.wide / 2.0 + VERGE + 30.0;
            let at = self.at - self.to_road * 60.0 + along * (aside * side.sign());
            roads.iter().any(|(line, width)| line.off(at) < width / 2.0)
        };
        [Side::Left, Side::Right].into_iter().find(|&side| beside(side))
    }

    /// What a house covers that is `half` of so much, with its front on the plot's.
    fn ground(&self, half: Vec2) -> Slab {
        Slab {
            at: self.at - self.to_road * half.y,
            along: self.to_road.perpendicular(),
            half,
        }
    }
}

/// The plot on a side of a road that goes `wide` along it from `low`. Its front is
/// along the road from one of its corners to the other, and clear of what of the road
/// bends toward it between them. Where the road bends so far away from it that the door
/// would not be by the road, there is none.
fn plot_by(road: &Way, side: f32, low: f32, wide: f32) -> Option<Plot> {
    let high = low + wide;
    let ends = [road.line.at(low).0, road.line.at(high).0];
    let out = (ends[1] - ends[0]).normalized().perpendicular() * side;
    let (mut along, mut bulge) = (0.0, 0.0_f32);
    for (a, b) in road.line.steps() {
        along += a.distance(b);
        if (low..high).contains(&along) {
            bulge = bulge.max((b - ends[0]).dot(out));
        }
    }
    let middle = (ends[0] + ends[1]) * 0.5;
    (road.line.off(middle + out * bulge) < BACK).then_some(Plot {
        at: middle + out * (road.width / 2.0 + VERGE + bulge),
        to_road: out * -1.0,
        room: Room {
            wide,
            deep: DEEP,
            size: road.size,
            corner: None,
        },
    })
}

/// The frontages wanted along a side of a road, one after another: a street's are
/// narrow and a path's wide. They go by the road, so that they stay the same as its
/// houses come one by one.
fn wanted(road: &Way, side: f32) -> impl FnMut() -> f32 + use<> {
    let mut rng = Rng::new(u64::from(road.id) * 2 + u64::from(side > 0.0));
    let shares = match road.size {
        RoadSize::Path => [0, 1, 2, 2],
        RoadSize::Lane => [0, 1, 1, 2],
        RoadSize::Street => [0, 0, 1, 2],
    };
    move || FRONTS[shares[rng.index(shares.len())]]
}

/// The parts of a side of a road, from where to where along it, that no road's ground
/// is in.
fn stretches(road: &Way, side: f32, grounds: &[Slab]) -> Vec<(f32, f32)> {
    const STEP: f32 = 6.0;
    // As many strips as are looked at together, with only the ground near them.
    const BLOCK: usize = 12;
    let half = vec2(STEP, DEEP) * 0.5;
    let (mut strips, mut before) = (Vec::new(), 0.0);
    for (a, b) in road.line.steps() {
        let (long, way) = (a.distance(b), (b - a).normalized());
        let out = way.perpendicular() * side;
        // The middle of each, by how far along the road it is.
        while (strips.len() as f32 + 0.5) * STEP < before + long {
            let far = (strips.len() as f32 + 0.5) * STEP - before;
            strips.push(Slab {
                at: a + way * far + out * (road.width / 2.0 + VERGE + half.y),
                along: way,
                half,
            });
        }
        before += long;
    }
    let mut stretches: Vec<(f32, f32)> = Vec::new();
    let mut goes_on = false;
    for (block, strips) in strips.chunks(BLOCK).enumerate() {
        let middle = strips[strips.len() / 2].at;
        let reach = strips.iter().fold(0.0, |most: f32, strip| most.max(strip.at.distance(middle)));
        let reach = reach + half.length();
        let near: Vec<&Slab> = (grounds.iter())
            .filter(|ground| ground.at.distance(middle) < ground.half.length() + reach)
            .collect();
        for (k, strip) in strips.iter().enumerate() {
            let low = (block * BLOCK + k) as f32 * STEP;
            let clear = !near.iter().any(|ground| ground.overlaps(strip));
            match stretches.last_mut() {
                Some(last) if clear && goes_on => last.1 = low + STEP,
                _ if clear => stretches.push((low, low + STEP)),
                _ => {}
            }
            goes_on = clear;
        }
    }
    stretches
}

/// The widest of the frontages that is no more than `wide`.
fn fits(wide: f32) -> Option<f32> {
    FRONTS.into_iter().rev().find(|&front| front <= wide)
}

impl Town {
    /// The hamlet a game begins with: a lane with a row of houses on each side, one plot
    /// left empty, trees behind them, and trees here and there on the rest of the green.
    pub fn hamlet(rng: &mut Rng, tuning: &Tuning) -> Town {
        let mut town = Town {
            ids: Ids::new(),
            roads: Vec::new(),
            houses: Vec::new(),
            trees: Vec::new(),
            river: River::default(),
            hills: Hills::default(),
            fields: Vec::new(),
            hungry: 0,
            far_off: 0,
            clock: 0,
            wait: steps(tuning.house_every),
            full: false,
            barren: None,
            wanting: Vec::new(),
            rank: Rank::Hamlet,
            news: 0,
            share: SHARE,
            wind: 0.0,
            purse: Purse::of(tuning.gold.begins),
        };
        let lane = &tuning.lane;
        let long = (4.0 * (258.0 + lane.gap) + 60.0).clamp(LEAST, 2.0 * ROAD_REACH - 100.0);
        let (from, to) = (vec2(-long / 2.0, 0.0), vec2(long / 2.0, 0.0));
        let plan = roads::plan(&[], RoadSize::Lane, lane.width, from, to);
        roads::lay(&mut town.roads, &mut town.ids, &plan);

        let plots = town.plots(tuning);
        let empty = 5 + rng.index(2);
        for (place, plot) in plots.iter().enumerate() {
            if place != empty {
                let kind = town.choose(plot, rng);
                let id = town.settle(plot, kind, rng);
                if let Some(house) = town.houses.iter_mut().find(|house| house.id == id) {
                    house.age = GROWING;
                    house.families = 1;
                    house.since = -(steps(tuning.patience) as i32);
                }
            }
            let behind = plot.at - plot.to_road * (400.0 + rng.range_f32(-22.0, 22.0));
            town.plant(behind + vec2(89.0 + rng.range_f32(-40.0, 40.0), 0.0), rng);
        }
        for _ in 0..60 {
            let at = vec2(rng.range_f32(-1.0, 1.0), rng.range_f32(-1.0, 1.0)) * HOUSE_REACH;
            let clear = town.trees.iter().all(|tree| tree.at.distance(at) > 170.0);
            if clear && at.length() > 1000.0 && from_middle(at) < HOUSE_REACH - 60.0 {
                town.plant(at, rng);
            }
        }
        if tuning.river {
            let lane = town.roads.iter().flat_map(|road| road.footing(&town.roads, 0.0));
            let kept: Vec<Slab> = town.houses.iter().map(House::slab).chain(lane).collect();
            town.river = River::new(&kept, rng);
            let Town { trees, river, .. } = &mut town;
            trees.retain(|tree| river.off(tree.at) > WATER / 2.0 + 75.0);
        }
        if tuning.hills {
            let river = &town.river;
            town.hills = Hills::new(|at| river.off(at) - WATER / 2.0, rng);
            let Town { trees, hills, .. } = &mut town;
            trees.retain(|tree| hills.off(tree.at) > 50.0);
        }
        town.purse.rate = town.rate_now(tuning);
        town
    }

    /// A road that is planned, with what the river and the hills have against it.
    pub fn over(&self, plan: Plan) -> Plan {
        let land = || self.hills.refuses(&plan).or_else(|| self.river.refuses(&plan, &self.roads));
        Plan {
            refusal: plan.refusal.or_else(land),
            ..plan
        }
    }

    fn plant(&mut self, at: Vec2, rng: &mut Rng) {
        self.trees.push(Tree {
            id: self.ids.next_id(),
            at,
            turn: rng.range_f32(0.0, TAU),
            scale: rng.range_f32(0.85, 1.15),
            tone: rng.index(3) as u32,
        });
    }

    /// Every free plot beside a road, as many as can be built side by side along each
    /// side of it.
    pub fn plots(&self, tuning: &Tuning) -> Vec<Plot> {
        let grounds: Vec<Slab> = (self.roads.iter())
            .flat_map(|road| road.footing(&self.roads, VERGE - 1.5))
            .chain(self.river.slabs(VERGE))
            .chain(self.river.feet(&roads::ways(&self.roads), VERGE + 2.0))
            .chain(self.hills.slabs(VERGE))
            .chain(self.fields.iter().flat_map(|field| [field.slab().grown(VERGE), field.track().grown(4.0)]))
            .chain(self.houses.iter().filter_map(House::track).map(|track| track.grown(4.0)))
            .collect();
        let mut plots = Vec::new();
        // Along the whole of a road, for a road that meets it is in no way of a house on
        // its other side.
        for road in &roads::ways(&self.roads) {
            let gap = tuning.road(road.size).gap;
            let long = road.line.length();
            // Only what is near it can be in the way of its plots.
            let reach = grown(road.line.bounds(), road.width / 2.0 + VERGE + DEEP_WING + FRONTS[2] + gap);
            let near = |slab: &Slab| grown(reach, slab.half.length()).contains(slab.at);
            let grounds: Vec<Slab> = grounds.iter().copied().filter(near).collect();
            let houses: Vec<&House> = self.houses.iter().filter(|house| near(&house.slab())).collect();
            for side in [-1.0, 1.0] {
                // What stands. A house of this row has the gap at each side, less what
                // the houses can be off their plots by.
                let taken: Vec<Slab> = (grounds.iter().copied())
                    .chain(houses.iter().map(|house| {
                        let aside = (gap - 2.0 * CROWDED).max(-CROWDED);
                        let more = if house.in_row(road, side) { aside + CROWDED } else { 0.0 };
                        house.slab().grown(-CROWDED).longer(more, more)
                    }))
                    .collect();
                let free = |plot: &Slab| {
                    plot.corners().iter().all(|&at| from_middle(at) < HOUSE_REACH)
                        && !taken.iter().any(|slab| slab.near(plot) && slab.overlaps(plot))
                };
                // The row each stretch between two crossings would have, in the middle of
                // what it leaves over: the plots of it that are free are where houses go
                // first.
                let gap = gap.max(TRY - FRONTS[0]);
                let mut next = wanted(road, side);
                let mut row: Vec<(f32, f32)> = Vec::new();
                for (from, to) in stretches(road, side, &grounds) {
                    // Of a few, the one that leaves the least over.
                    let mut best: (f32, Vec<(f32, f32)>) = (f32::INFINITY, Vec::new());
                    for _ in 0..8 {
                        let (mut one, mut far) = (Vec::new(), from);
                        while let Some(wide) = fits(next().min(to - far)) {
                            one.push((far, wide));
                            far += wide + gap;
                        }
                        let over = (to + gap - far).max(0.0);
                        if over < best.0 {
                            one.iter_mut().for_each(|(low, _)| *low += over / 2.0);
                            best = (over, one);
                        }
                    }
                    row.append(&mut best.1);
                }
                let mut found: Vec<Plot> = Vec::new();
                let put = |found: &mut Vec<Plot>, low: f32, wide: f32| {
                    let Some(plot) = plot_by(road, side, low, wide) else {
                        return false;
                    };
                    let slab = plot.slab();
                    // On the inside of a bend they come nearer to one another.
                    let clear = found.last().is_none_or(|last| !last.slab().grown(-1.0).overlaps(&slab));
                    let fits = clear && free(&slab);
                    if fits {
                        found.push(plot);
                    }
                    fits
                };
                for (low, wide) in row {
                    put(&mut found, low, wide);
                }
                if found.is_empty() {
                    // What others have cut up: the widest that there is room for.
                    let mut low = 0.0;
                    while low + FRONTS[0] <= long {
                        let wide = next();
                        let one = FRONTS.into_iter().rev().filter(|&front| front <= wide && low + front <= long);
                        let one = one.into_iter().find(|&front| put(&mut found, low, front));
                        low += one.map_or(TRY, |front| front + gap);
                    }
                }
                plots.append(&mut found);
            }
        }
        // Two roads that meet can each have a plot on the same ground.
        let mut kept: Vec<Plot> = Vec::new();
        for plot in plots {
            let slab = plot.slab();
            if !kept.iter().any(|other| other.slab().grown(-CROWDED).overlaps(&slab)) {
                kept.push(plot);
            }
        }
        // Room for a wing is where it takes no ground of a road, a house or another plot.
        let mut taken = grounds;
        taken.extend(self.houses.iter().map(|house| house.slab().grown(-CROWDED)));
        let plots: Vec<Slab> = kept.iter().map(|plot| plot.slab().grown(-CROWDED)).collect();
        let lines: Vec<(Line, f32)> = self.roads.iter().map(|road| (road.line(), road.width)).collect();
        for (k, plot) in kept.iter_mut().enumerate() {
            plot.room.corner = plot.corner(&lines);
            let deep = plot.ground(vec2(plot.room.wide, DEEP_WING) * 0.5);
            let others = plots.iter().enumerate().filter(|&(other, _)| other != k).map(|(_, slab)| slab);
            if deep.corners().iter().all(|&at| from_middle(at) < HOUSE_REACH)
                && !taken.iter().chain(others).any(|slab| slab.near(&deep) && slab.overlaps(&deep))
            {
                plot.room.deep = DEEP_WING;
            }
        }
        kept
    }

    /// What is to stand on a plot: of a few throws, the one least like its neighbors.
    fn choose(&self, plot: &Plot, rng: &mut Rng) -> Kind {
        let count = |kind: Kind| self.houses.iter().filter(|house| house.kind == kind).count();
        let near = |house: &&House| house.at.distance(plot.slab().at) < 420.0;
        let near: Vec<Kind> = self.houses.iter().filter(near).map(|house| house.kind).collect();
        // Two that share a thing or two are no matter: it is more that shows.
        let like = |kind: &Kind| near.iter().map(|other| other.like(*kind).saturating_sub(1).pow(2)).sum::<u32>();
        let throws: Vec<Kind> =
            (0..6).map(|_| Kind::choose(&plot.room, self.houses.len(), count, rng)).collect();
        throws.into_iter().min_by_key(like).unwrap_or(Kind::Tiled)
    }

    /// Begins a house on a plot, a little off its middle and a little askew, and gives
    /// its id. The trees there are cut down.
    fn settle(&mut self, plot: &Plot, kind: Kind, rng: &mut Rng) -> u32 {
        let id = self.ids.next_id();
        let along = plot.to_road.perpendicular();
        // With its front by the road, however deep it is.
        let at = plot.ground(kind.half()).at + along * rng.range_f32(-4.0, 4.0)
            - plot.to_road * rng.range_f32(0.0, 6.0);
        let askew = rng.range_f32(-0.05, 0.05);
        let house = House {
            facing: trimmed(plot.to_road.angle() - PI / 2.0 + askew),
            scale: rng.range_f32(0.93, 1.0),
            ..House::new(id, kind, at)
        };
        self.fell(&[house.slab()]);
        self.houses.push(house);
        id
    }

    fn fell(&mut self, ground: &[Slab]) {
        let wide: Vec<Slab> = ground.iter().map(|slab| slab.grown(34.0)).collect();
        self.trees.retain(|tree| !wide.iter().any(|slab| slab.holds(tree.at)));
    }

    /// Each house that is being built is a step further.
    pub fn build_up(&mut self, tuning: &Tuning) {
        let more = (GROWING as f32 * DT / tuning.build_time.max(DT)).round().max(1.0) as u32;
        for house in self.houses.iter_mut().filter(|house| house.age < GROWING) {
            house.age = (house.age + more).min(GROWING);
            if house.age == GROWING && Building::of(house.kind).is_some() {
                self.full = false;
                // What it gives is shared out at once.
                self.share = 0;
            }
        }
    }

    /// Houses are built up, their families come and go, and when it is time another is
    /// begun.
    pub fn step(&mut self, tuning: &Tuning, rng: &mut Rng, events: &mut Vec<Event>) {
        self.wind = (self.wind + 0.011) % TAU;
        self.clock = self.clock.wrapping_add(1);
        if tuning.money {
            self.purse.step();
        }
        self.build_up(tuning);
        self.share = self.share.saturating_sub(1);
        if self.share == 0 {
            self.share = SHARE;
            self.sort_out_fields(tuning);
            self.share_out(tuning, events);
        }
        // A full town looks again now and then, for what no change of its own told it of.
        let every = |full: bool| steps(if full { LOOK_AGAIN } else { tuning.house_every });
        self.wait = self.wait.saturating_sub(1);
        // One that was full and is not has its first house at once.
        if self.wait > every(self.full) {
            self.wait = 0;
        }
        if self.wait > 0 {
            return;
        }
        self.wait = every(false);
        let Some(plot) = self.look(tuning, rng) else {
            if self.full {
                self.wait = every(true);
            }
            return;
        };
        let kind = self.choose(&plot, rng);
        let id = self.settle(&plot, kind, rng);
        events.push(Event::HouseBegun { id, kind });
    }

    /// Looks for a free plot with all in reach that a house there must have, and remembers
    /// what the free ground wants if there is none.
    fn look(&mut self, tuning: &Tuning, rng: &mut Rng) -> Option<Plot> {
        self.barren = None;
        self.wanting.clear();
        let mut plots = self.plots(tuning);
        // What is lacked, that which would do by itself first.
        let mut lacked = Vec::new();
        if tuning.needs && !plots.is_empty() {
            let lacks = self.lacking(&plots, tuning);
            let of = lacks.iter().zip(&plots);
            let mut dry: Vec<_> = of.filter_map(|(lack, plot)| Some(((*lack)?, plot.house()))).collect();
            dry.sort_by_key(|&((more, _), _)| more);
            for ((more, need), house) in dry {
                self.wants_there(&house, need);
                lacked.push((more, need));
            }
            let mut lacks = lacks.iter();
            plots.retain(|_| lacks.next() == Some(&None));
        }
        for _ in 0..12 {
            if plots.is_empty() {
                break;
            }
            let plot = plots.swap_remove(rng.index(plots.len()));
            let Err(need) = self.has_room(&plot, tuning) else {
                self.barren = None;
                self.full = false;
                self.wanting.clear();
                return Some(plot);
            };
            self.wants_there(&plot.house(), need);
            lacked.push((false, need));
        }
        // So many tried in vain are as good as none.
        self.full = true;
        // What most of them lack, by that alone if there are some of those: one stray
        // plot does not speak for the rest.
        let alone = lacked.iter().filter(|(more, _)| !more).count() > 2;
        let of = |need: Need| lacked.iter().filter(|&&(more, lack)| lack == need && !(alone && more)).count();
        self.barren = Need::ALL.into_iter().rev().max_by_key(|&need| of(need)).filter(|&need| of(need) > 0);
        None
    }

    /// The house that is seen where the eye at `from` looks at a place on the ground, or
    /// of the buildings the player `placed` alone.
    pub fn seen(&self, from: Vec3, to: Vec2, placed: bool) -> Option<u32> {
        let of = self.houses.iter().filter(|house| !placed || Building::of(house.kind).is_some());
        let met = of.filter_map(|house| Some((house.met_by(from, to)?, house.id)));
        met.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
    }

    /// Remembers what a place lacks, if it is well apart from the others.
    fn wants_there(&mut self, house: &House, need: Need) {
        if self.wanting.iter().all(|place| place.at.distance(house.at) > 220.0) {
            let (at, facing) = (house.at, house.facing);
            self.wanting.push(Wanting { at, facing, need });
        }
    }

    /// What each plot has not in reach, with some to spare, that a first family must have:
    /// the first of it, and whether there is more.
    fn lacking(&self, plots: &[Plot], tuning: &Tuning) -> Vec<Option<(bool, Need)>> {
        let walks = Walks::new(&self.roads, tuning);
        let left = supply(self, tuning).left;
        let wants = self.rank.wants();
        let by: Vec<_> = (Need::ALL.into_iter())
            .filter(|&need| wants.has(need))
            .map(|need| (need, with_some_left(&self.houses, need, &left, &walks, tuning)))
            .collect();
        let of = |plot: &Plot| {
            let to = walks.door(&plot.house());
            let has = |by: &[(Door, Vec<f32>, f32)]| {
                to.is_some_and(|to| by.iter().any(|(door, far, reach)| walks.between(*door, far, to) <= *reach))
            };
            let mut lacks = by.iter().filter(|(_, by)| !has(by)).map(|&(need, _)| need);
            let first = lacks.next()?;
            Some((lacks.next().is_some(), first))
        };
        plots.iter().map(of).collect()
    }

    /// Finds for each new field the mill that asks for its grain. One with a mill in reach
    /// that is still being built waits for it, since it may be that which will ask.
    fn sort_out_fields(&mut self, tuning: &Tuning) {
        for k in 0..self.fields.len() {
            if self.fields[k].to.is_some() || self.waits_for_a_mill(k, tuning) {
                continue;
            }
            // As all is without it.
            let field = self.fields.remove(k);
            let reach = self.reach(&self.houses, tuning);
            let left = reach.deal(&families(&self.houses)).left;
            let walks = Walks::new(&self.roads, tuning);
            let to = walks.gate(field.gate).and_then(|gate| {
                let far = walks.far(gate, tuning.field.reach);
                let asks = |&(k, house): &(usize, &House)| {
                    Building::of(house.kind).is_some_and(Building::is_mill)
                        && house.age == GROWING
                        && left[k] == 0
                        && self.mill_most(house, tuning) > reach.serves[k]
                };
                (self.houses.iter().enumerate().filter(asks))
                    .filter_map(|(_, house)| Some((walks.between(gate, &far, walks.door(house)?), house.id)))
                    .filter(|&(cost, _)| cost <= tuning.field.reach)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            });
            let to = Some(to.map_or(0, |(_, id)| id));
            self.fields.insert(k, Field { to, ..field });
        }
    }

    /// The town as if each building that is begun stood, for what another would give of
    /// `need`. The free ground is not looked over anew, which takes long: what wants the need
    /// and has it in reach by then is left out.
    pub fn with_all_built(&self, need: Need, tuning: &Tuning) -> Town {
        let mut soon = self.clone();
        for house in soon.houses.iter_mut().filter(|house| house.is_begun()) {
            house.age = GROWING;
        }
        soon.sort_out_fields(tuning);
        let (_, supply) = soon.tell_houses(tuning);
        let walks = Walks::new(&soon.roads, tuning);
        let by = with_some_left(&soon.houses, need, &supply.left, &walks, tuning);
        soon.wanting.retain(|place| {
            let to = walks.door(&place.house()).filter(|_| place.need == need);
            !to.is_some_and(|to| by.iter().any(|(door, far, reach)| walks.between(*door, far, to) <= *reach))
        });
        soon
    }

    fn waits_for_a_mill(&self, field: usize, tuning: &Tuning) -> bool {
        let is_mill = |house: &&House| Building::of(house.kind).is_some_and(Building::is_mill);
        let mut begun = self.houses.iter().filter(|house| house.is_begun()).filter(is_mill).peekable();
        if begun.peek().is_none() {
            return false;
        }
        let walks = Walks::new(&self.roads, tuning);
        let Some(gate) = walks.gate(self.fields[field].gate) else { return false };
        let far = walks.far(gate, tuning.field.reach);
        begun.filter_map(|mill| walks.door(mill)).any(|door| walks.between(gate, &far, door) <= tuning.field.reach)
    }

    /// Whether a house there would drive nobody out, or what there is too little of.
    fn has_room(&self, plot: &Plot, tuning: &Tuning) -> Result<(), Need> {
        if !tuning.needs {
            return Ok(());
        }
        let mut houses = self.houses.clone();
        houses.push(House {
            families: 1,
            ..plot.house()
        });
        let reach = self.reach(&houses, tuning);
        let (is, was) = (reach.deal(&families(&houses)), supply(self, tuning));
        let wants = self.rank.wants();
        let met = is.met[houses.len() - 1];
        match Need::ALL.into_iter().find(|&need| wants.has(need) && !met.has(need)) {
            Some(need) => Err(need),
            None => reach.taken(&is, &was, &families(&houses)).map_or(Ok(()), Err),
        }
    }

    /// What each house has and lacks as the town now is, with nobody coming or going: for
    /// what is built and taken down while time stands.
    pub fn renew(&mut self, tuning: &Tuning) {
        if !tuning.needs {
            return;
        }
        self.sort_out_fields(tuning);
        let (reach, supply) = self.tell_houses(tuning);
        // And what the free ground wants, with a chance of its own, since the town's is not
        // to go otherwise for it.
        self.look(tuning, &mut Rng::new(u64::from(self.clock)));
        self.purse.rate = self.rate_now(tuning);
        self.ask_for_grain(&reach, &supply.left, tuning);
        // And in full as soon as time goes on.
        self.share = 1;
    }

    /// The same of the houses alone, which is quick.
    fn tell_houses(&mut self, tuning: &Tuning) -> (Reach, Supply) {
        let families = families(&self.houses);
        let wants = self.rank.wants();
        let reach = self.reach(&self.houses, tuning);
        let supply = reach.deal(&families);
        let ids: Vec<u32> = self.houses.iter().map(|house| house.id).collect();
        for (k, house) in self.houses.iter_mut().enumerate().filter(|(_, house)| house.kind.room() > 0) {
            let by = supply.by[k].map(|by| by.map_or(0, |by| ids[by]));
            let keeps = house.is_given(supply.met[k], by, reach.comforts[k], wants);
            if house.held.is_some() {
                let none_more = house.families >= keeps;
                house.held = house.held.filter(|_| !none_more);
                house.held = house.held.and_then(|_| reach.one_more(&mut supply.clone(), &mut families.clone(), k).err());
            }
        }
        (reach, supply)
    }

    /// Of which mills, that have too little bread `left`, there is somebody in reach who lacks
    /// it, so that more grain would feed them, and how many houses no mill is near.
    fn ask_for_grain(&mut self, reach: &Reach, left: &[u32], tuning: &Tuning) {
        let lacks = |house: &House| house.age == GROWING && (!house.met.bread || house.held == Some(Need::Bread));
        let mut asked = vec![false; self.houses.len()];
        let mut near = vec![false; self.houses.len()];
        for (house, mill) in reach.pairs(Need::Bread) {
            near[house] = true;
            // Who has bread wants it for one family more, and who has none for the whole house.
            let house = &self.houses[house];
            let wants = if house.met.bread { 1 } else { house.families.max(1) };
            asked[mill] |= lacks(house) && left[mill] < wants;
        }
        let stands = |house: &House| house.kind.room() > 0 && house.age == GROWING;
        self.far_off = (self.houses.iter().zip(&near))
            .filter(|(house, near)| stands(house) && !house.met.bread && !**near)
            .count() as u32;
        let ground = self.barren == Some(Need::Bread);
        let walks = ground.then(|| Walks::new(&self.roads, tuning));
        self.hungry = 0;
        for (k, mill) in self.houses.iter().enumerate() {
            let Some(building) = Building::of(mill.kind).filter(|building| building.is_mill()) else { continue };
            let more = self.mill_most(mill, tuning).saturating_sub(reach.serves[k]);
            if mill.age < GROWING || more == 0 {
                continue;
            }
            let wanted = || {
                let walks = walks.as_ref()?;
                let (door, reach) = (walks.door(mill)?, tuning.building(building).reach);
                let far = walks.far(door, reach);
                let places = self.wanting.iter().filter(|place| place.need == Need::Bread);
                let doors = places.filter_map(|place| walks.door(&place.house()));
                Some(doors.into_iter().any(|to| walks.between(door, &far, to) <= reach))
            };
            if asked[k] || wanted() == Some(true) {
                self.hungry += more;
            }
        }
    }

    /// Shares out what the buildings give, and has families come and go by it.
    fn share_out(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let mut families = families(&self.houses);
        let count: u32 = families.iter().sum();
        let rank = match count {
            _ if !tuning.needs => Rank::Hamlet,
            _ if count >= tuning.town_at => Rank::Town,
            _ if count >= tuning.village_at => Rank::Village,
            _ => Rank::Hamlet,
        };
        self.news = self.news.saturating_sub(SHARE);
        if rank > self.rank {
            self.rank = rank;
            self.news = NEWS;
            self.full = false;
            events.push(Event::TownGrew { rank });
        }
        let wants = self.rank.wants();
        let reach = self.reach(&self.houses, tuning);
        let mut supply = reach.deal(&families);
        let all = Met {
            water: true,
            bread: true,
            work: true,
            chapel: true,
            comfort: true,
        };
        let mut fallen = Vec::new();
        let ids: Vec<u32> = self.houses.iter().map(|house| house.id).collect();
        for (k, house) in self.houses.iter_mut().enumerate() {
            if house.kind.room() == 0 {
                continue;
            }
            let room = reach.rooms[k];
            let met = if tuning.needs { supply.met[k] } else { all };
            let by = supply.by[k].map(|by| by.map_or(0, |by| ids[by]));
            let keeps = house.is_given(met, by, reach.comforts[k], wants);
            if house.age < GROWING {
                continue;
            }
            house.since = house.since.saturating_add(SHARE as i32);
            let waited = house.since as f32 * DT / house.pace();
            let due = |seconds: f32| waited >= seconds;
            // Longer than a chapel can be had for nothing, `UNDO`.
            let slow = if matches!(house.kind, Kind::Home(home) if home.floors >= 2) { 2.2 } else { 1.0 };
            if house.families >= keeps {
                house.held = None;
            }
            if house.families > keeps && tuning.leaving {
                // The last holds out longer for bread or work than for water.
                let last = house.families == 1 && met.water;
                if due(if last { tuning.hold_out } else { tuning.leave_after }) {
                    house.families -= 1;
                    families[k] -= 1;
                    house.since = 0;
                    self.full = false;
                    events.push(Event::FamilyLeft { house: house.id });
                }
            }
            // Whoever has come stays, though no more do.
            if house.families < keeps {
                if due(tuning.come_after) {
                    let more = reach.one_more(&mut supply, &mut families, k);
                    house.held = more.err().filter(|_| tuning.needs);
                    if house.held.is_some() && house.families == 0 {
                        // Others took what it was begun for, and it falls as one without.
                        if due(tuning.fall_after) {
                            fallen.push(house.id);
                        }
                        continue;
                    }
                    house.since = 0;
                    if house.held.is_none() {
                        house.families += 1;
                        events.push(Event::FamilyCame { house: house.id });
                    }
                }
            } else if house.families == 0 {
                // Nobody has come to it yet, and nobody will.
                if due(tuning.fall_after) {
                    fallen.push(house.id);
                }
            } else if house.families >= room
                && keeps >= room
                && let Kind::Home(home) = &mut house.kind
                && home.floors < home.most
                && (home.floors < 2 || met.chapel && house.comforts > 0)
                && house.since as f32 * DT >= tuning.rise_after * slow * (0.7 + 0.6 * chance(house.id, 60))
            {
                home.floors += 1;
                house.since = 0;
                // The new floor and the roof are drawn and painted anew.
                house.age = GROWING - RAISING;
                events.push(Event::HouseRaised { id: house.id, floors: home.floors });
            }
        }
        self.purse.rate = self.rate_now(tuning);
        self.ask_for_grain(&reach, &supply.left, tuning);
        if !fallen.is_empty() {
            self.full = false;
            self.houses.retain(|house| !fallen.contains(&house.id));
            events.extend(fallen.into_iter().map(|id| Event::HouseGone { id }));
        }
    }

    /// Places a building where it fits, and gives its id. The homes and the trees there go.
    pub fn place(&mut self, site: &Site, events: &mut Vec<Event>) -> u32 {
        self.houses.retain(|house| !site.gone.contains(&house.id));
        events.extend(site.gone.iter().map(|&id| Event::HouseGone { id }));
        let id = self.ids.next_id();
        self.fell(&[site.house.slab()]);
        self.fell(&site.house.track().into_iter().collect::<Vec<_>>());
        self.houses.push(House {
            id,
            paid: site.price.min(self.purse.gold),
            placed: self.clock,
            ..site.house.clone()
        });
        self.purse.pay(site.price);
        self.full = false;
        events.push(Event::Placed {
            id,
            building: site.building,
        });
        id
    }

    /// Takes away a building the player placed.
    pub fn take_down(&mut self, id: u32, events: &mut Vec<Event>) {
        self.clear(&[id], events);
        self.full = false;
    }

    /// Houses and buildings go, and of what a building cost some comes back.
    fn clear(&mut self, gone: &[u32], events: &mut Vec<Event>) {
        let back = self.houses.iter().filter(|house| gone.contains(&house.id)).map(|house| house.back(self.clock));
        self.purse.gold += back.sum::<u32>();
        self.houses.retain(|house| !gone.contains(&house.id));
        events.extend(gone.iter().map(|&id| Event::HouseGone { id }));
    }

    /// Lays out a field that is not refused, and gives its id. The homes and the trees there
    /// go.
    pub fn sow(&mut self, patch: &Patch, events: &mut Vec<Event>) -> u32 {
        self.houses.retain(|house| !patch.gone.contains(&house.id));
        events.extend(patch.gone.iter().map(|&id| Event::HouseGone { id }));
        let id = self.ids.next_id();
        let field = Field {
            id,
            crop: self.next_crop(),
            paid: patch.price.min(self.purse.gold),
            sown: self.clock,
            ..patch.field.clone()
        };
        self.purse.pay(patch.price);
        self.fell(&[field.slab(), field.track()]);
        self.fields.push(field);
        self.changed();
        events.push(Event::FieldSown { id });
        id
    }

    /// Gives up a field.
    pub fn leave(&mut self, id: u32, events: &mut Vec<Event>) {
        let back = self.fields.iter().filter(|field| field.id == id).map(|field| field.back(self.clock));
        self.purse.gold += back.sum::<u32>();
        self.fields.retain(|field| field.id != id);
        self.changed();
        events.push(Event::FieldGone { id });
    }

    /// What is given is shared out anew at the next step, and there may be ground free.
    fn changed(&mut self) {
        self.full = false;
        self.share = 0;
    }

    /// The fields a road would go through.
    pub fn fields_in_the_way(&self, plan: &Plan) -> Vec<u32> {
        let ground = plan.footing();
        let hit = |field: &&Field| ground.iter().any(|road| road.overlaps(&field.slab()));
        self.fields.iter().filter(hit).map(|field| field.id).collect()
    }

    /// The fields that no road would go by with the piece `id` gone.
    pub fn fields_left_by(&self, id: u32) -> Vec<u32> {
        let mut roads = self.roads.clone();
        roads::take_up(&mut roads, id);
        let by = |field: &Field| roads.iter().any(|road| road.line().off(field.gate) < road.width / 2.0 + 5.0);
        let hit = |field: &Field| !crate::hills::is_clear_of(&roads, &field.slab().grown(-CROWDED));
        self.fields.iter().filter(|field| !by(field) || hit(field)).map(|field| field.id).collect()
    }

    /// The houses a road would go through.
    pub fn in_the_way<'a>(&'a self, plan: &Plan) -> impl Iterator<Item = &'a House> {
        let ground = plan.footing();
        (self.houses.iter()).filter(move |house| {
            let slab = house.slab().grown(-CROWDED);
            ground.iter().any(|road| road.overlaps(&slab))
        })
    }

    /// Lays a road that has no refusal. The houses and the trees it goes through go.
    pub fn lay(&mut self, plan: &Plan, events: &mut Vec<Event>) {
        // Before anything comes back for what is in its way.
        self.purse.pay(plan.price());
        let gone: Vec<u32> = self.in_the_way(plan).map(|house| house.id).collect();
        self.clear(&gone, events);
        for id in self.fields_in_the_way(plan) {
            self.leave(id, events);
        }
        self.fell(&plan.footing());
        let plan = &Plan { laid: self.clock, ..plan.clone() };
        let pieces = roads::lay(&mut self.roads, &mut self.ids, plan).len();
        self.full = false;
        events.push(Event::RoadLaid {
            size: plan.size,
            pieces,
        });
    }

    /// What is always so of each road and each house by itself. How they stand to one
    /// another costs too much for every step, and is `tests/roads.rs`.
    pub fn check(&self) -> Result<(), String> {
        for road in &self.roads {
            if road.width <= 0.0 {
                return Err(format!("road {} is {} wide", road.id, road.width));
            }
            let line = road.line();
            if line.length() < LEAST - 1.0 {
                return Err(format!("road {} is {} long", road.id, line.length()));
            }
            if line.0.iter().any(|&place| from_middle(place) > ROAD_REACH + 1.0) {
                return Err(format!("road {} is off the green", road.id));
            }
            if [road.from, road.to].iter().any(|&end| self.river.off(end) < WATER / 2.0) {
                return Err(format!("road {} ends in the river", road.id));
            }
        }
        for house in &self.houses {
            if from_middle(house.at) > HOUSE_REACH || house.age > GROWING {
                return Err(format!("house {} is off the green, or older than it can be", house.id));
            }
            if self.river.wets(&house.dry()) {
                return Err(format!("house {} is in the river", house.id));
            }
            if self.hills.hold(&house.slab().grown(-60.0)) {
                return Err(format!("house {} is on a hill", house.id));
            }
            if house.families > house.kind.room() + better(9) {
                return Err(format!("house {} has {} families", house.id, house.families));
            }
        }
        Ok(())
    }

    /// Whether a house has a road before its door.
    pub fn by_a_road(&self, house: &House) -> bool {
        self.roads.iter().any(|road| house.fronts(road))
    }

    /// The houses that would go with the piece of road `id`: those left by no road, and
    /// any that is where a road that it went on from would have its round end.
    pub fn left_by(&self, id: u32) -> Vec<&House> {
        let mut roads = self.roads.clone();
        roads::take_up(&mut roads, id);
        let footings: Vec<Slab> = roads.iter().flat_map(|road| road.footing(&roads, 0.0)).collect();
        let stays = |house: &&House| {
            let slab = house.slab().grown(-CROWDED);
            roads.iter().any(|road| house.fronts(road))
                && !footings.iter().any(|footing| footing.overlaps(&slab))
        };
        self.houses.iter().filter(|house| !stays(house)).collect()
    }

    /// Takes up a piece of road, and with it the houses that no other road goes by.
    pub fn take_up(&mut self, id: u32, events: &mut Vec<Event>) {
        self.purse.gold += self.roads.iter().find(|road| road.id == id).map_or(0, |road| road.back(self.clock));
        for id in self.fields_left_by(id) {
            self.leave(id, events);
        }
        let gone: Vec<u32> = self.left_by(id).iter().map(|house| house.id).collect();
        self.clear(&gone, events);
        roads::take_up(&mut self.roads, id);
        for road in self.roads.clone() {
            self.fell(&road.footing(&self.roads, 0.0));
        }
        self.full = false;
        events.push(Event::RoadTakenUp { id });
    }
}

impl Tuning {
    pub fn road(&self, size: RoadSize) -> &RoadTuning {
        match size {
            RoadSize::Path => &self.path,
            RoadSize::Lane => &self.lane,
            RoadSize::Street => &self.street,
        }
    }
}

/// A time in seconds as steps, at least one.
pub fn steps(seconds: f32) -> u32 {
    (seconds / DT).round().max(1.0) as u32
}

/// An angle between −π and π.
pub fn trimmed(angle: f32) -> f32 {
    angle - TAU * (angle / TAU).round()
}

/// The buildings that have some `left` of a need: the door, the way from it to
/// everywhere and how far of it they walk.
pub fn with_some_left(houses: &[House], need: Need, left: &[u32], walks: &Walks, tuning: &Tuning) -> Vec<(Door, Vec<f32>, f32)> {
    (houses.iter().zip(left))
        .filter(|(_, left)| **left > 0)
        .filter_map(|(house, _)| {
            let building = Building::of(house.kind).filter(|building| building.gives() == need)?;
            let (door, reach) = (walks.door(house)?, tuning.building(building).reach);
            Some((door, walks.far(door, reach), reach))
        })
        .collect()
}
