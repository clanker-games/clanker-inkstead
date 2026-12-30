//! The page round the green: its border grows with the town, and what the town has done is
//! painted in the margin. Nothing in the town goes by it.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::needs::{Building, Rank};
use crate::town::Town;
use crate::shapes::PAINTED;

/// What a town is remembered for, each with a picture in the margin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deed {
    Village,
    Harvest,
    Bridge,
    Chapel,
    Town,
    Guildhall,
}

impl Deed {
    pub const ALL: [Deed; 6] =
        [Deed::Village, Deed::Harvest, Deed::Bridge, Deed::Chapel, Deed::Town, Deed::Guildhall];

    /// The mesh of its picture, and what is told as it is painted.
    fn picture(self) -> (&'static str, &'static str) {
        match self {
            Deed::Village => ("mini_village", "The village is painted in the margin"),
            Deed::Harvest => ("mini_harvest", "The harvest is painted in the margin"),
            Deed::Bridge => ("mini_bridge", "The bridge is painted in the margin"),
            Deed::Chapel => ("mini_chapel", "The chapel is painted in the margin"),
            Deed::Town => ("mini_town", "The town is painted in the margin"),
            Deed::Guildhall => ("mini_guildhall", "The guildhall is painted in the margin"),
        }
    }

    pub fn words(self) -> &'static str {
        self.picture().1
    }

    fn done(self, town: &Town) -> bool {
        let stands = |building: Building| {
            town.houses.iter().any(|house| house.kind == building.kind() && house.age == crate::town::GROWING)
        };
        match self {
            Deed::Village => town.rank >= Rank::Village,
            // Five fields of a fair size.
            Deed::Harvest => town.fields.iter().map(|field| field.wide * field.deep).sum::<u32>() >= 100,
            Deed::Bridge => town.river.line().is_some_and(|river| {
                town.roads.iter().any(|road| !road.line().crossings(river).is_empty())
            }),
            Deed::Chapel => stands(Building::Chapel),
            Deed::Town => town.rank >= Rank::Town,
            Deed::Guildhall => stands(Building::Guildhall),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// How much of the border is painted, from 0 to 1. It never goes back.
    pub painted: f32,
    pub deeds: Vec<Deed>,
    /// How large the picture of each is yet, from 0 to 1, in their order.
    pub dry: Vec<f32>,
    /// What was painted last, and the steps it is still told for.
    pub news: Option<(Deed, u32)>,
}

/// The families of a town whose border is whole.
const WHOLE: f32 = 260.0;
/// The border grows by so much in a step, and a picture.
const STROKE: f32 = 0.0004;
const TOLD: u32 = 480;

impl Page {
    pub fn step(&mut self, town: &Town, events: &mut Vec<Event>) {
        let families = town.houses.iter().map(|house| house.families).sum::<u32>() as f32;
        let to = (families / WHOLE).min(1.0);
        if to > self.painted {
            self.painted = (self.painted + STROKE).min(to);
        }
        for dry in &mut self.dry {
            *dry = (*dry + 1.0 / 90.0).min(1.0);
        }
        self.news = self.news.and_then(|(deed, left)| Some((deed, left.checked_sub(1)?)));
        for deed in Deed::ALL {
            // One at a time, so that each is told.
            if self.news.is_none() && !self.deeds.contains(&deed) && deed.done(town) {
                self.deeds.push(deed);
                self.dry.push(0.0);
                self.news = Some((deed, TOLD));
                events.push(Event::Painted { deed });
            }
        }
    }

    pub fn has(&self, deed: Deed) -> bool {
        self.deeds.contains(&deed)
    }
}

/// The line of the frame, from the middle of the page, and how long a bar is.
const FRAME: f32 = 2960.0;
const BAR: f32 = 400.0;
const SIDE: usize = 14;
/// How far off the pictures and the beasts are.
const MARGIN: f32 = 3480.0;
/// Over the page that lies on the ends of the river.
const OVER: f32 = 0.9;

/// How large a piece is that is begun once `at` of the border is painted.
fn grown(painted: f32, at: f32) -> f32 {
    ((painted - at) / 0.012).clamp(0.0, 1.0)
}

/// The border goes both ways round from the corner where a page begins.
pub fn draw(page: &Page, d: &mut DrawList) {
    let mut put = |name: &'static str, at: Vec2, turn: f32, scale: f32, id: u32| {
        if scale > 0.02 {
            // From the lowest up, each over the one before.
            let meshes = PAINTED.iter().find(|piece| piece.0 == name).map_or(&[][..], |piece| piece.1);
            for mesh in meshes {
                d.solid(mesh, at.at_height(OVER)).turn(turn).scale(scale).no_shadow().tag("page", id);
            }
        }
    };
    // The sides from that corner: along the top and down the left, then on from each.
    // A side is its first corner, the way along it, and the way out of it.
    let corners = [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)];
    for (k, corner) in corners.into_iter().enumerate() {
        let begun = [0.0, 0.42, 0.86, 0.42][k];
        put("corner", corner * FRAME, k as f32 * PI / 2.0, grown(page.painted, begun), k as u32);
    }
    let sides = [
        (corners[0], vec2(1.0, 0.0), vec2(0.0, -1.0), 0.0),
        (corners[0], vec2(0.0, 1.0), vec2(-1.0, 0.0), 0.0),
        (corners[1], vec2(0.0, 1.0), vec2(1.0, 0.0), 0.43),
        (corners[3], vec2(1.0, 0.0), vec2(0.0, 1.0), 0.43),
    ];
    for name in ["bar", "vine_0", "vine_1", "vine_2", "bloom_0", "bloom_1", "bloom_2", "bloom_3"] {
        for (side, &(corner, along, out, begun)) in sides.iter().enumerate() {
            // The +y side of a piece is the outer one.
            let turn = out.angle() - PI / 2.0;
            for k in 0..SIDE {
                let at = corner * FRAME + along * (160.0 + BAR * (k as f32 + 0.5));
                let id = 10 + (side * SIDE + k) as u32;
                let share = begun + 0.42 * k as f32 / SIDE as f32;
                let of = match name {
                    // It grows on from the one before it.
                    "bar" => Some((at - along * (BAR / 2.0 * (1.0 - grown(page.painted, share))), share)),
                    "vine_0" | "vine_1" | "vine_2" => {
                        let kind = ["vine_0", "vine_1", "vine_2"][(k + side) % 3];
                        (kind == name).then_some((at, share + 0.05))
                    }
                    // Now and then one on the inner side, over a joint of the bars.
                    _ => {
                        let kind = ["bloom_0", "bloom_1", "bloom_2", "bloom_3"][(k / 2 + side) % 4];
                        (k % 2 == 1 && kind == name).then_some((at + along * (BAR / 2.0) - out * 23.0, share + 0.1))
                    }
                };
                let Some((at, begun)) = of else { continue };
                let turn = if name.starts_with("bloom") { turn + PI } else { turn };
                put(name, at, turn, grown(page.painted, begun), id);
            }
        }
    }

    // The beasts, as they come into the margin over and under the page.
    for (k, (name, x, y, begun)) in [
        ("beast_hare", -1500.0, -1.0, 0.16),
        ("beast_cat", 1200.0, -1.0, 0.4),
        ("beast_snail", -1900.0, 1.0, 0.55),
        ("beast_knight", -1150.0, 1.0, 0.6),
        ("beast_heron", 500.0, 1.0, 0.75),
        ("beast_dragon", 1800.0, 1.0, 0.9),
    ]
    .into_iter()
    .enumerate()
    {
        // Those below stand clear of the vines, for the menu is over what is under them.
        let off = if y > 0.0 { MARGIN + 260.0 } else { -MARGIN };
        put(name, vec2(x, off), 0.0, 1.35 * grown(page.painted, begun), 90 + k as u32);
    }
    // And what the town did, down the two sides in the order it was done.
    for (k, (deed, dry)) in page.deeds.iter().zip(&page.dry).enumerate() {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let at = vec2(side * (MARGIN + 60.0), -1500.0 + 1500.0 * (k / 2) as f32);
        put("frame_mini", at, 0.0, 1.3 * dry, 100 + k as u32);
        put(deed.picture().0, at, 0.0, 1.3 * dry, 100 + k as u32);
    }
}
