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
use crate::ground::grown;
use crate::homes::Kind;
use crate::roads::Road;
use crate::town::{GROWING, House, Town};

/// What a family needs, in the order it does: without water nobody stays, with bread
/// two families live in a house, with work it fills and grows, and by a chapel it grows
/// to three floors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    Water,
    Bread,
    Work,
    Chapel,
}

impl Need {
    pub const ALL: [Need; 4] = [Need::Water, Need::Bread, Need::Work, Need::Chapel];
}

/// Which of the needs a house has met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Met {
    pub water: bool,
    pub bread: bool,
    pub work: bool,
    pub chapel: bool,
}

impl Need {
    pub fn name(self) -> &'static str {
        match self {
            Need::Water => "water",
            Need::Bread => "bread",
            Need::Work => "work",
            Need::Chapel => "a chapel",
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
        }
    }

    fn set(&mut self, need: Need) {
        match need {
            Need::Water => self.water = true,
            Need::Bread => self.bread = true,
            Need::Work => self.work = true,
            Need::Chapel => self.chapel = true,
        }
    }

    /// The most families that stay in a house of `room` families, by what the town wants.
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
    /// No family stays without bread.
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

/// What a house must have for any family to stay, beside water.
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
            Need::Chapel => false,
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
}

impl Building {
    pub const ALL: [Building; 5] = [
        Building::Well,
        Building::Mill,
        Building::Market,
        Building::Chapel,
        Building::Guildhall,
    ];

    pub fn kind(self) -> Kind {
        match self {
            Building::Well => Kind::Well,
            Building::Mill => Kind::Windmill,
            Building::Market => Kind::Market,
            Building::Chapel => Kind::Chapel,
            Building::Guildhall => Kind::Guildhall,
        }
    }

    pub fn of(kind: Kind) -> Option<Building> {
        Building::ALL.into_iter().find(|building| building.kind() == kind)
    }

    pub fn gives(self) -> Need {
        match self {
            Building::Well => Need::Water,
            Building::Mill => Need::Bread,
            Building::Market | Building::Guildhall => Need::Work,
            Building::Chapel => Need::Chapel,
        }
    }
}

/// The numbers of a building that the player places.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceTuning {
    pub serves: u32,
    pub reach: f32,
    /// The families the town has for the first, and more for each after it.
    pub first: u32,
    pub every: u32,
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
    /// The joints at the two ends of each, and what goes from each joint.
    ends: Vec<[usize; 2]>,
    from: Vec<Vec<(usize, f32)>>,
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
            from[a].push((b, long[k] * pace[k]));
            from[b].push((a, long[k] * pace[k]));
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
            for &(other, more) in &self.from[joint] {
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
    pub by: Vec<[Option<usize>; 4]>,
    /// The families each building could still take, by its place among the houses.
    pub left: Vec<u32>,
}

/// Which houses each building can serve, the nearest first. It is the walking, which is
/// slow, and `deal` shares out by it, which is not.
pub struct Reach {
    /// Of each need, the way as bits that sort as it does, the house and the building.
    pairs: [Vec<(u32, usize, usize)>; 4],
    serves: Vec<u32>,
    rooms: Vec<u32>,
    /// Those with a garden that feeds them.
    fed: Vec<bool>,
    wants: Wants,
}

impl Reach {
    pub fn of(houses: &[House], walks: &Walks, wants: Wants, tuning: &Tuning) -> Reach {
        let doors: Vec<Option<Door>> = houses.iter().map(|house| walks.door(house)).collect();
        let service = |k: usize| Building::of(houses[k].kind).filter(|_| houses[k].age == GROWING);
        let mut pairs: [Vec<(u32, usize, usize)>; 4] = Default::default();
        for (k, door) in doors.iter().enumerate() {
            let (Some(building), Some(door)) = (service(k), *door) else {
                continue;
            };
            let reach = tuning.building(building).reach;
            let far = walks.far(door, reach);
            for (other, to) in doors.iter().enumerate() {
                if houses[other].kind.room() > 0
                    && let Some(to) = *to
                {
                    let cost = walks.between(door, &far, to);
                    if cost <= reach {
                        pairs[building.gives() as usize].push((cost.to_bits(), other, k));
                    }
                }
            }
        }
        for pairs in &mut pairs {
            pairs.sort_unstable();
        }
        Reach {
            pairs,
            serves: (0..houses.len())
                .map(|k| service(k).map_or(0, |building| tuning.building(building).serves))
                .collect(),
            rooms: houses.iter().map(|house| house.kind.room()).collect(),
            fed: houses.iter().map(|house| house.kind.has_garden()).collect(),
            wants,
        }
    }

    /// How much a house of so many families takes. An empty one keeps what the first
    /// family must have, and a chapel is for all who come to it.
    fn takes(&self, need: Need, families: u32) -> u32 {
        match need {
            Need::Chapel => 0,
            _ => families.max(u32::from(self.wants.has(need))),
        }
    }

    /// Shares out what the buildings give among houses of so many `families`: the
    /// nearest house to a building is served first, and a house whole or not at all.
    pub fn deal(&self, families: &[u32]) -> Supply {
        let mut supply = Supply {
            met: vec![Met::default(); families.len()],
            by: vec![[None; 4]; families.len()],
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
        (0..families.len().min(was.met.len())).all(|k| {
            let keeps = |supply: &Supply| supply.met[k].keeps(self.rooms[k], self.wants);
            keeps(is) >= keeps(was).min(families[k].max(1))
        })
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
    pub met: [u32; 4],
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
        Reach::of(houses, &Walks::new(&self.roads, tuning), self.rank.wants(), tuning)
    }

    /// The one thing worth hearing now, and whether it is urgent: what drives families
    /// out, then what holds the town back.
    pub fn advice(&self, tuning: &Tuning) -> Option<(String, bool)> {
        let count = self.count();
        let none = |building: Building| self.placed(building) == 0;
        // Nothing is said of what a building does that is just being built.
        let begun = |building: Building| {
            self.houses.iter().any(|house| house.kind == building.kind() && house.age < GROWING)
        };
        let wants = self.rank.wants();
        let homes = || self.houses.iter().filter(|house| house.kind.room() > 0 && house.age == GROWING);
        let without = |need: Need| homes().filter(|house| !house.met.has(need)).count();
        let say = |words: &str| Some((words.to_string(), false));
        let warn = |words: String| Some((words, true));
        let houses = |count: usize, lack: &str| match count {
            1 => format!("A house has {lack}"),
            _ => format!("{count} houses have {lack}"),
        };
        if self.roads.is_empty() {
            return say("Draw a road for houses to stand by");
        }
        if none(Building::Well) && count.families == 0 {
            return say("Set a well by a road, and houses come");
        }
        if none(Building::Well) {
            return warn("Families leave without water: set a well by their road".to_string());
        }
        let dry = without(Need::Water);
        if dry > 0 && !begun(Building::Well) {
            return warn(houses(dry, "no water: set a well by their road"));
        }
        let unfed = without(Need::Bread);
        if wants.bread && unfed > 0 && !begun(Building::Mill) {
            return warn(houses(unfed, "no bread, and will empty"));
        }
        let idle = without(Need::Work);
        if wants.work && idle > 0 && !begun(Building::Market) && !begun(Building::Guildhall) {
            return warn(houses(idle, "no work, and will empty"));
        }
        if self.news > 0 {
            match self.rank {
                Rank::Hamlet => {}
                Rank::Village => return say("The hamlet is a village: a house with no bread will empty"),
                Rank::Town => return say("The village is a town: a house with no work will empty"),
            }
        }
        if none(Building::Mill) {
            return say("With bread, two families live in a house: build a mill");
        }
        if none(Building::Market) {
            return say("With work, houses fill and grow taller: build a market");
        }
        // Houses that have too little, or no room for more by it.
        let held = |need: Need| homes().filter(|house| house.held == Some(need)).count();
        // Not one the town is too small for.
        let one = |building: Building| match (building, self.may(building, tuning)) {
            (Building::Mill, true) => "another mill",
            (Building::Mill, false) => "a quicker road to a mill",
            (_, true) => "another market",
            (_, false) => "a quicker road to a market",
        };
        for (need, building) in [(Need::Bread, Building::Mill), (Need::Work, Building::Market)] {
            let short = without(need) + held(need);
            if short > 2 && !begun(building) {
                if need == Need::Work && none(Building::Guildhall) && self.may(Building::Guildhall, tuning) {
                    return say(&format!("{short} houses want more work: the town has earned a guildhall"));
                }
                return say(&format!("{short} houses want more {}: {}", need.name(), one(building)));
            }
        }
        let chapel = none(Building::Chapel) && self.may(Building::Chapel, tuning);
        let guildhall = none(Building::Guildhall) && self.may(Building::Guildhall, tuning);
        if self.full && self.barren.is_none() {
            return say(match (chapel, guildhall) {
                (true, _) => "No ground is free: draw another road, or place a chapel",
                (_, true) => "No ground is free: draw another road, or place a guildhall",
                _ => "No ground is free: draw another road",
            });
        }
        if chapel {
            return say("The town has earned a chapel: by it, houses grow to three floors");
        }
        if held(Need::Water) > 2 && !begun(Building::Well) {
            return say("The wells are full: another brings more families");
        }
        match self.barren {
            _ if !self.full => None,
            Some(Need::Water) => say("Free ground wants a well with water to spare"),
            Some(Need::Bread) => say(&format!("Free ground wants bread to spare: {}", one(Building::Mill))),
            Some(_) => say(&format!("Free ground wants work to spare: {}", one(Building::Market))),
            None => None,
        }
    }
}
