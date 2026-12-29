//! Roads: straight pieces that meet at their ends, in three sizes. What the player
//! draws is first a [`Plan`], which snaps to the roads there are and says why it
//! cannot be laid, and then pieces, with the roads it crosses cut where it does.
//!
//! There is no list of crossings: pieces meet where they hold the same place, to the
//! bit, which every cut and every snap keeps.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ground::{Slab, apart, crossing, from_middle, nearest};

/// How far from the middle of the green a road can go, by [`from_middle`].
pub const ROAD_REACH: f32 = 2200.0;
/// The least of a piece that shows between the roads at its ends.
pub const LEAST: f32 = 50.0;
/// The least room between the sides of two roads that do not meet.
pub const ROOM: f32 = 10.0;
/// The cosine of the least angle two roads meet at, 30 degrees.
const SHARPEST: f32 = 0.866;
/// The cosine of the most a road turns by and still goes straight on, 18 degrees.
const STRAIGHT: f32 = 0.95;
/// How far from a straight line the joint of two pieces can be, for them to be one.
const IN_LINE: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoadSize {
    Path,
    Lane,
    Street,
}

impl RoadSize {
    /// From the narrowest to the widest, as they are drawn over one another.
    pub const ALL: [RoadSize; 3] = [RoadSize::Path, RoadSize::Lane, RoadSize::Street];
}

/// A straight piece of road.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Road {
    pub id: u32,
    pub size: RoadSize,
    /// How wide it was laid: a change of the tuning is for the roads after it.
    pub width: f32,
    pub from: Vec2,
    pub to: Vec2,
}

impl Road {
    pub fn slab(&self) -> Slab {
        Slab::between(self.from, self.to, self.width)
    }

    pub fn length(&self) -> f32 {
        self.from.distance(self.to)
    }

    pub fn ends_at(&self, place: Vec2) -> bool {
        self.from == place || self.to == place
    }

    /// The way it goes from `end`, one of its ends.
    pub fn way_from(&self, end: Vec2) -> Vec2 {
        let way = (self.to - self.from).normalized();
        if self.from == end { way } else { way * -1.0 }
    }

    /// The ground it covers: at an end where no other road ends it is round, and goes
    /// on by half its width.
    pub fn footing(&self, roads: &[Road]) -> Slab {
        let past = |end: Vec2| {
            let open = !roads.iter().any(|other| other.id != self.id && other.ends_at(end));
            if open { self.width / 2.0 } else { 0.0 }
        };
        self.slab().longer(past(self.from), past(self.to))
    }

    /// The two pieces as one, when `other` goes straight on from this one at a place
    /// they share and is like it in all else.
    fn joined(&self, other: &Road) -> Option<Road> {
        if (self.size, self.width) != (other.size, other.width) || self.id == other.id {
            return None;
        }
        let at = [self.from, self.to].into_iter().find(|&end| other.ends_at(end))?;
        let far = if other.from == at { other.to } else { other.from };
        let (from, to) = if self.to == at { (self.from, far) } else { (far, self.to) };
        let in_line = nearest(from, to, at).distance(at) < IN_LINE
            && self.way_from(at).dot(other.way_from(at)) < -STRAIGHT;
        in_line.then(|| Road {
            from,
            to,
            ..self.clone()
        })
    }
}

/// The roads as they look: every row of pieces that go straight on from one another is
/// one, wherever others meet it. Each has the id of one of its pieces.
pub fn runs(roads: &[Road]) -> Vec<Road> {
    let mut runs: Vec<Road> = Vec::new();
    for road in roads {
        let mut road = road.clone();
        // Joined to one run it can then join another.
        while let Some((k, one)) =
            (runs.iter().enumerate()).find_map(|(k, run)| Some((k, run.joined(&road)?)))
        {
            runs.remove(k);
            road = one;
        }
        runs.push(road);
    }
    runs
}

/// Takes up the piece `id`. The cuts it made in the roads it met are gone with it.
pub fn take_up(roads: &mut Vec<Road>, id: u32) {
    let Some(place) = roads.iter().position(|road| road.id == id) else {
        return;
    };
    let gone = roads.remove(place);
    for end in [gone.from, gone.to] {
        let left: Vec<usize> = (0..roads.len()).filter(|&k| roads[k].ends_at(end)).collect();
        if let [a, b] = left[..]
            && let Some(one) = roads[a].joined(&roads[b])
        {
            roads[a] = one;
            roads.remove(b);
        }
    }
}

/// Why a road cannot be laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Short,
    OffTheGreen,
    Sharp,
    Close,
    /// It crosses a road by the end of a piece of it.
    Crossing,
}

impl Refusal {
    /// What the player is told.
    pub fn words(self) -> &'static str {
        match self {
            Refusal::Short => "Too short",
            Refusal::OffTheGreen => "Too near the edge",
            Refusal::Sharp => "Too sharp a corner",
            Refusal::Close => "Too close to another road",
            Refusal::Crossing => "End it on the crossing",
        }
    }
}

/// A road as it would be laid.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub size: RoadSize,
    pub width: f32,
    pub from: Vec2,
    pub to: Vec2,
    /// The roads it cuts, each with where, in order along it.
    pub cuts: Vec<(u32, Vec2)>,
    /// Whether its first end, and its last, is on no other road, and so round.
    pub open: [bool; 2],
    pub refusal: Option<Refusal>,
}

impl Plan {
    pub fn slab(&self) -> Slab {
        Slab::between(self.from, self.to, self.width)
    }

    /// The ground it would cover, its round ends too.
    pub fn footing(&self) -> Slab {
        let past = self.open.map(|open| if open { self.width / 2.0 } else { 0.0 });
        self.slab().longer(past[0], past[1])
    }
}

/// The end of a road that is as good as `place`.
fn end_by(roads: &[Road], place: Vec2) -> Option<Vec2> {
    let mut best: Option<(f32, Vec2)> = None;
    for road in roads {
        for end in [road.from, road.to] {
            let far = place.distance(end);
            if far < road.width / 2.0 + 24.0 && best.is_none_or(|(least, _)| far < least) {
                best = Some((far, end));
            }
        }
    }
    best.map(|(_, end)| end)
}

/// `place`, or the end of a road or the place on one that a road `width` wide that
/// ended there would run into: a road ends on another or well clear of it. A place it
/// gives is one it leaves where it is.
pub fn snap(roads: &[Road], place: Vec2, width: f32) -> Vec2 {
    if let Some(end) = end_by(roads, place) {
        return end;
    }
    let mut best = (f32::INFINITY, place);
    let mut take = |far: f32, to: Vec2| {
        if far < best.0 {
            best = (far, to);
        }
    };
    for road in roads {
        let on = nearest(road.from, road.to, place);
        // From the road's side, so that a wide one does not hide a narrow one by it.
        let far = place.distance(on) - road.width / 2.0;
        if far < width / 2.0 + ROOM {
            // Not a stub from an end: the end itself.
            let near = [road.from, road.to].into_iter().find(|end| end.distance(on) < LEAST);
            take(far, near.or_else(|| end_by(roads, on)).unwrap_or(on));
        }
    }
    best.1
}

/// The road from one place to another as it would be laid among `roads`.
pub fn plan(roads: &[Road], size: RoadSize, width: f32, from: Vec2, to: Vec2) -> Plan {
    let (from, to) = (snap(roads, from, width), snap(roads, to, width));
    let open = [from, to].map(|end| !roads.iter().any(|road| on_it(road, end)));
    let mut plan = Plan {
        size,
        width,
        from,
        to,
        cuts: Vec::new(),
        open,
        refusal: None,
    };
    plan.refusal = refusal(roads, &mut plan);
    let along = |place: Vec2| from.distance(place);
    plan.cuts.sort_by(|a, b| along(a.1).total_cmp(&along(b.1)).then(a.0.cmp(&b.0)));
    plan
}

/// Whether `place`, an end that was snapped, is on the road. A place worked out twice
/// can differ in its last bits.
fn on_it(road: &Road, place: Vec2) -> bool {
    nearest(road.from, road.to, place).distance(place) < 0.5
}

fn refusal(roads: &[Road], plan: &mut Plan) -> Option<Refusal> {
    let (from, to, width) = (plan.from, plan.to, plan.width);
    let way = (to - from).normalized();
    let ends = [(from, way), (to, way * -1.0)];
    if [from, to].iter().any(|&end| from_middle(end) > ROAD_REACH) {
        return Some(Refusal::OffTheGreen);
    }

    // What of it shows between the roads at its ends. A road it goes straight on from
    // covers none of it, and then it need only close the gap to the next.
    let goes_on = |road: &Road, end: Vec2, out: Vec2| {
        road.ends_at(end) && out.dot(road.way_from(end)) < -STRAIGHT
    };
    let covered = |(end, out): (Vec2, Vec2)| {
        roads
            .iter()
            .filter(|road| on_it(road, end) && !goes_on(road, end, out))
            .fold(0.0, |most: f32, road| most.max(road.width / 2.0))
    };
    let straight = ends.iter().any(|&(end, out)| roads.iter().any(|road| goes_on(road, end, out)));
    let shown = if straight { LEAST.min(width / 2.0 + ROOM) } else { LEAST };
    if from.distance(to) < (covered(ends[0]) + covered(ends[1]) + shown).max(LEAST) {
        return Some(Refusal::Short);
    }

    // The roads it meets, each with the ways it goes from there.
    let mut met: Vec<(&Road, Vec<Vec2>)> = Vec::new();
    for road in roads {
        let mut outs = Vec::new();
        for (end, out) in ends {
            if road.ends_at(end) {
                if out.dot(road.way_from(end)) > SHARPEST {
                    return Some(Refusal::Sharp);
                }
                outs.push(out);
            } else if on_it(road, end) {
                // It ends on the road's side: the road is cut there.
                if out.dot(road.way_from(road.from)).abs() > SHARPEST {
                    return Some(Refusal::Sharp);
                }
                plan.cuts.push((road.id, end));
                outs.push(out);
            }
        }
        if outs.is_empty()
            && let Some(at) = crossing(from, to, road.from, road.to)
        {
            if way.dot(road.way_from(road.from)).abs() > SHARPEST {
                return Some(Refusal::Sharp);
            }
            if [road.from, road.to, from, to].iter().any(|end| end.distance(at) < LEAST) {
                return Some(Refusal::Crossing);
            }
            plan.cuts.push((road.id, at));
            outs = vec![way, way * -1.0];
        }
        if !outs.is_empty() {
            met.push((road, outs));
        }
    }

    // And those it does not. One that goes on from a road it meets, straight or to the
    // other side, and comes no nearer than where it does, is in no one's way.
    for road in roads {
        let far = apart(from, to, road.from, road.to);
        if met.iter().any(|(other, _)| other.id == road.id)
            || far >= (width + road.width) / 2.0 + ROOM
        {
            continue;
        }
        let beside = met.iter().any(|(other, outs)| {
            [other.from, other.to].iter().any(|&joint| {
                let on = road.way_from(joint);
                road.ends_at(joint)
                    && far > nearest(from, to, joint).distance(joint) - 1.0
                    && (on.dot(other.way_from(joint)) < -STRAIGHT
                        || outs.iter().all(|out| out.dot(on) < 0.05))
            })
        });
        if !beside {
            return Some(Refusal::Close);
        }
    }

    let mut places: Vec<f32> = plan.cuts.iter().map(|cut| from.distance(cut.1)).collect();
    places.sort_by(f32::total_cmp);
    if places.windows(2).any(|pair| pair[1] - pair[0] < LEAST) {
        return Some(Refusal::Close);
    }
    None
}

/// Lays `plan`, which has no refusal, and gives the ids of its pieces.
pub fn lay(roads: &mut Vec<Road>, ids: &mut Ids, plan: &Plan) -> Vec<u32> {
    let mut places = vec![plan.from];
    for &(id, at) in &plan.cuts {
        let Some(road) = roads.iter_mut().find(|road| road.id == id) else {
            continue;
        };
        let rest = Road {
            id: ids.next_id(),
            from: at,
            ..road.clone()
        };
        road.to = at;
        roads.push(rest);
        if at != plan.from && at != plan.to {
            places.push(at);
        }
    }
    places.push(plan.to);
    places
        .windows(2)
        .map(|pair| {
            let id = ids.next_id();
            roads.push(Road {
                id,
                size: plan.size,
                width: plan.width,
                from: pair[0],
                to: pair[1],
            });
            id
        })
        .collect()
}

/// The piece of road at a place, the one whose middle is nearest.
pub fn road_at(roads: &[Road], place: Vec2) -> Option<&Road> {
    let far = |road: &Road| place.distance(nearest(road.from, road.to, place));
    roads
        .iter()
        .filter(|road| far(road) <= road.width / 2.0)
        .min_by(|a, b| far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id)))
}
