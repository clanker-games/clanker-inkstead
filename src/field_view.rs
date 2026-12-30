//! How the fields and the hills are drawn: a tile of the crop for every square of a
//! field, which goes from ploughed land to stubble and round again row by row, a hedge
//! about it, and what stands in it.

use std::f32::consts::PI;

use engine::prelude::*;

use crate::fields::{Crop, Field, TILE};
use crate::ground::Slab;
use crate::homes::Kind;
use crate::people::FEET_SEEN;
use crate::town::Town;
use crate::view::{chance, either};

/// The steps from one sowing to the next.
const YEAR: f32 = 5.0 * 60.0 * 60.0;
/// How much of that lies between the first row of a field and its last.
const SWEEP: f32 = 0.05;

/// A length of hedge, and how wide a gate is.
const HEDGE: f32 = 60.0;
const TRACK_COLOR: Color = Color::hex(0xbd_9a_70);

/// What is in the ground that far through the year.
fn grown(crop: Crop, year: f32) -> &'static str {
    match (crop, year) {
        (_, ..0.14) => "crop_ploughed",
        (_, ..0.28) => "crop_sprout",
        (Crop::Wheat, ..0.5) => "crop_green",
        (Crop::Wheat, ..0.84) => "crop_wheat",
        (Crop::Flax, ..0.84) => "crop_flax",
        (Crop::Cabbage, ..0.9) => "crop_cabbage",
        (Crop::Cabbage, _) => "crop_ploughed",
        _ => "crop_stubble",
    }
}

/// A place in a field by how far it is along its road and from it, and its height.
fn place(field: &Field, slab: &Slab, x: f32, y: f32, z: f32) -> Vec3 {
    (slab.at + slab.along * x + field.front() * y).at_height(z)
}

/// How far through its year the square of a field is that is cut last by `share`.
fn year_of(field: &Field, clock: u32, share: f32) -> f32 {
    let year = clock as f32 / YEAR + chance(field.id, 60) + 1.0 - share * SWEEP;
    year - year.floor()
}

/// How large what grazes a field is drawn: whole from when all of it is cut until it is
/// ploughed again, and 0 before.
pub fn grazed(field: &Field, clock: u32) -> f32 {
    let year = year_of(field, clock, 0.0);
    ((year - 0.9) / 0.003).min((0.995 - year) / 0.003).clamp(0.0, 1.0)
}

/// Whether most of a field of wheat is cut.
pub fn is_cut(field: &Field, clock: u32) -> bool {
    field.crop == Crop::Wheat && grown(field.crop, year_of(field, clock, 0.5)) == "crop_stubble"
}

pub fn draw(town: &Town, far: f32, d: &mut DrawList) {
    draw_hills(town, d);
    let tracks = (town.fields.iter().map(|field| (field.id, field.track())))
        .chain(town.houses.iter().filter_map(|house| Some((house.id, house.track()?))));
    for (id, track) in tracks {
        // Two ruts, that end under the edge of the road.
        for side in [-1.0, 1.0] {
            let at = track.at + track.along.perpendicular() * (side * 9.0);
            d.block(at.at_height(0.15), vec3(track.half.x * 2.0, 8.0, 0.2), TRACK_COLOR)
                .turn(track.along.angle())
                .no_shadow()
                .tag("track", id);
        }
    }
    // The tiles by their mesh, so that those of one are drawn at once.
    let mut tiles: std::collections::BTreeMap<&str, Vec<(Vec3, f32, u32)>> = Default::default();
    for field in &town.fields {
        let slab = field.slab();
        for row in 0..field.deep {
            for k in 0..field.wide {
                let share = (row as f32 + k as f32 / field.wide as f32) / field.deep as f32;
                let year = year_of(field, town.clock, share);
                let x = (k as f32 + 0.5) * TILE - slab.half.x;
                let y = (row as f32 + 0.5) * TILE - slab.half.y;
                let name = grown(field.crop, year);
                // Every other one half round, so that no two in a row are alike.
                let turn = field.facing + if (row + k) % 2 == 0 { 0.0 } else { PI };
                tiles.entry(name).or_default().push((place(field, &slab, x, y, 0.05), turn, field.id));
                // The sheaves are stood together where the wheat was cut.
                let id = field.id * 200 + row * 12 + k;
                if name == "crop_stubble" && field.crop == Crop::Wheat && year < 0.95 && chance(id, 61) < 0.45 {
                    let at = place(field, &slab, x + 14.0 * either(id, 62), y + 12.0 * either(id, 63), 0.5);
                    tiles.entry("shock").or_default().push((at, chance(id, 64) * PI, field.id));
                }
            }
        }
        let middle = field.facing;
        if chance(field.id, 65) < 0.6 {
            let at = place(field, &slab, slab.half.x * 0.5 * either(field.id, 66), slab.half.y * 0.4 * either(field.id, 67), 0.5);
            tiles.entry("scarecrow").or_default().push((at, middle, field.id));
        }
        hedge(field, &slab, &mut |name, at, turn| tiles.entry(name).or_default().push((at, turn, field.id)));
    }
    for (name, places) in tiles {
        // From far off a hedge's shadow is hardly seen, and there are more of them than houses.
        let flat = name.starts_with("crop") || far >= FEET_SEEN;
        for (at, turn, id) in places {
            let solid = d.solid(name, at).turn(turn);
            let solid = if flat { solid.no_shadow() } else { solid };
            solid.tag("field", id);
        }
    }
}

/// The hedge round a field, open where its track comes in, with a gate there.
fn hedge(field: &Field, slab: &Slab, put: &mut dyn FnMut(&'static str, Vec3, f32)) {
    let track = field.track();
    // Where the gate is along the side by the road.
    let from = track.at - (field.gate - track.at);
    let gate = (from - slab.at).dot(slab.along);
    let (wide, deep) = (slab.half.x, slab.half.y);
    let mut run = |from: Vec2, to: Vec2, turn: f32| {
        let long = from.distance(to);
        let count = (long / HEDGE).round() as u32;
        for k in 0..count {
            let at = from + (to - from) * ((k as f32 + 0.5) / count as f32);
            put("hedge", place(field, slab, at.x, at.y, 0.5), field.facing + turn);
        }
    };
    run(vec2(-wide, -deep), vec2(wide, -deep), 0.0);
    run(vec2(-wide, -deep), vec2(-wide, deep), PI / 2.0);
    run(vec2(wide, -deep), vec2(wide, deep), PI / 2.0);
    // On either side of the gate, as many lengths as there is room for.
    let open = HEDGE / 2.0;
    for (from, to) in [(-wide, gate - open), (gate + open, wide)] {
        run(vec2(from, deep), vec2(from + ((to - from) / HEDGE).floor().max(0.0) * HEDGE, deep), 0.0);
    }
    put("gate", place(field, slab, gate, deep, 0.5), field.facing);
}

/// The hills, and the pines and rocks at their feet.
fn draw_hills(town: &Town, d: &mut DrawList) {
    let hills = &town.hills;
    // Not in what is cut into the hill.
    let cut = town.houses.iter().filter(|house| house.kind == Kind::Quarry).map(|house| house.slab().grown(14.0));
    let cut: Vec<Slab> = cut.collect();
    const SHAPES: [&str; crate::hills::SHAPES as usize] = ["hill_0", "hill_1", "hill_2", "hill_3"];
    for (shape, name) in SHAPES.into_iter().enumerate() {
        for (k, hill) in hills.0.iter().enumerate().filter(|(_, hill)| hill.shape as usize == shape) {
            d.solid(name, hill.at.at_height(0.0)).turn(hill.turn).scale(hill.scale).tag("hill", k as u32);
        }
    }
    const ABOUT: [&str; 4] = ["pine", "bush", "rock_0", "rock_1"];
    for (salt, name) in ABOUT.into_iter().enumerate() {
        for (k, hill) in hills.0.iter().enumerate() {
            for n in 0..[4, 3, 1, 1][salt] {
                let id = k as u32 * 40 + salt as u32 * 8 + n;
                let out = Vec2::from_angle(chance(id, 68) * PI * 2.0);
                let at = hill.at + out * (hill.reach() * (0.93 + 0.1 * chance(id, 69)));
                // Not in the foot of the next.
                let clear = hills.0.iter().enumerate().all(|(other, of)| other == k || of.at.distance(at) > of.reach() * 0.95);
                if clear && !cut.iter().any(|slab| slab.holds(at)) {
                    let scale = 0.8 + 0.4 * chance(id, 73);
                    d.solid(name, at.at_height(0.0)).turn(chance(id, 74) * PI * 2.0).scale(scale).tag("hill", k as u32);
                }
            }
        }
    }
}
