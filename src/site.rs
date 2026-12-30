//! Where a building the player places would stand: beside the road nearest the pointer,
//! on the pointer's side of it, with its front to it.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::ground::{Slab, from_middle};
use crate::homes::Kind;
use crate::needs::{Building, Need, Walks, families};
use crate::roads;
use crate::town::{CROWDED, GROWING, HOUSE_REACH, House, Town, VERGE, trimmed};

/// How far from the side of a road the pointer can be.
const NEAR: f32 = 420.0;
/// How far back from its place by the road a building goes to be clear of another road,
/// or of a bend, and still has its door by it.
const BACK: f32 = 40.0;

/// Why a building cannot be placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unfit {
    NoRoad,
    OffTheGreen,
    OnARoad,
    InWater,
    ByBridge,
    Taken,
    /// The town has too few families for one more.
    NotEarned,
}

impl Unfit {
    /// It as the player is told.
    pub fn words(self) -> &'static str {
        match self {
            Unfit::NoRoad => "Set it beside a road",
            Unfit::OffTheGreen => "Too near the edge",
            Unfit::OnARoad => "No room between the roads",
            Unfit::InWater => "It would stand in the river",
            Unfit::ByBridge => "The wall of the bridge is in the way",
            Unfit::Taken => "Another building is there",
            Unfit::NotEarned => "The town is too small for one more",
        }
    }
}

/// A building as it would be placed.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub building: Building,
    /// It as it would stand, with no id yet.
    pub house: House,
    /// The homes that would go.
    pub gone: Vec<u32>,
    pub unfit: Option<Unfit>,
}

/// What would come of a building.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gain {
    /// The houses it would do something for.
    pub houses: Vec<u32>,
    /// The families of them that it would serve, or of a chapel the houses.
    pub count: u32,
    /// The places it would open to new houses, each for one or two.
    pub opens: usize,
}

impl Town {
    /// Where a building would stand with the pointer at `place`.
    pub fn site(&self, building: Building, place: Vec2, tuning: &Tuning) -> Site {
        let kind = building.kind();
        let half = kind.half();
        let stood = |at: Vec2, to_road: Vec2| House {
            facing: trimmed(to_road.angle() - PI / 2.0),
            ..House::new(0, kind, at)
        };
        let mut site = Site {
            building,
            house: stood(place, vec2(0.0, 1.0)),
            gone: Vec::new(),
            unfit: Some(Unfit::NoRoad),
        };
        let ways = roads::ways(&self.roads);
        let nearest = (ways.iter())
            .map(|road| (road.line.off(place) - road.width / 2.0, road))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, road)) = nearest.filter(|(far, _)| *far < NEAR) else {
            return site;
        };
        let (on, along) = road.line.nearest(place);
        let aside = road.line.at(along).1.perpendicular();
        let out = if (place - on).dot(aside) < 0.0 { aside * -1.0 } else { aside };

        let grounds: Vec<Slab> = (self.roads.iter())
            .flat_map(|road| road.footing(&self.roads, VERGE - 1.5))
            .collect();
        let on_a_road = |slab: &Slab| grounds.iter().any(|road| road.near(slab) && road.overlaps(slab));
        let mut back = 0.0;
        loop {
            let at = on + out * (road.width / 2.0 + VERGE + half.y + back);
            site.house = stood(at, out * -1.0);
            if back >= BACK || !on_a_road(&site.house.slab()) {
                break;
            }
            back += 5.0;
        }

        let slab = site.house.slab();
        let small = slab.grown(-CROWDED);
        let hit = || self.houses.iter().filter(|house| house.slab().grown(-CROWDED).overlaps(&small));
        site.unfit = if !self.may(building, tuning) {
            Some(Unfit::NotEarned)
        } else if slab.corners().iter().any(|&at| from_middle(at) > HOUSE_REACH) {
            Some(Unfit::OffTheGreen)
        } else if self.river.wets(&slab) {
            Some(Unfit::InWater)
        } else if self.river.feet(&ways, VERGE - 2.0).iter().any(|foot| foot.grown(20.0).holds(site.house.door()) || foot.near(&slab) && foot.overlaps(&slab)) {
            Some(Unfit::ByBridge)
        } else if on_a_road(&slab) {
            Some(Unfit::OnARoad)
        } else if hit().any(|house| Building::of(house.kind).is_some()) {
            Some(Unfit::Taken)
        } else {
            None
        };
        site.gone = hit().map(|house| house.id).collect();
        site
    }

    /// The houses that would have what a building gives and have not now, and how many
    /// families they are.
    pub fn gain(&self, site: &Site, tuning: &Tuning) -> Gain {
        if site.unfit.is_some() || !tuning.needs {
            return Gain::default();
        }
        let mut houses: Vec<House> =
            self.houses.iter().filter(|house| !site.gone.contains(&house.id)).cloned().collect();
        houses.push(House {
            age: GROWING,
            ..site.house.clone()
        });
        let reach = self.reach(&houses, tuning);
        let mut families = families(&houses);
        let mut supply = reach.deal(&families);
        let need = site.building.gives();
        let (mut gains, mut count) = (Vec::new(), 0);
        for (k, house) in houses.iter().enumerate() {
            let now = supply.met[k].has(need) && !house.met.has(need);
            let before = families[k];
            let more = match need {
                Need::Chapel => u32::from(now && house.wants_chapel()),
                _ if now => before,
                _ if house.held == Some(need) => {
                    while families[k] < house.kind.room()
                        && reach.one_more(&mut supply, &mut families, k).is_ok()
                    {}
                    families[k] - before
                }
                _ => 0,
            };
            if more > 0 || now && need != Need::Chapel {
                gains.push(house.id);
                count += more;
            }
        }
        Gain {
            houses: gains,
            count,
            opens: self.opens(site, tuning),
        }
    }

    /// The places for a house that want what the building gives and would be in its reach.
    fn opens(&self, site: &Site, tuning: &Tuning) -> usize {
        if self.barren != Some(site.building.gives()) {
            return 0;
        }
        let walks = Walks::new(&self.roads, tuning);
        let Some(door) = walks.door(&site.house) else { return 0 };
        let reach = tuning.building(site.building).reach;
        let far = walks.far(door, reach);
        let within = |&&(at, facing): &&(Vec2, f32)| {
            let house = House { facing, ..House::new(0, Kind::Tiled, at) };
            walks.door(&house).is_some_and(|to| walks.between(door, &far, to) <= reach)
        };
        self.wanting.iter().filter(within).count()
    }
}
