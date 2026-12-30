//! The town's gold: what its families pay, by what they have, what the things the player
//! lays and places cost, and what comes back for one that is taken away. It never goes
//! below nought, and nobody leaves for the want of it: with too little one waits.

use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::curve::Line;
use crate::fields::{Field, Patch};
use crate::needs::{Building, Met, better};
use crate::roads::{Plan, Road};
use crate::town::{House, Town};

/// The steps within which all of what a thing cost comes back for it: a slip of the hand
/// costs nothing. They are of the town's time, so there is no hurry while that stands.
pub const UNDO: u32 = 20 * 60;
/// Of what it cost, one part in so many comes back after that.
const BACK: u32 = 2;
/// How long the piece of road is that the price in `tuning.toml` is of: some one house.
pub const PIECE: f32 = 200.0;
/// A minute has so many steps, and a piece of gold so many parts.
const MINUTE: u32 = 60 * 60;
const PARTS: u32 = 100;

/// What a family pays in a minute, in gold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoldTuning {
    /// What a new town has.
    pub begins: u32,
    /// What comes in at the least, so that nobody waits forever.
    pub least: f32,
    /// Of a family with nothing, and more for each thing it has.
    pub family: f32,
    pub water: f32,
    pub bread: f32,
    pub work: f32,
    /// More for each family that its house has more room for by the comforts about it.
    pub comfort: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purse {
    pub gold: u32,
    /// What comes in in a minute, in hundredths, as it was when all was last shared out.
    pub rate: u32,
    /// What has come of the next piece of gold.
    pub part: u32,
}

impl Default for Purse {
    /// What a town has that was kept before there was gold.
    fn default() -> Purse {
        Purse::of(400)
    }
}

impl Purse {
    pub fn of(gold: u32) -> Purse {
        Purse { gold, rate: 0, part: 0 }
    }

    pub fn has(&self, price: u32) -> bool {
        self.gold >= price
    }

    pub(crate) fn pay(&mut self, price: u32) {
        self.gold = self.gold.saturating_sub(price);
    }

    /// A step's worth comes in.
    pub(crate) fn step(&mut self) {
        self.part += self.rate;
        self.gold = self.gold.saturating_add(self.part / (MINUTE * PARTS));
        self.part %= MINUTE * PARTS;
    }

    /// The seconds until there is enough for a thing, or 0.
    pub fn wait(&self, price: u32) -> u32 {
        let short = u64::from(price.saturating_sub(self.gold)) * u64::from(PARTS) * 60;
        short.div_ceil(u64::from(self.rate.max(1))) as u32
    }
}

/// What a house of so many families pays in a minute, in hundredths.
pub fn pays(families: u32, met: Met, comforts: u32, gold: &GoldTuning) -> u32 {
    let has = |met: bool, pays: f32| if met { pays } else { 0.0 };
    let each = gold.family
        + has(met.water, gold.water)
        + has(met.bread, gold.bread)
        + has(met.work, gold.work)
        + better(comforts) as f32 * gold.comfort;
    families * (each * PARTS as f32).round() as u32
}

/// What comes back for a thing that cost `paid` at the step `at` of the town's clock.
fn back(paid: u32, at: u32, clock: u32) -> u32 {
    if clock.saturating_sub(at) <= UNDO { paid } else { paid / BACK }
}

fn road_price(line: &Line, cost: f32) -> u32 {
    (line.length() / PIECE * cost).round() as u32
}

impl Plan {
    /// With what a piece of it costs.
    pub fn priced(self, tuning: &Tuning) -> Plan {
        let cost = if tuning.money { tuning.road(self.size).gold } else { 0.0 };
        Plan { cost, ..self }
    }

    pub fn price(&self) -> u32 {
        road_price(&self.curve.line(), self.cost)
    }
}

impl Patch {
    /// With what it costs.
    pub fn priced(self, tuning: &Tuning) -> Patch {
        let each = if tuning.money { tuning.field.gold } else { 0.0 };
        let price = ((self.field.wide * self.field.deep) as f32 * each).round() as u32;
        Patch { price, ..self }
    }
}

impl Road {
    /// What comes back for it.
    pub fn back(&self, clock: u32) -> u32 {
        // A little less for its parts than for the whole.
        let paid = (self.line().length() / PIECE * self.cost + 0.01).floor() as u32;
        back(paid, self.laid, clock)
    }
}

impl House {
    pub fn back(&self, clock: u32) -> u32 {
        back(self.paid, self.placed, clock)
    }
}

impl Field {
    pub fn back(&self, clock: u32) -> u32 {
        back(self.paid, self.sown, clock)
    }
}

impl Town {
    /// What one more of a building costs: more for each that stands, and nothing for the
    /// first well.
    pub fn price(&self, building: Building, tuning: &Tuning) -> u32 {
        let placed = self.placed(building);
        if !tuning.money || building == Building::Well && placed == 0 {
            return 0;
        }
        let numbers = tuning.building(building);
        // To the nearest five.
        ((numbers.gold * (1.0 + numbers.more * placed as f32) / 5.0).round() * 5.0) as u32
    }

    /// What comes in in a minute from houses of so many `families`, each with what it has
    /// met and how many comforts, in hundredths.
    pub fn rate(of: impl Iterator<Item = (u32, Met, u32)>, tuning: &Tuning) -> u32 {
        let all: u32 = of.map(|(families, met, comforts)| pays(families, met, comforts, &tuning.gold)).sum();
        all.max((tuning.gold.least * PARTS as f32).round() as u32)
    }

    /// The same of the town, by what was last shared out.
    pub fn rate_now(&self, tuning: &Tuning) -> u32 {
        Town::rate(self.houses.iter().map(|house| (house.families, house.met, house.comforts)), tuning)
    }

    /// What comes back for the piece of road `id` and all that goes with it.
    pub fn back_for_road(&self, id: u32) -> u32 {
        let road = self.roads.iter().find(|road| road.id == id).map_or(0, |road| road.back(self.clock));
        let houses: u32 = self.left_by(id).iter().map(|house| house.back(self.clock)).sum();
        let left = self.fields_left_by(id);
        let fields = self.fields.iter().filter(|field| left.contains(&field.id));
        road + houses + fields.map(|field| field.back(self.clock)).sum::<u32>()
    }
}
