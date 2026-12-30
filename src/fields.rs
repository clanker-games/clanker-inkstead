//! The fields: rectangles of open land that the player lays out by a road, which give the
//! mills their grain. What each grows, and how far it is, is for the eye alone.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::ground::{Slab, from_middle};
use crate::needs::{Building, Door, Walks};
use crate::roads;
use crate::site::{NEAR, Unfit};
use crate::town::{CROWDED, HOUSE_REACH, House, TRACK, Town, VERGE, trimmed};

/// A field is so many of these each way, a square of one crop each.
pub const TILE: f32 = 60.0;
pub const LEAST: u32 = 2;
pub const MOST: u32 = 12;
/// What a click alone lays out, along the road and away from it.
const PLAIN: (u32, u32) = (5, 4);
/// How near a road one that is begun there has its side along it.
const BESIDE: f32 = 130.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Crop {
    Wheat,
    Flax,
    Cabbage,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub id: u32,
    pub at: Vec2,
    /// The way its side by the road looks, as of a house.
    pub facing: f32,
    /// How many squares it has along the road and away from it.
    pub wide: u32,
    pub deep: u32,
    /// The place on the road where it is come to.
    pub gate: Vec2,
    pub crop: Crop,
    /// The mill that has its grain before the others that stood when it was sown: the
    /// nearest that had no bread left, or 0. It is not known until the bread is next
    /// shared out.
    #[serde(default)]
    pub to: Option<u32>,
    /// What it cost, and when it was laid out, by the town's clock.
    #[serde(default)]
    pub paid: u32,
    #[serde(default)]
    pub sown: u32,
}

impl Field {
    pub fn front(&self) -> Vec2 {
        Vec2::from_angle(self.facing + PI / 2.0)
    }

    pub fn slab(&self) -> Slab {
        Slab {
            at: self.at,
            along: Vec2::from_angle(self.facing),
            half: vec2(self.wide as f32, self.deep as f32) * (TILE / 2.0),
        }
    }

    /// The way from it to its road.
    pub fn track(&self) -> Slab {
        let side = self.at + self.front() * self.slab().half.y;
        // From where on that side the gate is nearest.
        let along = Vec2::from_angle(self.facing);
        let reach = self.slab().half.x - TRACK;
        let from = side + along * (self.gate - side).dot(along).clamp(-reach, reach);
        Slab::between(from, self.gate, TRACK)
    }

    /// The families its grain is enough for.
    pub fn grain(&self, tuning: &Tuning) -> u32 {
        ((self.wide * self.deep) as f32 / tuning.field.tiles).floor() as u32
    }
}

/// A field as it would be laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub field: Field,
    /// The homes that would go.
    pub gone: Vec<u32>,
    pub unfit: Option<Unfit>,
    /// What it costs, once it is `priced`.
    pub price: u32,
}

impl Town {
    /// The field that goes from one place to another, or a plain one for a click there.
    pub fn patch(&self, from: Vec2, to: Option<Vec2>) -> Patch {
        let mut patch = Patch {
            field: Field {
                id: 0,
                at: from,
                facing: 0.0,
                wide: PLAIN.0,
                deep: PLAIN.1,
                gate: from,
                crop: Crop::Wheat,
                to: None,
                paid: 0,
                sown: 0,
            },
            gone: Vec::new(),
            unfit: Some(Unfit::NoRoad),
            price: 0,
        };
        let ways = roads::ways(&self.roads);
        let nearest = (ways.iter())
            .map(|road| (road.line.off(from) - road.width / 2.0, road))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((far, road)) = nearest.filter(|(far, _)| *far < NEAR) else {
            return patch;
        };
        let (on, at_road) = road.line.nearest(from);
        let along = road.line.at(at_road).1;
        let aside = along.perpendicular();
        let out = if (from - on).dot(aside) < 0.0 { aside * -1.0 } else { aside };
        // By the road, or as far from it as the nearer end of what is drawn.
        let by_road = |near: f32| if near < BESIDE { VERGE + 2.0 } else { near };
        let mut back = by_road(far);
        let tiles = |far: f32| ((far / TILE).round().max(0.0) as u32).clamp(LEAST, MOST);
        let (wide, deep, middle) = match to {
            Some(to) => {
                let drawn = to - from;
                let wide = tiles(drawn.dot(along).abs());
                let side = if drawn.dot(along) < 0.0 { -1.0 } else { 1.0 };
                // From the end by the road to the other, whichever the hand is at.
                let hand = (to - on).dot(out) - road.width / 2.0;
                back = by_road(far.min(hand));
                let deep = tiles(far.max(hand) - back);
                if hand < far && hand >= BESIDE {
                    // What is over of a square is by the hand, and not where it was begun.
                    back = (far - deep as f32 * TILE).max(VERGE + 2.0);
                }
                (wide, deep, side * wide as f32 * TILE / 2.0)
            }
            None => (PLAIN.0, PLAIN.1, 0.0),
        };
        let field = &mut patch.field;
        (field.wide, field.deep) = (wide, deep);
        field.facing = trimmed((out * -1.0).angle() - PI / 2.0);
        // Where the road bends toward it, a little farther back.
        let mut more = 0.0;
        let grounds: Vec<Slab> = self.roads.iter().flat_map(|road| road.footing(&self.roads, VERGE - 4.0)).collect();
        let on_a_road = |slab: &Slab| grounds.iter().any(|road| road.near(slab) && road.overlaps(slab));
        loop {
            field.at = on + along * middle + out * (road.width / 2.0 + back + more + deep as f32 * TILE / 2.0);
            if more >= 90.0 || !on_a_road(&field.slab()) {
                break;
            }
            more += 10.0;
        }
        let slab = field.slab();
        let side = field.at + field.front() * slab.half.y;
        let (gate, _) = road.line.nearest(side);
        field.gate = gate + (side - gate).normalized() * (road.width / 2.0 - 20.0);
        let track = field.track();

        let small = slab.grown(-CROWDED);
        let covers = |house: &House| {
            let other = house.slab().grown(-CROWDED);
            other.overlaps(&small) || other.overlaps(&track)
        };
        let is_kept = |house: &&House| Building::of(house.kind).is_some();
        patch.unfit = if slab.corners().iter().any(|&at| from_middle(at) > HOUSE_REACH) {
            Some(Unfit::OffTheGreen)
        } else if self.river.wets(&slab) || self.river.wets(&track) {
            Some(Unfit::InWater)
        } else if self.hills.hold(&slab) || self.hills.hold(&track) {
            Some(Unfit::OnHill)
        } else if on_a_road(&slab) || !crate::hills::is_clear_of(&self.roads, &short(&track)) {
            Some(Unfit::OnARoad)
        } else if self.houses.iter().filter(is_kept).any(|house| {
            covers(house) || house.track().is_some_and(|other| other.overlaps(&small))
        }) {
            Some(Unfit::Taken)
        } else if self.fields.iter().any(|other| {
            other.slab().overlaps(&small) || other.track().overlaps(&small) || other.slab().overlaps(&track)
        }) {
            Some(Unfit::OnField)
        } else {
            None
        };
        patch.gone = self.houses.iter().filter(|house| covers(house)).map(|house| house.id).collect();
        patch
    }

    /// Whether a mill is near enough to a gate on a road for the grain there.
    pub fn has_mill_by(&self, gate: Vec2, tuning: &Tuning) -> bool {
        let walks = Walks::new(&self.roads, tuning);
        let Some(gate) = walks.gate(gate) else { return false };
        let far = walks.far(gate, tuning.field.reach);
        (self.houses.iter())
            .filter(|house| Building::of(house.kind).is_some_and(Building::is_mill))
            .filter_map(|house| walks.door(house))
            .any(|door| walks.between(gate, &far, door) <= tuning.field.reach)
    }

    /// The field a place on the ground is in.
    pub fn field_at(&self, place: Vec2) -> Option<&Field> {
        self.fields.iter().find(|field| field.slab().holds(place))
    }

    /// What grows in the next one: mostly wheat.
    pub fn next_crop(&self) -> Crop {
        match self.fields.len() % 5 {
            2 => Crop::Flax,
            4 => Crop::Cabbage,
            _ => Crop::Wheat,
        }
    }
}

/// A track, less what of it is on its road.
pub fn short(track: &Slab) -> Slab {
    track.longer(0.0, -26.0)
}

/// The mills, by their places among the houses, that each field's grain could go to: the
/// field and the mill. What came first goes first, a mill as well as a field, so that a new
/// one takes nobody's bread, and then the mill that the field is for, and the nearest. The
/// mill in hand, which has no id yet, comes last.
pub fn ways_to_mills(
    fields: &[Field],
    walks: &Walks,
    mills: &[(usize, Vec<f32>, Door)],
    reach: f32,
    houses: &[House],
) -> Vec<(usize, usize)> {
    let mut ways = Vec::new();
    for (k, field) in fields.iter().enumerate() {
        let Some(gate) = walks.gate(field.gate) else { continue };
        for (mill, far, door) in mills {
            let cost = walks.between(*door, far, gate);
            if cost <= reach {
                let id = houses[*mill].id;
                let since = field.id.max(if id == 0 { u32::MAX } else { id });
                ways.push((since, field.to != Some(id), cost.to_bits(), k, *mill));
            }
        }
    }
    ways.sort_unstable();
    ways.into_iter().map(|(.., field, mill)| (field, mill)).collect()
}
