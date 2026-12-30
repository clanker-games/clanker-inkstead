//! Roads: pieces, straight or with one bend, that meet at their ends, in three sizes.
//! What the player draws is first a [`Plan`], which snaps to the roads there are and
//! says why it cannot be laid, and then pieces, with the roads it crosses cut where it
//! does.
//!
//! There is no list of crossings: pieces meet where they hold the same place, to the
//! bit, which every cut and every snap keeps.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::{Curve, Line};
use crate::ground::{Slab, from_middle};

/// How far from the middle of the green a road can go, by [`from_middle`].
pub const ROAD_REACH: f32 = 2200.0;
/// The least of a piece that shows between the roads at its ends.
pub const LEAST: f32 = 50.0;
/// The least room between the sides of two roads that do not meet.
pub const ROOM: f32 = 10.0;
/// The least radius of the inner side of a bend.
const INSIDE: f32 = 34.0;
/// The cosine of the least angle two roads meet at, 30 degrees.
const SHARPEST: f32 = 0.866;
/// The cosine of the most a road turns by and still goes straight on, 18 degrees.
const STRAIGHT: f32 = 0.95;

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

/// A piece of road.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Road {
    pub id: u32,
    pub size: RoadSize,
    /// How wide it was laid: a change of the tuning is for the roads after it.
    pub width: f32,
    pub from: Vec2,
    /// What it bends toward, and its middle when it is straight: see [`Curve`].
    pub bend: Vec2,
    pub to: Vec2,
    /// When it was laid, by the town's clock, and what a piece of it cost: see `purse.rs`.
    #[serde(default)]
    pub laid: u32,
    #[serde(default)]
    pub cost: f32,
}

impl Road {
    pub fn curve(&self) -> Curve {
        Curve {
            from: self.from,
            bend: self.bend,
            to: self.to,
        }
    }

    pub fn line(&self) -> Line {
        self.curve().line()
    }

    /// The same road along another line.
    fn along(&self, curve: Curve) -> Road {
        Road {
            from: curve.from,
            bend: curve.bend,
            to: curve.to,
            ..*self
        }
    }

    pub fn ends_at(&self, place: Vec2) -> bool {
        self.from == place || self.to == place
    }

    /// The way it goes from `end`, one of its ends.
    pub fn way_from(&self, end: Vec2) -> Vec2 {
        let curve = self.curve();
        if self.from == end { curve.way() } else { curve.reversed().way() }
    }

    /// Whether its first end, and its last, is an end of no other road, and so round.
    pub fn open(&self, roads: &[Road]) -> [bool; 2] {
        [self.from, self.to]
            .map(|end| !roads.iter().any(|other| other.id != self.id && other.ends_at(end)))
    }

    /// Whether its round shows at its first end, and at its last: no road that meets it
    /// there is as wide.
    pub fn round(&self, roads: &[Road]) -> [bool; 2] {
        [self.from, self.to].map(|end| {
            !roads.iter().any(|other| other.id != self.id && other.width >= self.width && other.ends_at(end))
        })
    }

    /// The ground it covers, its round ends too, and `more` on every side.
    pub fn footing(&self, roads: &[Road], more: f32) -> Vec<Slab> {
        footing(&self.line(), self.width, self.round(roads), more)
    }

    /// The two pieces that meet at `at` as one, when they are the parts of one line and
    /// alike in all else. A bend and its chord meet at both ends, so it is told which.
    fn joined(&self, other: &Road, at: Vec2) -> Option<Road> {
        // One laid later can still be undone by itself.
        if (self.size, self.width, self.laid) != (other.size, other.width, other.laid) || self.id == other.id {
            return None;
        }
        let to_it = |curve: Curve| if curve.to == at { curve } else { curve.reversed() };
        let one = to_it(self.curve()).joined(&to_it(other.curve()).reversed())?;
        // What the whole cost is what the parts did.
        let [a, b] = [self, other].map(|road| road.line().length());
        Some(Road {
            cost: if self.cost == other.cost { self.cost } else { (self.cost * a + other.cost * b) / (a + b) },
            ..self.along(if self.to == at { one } else { one.reversed() })
        })
    }
}

/// The ground under a road along `line`, which goes on by half its width where it is
/// `open`, and `more` on every side.
fn footing(line: &Line, width: f32, open: [bool; 2], more: f32) -> Vec<Slab> {
    let past = open.map(|open| if open { width / 2.0 + more } else { more });
    line.slabs(width + 2.0 * more, past)
}

/// A road as it looks: every row of pieces that go straight on from one another,
/// wherever others meet it.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    /// The id of its oldest piece, which a cut does not change.
    pub id: u32,
    pub size: RoadSize,
    pub width: f32,
    pub line: Line,
}

pub fn ways(roads: &[Road]) -> Vec<Way> {
    // An end by its road and whether it is the last of it.
    type End = (usize, bool);
    let place = |(k, last): End| if last { roads[k].to } else { roads[k].from };
    let ends: Vec<End> = (0..roads.len()).flat_map(|k| [(k, false), (k, true)]).collect();
    // The end each goes straight on to, if any.
    let onto = |end: End| -> Option<End> {
        let (road, at) = (&roads[end.0], place(end));
        let out = road.way_from(at);
        let on = |other: End| roads[other.0].way_from(at).dot(out);
        (ends.iter().copied())
            .filter(|&other| other.0 != end.0 && place(other) == at)
            .filter(|&(k, _)| (roads[k].size, roads[k].width) == (road.size, road.width))
            .filter(|&other| on(other) < -STRAIGHT)
            .min_by(|&a, &b| on(a).total_cmp(&on(b)))
    };
    let onto: Vec<Option<End>> = ends.iter().map(|&end| onto(end)).collect();
    let next = |end: End| -> Option<End> {
        let other = onto[end.0 * 2 + usize::from(end.1)]?;
        (onto[other.0 * 2 + usize::from(other.1)] == Some(end)).then_some(other)
    };

    let mut taken = vec![false; roads.len()];
    let mut ways = Vec::new();
    for (k, road) in roads.iter().enumerate() {
        if std::mem::replace(&mut taken[k], true) {
            continue;
        }
        // On from its end, and then on from its beginning.
        let mut line = road.line();
        for side in [true, false] {
            let mut end = (k, side);
            while let Some((other, last)) = next(end)
                && !std::mem::replace(&mut taken[other], true)
            {
                let more = roads[other].line();
                line = line.and(if last { more.reversed() } else { more });
                end = (other, !last);
            }
            line = line.reversed();
        }
        ways.push(Way {
            id: road.id,
            size: road.size,
            width: road.width,
            line,
        });
    }
    ways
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
            && let Some(one) = roads[a].joined(&roads[b], end)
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
    /// It bends by less than it is wide.
    Tight,
    /// It ends in the river, or too near it.
    InWater,
    /// It crosses the river at a slant.
    AlongWater,
    /// It runs by the river, or meets another road there.
    NearWater,
    OnHill,
    /// The town has too little gold for it.
    Gold,
}

impl Refusal {
    /// It as the player is told.
    pub fn words(self) -> &'static str {
        match self {
            Refusal::Short => "Too short",
            Refusal::OffTheGreen => "Too near the edge",
            Refusal::Sharp => "Too sharp a corner",
            Refusal::Close => "Too close to another road",
            Refusal::Crossing => "End it on the crossing",
            Refusal::Tight => "Too tight a bend",
            Refusal::InWater => "Keep its ends away from the river",
            Refusal::AlongWater => "Cross the river more squarely",
            Refusal::NearWater => "Keep farther from the river",
            Refusal::OnHill => "Go round the hills",
            Refusal::Gold => "Not enough gold yet",
        }
    }
}

/// Where a road that is drawn cuts another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub road: u32,
    pub at: Vec2,
    /// How far along the road that is cut it is, and along the one that is drawn.
    pub on: f32,
    pub along: f32,
}

/// A road as it would be laid.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub size: RoadSize,
    pub width: f32,
    pub curve: Curve,
    /// The roads it cuts, from its beginning to its end.
    pub cuts: Vec<Cut>,
    /// Whether its first end, and its last, is on no other road.
    pub open: [bool; 2],
    /// Whether its round shows there: it is on no road as wide.
    pub round: [bool; 2],
    pub refusal: Option<Refusal>,
    /// What a piece of it costs, once it is `priced`, and when it is laid.
    pub cost: f32,
    pub laid: u32,
}

impl Plan {
    /// The ground it would cover, its round ends too.
    pub fn footing(&self) -> Vec<Slab> {
        footing(&self.curve.line(), self.width, self.round, 0.0)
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
    for road in roads {
        let (on, _) = road.line().nearest(place);
        // From the road's side, so that a wide one does not hide a narrow one by it.
        let far = place.distance(on) - road.width / 2.0;
        if far < width / 2.0 + ROOM && far < best.0 {
            // Not a stub from an end: the end itself. An open one is to show from under it.
            let ends = [road.from, road.to].into_iter().zip(road.open(roads));
            let least = |open: bool| if open { LEAST + width / 2.0 } else { LEAST };
            let near = ends.filter(|&(end, open)| end.distance(on) < least(open)).map(|(end, _)| end).next();
            best = (far, near.or_else(|| end_by(roads, on)).unwrap_or(on));
        }
    }
    best.1
}

/// How far the hand can be from a bend that goes smoothly on from a road, as the sine
/// of the angle at the road's end, for the bend to be that one.
const SMOOTH: f32 = 0.16;

/// The curve between two places that were snapped whose middle is drawn aside by
/// `pull`. A small pull is none, and one that nearly goes on from the road at an end,
/// or squarely out of its side, does so, at both ends where it can.
pub fn bent(roads: &[Road], from: Vec2, to: Vec2, pull: Vec2) -> Curve {
    let straight = Curve::straight(from, to);
    if pull.length() < 12.0 {
        return straight;
    }
    // The middle of the curve is half as far aside as its bend.
    let hand = straight.bend + pull * 2.0;
    // The way of an end that is nearest the hand's, and how far from it that is.
    let near = |end: Vec2| -> Option<(Vec2, f32)> {
        let out = hand - end;
        let mut ways = Vec::new();
        for road in roads {
            if road.ends_at(end) {
                ways.push(road.way_from(end) * -1.0);
            } else if on_it(&road.line(), end) {
                let line = road.line();
                let aside = line.at(line.nearest(end).1).1.perpendicular();
                ways.extend([aside, aside * -1.0]);
            }
        }
        (ways.into_iter())
            .filter(|&way| out.dot(way) > 0.0)
            .map(|way| (way, out.dot(way.perpendicular()).abs() / out.length()))
            .filter(|&(_, off)| off < SMOOTH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    };
    let along = |end: Vec2, way: Vec2| end + way * (hand - end).dot(way);
    let bend = match (near(from), near(to)) {
        // Smooth at both ends, if that is near the hand, and else at the nearer one.
        (Some((a, off)), Some((b, other_off))) => {
            let turn = a.x * b.y - a.y * b.x;
            let far = (to - from).x * b.y - (to - from).y * b.x;
            let both = from + a * (far / turn);
            let reach = 0.32 * (hand - from).length().max((hand - to).length());
            let ahead = far / turn > 0.0 && (both - to).dot(b) > 0.0;
            if turn.abs() > 0.05 && ahead && both.distance(hand) < reach {
                both
            } else if off <= other_off {
                along(from, a)
            } else {
                along(to, b)
            }
        }
        (Some((way, _)), None) => along(from, way),
        (None, Some((way, _))) => along(to, way),
        (None, None) => hand,
    };
    Curve { from, bend, to }
}

/// The straight road from one place to another as it would be laid among `roads`.
pub fn plan(roads: &[Road], size: RoadSize, width: f32, from: Vec2, to: Vec2) -> Plan {
    let curve = Curve::straight(snap(roads, from, width), snap(roads, to, width));
    plan_along(roads, size, width, curve)
}

/// The road along a line whose ends were snapped as it would be laid among `roads`.
pub fn plan_along(roads: &[Road], size: RoadSize, width: f32, curve: Curve) -> Plan {
    let lines: Vec<Line> = roads.iter().map(Road::line).collect();
    let mut plan = Plan {
        size,
        width,
        curve,
        cuts: Vec::new(),
        open: [curve.from, curve.to].map(|end| !lines.iter().any(|line| on_it(line, end))),
        round: [curve.from, curve.to].map(|end| {
            !roads.iter().zip(&lines).any(|(road, line)| road.width >= width && on_it(line, end))
        }),
        refusal: None,
        cost: 0.0,
        laid: 0,
    };
    plan.refusal = refusal(roads, &lines, &mut plan);
    plan.cuts.sort_by(|a, b| a.along.total_cmp(&b.along).then(a.road.cmp(&b.road)));
    plan
}

/// Whether `place`, an end that was snapped, is on the line of a road. A place worked
/// out twice can differ in its last bits.
fn on_it(line: &Line, place: Vec2) -> bool {
    line.off(place) < 0.5
}

fn refusal(roads: &[Road], lines: &[Line], plan: &mut Plan) -> Option<Refusal> {
    let (curve, width) = (plan.curve, plan.width);
    let line = curve.line();
    let long = line.length();
    // Its ends, the way it goes from each, and how far along it each is.
    let ends = [
        (curve.from, curve.way(), 0.0),
        (curve.to, curve.reversed().way(), long),
    ];
    let of = || roads.iter().zip(lines);
    if line.0.iter().any(|&place| from_middle(place) > ROAD_REACH) {
        return Some(Refusal::OffTheGreen);
    }

    // What of it shows between the roads at its ends. A road it goes straight on from
    // covers none of it, and then it need only close the gap to the next.
    let goes_on = |road: &Road, end: Vec2, out: Vec2| {
        road.ends_at(end) && out.dot(road.way_from(end)) < -STRAIGHT
    };
    let covered = |(end, out, _): (Vec2, Vec2, f32)| {
        of().filter(|(road, on)| on_it(on, end) && !goes_on(road, end, out))
            .fold(0.0, |most: f32, (road, _)| most.max(road.width / 2.0))
    };
    let straight = ends.iter().any(|&(end, out, _)| roads.iter().any(|road| goes_on(road, end, out)));
    let shown = if straight { LEAST.min(width / 2.0 + ROOM) } else { LEAST };
    if long < (covered(ends[0]) + covered(ends[1]) + shown).max(LEAST) {
        return Some(Refusal::Short);
    }
    if curve.tightest() < width / 2.0 + INSIDE {
        return Some(Refusal::Tight);
    }

    // The roads it meets, each with the ways it goes from there and how far along it
    // that is.
    let mut met: Vec<(&Road, Vec<Vec2>, Vec<f32>)> = Vec::new();
    // Whether it keeps clear of a road all along, but for where it goes from `meets`.
    let clear = |road: &Road, on: &Line, meets: &[f32]| {
        let need = (width + road.width) / 2.0 + ROOM;
        let count = (long / 15.0).ceil() as u32;
        (0..=count).all(|k| {
            let along = long * k as f32 / count as f32;
            let from_it = meets.iter().fold(long, |least, meet| least.min((along - meet).abs()));
            on.off(line.at(along).0) >= need.min(from_it * 0.4) - 1.0
        })
    };
    for (road, on) in of() {
        let (mut outs, mut meets) = (Vec::new(), Vec::new());
        let mut touched = Vec::new();
        for (end, out, along) in ends {
            if road.ends_at(end) {
                if out.dot(road.way_from(end)) > SHARPEST {
                    return Some(Refusal::Sharp);
                }
            } else if on_it(on, end) {
                // It ends on the road's side: the road is cut there.
                let far = on.nearest(end).1;
                if out.dot(on.at(far).1).abs() > SHARPEST {
                    return Some(Refusal::Sharp);
                }
                plan.cuts.push(Cut {
                    road: road.id,
                    at: end,
                    on: far,
                    along,
                });
            } else {
                continue;
            }
            outs.push(out);
            meets.push(along);
            touched.push(end);
        }
        for (at, along, far) in line.crossings(on) {
            if touched.iter().any(|end| end.distance(at) < 1.0) {
                continue;
            }
            let way = line.at(along).1;
            if way.dot(on.at(far).1).abs() > SHARPEST {
                return Some(Refusal::Sharp);
            }
            // An open end is to show from under the wider of the two.
            let [first, last] = road.open(roads);
            let least = |open: bool, other: f32| if open { LEAST + other / 2.0 } else { LEAST };
            let shows = far >= least(first, width)
                && on.length() - far >= least(last, width)
                && along >= least(plan.open[0], road.width)
                && long - along >= least(plan.open[1], road.width);
            if !shows {
                return Some(Refusal::Crossing);
            }
            plan.cuts.push(Cut {
                road: road.id,
                at,
                on: far,
                along,
            });
            outs.extend([way, way * -1.0]);
            meets.push(along);
        }
        if outs.is_empty() {
            continue;
        }
        // Where one bends, they part for good: they do not come by each other again.
        if !(curve.is_straight() && road.curve().is_straight()) && !clear(road, on, &meets) {
            return Some(Refusal::Close);
        }
        met.push((road, outs, meets));
    }

    // And those it does not. One that goes on from a road it meets, straight or to the
    // other side, and comes no nearer than where it does, is in no one's way.
    for (road, on) in of() {
        if met.iter().any(|(other, ..)| other.id == road.id) {
            continue;
        }
        let far = line.apart(on);
        if far >= (width + road.width) / 2.0 + ROOM {
            continue;
        }
        let beside = met.iter().any(|(other, outs, meets)| {
            [other.from, other.to].iter().any(|&joint| {
                let goes = |road: &Road| road.way_from(joint);
                road.ends_at(joint)
                    && far > line.off(joint) - 1.0
                    && (goes(road).dot(goes(other)) < -STRAIGHT
                        || outs.iter().all(|out| out.dot(goes(road)) < 0.05))
            }) && clear(road, on, meets)
        });
        if !beside {
            return Some(Refusal::Close);
        }
    }

    // Two cuts of one road, or of this one, leave a piece between them.
    for (k, a) in plan.cuts.iter().enumerate() {
        for b in &plan.cuts[k + 1..] {
            let on_one = a.road == b.road && (a.on - b.on).abs() < LEAST;
            if on_one || (a.along - b.along).abs() < LEAST {
                return Some(Refusal::Close);
            }
        }
    }
    None
}

/// Lays `plan`, which has no refusal, and gives the ids of its pieces.
pub fn lay(roads: &mut Vec<Road>, ids: &mut Ids, plan: &Plan) -> Vec<u32> {
    // From the far end of each road that is cut, so that what is left of it for the
    // next cut is its beginning.
    let mut cuts = plan.cuts.clone();
    cuts.sort_by(|a, b| a.road.cmp(&b.road).then(b.on.total_cmp(&a.on)));
    for cut in cuts {
        let Some(road) = roads.iter_mut().find(|road| road.id == cut.road) else {
            continue;
        };
        let [first, rest] = road.curve().split(cut.on, cut.at);
        let rest = Road {
            id: ids.next_id(),
            ..road.along(rest)
        };
        *road = road.along(first);
        roads.push(rest);
    }

    let mut pieces = Vec::new();
    let (mut left, mut before) = (plan.curve, 0.0);
    for cut in &plan.cuts {
        if cut.at != plan.curve.from && cut.at != plan.curve.to {
            let [piece, rest] = left.split(cut.along - before, cut.at);
            pieces.push(piece);
            (left, before) = (rest, cut.along);
        }
    }
    pieces.push(left);
    pieces
        .into_iter()
        .map(|Curve { from, bend, to }| {
            let id = ids.next_id();
            roads.push(Road {
                id,
                size: plan.size,
                width: plan.width,
                from,
                bend,
                to,
                laid: plan.laid,
                cost: plan.cost,
            });
            id
        })
        .collect()
}

/// The piece of road at a place, the one whose middle is nearest.
pub fn road_at(roads: &[Road], place: Vec2) -> Option<&Road> {
    roads
        .iter()
        .map(|road| (road, road.line().off(place)))
        .filter(|(road, far)| *far <= road.width / 2.0)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.id.cmp(&b.0.id)))
        .map(|(road, _)| road)
}
