//! What families need and how it reaches them. Water, bread, work and a chapel come
//! from the buildings the player places, each to so many families, as far as they walk
//! along the roads: a wide road is quicker to walk than a narrow one, and where no road
//! goes nobody does. What comes of it is `town.rs`.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::curve::Line;
use crate::fields::ways_to_mills;
use crate::ground::grown;
use crate::homes::Kind;
use crate::roads::Road;
use crate::town::{GROWING, House, Town};

/// What a family needs, in the order it does: without water nobody comes, with bread
/// two families live in a house, with work it fills and grows, and by a chapel, in a
/// better street, it grows to three floors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    Water,
    Bread,
    Work,
    Chapel,
    /// A place that makes the street a better one to live in: by one there is room for a
    /// family more in a house, by two kinds for two and by four for three.
    Comfort,
}

impl Need {
    pub const ALL: [Need; 5] = [Need::Water, Need::Bread, Need::Work, Need::Chapel, Need::Comfort];
}

/// Which of the needs a house has met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Met {
    pub water: bool,
    pub bread: bool,
    pub work: bool,
    pub chapel: bool,
    pub comfort: bool,
}

impl Need {
    pub fn name(self) -> &'static str {
        match self {
            Need::Water => "water",
            Need::Bread => "bread",
            Need::Work => "work",
            Need::Chapel => "a chapel",
            Need::Comfort => "comfort",
        }
    }
}

impl Met {
    pub fn has(&self, need: Need) -> bool {
        match need {
            Need::Water => self.water,
            Need::Bread => self.bread,
            Need::Work => self.work,
            Need::Chapel => self.chapel,
            Need::Comfort => self.comfort,
        }
    }

    fn set(&mut self, need: Need) {
        match need {
            Need::Water => self.water = true,
            Need::Bread => self.bread = true,
            Need::Work => self.work = true,
            Need::Chapel => self.chapel = true,
            Need::Comfort => self.comfort = true,
        }
    }

    /// The most families that come to a house of `room` families, by what the town wants:
    /// with `leaving` in the tuning, also the most that stay.
    pub fn keeps(&self, room: u32, wants: Wants) -> u32 {
        match (self.water, self.bread, self.work) {
            (false, ..) => 0,
            (true, false, _) => if wants.bread { 0 } else { room.min(1) },
            (true, true, false) => if wants.work { 0 } else { room.min(2) },
            _ => room,
        }
    }
}

/// What a town has grown to. It is not forgotten when it shrinks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    #[default]
    Hamlet,
    /// No family comes without bread.
    Village,
    /// Nor without work.
    Town,
}

impl Rank {
    pub fn name(self) -> &'static str {
        match self {
            Rank::Hamlet => "Hamlet",
            Rank::Village => "Village",
            Rank::Town => "Town",
        }
    }

    pub fn wants(self) -> Wants {
        Wants {
            bread: self >= Rank::Village,
            work: self >= Rank::Town,
        }
    }
}

/// What a house must have for any family to come, beside water.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    pub bread: bool,
    pub work: bool,
}

impl Wants {
    pub fn has(self, need: Need) -> bool {
        match need {
            Need::Water => true,
            Need::Bread => self.bread,
            Need::Work => self.work,
            Need::Chapel | Need::Comfort => false,
        }
    }
}

/// A building the player places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Building {
    Well,
    Mill,
    Market,
    Chapel,
    Guildhall,
    /// It stands at the river, and turns with it.
    Watermill,
    /// It stands at the river too.
    Fishery,
    Smithy,
    /// It is cut into the foot of a hill.
    Quarry,
    Inn,
    Square,
    Garden,
    Orchard,
    Cross,
}

impl Building {
    pub const ALL: [Building; 14] = [
        Building::Well,
        Building::Mill,
        Building::Market,
        Building::Chapel,
        Building::Guildhall,
        Building::Watermill,
        Building::Fishery,
        Building::Smithy,
        Building::Quarry,
        Building::Inn,
        Building::Square,
        Building::Garden,
        Building::Orchard,
        Building::Cross,
    ];

    pub fn kind(self) -> Kind {
        match self {
            Building::Well => Kind::Well,
            Building::Mill => Kind::Windmill,
            Building::Market => Kind::Market,
            Building::Chapel => Kind::Chapel,
            Building::Guildhall => Kind::Guildhall,
            Building::Watermill => Kind::Watermill,
            Building::Fishery => Kind::Fishery,
            Building::Smithy => Kind::Smithy,
            Building::Quarry => Kind::Quarry,
            Building::Inn => Kind::Inn,
            Building::Square => Kind::Square,
            Building::Garden => Kind::Garden,
            Building::Orchard => Kind::Orchard,
            Building::Cross => Kind::Cross,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Building::Well => "Well",
            Building::Mill => "Windmill",
            Building::Market => "Market",
            Building::Chapel => "Chapel",
            Building::Guildhall => "Guildhall",
            Building::Watermill => "Watermill",
            Building::Fishery => "Fishery",
            Building::Smithy => "Smithy",
            Building::Quarry => "Quarry",
            Building::Inn => "Inn",
            Building::Square => "Square",
            Building::Garden => "Garden",
            Building::Orchard => "Orchard",
            Building::Cross => "Stone cross",
        }
    }

    pub fn of(kind: Kind) -> Option<Building> {
        Building::ALL.into_iter().find(|building| building.kind() == kind)
    }

    pub fn gives(self) -> Need {
        match self {
            Building::Well => Need::Water,
            Building::Mill | Building::Watermill | Building::Fishery => Need::Bread,
            Building::Market | Building::Guildhall | Building::Smithy | Building::Quarry => Need::Work,
            Building::Chapel => Need::Chapel,
            Building::Inn | Building::Square | Building::Garden | Building::Orchard | Building::Cross => Need::Comfort,
        }
    }

    /// Whether it grinds what the fields give.
    pub fn is_mill(self) -> bool {
        matches!(self, Building::Mill | Building::Watermill)
    }

    /// Whether a street is a better one by it. The guildhall is, over the work it gives.
    pub fn is_comfort(self) -> bool {
        self.gives() == Need::Comfort || self == Building::Guildhall
    }
}

/// How many families more a house has room for by the kinds of comfort in its reach.
pub fn better(comforts: u32) -> u32 {
    u32::from(comforts > 0) + u32::from(comforts > 1) + u32::from(comforts > 3)
}

/// The numbers of a building that the player places.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceTuning {
    pub serves: u32,
    /// Of a mill, how many of those it feeds by itself, with no field.
    #[serde(default)]
    pub own: u32,
    pub reach: f32,
    /// The families the town has for the first, and more for each after it.
    pub first: u32,
    pub every: u32,
    /// What the first costs, and by how much of that each after it costs more.
    pub gold: f32,
    pub more: f32,
}

/// A place on a road: the road, by its place in the list, and how far along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub road: usize,
    pub along: f32,
}

/// The roads as they are walked.
pub struct Walks<'a> {
    roads: &'a [Road],
    lines: Vec<Line>,
    /// Where a door by each can be.
    bounds: Vec<Rect>,
    long: Vec<f32>,
    /// What a unit of each costs to walk.
    pace: Vec<f32>,
    /// The joints at the two ends of each, and what goes from each joint: the
    /// joint it comes to, what it costs and which road it is.
    ends: Vec<[usize; 2]>,
    from: Vec<Vec<(usize, f32, usize)>>,
}

impl<'a> Walks<'a> {
    pub fn new(roads: &'a [Road], tuning: &Tuning) -> Walks<'a> {
        let mut joints: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        // Pieces that meet hold one place, but one may have a zero below nought.
        let mut joint = |at: Vec2| {
            let next = joints.len();
            *joints.entry(((at.x + 0.0).to_bits(), (at.y + 0.0).to_bits())).or_insert(next)
        };
        let ends: Vec<[usize; 2]> = roads.iter().map(|road| [joint(road.from), joint(road.to)]).collect();
        let lines: Vec<Line> = roads.iter().map(Road::line).collect();
        let long: Vec<f32> = lines.iter().map(Line::length).collect();
        let pace: Vec<f32> = roads.iter().map(|road| tuning.road(road.size).pace).collect();
        let mut from = vec![Vec::new(); joints.len()];
        for (k, &[a, b]) in ends.iter().enumerate() {
            from[a].push((b, long[k] * pace[k], k));
            from[b].push((a, long[k] * pace[k], k));
        }
        Walks {
            roads,
            bounds: (lines.iter().zip(roads))
                .map(|(line, road)| grown(line.bounds(), road.width / 2.0 + 60.0))
                .collect(),
            lines,
            long,
            pace,
            ends,
            from,
        }
    }

    /// The place on a road that is nearest a gate on it.
    pub fn gate(&self, at: Vec2) -> Option<Door> {
        (0..self.roads.len())
            .filter(|&k| self.bounds[k].contains(at))
            .map(|k| {
                let (on, along) = self.lines[k].nearest(at);
                (on.distance(at) - self.roads[k].width / 2.0, Door { road: k, along })
            })
            .filter(|(off, _)| *off < 5.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, door)| door)
    }

    /// Where the door of a house is on the road before it, if there is one.
    pub fn door(&self, house: &House) -> Option<Door> {
        let at = house.door();
        (0..self.roads.len())
            .filter(|&k| self.bounds[k].contains(at))
            .map(|k| {
                let (on, along) = self.lines[k].nearest(at);
                (on.distance(at) - self.roads[k].width / 2.0, Door { road: k, along })
            })
            .filter(|(_, door)| house.by(&self.lines[door.road], self.roads[door.road].width))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, door)| door)
    }

    /// How far it is from a door to every joint, for those within `reach`.
    pub fn far(&self, door: Door, reach: f32) -> Vec<f32> {
        let mut far = vec![f32::INFINITY; self.from.len()];
        // Lengths are never below nought, and so their bits go as they do.
        let mut next = BinaryHeap::new();
        let [a, b] = self.ends[door.road];
        let (along, pace) = (door.along * self.pace[door.road], self.pace[door.road]);
        for (joint, cost) in [(a, along), (b, (self.long[door.road] * pace - along).max(0.0))] {
            if cost <= reach && cost < far[joint] {
                far[joint] = cost;
                next.push(Reverse((cost.to_bits(), joint)));
            }
        }
        while let Some(Reverse((bits, joint))) = next.pop() {
            let cost = f32::from_bits(bits);
            if cost > far[joint] {
                continue;
            }
            for &(other, more, _) in &self.from[joint] {
                let cost = cost + more;
                if cost <= reach && cost < far[other] {
                    far[other] = cost;
                    next.push(Reverse((cost.to_bits(), other)));
                }
            }
        }
        far
    }

    /// How far it is from the door that `far` was worked out from to another.
    pub fn between(&self, from: Door, far: &[f32], to: Door) -> f32 {
        let ([a, b], pace) = (self.ends[to.road], self.pace[to.road]);
        let ends = (far[a] + to.along * pace).min(far[b] + (self.long[to.road] - to.along) * pace);
        if from.road == to.road {
            ends.min((from.along - to.along).abs() * pace)
        } else {
            ends
        }
    }

    /// The quickest way from one door to another within `reach`: the places it goes
    /// through, each with half the width of the road there.
    pub fn way(&self, from: Door, to: Door, reach: f32) -> Option<Vec<(Vec2, f32)>> {
        let far = self.far(from, reach);
        let whole = self.between(from, &far, to);
        if whole > reach {
            return None;
        }
        let near = |a: f32, b: f32| (a - b).abs() <= 0.01 + b * 1e-5;
        if from.road == to.road && near((from.along - to.along).abs() * self.pace[to.road], whole) {
            return Some(self.stretch(from.road, from.along, to.along));
        }
        // Back from its end, joint by joint, each by the road it was come to by.
        let ([a, b], pace) = (self.ends[to.road], self.pace[to.road]);
        let mut parts = Vec::new();
        let mut joint = if near(far[a] + to.along * pace, whole) {
            parts.push((to.road, 0.0, to.along));
            a
        } else {
            parts.push((to.road, self.long[to.road], to.along));
            b
        };
        let first = |joint: usize| {
            let ([a, b], long) = (self.ends[from.road], self.long[from.road]);
            let pace = self.pace[from.road];
            [(a, 0.0, from.along), (b, long, long - from.along)]
                .into_iter()
                .find(|&(end, _, far_to)| end == joint && near(far_to * pace, far[joint]))
        };
        loop {
            if let Some((_, end, _)) = first(joint) {
                parts.push((from.road, from.along, end));
                break;
            }
            let back = |&&(other, more, _): &&(usize, f32, usize)| far[other] < far[joint] && near(far[other] + more, far[joint]);
            let &(other, _, road) = self.from[joint].iter().find(back)?;
            let long = self.long[road];
            let ends = if self.ends[road][0] == other { (0.0, long) } else { (long, 0.0) };
            parts.push((road, ends.0, ends.1));
            joint = other;
        }
        Some(parts.into_iter().rev().flat_map(|(road, low, high)| self.stretch(road, low, high)).collect())
    }

    /// The places of a road from one place along it to another, either way.
    fn stretch(&self, road: usize, from: f32, to: f32) -> Vec<(Vec2, f32)> {
        let (line, half) = (&self.lines[road], self.roads[road].width / 2.0);
        let (low, high) = (from.min(to), from.max(to));
        let mut places = vec![line.at(low).0];
        let mut along = 0.0;
        for (a, b) in line.steps() {
            along += a.distance(b);
            if along > low + 1.0 && along < high - 1.0 {
                places.push(b);
            }
        }
        places.push(line.at(high).0);
        if to < from {
            places.reverse();
        }
        places.into_iter().map(|at| (at, half)).collect()
    }

    /// The stretches of road within `reach` of a door, each as the places along it.
    pub fn within(&self, door: Door, reach: f32) -> Vec<Vec<Vec2>> {
        let far = self.far(door, reach);
        let mut found = Vec::new();
        for (k, line) in self.lines.iter().enumerate() {
            let (long, pace, [a, b]) = (self.long[k], self.pace[k], self.ends[k]);
            // From its beginning, from its end, and from the door when it is on it.
            let mut parts = Vec::new();
            if far[a] < reach {
                parts.push((0.0, ((reach - far[a]) / pace).min(long)));
            }
            if door.road == k {
                let more = reach / pace;
                parts.push(((door.along - more).max(0.0), (door.along + more).min(long)));
            }
            if far[b] < reach {
                parts.push(((long - (reach - far[b]) / pace).max(0.0), long));
            }
            parts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut whole: Vec<(f32, f32)> = Vec::new();
            for part in parts {
                match whole.last_mut() {
                    Some(last) if part.0 <= last.1 => last.1 = last.1.max(part.1),
                    _ => whole.push(part),
                }
            }
            for (low, high) in whole {
                let count = ((high - low) / 40.0).ceil().max(1.0) as u32;
                let at = |k: u32| line.at(low + (high - low) * k as f32 / count as f32).0;
                found.push((0..=count).map(at).collect());
            }
        }
        found
    }
}

/// What every house has, and what every building has left to give.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Supply {
    pub met: Vec<Met>,
    /// Of each house and each need, the building it is met by.
    pub by: Vec<[Option<usize>; 5]>,
    /// The families each building could still take, by its place among the houses.
    pub left: Vec<u32>,
}

/// Which houses each building can serve, the nearest first. It is the walking, which is
/// slow, and `deal` shares out by it, which is not.
pub struct Reach {
    /// Of each need, the way as bits that sort as it does, the house and the building.
    pairs: [Vec<(u32, usize, usize)>; 5],
    /// The families each building can serve: a mill as many as it has grain for.
    pub serves: Vec<u32>,
    /// The families each house has room for, by the comforts in its reach too, and how
    /// many kinds of those there are.
    pub rooms: Vec<u32>,
    pub comforts: Vec<u32>,
    /// Those with a garden that feeds them.
    fed: Vec<bool>,
    wants: Wants,
}

impl Reach {
    /// Of a town, were `houses` what stands in it.
    pub fn of(town: &Town, houses: &[House], walks: &Walks, tuning: &Tuning) -> Reach {
        let doors: Vec<Option<Door>> = houses.iter().map(|house| walks.door(house)).collect();
        let service = |k: usize| Building::of(houses[k].kind).filter(|_| houses[k].age == GROWING);
        let mut pairs: [Vec<(u32, usize, usize)>; 5] = Default::default();
        let mut kinds = vec![0_u32; houses.len()];
        let mut mills = Vec::new();
        for (k, door) in doors.iter().enumerate() {
            let (Some(building), Some(door)) = (service(k), *door) else {
                continue;
            };
            let reach = tuning.building(building).reach;
            let far = walks.far(door, if building.is_mill() { reach.max(tuning.field.reach) } else { reach });
            for (other, to) in doors.iter().enumerate() {
                if houses[other].kind.room() > 0
                    && let Some(to) = *to
                {
                    let cost = walks.between(door, &far, to);
                    if cost <= reach {
                        pairs[building.gives() as usize].push((cost.to_bits(), other, k));
                        if building.is_comfort() {
                            kinds[other] |= 1 << building as u32;
                        }
                    }
                }
            }
            if building.is_mill() {
                mills.push((k, far, door));
            }
        }
        for pairs in &mut pairs {
            pairs.sort_unstable();
        }
        let mut serves: Vec<u32> = (0..houses.len())
            .map(|k| service(k).map_or(0, |building| tuning.building(building).serves))
            .collect();
        // What each mill has room for, and then what the fields bring it, the first built first.
        for (k, ..) in &mills {
            let house = &houses[*k];
            let most = town.mill_most(house, tuning);
            let own = Building::of(house.kind).map_or(0, |building| tuning.building(building).own);
            serves[*k] = own.min(most);
        }
        let mut grain: Vec<u32> = town.fields.iter().map(|field| field.grain(tuning)).collect();
        for (field, mill) in ways_to_mills(&town.fields, walks, &mills, tuning.field.reach, houses) {
            let more = grain[field].min(town.mill_most(&houses[mill], tuning) - serves[mill]);
            serves[mill] += more;
            grain[field] -= more;
        }
        let comforts: Vec<u32> = kinds.iter().map(|kinds| kinds.count_ones()).collect();
        Reach {
            pairs,
            serves,
            rooms: (houses.iter().zip(&comforts))
                .map(|(house, &comforts)| match house.kind.room() {
                    0 => 0,
                    room => room + better(comforts),
                })
                .collect(),
            comforts,
            fed: houses.iter().map(|house| house.kind.has_garden()).collect(),
            wants: town.rank.wants(),
        }
    }

    /// The buildings that give a need to those in their reach, and the houses they could
    /// give it to.
    pub fn pairs(&self, need: Need) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.pairs[need as usize].iter().map(|&(_, house, by)| (house, by))
    }

    /// How much a house of so many families takes. An empty one keeps what the first
    /// family must have, and a chapel is for all who come to it.
    fn takes(&self, need: Need, families: u32) -> u32 {
        match need {
            Need::Chapel | Need::Comfort => 0,
            _ => families.max(u32::from(self.wants.has(need))),
        }
    }

    /// Shares out what the buildings give among houses of so many `families`: the
    /// nearest house to a building is served first, and a house whole or not at all.
    pub fn deal(&self, families: &[u32]) -> Supply {
        let mut supply = Supply {
            met: vec![Met::default(); families.len()],
            by: vec![[None; 5]; families.len()],
            left: self.serves.clone(),
        };
        for (met, _) in supply.met.iter_mut().zip(&self.fed).filter(|(_, fed)| **fed) {
            met.bread = true;
        }
        for (need, pairs) in Need::ALL.into_iter().zip(&self.pairs) {
            for &(_, house, by) in pairs {
                let takes = self.takes(need, families[house]);
                if !supply.met[house].has(need) && supply.left[by] >= takes {
                    supply.met[house].set(need);
                    supply.by[house][need as usize] = Some(by);
                    supply.left[by] -= takes;
                }
            }
        }
        supply
    }

    /// Whether every family of the `families` can stay by `is` that could by `was`, and
    /// every empty house be lived in.
    pub fn as_good(&self, is: &Supply, was: &Supply, families: &[u32]) -> bool {
        self.taken(is, was, families).is_none()
    }

    /// What somebody has by `was` and not by `is`, and has to leave for.
    pub fn taken(&self, is: &Supply, was: &Supply, families: &[u32]) -> Option<Need> {
        (0..families.len().min(was.met.len())).find_map(|k| {
            let keeps = |supply: &Supply| supply.met[k].keeps(self.rooms[k], self.wants);
            let worse = keeps(is) < keeps(was).min(families[k].max(1));
            worse.then(|| Need::ALL.into_iter().find(|&need| was.met[k].has(need) && !is.met[k].has(need)))?
        })
    }

    /// How many families there are when all have come who would.
    pub fn fill(&self, families: &[u32]) -> u32 {
        let (mut families, mut supply) = (families.to_vec(), self.deal(families));
        for k in 0..families.len() {
            while families[k] < supply.met[k].keeps(self.rooms[k], self.wants)
                && self.one_more(&mut supply, &mut families, k).is_ok()
            {}
        }
        families.iter().sum()
    }

    /// Has a family more in a house that has all it needs, if nobody has to leave for
    /// it, or gives what there is too little of. Where the building the house goes to
    /// is full, some may go to another of its kind that is not.
    pub fn one_more(&self, supply: &mut Supply, families: &mut [u32], house: usize) -> Result<(), Need> {
        let had = families[house];
        families[house] += 1;
        let more = Need::ALL.map(|need| self.takes(need, had + 1) - self.takes(need, had));
        let own = Need::ALL.into_iter().zip(more).filter(|&(_, more)| more > 0);
        let own = own.filter_map(|(need, more)| Some((need, more, supply.by[house][need as usize]?)));
        let own: Vec<(Need, u32, usize)> = own.collect();
        if let Some(&(need, ..)) = own.iter().find(|&&(_, more, by)| supply.left[by] < more) {
            let other = self.deal(families);
            if !self.as_good(&other, supply, families) {
                families[house] = had;
                return Err(need);
            }
            *supply = other;
        } else {
            for (_, more, by) in own {
                supply.left[by] -= more;
            }
        }
        Ok(())
    }
}

pub fn families(houses: &[House]) -> Vec<u32> {
    houses.iter().map(|house| house.families).collect()
}

/// What the buildings give as the town is.
pub fn supply(town: &Town, tuning: &Tuning) -> Supply {
    town.reach(&town.houses, tuning).deal(&families(&town.houses))
}

/// How many families there are, and how many of them have each need met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub families: u32,
    pub met: [u32; 5],
}

impl Town {
    pub fn count(&self) -> Count {
        let mut count = Count::default();
        for house in &self.houses {
            count.families += house.families;
            for need in Need::ALL {
                count.met[need as usize] += if house.met.has(need) { house.families } else { 0 };
            }
        }
        count
    }

    /// The most families a mill can feed: a windmill more of them by the hills, where
    /// there is wind.
    pub fn mill_most(&self, mill: &House, tuning: &Tuning) -> u32 {
        match mill.kind {
            Kind::Windmill if self.hills.off(mill.at) < tuning.windy_reach => tuning.mill.serves + tuning.windy,
            Kind::Windmill => tuning.mill.serves,
            _ => tuning.watermill.serves,
        }
    }

    pub fn placed(&self, building: Building) -> usize {
        self.houses.iter().filter(|house| house.kind == building.kind()).count()
    }

    /// The families the town must have for one more of a building.
    pub fn earned_at(&self, building: Building, tuning: &Tuning) -> u32 {
        let numbers = tuning.building(building);
        numbers.first + numbers.every * self.placed(building) as u32
    }

    pub fn may(&self, building: Building, tuning: &Tuning) -> bool {
        self.count().families >= self.earned_at(building, tuning)
    }

    pub fn reach(&self, houses: &[House], tuning: &Tuning) -> Reach {
        Reach::of(self, houses, &Walks::new(&self.roads, tuning), tuning)
    }

    /// The one thing worth hearing now, and whether it is urgent: what a house must have
    /// for anybody to come to it, then what else holds the town back.
    pub fn advice(&self, tuning: &Tuning) -> Option<(String, bool)> {
        let count = self.count();
        let none = |building: Building| self.placed(building) == 0;
        // Nothing is said of what a building does that is just being built.
        let begun = |building: Building| {
            let gives = |house: &House| Building::of(house.kind).is_some_and(|of| of.gives() == building.gives());
            self.houses.iter().any(|house| gives(house) && house.age < GROWING)
        };
        let nobody = |need: Need| !Building::ALL.into_iter().any(|building| building.gives() == need && !none(building));
        let wants = self.rank.wants();
        let homes = || self.houses.iter().filter(|house| house.kind.room() > 0 && house.age == GROWING);
        let without = |need: Need| homes().filter(|house| !house.met.has(need)).count();
        let say = |words: &str| Some((words.to_string(), false));
        let warn = |words: String| Some((words, true));
        let houses = |count: usize, lack: &str| match count {
            1 => format!("A house has {lack}").replace("by them", "by it").replace("their road", "its road"),
            _ => format!("{count} houses have {lack}"),
        };
        if self.roads.is_empty() {
            return say("Draw a road for houses to stand by");
        }
        if none(Building::Well) && count.families == 0 {
            return say("Set a well by a road, and houses come");
        }
        if none(Building::Well) {
            return warn("Nobody else comes without water: set a well by the road".to_string());
        }
        // Where nobody leaves, a house or two that lack something hide nothing else: they have
        // their marks.
        let few = if tuning.leaving { 0 } else { 2 };
        let dry = without(Need::Water);
        if dry > few && !begun(Building::Well) {
            return warn(houses(dry, "no water: set a well by their road, or draw another road"));
        }
        let unfed = without(Need::Bread);
        if wants.bread && unfed > few && !begun(Building::Mill) {
            if self.far_off as usize > few {
                return warn(houses(self.far_off as usize, "no mill in reach: build a windmill by them"));
            }
            if self.hungry > 0 && tuning.leaving {
                return warn(houses(unfed, "no bread: lay out a field for the mills"));
            }
            if tuning.leaving {
                return warn(houses(unfed, "no bread: build a windmill by them"));
            }
        }
        let idle = without(Need::Work);
        if wants.work && idle > 0 && tuning.leaving && !begun(Building::Market) {
            return warn(houses(idle, "no work: build a market by them"));
        }
        if self.news > 0 {
            match self.rank {
                Rank::Hamlet => {}
                Rank::Village => return say("The hamlet is a village: nobody new comes to a house with no bread"),
                Rank::Town => return say("The village is a town: nobody new comes to a house with no work"),
            }
        }
        // Where no ground is free, a house would go for it.
        let filled = self.full && self.barren.is_none();
        if nobody(Need::Bread) {
            return say(match filled {
                true => "With bread, two families live in a house: draw a road, and build a windmill by it",
                false => "With bread, two families live in a house: build a windmill",
            });
        }
        if nobody(Need::Work) {
            return say(match filled {
                true => "With work, houses fill and grow taller: draw a road, and build a market by it",
                false => "With work, houses fill and grow taller: build a market",
            });
        }
        // What is earned and can be paid for: nothing is hidden by what has to wait.
        let can = |building: Building| self.may(building, tuning) && self.purse.has(self.price(building, tuning));
        // Houses that have too little, or no room for more by it.
        let held = |need: Need| homes().filter(|house| house.held == Some(need)).count();
        // Not one the town is too small for.
        let one = |building: Building| match (building, self.may(building, tuning)) {
            (Building::Mill, true) => "another windmill",
            (Building::Mill, false) => "a quicker road to a mill",
            (_, true) => "another market",
            (_, false) => "a quicker road to a market",
        };
        for (need, building) in [(Need::Bread, Building::Mill), (Need::Work, Building::Market)] {
            let short = without(need) + held(need);
            // Nor by a few houses, where more ground wants something else.
            let ground = self.full && self.barren.is_some_and(|other| other != need) && self.wanting.len() > short;
            if short > 2 && !ground && !begun(building) {
                if need == Need::Bread && self.hungry > 0 {
                    return say(&format!("{short} houses want more bread: lay out a field, or build another windmill"));
                }
                if need == Need::Work && none(Building::Guildhall) && can(Building::Guildhall) {
                    return say(&format!("{short} houses want more work: the town has earned a guildhall"));
                }
                return say(&format!("{short} houses want more {}: {}, or draw another road", need.name(), one(building)));
            }
        }
        let chapel = none(Building::Chapel) && can(Building::Chapel) && homes().any(|house| house.wants_chapel());
        if none(Building::Guildhall) && can(Building::Guildhall) {
            return say("The town has earned a guildhall: work, and room for more in all the houses about it");
        }
        // What a better street brings, which hides nothing that holds the town back.
        let cross = can(Building::Cross);
        let taller = homes().any(|house| house.met.chapel && house.comforts == 0 && house.wants_chapel());
        let plain = tuning.money && self.rank > Rank::Hamlet && nobody(Need::Comfort) && none(Building::Guildhall);
        if filled {
            // What else there is to do with the gold of a town that has all this.
            let kinds = [Building::Garden, Building::Orchard, Building::Inn, Building::Square];
            let more = match kinds.into_iter().find(|&kind| none(kind) && can(kind)) {
                _ if !tuning.money || nobody(Need::Comfort) || none(Building::Chapel) => None,
                _ if can(Building::Guildhall) => Some("another guildhall"),
                Some(Building::Garden) => Some("a garden"),
                Some(Building::Orchard) => Some("an orchard"),
                Some(Building::Inn) => Some("an inn"),
                Some(_) => Some("a square"),
                None => None,
            };
            if let Some(more) = more.filter(|_| !chapel && !(cross && taller)) {
                return say(&format!("No ground is free: draw another road, or place {more}, and houses by it have room for more"));
            }
            return say(match chapel {
                true => "No ground is free: draw another road, or place a chapel",
                _ if cross && taller => "No ground is free: draw another road, or set a stone cross, and houses by it grow taller",
                _ if cross && plain => "No ground is free: draw another road, or set a stone cross, and houses by it pay more",
                _ => "No ground is free: draw another road",
            });
        }
        if chapel && (!self.full || self.wanting.len() <= 2) {
            return say(match nobody(Need::Comfort) {
                true => "The town has earned a chapel: by it and a stone cross, houses grow to three floors",
                false => "The town has earned a chapel: by it, houses in a better street grow to three floors",
            });
        }
        if held(Need::Water) > 2 && !begun(Building::Well) {
            return say("The wells are full: set another, or draw another road");
        }
        match self.barren {
            _ if !self.full => None,
            Some(Need::Water) => say("Free ground wants a well with water to spare, or draw another road"),
            Some(Need::Bread) if self.hungry > 0 => say("Free ground wants bread to spare: lay out a field, or build another windmill"),
            Some(Need::Bread) => say(&format!("Free ground wants bread to spare: {}, or draw another road", one(Building::Mill))),
            Some(_) => say(&format!("Free ground wants work to spare: {}, or draw another road", one(Building::Market))),
            None => None,
        }
    }
}
