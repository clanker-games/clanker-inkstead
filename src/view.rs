//! What is seen: the camera, and how the town is drawn. It reads the state and
//! changes none of it.
//!
//! The meshes are written by `examples/meshes/`, each with its lines of ink. The
//! things of one mesh are drawn one after another, which the GPU draws at once.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::curve::Line;
use crate::ground::from_middle;
use crate::field_view;
use crate::house_view;
use crate::fields::Patch;
use crate::needs::{Building, Need};
use crate::page;
use crate::river::WATER;
use crate::roads::RoadSize;
use crate::site::{Gain, Site, Unfit};
use crate::town::Tree;
use crate::{CANVAS, Tuning, World, ledger, life, menu, people, road_view};

/// The way the light lies: high enough to lie along no roof of the common pitch, 1.25. A
/// roof it lies along is specked with its own shadow from far off, on the GPU, which the
/// steeper end of a hipped one can still be on a slanting road.
const LIGHT: Vec3 = vec3(-0.5, 0.52, 1.0);
/// The color of the sun, of the sky in its shade, and of a corner neither gets into.
const SUN: Color = Color::rgb(255, 238, 200);
const SHADE: Color = Color::rgb(48, 52, 126);
const CORNER: Color = Color::rgb(66, 42, 62);

/// The page, and the ink its words are in.
pub const PAGE: Color = Color::hex(0xf0_e3_c2);
pub const WORDS: Color = Color::hex(0x33_21_1a);
pub const KEYS: Color = Color::hex(0x9d_3a_2a);

/// The ink round a road, and a road's own color: `ink`, `lime_0`, `lane` and `stone`
/// of the palette, as the ends in `ground.mesh` have them.
pub const fn casing() -> Color {
    WORDS
}

pub const fn fill(size: RoadSize) -> Color {
    match size {
        RoadSize::Path => Color::hex(0xbd_9a_70),
        RoadSize::Lane => Color::hex(0xec_d9_b0),
        RoadSize::Street => Color::hex(0xd5_cc_c0),
    }
}

/// How much larger than its mesh the green is drawn.
const GREEN: f32 = 3.0;

/// How far the edge of the green is from its middle, as [`from_middle`] has it, in the
/// way of a place: as `examples/meshes` draws it.
pub fn green_edge(place: Vec2) -> f32 {
    let a = place.angle();
    let wave = 0.035 * trig::sin(a * 3.0 + 0.5) + 0.02 * trig::cos(a * 7.0) + 0.012 * trig::sin(a * 17.0);
    940.0 * 0.9 * GREEN * (1.0 + wave)
}

/// The corners of the green, the way round that turns from +x to +y.
pub fn green_rim() -> impl Iterator<Item = Vec2> {
    (0..44).map(|k| {
        let way = Vec2::from_angle(k as f32 / 44.0 * TAU);
        way * (green_edge(way) / from_middle(way))
    })
}


/// The camera's angle of view from the top of the canvas to the bottom.
const ANGLE: f32 = 0.6;

/// How many clumps a tree's crown has, and the middle of a crown from its tree's
/// foot, over the end of the trunk.
const CLUMPS: u32 = 15;
const CROWN: Vec3 = vec3(6.0, 1.0, 112.0);

/// The clumps of a crown from dark to light, near and far.
const NEAR: [&str; 3] = ["clump_0", "clump_1", "clump_2"];
const FAR: [&str; 3] = ["far_clump_0", "far_clump_1", "far_clump_2"];

/// Where the player looks from.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct View {
    /// The place on the ground in the middle of the canvas.
    pub at: Vec2,
    /// The way the camera looks, in turns from 0 to 1. At 0 it looks to -y.
    pub around: f32,
    /// How far off it is, from 0 at its nearest to 1 at its farthest.
    pub zoom: f32,
}

impl View {
    /// How far the camera is from what it looks at. It goes by the square, so that a
    /// notch near the ground is a small one.
    pub fn distance(&self, tuning: &Tuning) -> f32 {
        tuning.near + (tuning.far - tuning.near) * self.zoom * self.zoom
    }

    /// The way it looks along the ground, and the way to its right.
    pub fn ways(&self) -> (Vec2, Vec2) {
        let (sin, cos) = trig::sin_cos(self.around * TAU);
        (vec2(sin, -cos), vec2(cos, sin))
    }

    pub fn camera(&self, tuning: &Tuning) -> Camera3 {
        let far = self.distance(tuning);
        let tilt = tuning.near_tilt + (tuning.far_tilt - tuning.near_tilt) * self.zoom;
        let (sin, cos) = trig::sin_cos(tilt);
        let from = self.at - self.ways().0 * (far * cos);
        // Near the ground it looks at a house's walls, and not at its foot.
        let look = 70.0 * (1.0 - self.zoom);
        Camera3::look(from.at_height(look + far * sin), self.at.at_height(look))
            .angle(ANGLE)
            .near(4.0 + far * 0.03)
    }

    /// The place on the ground under the middle of a pixel of the canvas, or None
    /// where the pixel looks over the ground.
    pub fn ground_at(&self, tuning: &Tuning, (x, y): (i32, i32)) -> Option<Vec2> {
        let view = engine::scene::View::new(&self.camera(tuning), CANVAS)?;
        let (right, up, ahead) = (view.right(), view.up(), view.forward());
        let (middle_x, middle_y) = view.center();
        let across = (f64::from(x) + 0.5 - middle_x) / view.zoom();
        let down = (f64::from(y) + 0.5 - middle_y) / view.zoom();
        let way = [0, 1, 2].map(|k| ahead[k] + right[k] * across - up[k] * down);
        let from = view.from();
        if way[2] > -0.02 {
            return None;
        }
        let far = -from[2] / way[2];
        Some(vec2((from[0] + way[0] * far) as f32, (from[1] + way[1] * far) as f32))
    }

    /// How many units a pixel of the canvas covers at what the camera looks at.
    fn unit(&self, tuning: &Tuning) -> f32 {
        self.distance(tuning) / pixels()
    }
}

/// The pixels of the canvas a unit covers, a unit from the camera.
fn pixels() -> f32 {
    let (sin, cos) = trig::sin_cos(ANGLE / 2.0);
    CANVAS.1 as f32 / 2.0 * cos / sin
}

/// A number from 0 to 1 that belongs to a thing: the same in every frame.
pub fn chance(id: u32, salt: u32) -> f32 {
    let mut n = id.wrapping_mul(0x9e37_79b1) ^ salt.wrapping_mul(0x85eb_ca77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    ((n ^ (n >> 15)) >> 8) as f32 / 16_777_216.0
}

/// From -1 to 1.
pub fn either(id: u32, salt: u32) -> f32 {
    chance(id, salt) * 2.0 - 1.0
}

/// A clump of a tree's crown: its tone, its middle, its turn and its scale.
fn clump(tree: &Tree, turn: Turn3, k: u32) -> (usize, Vec3, f32, f32) {
    let id = tree.id * CLUMPS + k;
    // Round the crown by the golden angle, from its top to a little under its
    // middle.
    let z = 1.0 - 1.66 * (k as f32 + 0.5) / CLUMPS as f32;
    let (sin, cos) = trig::sin_cos(k as f32 * 2.399_963 + either(id, 21) * 0.25);
    let ring = (1.0 - z * z).sqrt();
    let out = vec3(ring * cos, ring * sin, z);
    // One wash a clump, by how high it is, which way it looks and which tree's.
    let lit = turn.apply(out).dot(vec3(-0.4, 0.35, 0.85)) * 1.3 + 0.8 + tree.tone as f32 * 0.4;
    let tone = (lit + either(id, 22) * 0.4).clamp(0.0, 2.9) as usize;
    let at = CROWN + vec3(out.x * 37.0, out.y * 37.0, out.z * 34.0);
    (tone, at, chance(id, 24) * TAU, 1.02 + either(id, 23) * 0.12)
}

fn draw_ground(world: &World, d: &mut DrawList) {
    d.solid("green", Vec3::ZERO)
        .scale(GREEN)
        .no_shadow()
        .tag("green", 0);
    page::draw(&world.page, d);
    road_view::draw_river(&world.town, world.view.unit(&world.tuning), d);
    road_view::draw(&world.town, world.view.unit(&world.tuning), d);
    let roads: Vec<(Line, f32)> =
        (world.town.roads.iter()).map(|road| (road.line(), road.width / 2.0)).collect();
    for tree in &world.town.trees {
        let at = tree.at - vec2(70.0, 0.0);
        // No tuft grows on a road.
        let clear = roads.iter().all(|(line, half)| line.off(at) > half + 125.0)
            && world.town.river.off(at) > WATER / 2.0 + 90.0;
        if clear {
            d.solid("grass", at.at_height(0.0)).no_shadow().tag("grass", tree.id);
        }
    }
}

fn draw_trees(world: &World, camera: &Camera3, d: &mut DrawList) {
    let pixels = pixels();
    // The clumps with their mesh, so that those of one are drawn at once.
    let mut clumps: Vec<(&str, Vec3, f32, f32, u32)> = Vec::new();
    for tree in &world.town.trees {
        d.solid("trunk", tree.at.at_height(0.0))
            .turn(tree.turn)
            .scale(tree.scale)
            .tag("tree", tree.id);
    }
    for tree in &world.town.trees {
        let (at, turn) = (tree.at.at_height(0.0), Turn3::about_z(tree.turn));
        d.solid("core", at + turn.apply(CROWN) * tree.scale)
            .scale(1.75 * tree.scale)
            .tag("tree", tree.id);
        let to = at + vec3(0.0, 0.0, 90.0) - camera.from;
        let whole = pixels * tree.scale > world.tuning.whole_leaves * to.length();
        let names = if whole { &NEAR } else { &FAR };
        for k in 0..CLUMPS {
            let (tone, place, spun, scale) = clump(tree, turn, k);
            let place = at + turn.apply(place) * tree.scale;
            clumps.push((names[tone], place, spun, scale * tree.scale, tree.id));
        }
    }
    for name in NEAR.iter().chain(&FAR) {
        for &(_, at, turn, scale, id) in clumps.iter().filter(|clump| clump.0 == *name) {
            d.solid(name, at).turn(turn).scale(scale).tag("tree", id);
        }
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning;
    let camera = world.view.camera(&world.tuning);
    let far = world.view.distance(&world.tuning);
    d.clear(PAGE);
    d.scene(camera)
        .light(LIGHT * tuning.sun)
        .soft()
        .tint(SUN.with_alpha(tuning.sun_tint), SHADE.with_alpha(tuning.shade_tint))
        .haze(PAGE, far + 900.0, far * 1.6 + 3000.0)
        .shadows((far * 0.8).clamp(420.0, 2600.0))
        .shadow_steps(tuning.shadow_steps)
        .shadow_spread(tuning.shadow_spread)
        // From far off a corner is dark farther out, or it would be a pixel wide.
        .corners(CORNER.with_alpha(tuning.corner_dark), tuning.corner_reach.max(far * 0.04))
        .bounce(tuning.bounce);
    draw_ground(world, d);
    field_view::draw(&world.town, far, d);
    house_view::draw(&world.town, d);
    life::draw(&world.town, d);
    people::draw(&world.people, &world.town, far, d);
    draw_trees(world, &camera, d);
    road_view::draw_hand(world, &world.build, &world.tuning, d);
    d.end_scene();
    road_view::draw_outline(world, &camera, d);
    // What is under the pointer: a building in hand, or what stands there.
    let site = world.build.shown_site(&world.town, &world.tuning);
    let gain = site.as_ref().map(|site| world.town.gain(site, &world.tuning)).unwrap_or_default();
    let looked_at = ledger::looked_at(world);
    if let Some(site) = &site {
        road_view::draw_site(world, site, &camera, d);
    } else if let Some(house) = looked_at {
        road_view::draw_reach(world, house, &camera, d);
    }
    ledger::marks(world, &camera, &gain.houses, d);
    ledger::draw(world, d);
    if let Some((deed, _)) = world.page.news {
        menu::paper_slip("news", vec2(CANVAS.0 as f32 / 2.0, 62.0), deed.words(), KEYS, d);
    }
    menu::draw(world, d);
    draw_word(world, &camera, d);
    let said = match (&site, looked_at) {
        (Some(site), _) => Some(with_price(site_words(site, &gain, world), site.unfit.is_none(), site.price, world)),
        (None, Some(house)) => Some((ledger::about(house, world), WORDS)),
        // Why the field that was drawn just now was not laid out.
        _ if world.build.refused_field().is_some() => world.build.refused_field().map(|why| (why.words().to_string(), KEYS)),
        _ => world.build.shown_patch(&world.town, &world.tuning).map(|patch| {
            with_price(patch_words(&patch, world), patch.unfit.is_none(), patch.price, world)
        }).or_else(|| {
            ledger::met(world)
                .map(|walker| walker.about(&world.town))
                .or_else(|| ledger::field(world).map(|field| ledger::about_field(field, world)))
                .map(|words| (words, WORDS))
        }),
    };
    if let (Some((words, ink)), Some(at)) = (said, world.build.hover)
        && let Some(at) = camera.project(at.at_height(0.0), CANVAS)
    {
        menu::slip(menu::slip_foot(at), &words, ink, d);
    }
    menu::draw_hints(world, d);
}

/// What is told of a thing in hand, with what it costs before it.
fn with_price((words, ink): (String, Color), fits: bool, price: u32, world: &World) -> (String, Color) {
    match ledger::costs(price, world).filter(|_| fits) {
        Some((costs, enough)) => (format!("{costs}. {words}"), if enough { ink } else { KEYS }),
        None => (words, ink),
    }
}

/// What is told of a building in hand: why it cannot be placed, what goes for it, or what
/// comes of it.
fn site_words(site: &Site, gain: &Gain, world: &World) -> (String, Color) {
    let building = site.building;
    if site.unfit == Some(Unfit::NotEarned) {
        let at = world.town.earned_at(building, &world.tuning);
        let one = if world.town.placed(building) == 0 { "one" } else { "another" };
        return (format!("The town may have {one} at {at} families"), KEYS);
    }
    if let Some(why) = site.unfit {
        return (why.words().to_string(), KEYS);
    }
    let of = building.gives().name();
    let better = |house: &crate::town::House| gain.houses.contains(&house.id) && house.comforts == 2;
    // What it does, or, second, why it would do nothing.
    let (words, does) = match (building, gain.count) {
        (Building::Mill | Building::Watermill, _) if gain.brings == 0 => {
            ("It grinds the grain of fields, and none in its reach is to spare".to_string(), false)
        }
        (_, 0) if gain.opens > 0 || building == Building::Well && world.town.placed(building) == 0 => {
            ("New houses can come here".to_string(), true)
        }
        (_, 0) if gain.room > 0 => {
            ("Room for more by it, once there is more water, bread and work".to_string(), true)
        }
        (Building::Chapel, 0) => ("No house in reach would grow by it".to_string(), false),
        (Building::Chapel, many) => {
            let plain = |house: &crate::town::House| gain.houses.contains(&house.id) && house.comforts == 0;
            let too = if world.town.houses.iter().any(plain) { match many {
                    1 => ", with a cross or a garden by it too",
                    _ => ", with a cross or a garden by them too",
                }
            } else {
                ""
            };
            let houses = if many == 1 { "A house".to_string() } else { format!("{many} houses") };
            (format!("{houses} can grow taller by it{too}"), true)
        }
        (Building::Guildhall, 1..) => (format!("Work and room for {} more", families(gain.count)), true),
        _ if building.gives() == Need::Comfort => match gain.count {
            0 if gain.near == 0 => ("No house is in its reach".to_string(), false),
            0 if gain.houses.is_empty() => {
                (format!("The houses in its reach have {} already", ledger::one(building)), false)
            }
            0 if world.town.houses.iter().any(better) => {
                ("Two kinds of these are by the houses, and a fourth brings more".to_string(), false)
            }
            0 => ("The houses by it have all the room they can have".to_string(), false),
            many => (format!("Room for {} more in the houses by it", families(many)), true),
        },
        (_, 0) => match gain.wants_too {
            Some(too) => (format!("Free ground gets {of} by it, and wants {} too", too.name()), true),
            None => ("No families in reach need it yet".to_string(), false),
        },
        (_, many) => (format!("{} for {} more", capital(of), families(many)), true),
    };
    // While the gold is short, how long that lasts is told instead.
    let enough = !world.tuning.money || world.town.purse.has(site.price);
    let words = match (gain.pays + 50) / 100 {
        gold if gold == 0 || !enough => words,
        gold => format!("{words}, +{gold} gold a minute"),
    };
    let gone = world.town.houses.iter().filter(|house| site.gone.contains(&house.id));
    match ledger::will_go(gone, 0) {
        Some(goes) => (format!("{words}, {} {goes}", if does { "but" } else { "and" }), KEYS),
        None => (words, WORDS),
    }
}

fn families(count: u32) -> String {
    match count {
        1 => "a family".to_string(),
        _ => format!("{count} families"),
    }
}

/// What is told of a field in hand.
fn patch_words(patch: &Patch, world: &World) -> (String, Color) {
    if let Some(why) = patch.unfit {
        return (why.words().to_string(), KEYS);
    }
    let grain = patch.field.grain(&world.tuning);
    let (words, and) = if world.town.has_mill_by(patch.field.gate, &world.tuning) {
        (format!("Grain for {grain} families"), "but")
    } else {
        (format!("Grain for {grain} families, but no mill is near it"), "and")
    };
    let gone = world.town.houses.iter().filter(|house| patch.gone.contains(&house.id));
    match ledger::will_go(gone, 0) {
        Some(goes) => (format!("{words}, {and} {goes}"), KEYS),
        None => (words, WORDS),
    }
}

fn capital(words: &str) -> String {
    let (first, rest) = words.split_at(1);
    first.to_uppercase() + rest
}

/// By the pointer: why the road that is drawn cannot be laid, or what it costs.
fn draw_word(world: &World, camera: &Camera3, d: &mut DrawList) {
    let (build, town) = (&world.build, &world.town);
    // Under the place, and under the quill, which a snap leaves behind.
    let by = |place: Vec2| {
        let on = |place: Vec2| camera.project(place.at_height(0.0), CANVAS);
        let quill = build.hover.and_then(on).map_or(0.0, |at| at.y);
        on(place).map(|at| menu::slip_foot(vec2(at.x, at.y.max(quill))))
    };
    if let Some(plan) = build.plan(town, &world.tuning) {
        let bending = build.draft.as_ref().is_some_and(|draft| draft.end.is_some());
        let place = build.hover.filter(|_| bending).unwrap_or(plan.curve.to);
        let Some(at) = by(place) else { return };
        let gone = ledger::will_go(town.in_the_way(&plan), town.fields_in_the_way(&plan).len());
        // A road just begun is short, and that is no fault yet.
        let short = plan.curve.from.distance(plan.curve.to) < plan.width / 2.0 + 60.0;
        let begun = short && !bending;
        match (plan.refusal, gone) {
            (Some(why), _) if !begun || build.refused.is_some() => menu::slip(at, why.words(), KEYS, d),
            (None, goes) => {
                let costs = ledger::costs(plan.price(), world);
                let enough = costs.as_ref().is_none_or(|(_, enough)| *enough);
                let ink = if goes.is_some() || !enough || build.refused.is_some() { KEYS } else { WORDS };
                let houses: u32 = town.in_the_way(&plan).map(|house| house.back(town.clock)).sum();
                let ways = town.fields_in_the_way(&plan);
                let fields = town.fields.iter().filter(|field| ways.contains(&field.id));
                let back = houses + fields.map(|field| field.back(town.clock)).sum::<u32>();
                let back = (back > 0).then(|| format!("{back} gold comes back"));
                let goes = goes.map(|goes| capital(&goes));
                let words: Vec<String> = costs.map(|(words, _)| words).into_iter().chain(goes).chain(back).collect();
                if !words.is_empty() {
                    menu::slip(at, &words.join(". "), ink, d);
                }
            }
            _ => {}
        }
    } else if let Some((why, _)) = build.refused {
        menu::slip(vec2(CANVAS.0 as f32 / 2.0, menu::over()), why.words(), KEYS, d);
    } else if let Some(at) = build.hover.and_then(by) {
        // What would be removed, and what comes back for it.
        let (goes, back) = if let Some(id) = build.doomed(town) {
            (ledger::will_go(town.left_by(id).into_iter(), town.fields_left_by(id).len()), town.back_for_road(id))
        } else if let Some(house) = build.doomed_building(town) {
            (None, house.back(town.clock))
        } else if let Some(id) = build.doomed_field(town) {
            (None, town.fields.iter().find(|field| field.id == id).map_or(0, |field| field.back(town.clock)))
        } else {
            return;
        };
        let back = (back > 0).then(|| format!("{back} gold comes back"));
        let ink = if goes.is_some() { KEYS } else { WORDS };
        let words: Vec<String> = goes.map(|goes| capital(&goes)).into_iter().chain(back).collect();
        if !words.is_empty() {
            menu::slip(at, &words.join(". "), ink, d);
        }
    }
}
