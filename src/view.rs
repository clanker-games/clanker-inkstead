//! What is seen: the camera, and how the town is drawn. It reads the state and
//! changes none of it.
//!
//! The meshes are written by `examples/meshes.rs`, each with its lines of ink. The
//! things of one mesh are drawn one after another, which the GPU draws at once.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;

use crate::ground::nearest;
use crate::roads::RoadSize;
use crate::town::{GROWING, House, Kind, Tree};
use crate::{CANVAS, Tuning, World, menu, road_view};

/// The way the light lies: high enough to lie along no roof. A roof it lies along is
/// specked with its own shadow from far off, on the GPU.
const LIGHT: Vec3 = vec3(-0.5, 0.52, 0.84);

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

/// The camera's angle of view from the top of the canvas to the bottom.
const ANGLE: f32 = 0.6;

/// How many clumps a tree's crown has, and the middle of a crown from its tree's
/// foot, over the end of the trunk.
const CLUMPS: u32 = 15;
const CROWN: Vec3 = vec3(6.0, 1.0, 112.0);

/// What a kind of house is made of: the meshes of its ground floor, whether that is
/// of stone, those of what covers one slope of its roof, and the rest.
struct Parts {
    base: &'static str,
    stone: bool,
    skin: &'static [&'static str],
    rest: &'static [&'static str],
}

const fn parts(kind: Kind) -> Parts {
    match kind {
        Kind::Tiled => Parts {
            base: "tiled_base",
            stone: false,
            skin: &["tiled_skin_0", "tiled_skin_1"],
            rest: &["tiled_rest_0", "tiled_rest_1", "tiled_rest_2"],
        },
        Kind::Slated => Parts {
            base: "slated_base",
            stone: true,
            skin: &["slated_skin"],
            rest: &["slated_rest_0", "slated_rest_1", "slated_rest_2"],
        },
        Kind::Thatched => Parts {
            base: "thatched_base",
            stone: true,
            skin: &["thatched_skin"],
            rest: &["thatched_rest_0", "thatched_rest_1", "thatched_rest_2"],
        },
    }
}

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
    road_view::draw(&world.town, world.view.unit(&world.tuning), d);
    for tree in &world.town.trees {
        let at = tree.at - vec2(70.0, 0.0);
        // No tuft grows on a road.
        let clear = world.town.roads.iter().all(|road| {
            nearest(road.from, road.to, at).distance(at) > road.width / 2.0 + 125.0
        });
        if clear {
            d.solid("grass", at.at_height(0.0)).no_shadow().tag("grass", tree.id);
        }
    }
}

/// How large a house is drawn: it springs up from its foot as it is built.
fn size_of(house: &House) -> f32 {
    let left = 1.0 - house.age as f32 / GROWING as f32;
    house.scale * (1.0 - 0.9 * left * left * left)
}

fn draw_houses(world: &World, d: &mut DrawList) {
    for kind in Kind::ALL {
        let parts = parts(kind);
        let of_kind = || world.town.houses.iter().filter(|house| house.kind == kind);
        // A unit over the ground, so that the line of its foot is seen.
        for house in of_kind() {
            let base = d
                .solid(parts.base, house.at.at_height(1.0))
                .turn(house.facing)
                .scale(size_of(house));
            let base = if parts.stone {
                base.surface("stones")
            } else {
                base
            };
            base.tag("house", house.id);
        }
        for name in parts.rest {
            for house in of_kind() {
                d.solid(name, house.at.at_height(1.0))
                    .turn(house.facing)
                    .scale(size_of(house))
                    .tag("house", house.id);
            }
        }
        // What covers the one slope of the roof covers the other, half round.
        for name in parts.skin {
            for house in of_kind() {
                for turn in [house.facing, house.facing + PI] {
                    d.solid(name, house.at.at_height(1.0))
                        .turn(turn)
                        .scale(size_of(house))
                        .no_shadow()
                        .tag("house", house.id);
                }
            }
        }
    }
}

fn draw_trees(world: &World, camera: &Camera3, d: &mut DrawList) {
    let pixels = pixels();
    // The clumps with their mesh, so that those of one are drawn at once.
    let mut clumps: Vec<(&str, Vec3, f32, f32, u32)> = Vec::new();
    for tree in &world.town.trees {
        let (at, turn) = (tree.at.at_height(0.0), Turn3::about_z(tree.turn));
        d.solid("trunk", at)
            .turn(tree.turn)
            .scale(tree.scale)
            .tag("tree", tree.id);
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

/// The line along the foot of the page.
const BAR: HintBar = HintBar {
    band_color: PAGE,
    key_color: KEYS,
    text_color: WORDS,
    actions: World::ACTIONS,
    ..HintBar::new(Rect::new(0.0, 348.0, 640.0, 12.0))
};

pub fn draw(world: &World, d: &mut DrawList) {
    let camera = world.view.camera(&world.tuning);
    let far = world.view.distance(&world.tuning);
    d.clear(PAGE);
    d.scene(camera)
        .light(LIGHT)
        .soft()
        .tint(Color::rgba(255, 238, 200, 14), Color::rgba(92, 66, 92, 26))
        .haze(PAGE, far + 1400.0, far * 1.6 + 3200.0)
        .shadows((far * 0.8).clamp(420.0, 2600.0))
        .shadow_steps(world.tuning.shadow_steps);
    draw_ground(world, d);
    draw_houses(world, d);
    draw_trees(world, &camera, d);
    road_view::draw_hand(world, &world.build, &world.tuning, d);
    d.end_scene();
    road_view::draw_outline(world, &camera, d);
    menu::draw(&world.build, &world.tuning, d);
    draw_word(world, &camera, d);
    BAR.draw(&menu::hints(world), d);
}

/// By the end of the road that is drawn: why it cannot be laid, or what it costs.
fn draw_word(world: &World, camera: &Camera3, d: &mut DrawList) {
    let (build, town) = (&world.build, &world.town);
    let houses = |count: usize| match count {
        1 => "A house will go".to_string(),
        _ => format!("{count} houses will go"),
    };
    // Under the place, and under the quill, which a snap leaves behind.
    let by = |place: Vec2| {
        let on = |place: Vec2| camera.project(place.at_height(0.0), CANVAS);
        let quill = build.hover.and_then(on).map_or(0.0, |at| at.y);
        on(place).map(|at| vec2(at.x, at.y.max(quill) + 26.0))
    };
    if let Some(plan) = build.plan(town, &world.tuning) {
        let Some(at) = by(plan.to) else { return };
        let gone = town.in_the_way(&plan).count();
        // A road just begun is short, and that is no fault yet.
        let begun = plan.from.distance(plan.to) < plan.width / 2.0 + 60.0;
        match plan.refusal {
            Some(why) if !begun || build.refused.is_some() => menu::slip(at, why.words(), KEYS, d),
            None if gone > 0 => menu::slip(at, &houses(gone), KEYS, d),
            _ => {}
        }
    } else if let Some((why, _)) = build.refused {
        menu::slip(vec2(CANVAS.0 as f32 / 2.0, 282.0), why.words(), KEYS, d);
    } else if let (Some(id), Some(at)) = (build.doomed(town), build.hover) {
        let gone = town.left_by(id).len();
        if gone > 0
            && let Some(at) = by(at)
        {
            menu::slip(at, &houses(gone), KEYS, d);
        }
    }
}
