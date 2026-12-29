//! What stands: the roads, the houses along them and the trees, as plain data in the
//! state, and how houses come. How each is drawn is `view.rs`.
//!
//! The player draws roads and never a house. A house comes by itself, one at a time,
//! to a free plot beside a road, with its front to it.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::Line;
use crate::ground::{Slab, from_middle};
use crate::roads::{self, LEAST, Plan, ROAD_REACH, Road, RoadSize, Way};
use crate::{Event, RoadTuning, Tuning};

/// How far from the middle of the green a corner of a house can be, and a tree.
pub const HOUSE_REACH: f32 = 2330.0;

/// Half of what the largest house covers, along its road and away from it.
const PLOT: Vec2 = vec2(129.0, 121.0);
/// The grass between a road's side and a house's eaves.
const VERGE: f32 = 10.0;
/// How much nearer two houses' eaves can be than they are: a street's are crowded.
const CROWDED: f32 = 8.0;
/// How much farther than in a straight row a door can be from a road that bends.
const BACK: f32 = 24.0;
/// How far apart the places along a road are that are tried for a house.
const TRY: f32 = 12.0;

/// The steps from a house's first line to the whole of it.
pub const GROWING: u32 = 48;

/// What a house is roofed with, which its walls go by too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Tiled,
    Slated,
    Thatched,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Tiled, Kind::Slated, Kind::Thatched];

    /// Half of what it covers at a scale of 1, along its road and away from it.
    fn half(self) -> Vec2 {
        match self {
            Kind::Tiled => vec2(121.0, 112.0),
            Kind::Slated => vec2(110.0, 121.0),
            Kind::Thatched => vec2(129.0, 115.0),
        }
    }

    /// One for a road of a size: thatch by a path, tiles and slates on a street.
    fn by(size: RoadSize, rng: &mut Rng) -> Kind {
        let of = match size {
            RoadSize::Path => [1, 1, 5],
            RoadSize::Lane => [2, 2, 2],
            RoadSize::Street => [4, 4, 0],
        };
        let mut at = rng.range_i32(0, of.iter().sum());
        for (kind, share) in Kind::ALL.into_iter().zip(of) {
            if at < share {
                return kind;
            }
            at -= share;
        }
        Kind::Tiled
    }
}

/// A house: its foot, and the way its front faces, in radians from +y.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub id: u32,
    pub kind: Kind,
    pub at: Vec2,
    pub facing: f32,
    /// How large it is, near 1.
    pub scale: f32,
    /// The steps since it was begun, up to [`GROWING`].
    pub age: u32,
}

impl House {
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

    /// Whether its door is by `road`.
    fn fronts(&self, road: &Road) -> bool {
        self.by(&road.line(), road.width)
    }

    fn by(&self, line: &Line, width: f32) -> bool {
        let door = self.at + self.front() * (self.slab().half.y + VERGE + 20.0);
        // The slabs of a bend leave slits between them on its outside, and the distance
        // alone does not go square past the ends.
        line.off(door) < width / 2.0 + 24.0
            || line.slabs(width + 48.0, [24.0; 2]).iter().any(|slab| slab.holds(door))
    }

    /// Whether it is of the row on a side of a road, -1 or 1.
    fn in_row(&self, road: &Way, side: f32) -> bool {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub ids: Ids,
    pub roads: Vec<Road>,
    pub houses: Vec<House>,
    pub trees: Vec<Tree>,
    /// The steps to the next house.
    pub wait: u32,
    /// Whether no plot was free when one was last looked for, and no road has been
    /// laid or taken up since.
    pub full: bool,
}

/// A free plot beside a road: the middle of a house on it, the way to its road, and
/// the road's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    pub at: Vec2,
    pub to_road: Vec2,
    pub size: RoadSize,
}

impl Plot {
    fn slab(&self) -> Slab {
        Slab {
            at: self.at,
            along: self.to_road.perpendicular(),
            half: PLOT,
        }
    }
}

/// The plot on a side of a road whose middle is `place` along it. Its front is along
/// the road from one of its corners to the other, and clear of what of the road bends
/// toward it between them. Where the road bends so far away from it that the door would
/// not be by the road, there is none.
fn plot_by(road: &Way, side: f32, place: f32) -> Option<Plot> {
    let (low, high) = (place - PLOT.x, place + PLOT.x);
    let ends = [road.line.at(low).0, road.line.at(high).0];
    let out = (ends[1] - ends[0]).normalized().perpendicular() * side;
    let (mut along, mut bulge) = (0.0, 0.0_f32);
    for (a, b) in road.line.steps() {
        along += a.distance(b);
        if (low..high).contains(&along) {
            bulge = bulge.max((b - ends[0]).dot(out));
        }
    }
    let away = road.width / 2.0 + VERGE + PLOT.y + bulge;
    let middle = (ends[0] + ends[1]) * 0.5;
    (road.line.off(middle + out * bulge) < BACK).then_some(Plot {
        at: middle + out * away,
        to_road: out * -1.0,
        size: road.size,
    })
}

impl Town {
    /// The hamlet a game begins with: a lane with a row of houses on each side, no two
    /// of a kind side by side, one plot left empty, trees behind them, and trees here
    /// and there on the rest of the green.
    pub fn hamlet(rng: &mut Rng, tuning: &Tuning) -> Town {
        let mut town = Town {
            ids: Ids::new(),
            roads: Vec::new(),
            houses: Vec::new(),
            trees: Vec::new(),
            wait: steps(tuning.house_every),
            full: false,
        };
        let lane = &tuning.lane;
        let long = (4.0 * (PLOT.x * 2.0 + lane.gap) + 60.0).clamp(LEAST, 2.0 * ROAD_REACH - 100.0);
        let (from, to) = (vec2(-long / 2.0, 0.0), vec2(long / 2.0, 0.0));
        let plan = roads::plan(&[], RoadSize::Lane, lane.width, from, to);
        roads::lay(&mut town.roads, &mut town.ids, &plan);

        let plots = town.plots(tuning);
        let empty = 5 + rng.index(2);
        let mut last = 0;
        for (place, plot) in plots.iter().enumerate() {
            last = (last + 1 + rng.index(2)) % 3;
            if place != empty {
                let id = town.settle(plot, Kind::ALL[last], rng);
                if let Some(house) = town.houses.iter_mut().find(|house| house.id == id) {
                    house.age = GROWING;
                }
            }
            let behind = plot.at - plot.to_road * (178.0 + rng.range_f32(-22.0, 22.0));
            town.plant(behind + vec2(89.0 + rng.range_f32(-40.0, 40.0), 0.0), rng);
        }
        for _ in 0..60 {
            let at = vec2(rng.range_f32(-1.0, 1.0), rng.range_f32(-1.0, 1.0)) * HOUSE_REACH;
            let clear = town.trees.iter().all(|tree| tree.at.distance(at) > 170.0);
            if clear && at.length() > 1000.0 && from_middle(at) < HOUSE_REACH - 60.0 {
                town.plant(at, rng);
            }
        }
        town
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
            .collect();
        let mut plots = Vec::new();
        // Along the whole of a road, for a road that meets it is in no way of a house on
        // its other side.
        for road in &roads::ways(&self.roads) {
            let gap = tuning.road(road.size).gap;
            let long = road.line.length();
            for side in [-1.0, 1.0] {
                // What stands. A house of this row has the gap at each side, less what
                // the houses can be off their plots by.
                let taken: Vec<Slab> = (grounds.iter().copied())
                    .chain(self.houses.iter().map(|house| {
                        let aside = (gap - 2.0 * CROWDED).max(-CROWDED);
                        let more = if house.in_row(road, side) { aside + CROWDED } else { 0.0 };
                        house.slab().grown(-CROWDED).longer(more, more)
                    }))
                    .collect();
                let free = |plot: &Slab| {
                    plot.corners().iter().all(|&at| from_middle(at) < HOUSE_REACH)
                        && !taken.iter().any(|slab| slab.near(plot) && slab.overlaps(plot))
                };
                // In the middle of what a row as long as this leaves over.
                let pitch = (PLOT.x * 2.0 + gap).max(TRY);
                let row_of = ((long + gap) / pitch).floor();
                let over = (long + gap - row_of * pitch).max(0.0);
                let first = PLOT.x + over / 2.0;
                let begun = plot_by(road, side, first.min(long / 2.0));
                let bare = !self.houses.iter().any(|house| house.in_row(road, side))
                    && begun.is_some_and(|plot| free(&plot.slab()));
                let mut place = if bare { first } else { PLOT.x };
                let mut last: Option<Slab> = None;
                while place + PLOT.x <= long {
                    let Some(plot) = plot_by(road, side, place) else {
                        place += TRY;
                        continue;
                    };
                    let slab = plot.slab();
                    // On the inside of a bend they come nearer to one another.
                    let clear = last.is_none_or(|last| !last.grown(-1.0).overlaps(&slab));
                    if clear && free(&slab) {
                        plots.push(plot);
                        last = Some(slab);
                        place += pitch;
                    } else {
                        place += TRY;
                    }
                }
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
        kept
    }

    /// Begins a house on a plot, a little off its middle and a little askew, and gives
    /// its id. The trees there are cut down.
    fn settle(&mut self, plot: &Plot, kind: Kind, rng: &mut Rng) -> u32 {
        let id = self.ids.next_id();
        let along = plot.to_road.perpendicular();
        let at = plot.at + along * rng.range_f32(-4.0, 4.0) - plot.to_road * rng.range_f32(0.0, 9.0);
        let askew = rng.range_f32(-0.05, 0.05);
        let house = House {
            id,
            kind,
            at,
            facing: trimmed(plot.to_road.angle() - PI / 2.0 + askew),
            scale: rng.range_f32(0.93, 1.0),
            age: 0,
        };
        self.fell(&[house.slab()]);
        self.houses.push(house);
        id
    }

    fn fell(&mut self, ground: &[Slab]) {
        let wide: Vec<Slab> = ground.iter().map(|slab| slab.grown(34.0)).collect();
        self.trees.retain(|tree| !wide.iter().any(|slab| slab.holds(tree.at)));
    }

    /// Houses rise, and when it is time another is begun.
    pub fn step(&mut self, tuning: &Tuning, rng: &mut Rng, events: &mut Vec<Event>) {
        for house in &mut self.houses {
            house.age = (house.age + 1).min(GROWING);
        }
        self.wait = self.wait.saturating_sub(1).min(steps(tuning.house_every));
        if self.wait > 0 || self.full {
            return;
        }
        self.wait = steps(tuning.house_every);
        let plots = self.plots(tuning);
        if plots.is_empty() {
            self.full = true;
            return;
        }
        let plot = plots[rng.index(plots.len())];
        let mut kind = Kind::by(plot.size, rng);
        // A second throw for a house like its neighbor.
        let next_to = |house: &&House| house.at.distance(plot.at) < PLOT.x * 2.5;
        if self.houses.iter().filter(next_to).any(|house| house.kind == kind) {
            kind = Kind::by(plot.size, rng);
        }
        let id = self.settle(&plot, kind, rng);
        events.push(Event::HouseBegun { id, kind });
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
        let gone: Vec<u32> = self.in_the_way(plan).map(|house| house.id).collect();
        self.houses.retain(|house| !gone.contains(&house.id));
        events.extend(gone.into_iter().map(|id| Event::HouseGone { id }));
        self.fell(&plan.footing());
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
        }
        for house in &self.houses {
            if from_middle(house.at) > HOUSE_REACH || house.age > GROWING {
                return Err(format!("house {} is off the green, or older than it can be", house.id));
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
        let gone: Vec<u32> = self.left_by(id).iter().map(|house| house.id).collect();
        self.houses.retain(|house| !gone.contains(&house.id));
        events.extend(gone.into_iter().map(|id| Event::HouseGone { id }));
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
fn steps(seconds: f32) -> u32 {
    (seconds / DT).round().max(1.0) as u32
}

/// An angle between −π and π.
fn trimmed(angle: f32) -> f32 {
    angle - TAU * (angle / TAU).round()
}
