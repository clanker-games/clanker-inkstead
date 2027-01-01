//! How a house is put together of shapes, and drawn. A home is walls, a roof, its ends
//! and what there is room for, and which of each goes by the home and its id, so that
//! it looks the same in every frame and hardly like another.

use std::collections::BTreeMap;
use std::f32::consts::PI;

use engine::prelude::*;

use crate::homes::{Cover, Home, Kind, Shape, Side};
use crate::shapes::{SHAPES, UNPAINTED};
use crate::town::{GROWING, House, RAISING, Town};
use crate::view::{chance, either};

/// Where the sails of a windmill turn.
const HUB: Vec3 = vec3(0.0, 84.0, 220.0);

/// A shape of a house, where it is in the house's own frame and how it is turned.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub shape: String,
    pub at: Vec3,
    pub turn: Turn3,
}

fn put(shape: impl Into<String>, at: Vec3) -> Part {
    Part {
        shape: shape.into(),
        at,
        turn: Turn3::about_z(0.0),
    }
}

impl Part {
    fn turned(self, by: f32) -> Part {
        Part {
            turn: Turn3::about_z(by),
            ..self
        }
    }
}

/// The hub of a watermill's wheel, which is over the river behind it.
const WHEEL: Vec3 = vec3(30.0, -150.0, 48.0);

/// The shape of a name, if there is one.
pub fn shape(name: &str) -> Option<&'static crate::shapes::Shape> {
    let place = SHAPES.binary_search_by(|shape| shape.name.cmp(name)).ok()?;
    Some(&SHAPES[place])
}

/// The shapes a house is made of.
pub fn parts(kind: Kind, id: u32) -> Vec<Part> {
    dressed(kind, id, 0)
}

/// The same of one in a street with so many kinds of comfort, which the home shows.
pub fn dressed(kind: Kind, id: u32, comforts: u32) -> Vec<Part> {
    let mut all = shapes_of(kind, id, comforts);
    let whole = matches!(kind, Kind::Tiled | Kind::Slated | Kind::Thatched | Kind::Townhouse);
    if whole && comforts > 0 {
        let side = if chance(id, 39) < 0.5 { -1.0 } else { 1.0 };
        let half = kind.half();
        all.push(put("tub", vec3(side * (half.x - 16.0), half.y - 20.0, 0.0)));
    }
    all
}

fn shapes_of(kind: Kind, id: u32, comforts: u32) -> Vec<Part> {
    let whole = |name: &str| vec![put(name, Vec3::ZERO)];
    match kind {
        Kind::Home(it) => home(&it, id, comforts),
        Kind::Tiled => whole("tiled"),
        Kind::Slated => whole("slated"),
        Kind::Thatched => whole("thatched"),
        Kind::Townhouse => whole("townhouse"),
        Kind::Shop => whole("shop"),
        Kind::Cottage => whole("cottage"),
        Kind::Barn => whole("barn"),
        // The mill by the road, and its field behind it.
        Kind::Windmill => {
            let mill = vec3(0.0, 150.0, 0.0);
            vec![put("field", vec3(0.0, -121.0, 0.0)), put("windmill", mill), put("sails", mill + HUB)]
        }
        Kind::Chapel => whole("chapel"),
        Kind::Guildhall => whole("guildhall"),
        Kind::Well => whole("well"),
        Kind::Market => whole("market"),
        Kind::Watermill => vec![put("watermill", Vec3::ZERO), put("waterwheel", WHEEL)],
        Kind::Fishery => whole("fishery"),
        Kind::Smithy => whole("smithy"),
        Kind::Quarry => whole("quarry"),
        Kind::Inn => whole("inn"),
        Kind::Square => whole("square"),
        Kind::Garden => whole("garden"),
        Kind::Orchard => whole("orchard"),
        Kind::Cross => whole("cross"),
    }
}

/// A home as it is put together, and the chance that goes by its id.
struct Builder<'a> {
    it: &'a Home,
    id: u32,
    /// Its width, by the letter in the names of shapes, and as 0, 1 or 2.
    letter: &'static str,
    wide: usize,
    /// Half of what its floors over the ground are wide.
    half: f32,
    parts: Vec<Part>,
    comforts: u32,
}

/// The front of the floors over the ground, and of the ground floor.
const FRONT: f32 = 97.0;
const GROUND_FRONT: f32 = 85.0;
/// The middle of the floors over the ground, which the roof is on.
const MIDDLE: f32 = 4.5;

impl Builder<'_> {
    /// One of `of`, each as likely as the others.
    fn pick<T: Copy>(&self, salt: u32, of: &[T]) -> T {
        of[(chance(self.id, salt) * of.len() as f32) as usize % of.len()]
    }

    fn often(&self, salt: u32, part: f32) -> bool {
        chance(self.id, salt) < part
    }

    /// Puts a shape at a place of its body, turned by `turn`.
    fn put(&mut self, shape: impl Into<String>, x: f32, y: f32, z: f32, turn: f32) {
        let body = self.it.body();
        self.parts.push(put(shape, vec3(body.x + x, body.y + y, z)).turned(turn));
    }

    fn upper(&self, floor: usize) -> usize {
        usize::from(self.it.uppers[floor])
    }

    fn walls(&mut self) {
        let (letter, it) = (self.letter, self.it);
        self.put(format!("ground_{letter}_{}", it.ground), 0.0, 0.0, 0.0, 0.0);
        for floor in 0..usize::from(it.floors) - 1 {
            let upper = self.upper(floor);
            self.put(format!("upper_{letter}_{upper}"), 0.0, 0.0, 100.0 + 84.0 * floor as f32, 0.0);
        }
    }

    /// The wash of the wall under the roof, which its ends have too: `b` is boards, for
    /// those over stone, brick and boards.
    fn wash(&self) -> &'static str {
        match self.it.floors {
            1 => ["0", "b", "0", "1", "1", "b"][usize::from(self.it.ground)],
            floors => ["0", "1", "2", "0", "b", "0"][self.upper(usize::from(floors) - 2)],
        }
    }

    fn roof(&mut self) {
        let (letter, half, eave, wash) = (self.letter, self.half, self.it.eave(), self.wash());
        let cover = cover(self.it.cover);
        match self.it.shape {
            Shape::Hip => {
                self.put(format!("hip_{letter}_{cover}"), 0.0, MIDDLE, eave, 0.0);
                // There is ridge enough for the one or the other, or for both.
                match (self.wide, self.pick(20, &[0, 1, 2])) {
                    (1, 0) => self.dormers(&[0.0]),
                    (1, 1) => self.chimney(0.0, 0.0),
                    (2, 0) => {
                        self.dormers(&[-22.0]);
                        self.chimney(32.0, 0.0);
                    }
                    (2, 1) => self.chimney(-30.0, 0.0),
                    _ => {}
                }
            }
            Shape::Side => {
                self.put(format!("roof_side_{letter}_{cover}"), 0.0, MIDDLE, eave, 0.0);
                self.put(format!("end_side_{wash}"), half, MIDDLE, eave, 0.0);
                self.put(format!("end_side_{wash}"), -half, MIDDLE, eave, PI);
                let straw = self.it.cover.is_straw();
                let side = self.pick(21, &[-1.0, 1.0]);
                let pair = [45.0, 45.0, 62.0][self.wide];
                if !self.often(22, 0.45) {
                    self.chimney(side * [30.0, 52.0, 70.0][self.wide], 0.0);
                } else if self.wide == 0 || straw && self.wide == 1 || self.often(23, 0.4) {
                    self.dormers(&[0.0]);
                    self.chimney(side * [49.0, 62.0, 78.0][self.wide], 0.0);
                } else {
                    self.dormers(&[-pair, pair]);
                    self.chimney(0.0, 0.0);
                }
            }
            Shape::Gable => {
                self.put(format!("roof_gable_{letter}_{cover}"), 0.0, MIDDLE, eave, 0.0);
                self.gables(eave, wash);
                self.chimney(0.0, self.pick(24, &[-50.0, -35.0, -15.0]));
            }
        }
    }

    /// The two gables of a roof with its ridge to the road: each wash has a window, a
    /// door or crossed timbers in its loft, of which one has the plain name.
    fn gables(&mut self, eave: f32, wash: &str) {
        let name = format!("end_gable_{}_{wash}", self.letter);
        let lofts: Vec<String> = ["", "_window", "_cross", "_door"]
            .iter()
            .map(|loft| format!("{name}{loft}"))
            .filter(|name| shape(name).is_some())
            .collect();
        let plain_cross = ["end_gable_a_2", "end_gable_b_1", "end_gable_c_0"];
        let cross = |name: &str| name.ends_with("_cross") || plain_cross.contains(&name);
        // The roof of a wing goes up before the loft of a low house, but for a wide one.
        let hid = self.it.wing && self.it.floors == 1 && self.wide < 2;
        let quiet = match (hid, wash) {
            // Boards have their hatch to the road alone.
            (_, "b") => format!("{name}_plain"),
            (true, _) => lofts.iter().find(|name| cross(name)).unwrap_or(&name).clone(),
            _ => {
                let quiet = |loft: &&String| loft.ends_with("_cross") || loft.ends_with("_window");
                lofts.iter().find(quiet).unwrap_or(&name).clone()
            }
        };
        self.put(quiet, 0.0, -88.0, eave, PI);
        if self.stepped() {
            self.put(format!("end_gable_{}_step", self.letter), 0.0, FRONT, eave, 0.0);
            return;
        }
        let loft = lofts[(chance(self.id, 25) * lofts.len() as f32) as usize % lofts.len()].clone();
        if cross(&loft) && self.often(26, 0.3) {
            let high = [70.0, 93.0, 115.0][self.wide];
            self.put("hoist", 0.0, FRONT, eave + high, 0.0);
        }
        self.put(loft, 0.0, FRONT, eave, 0.0);
    }

    /// Whether its gable is of steps of stone that stand over the roof.
    fn stepped(&self) -> bool {
        let it = self.it;
        it.shape == Shape::Gable
            && !it.cover.is_straw()
            && it.corner.is_none()
            && it.floors > 1
            && ["0", "b"].contains(&self.wash())
            && self.often(27, 0.15)
    }

    fn dormers(&mut self, places: &[f32]) {
        let of: &[&str] = match self.it.cover {
            Cover::Tile => &["dormer_tile", "dormer_tile_hip"],
            Cover::Brown => &["dormer_brown", "dormer_brown_hip"],
            Cover::Slate => &["dormer_slate", "dormer_slate_gable"],
            Cover::Thatch => &["dormer_thatch"],
            Cover::Grey => &["dormer_grey"],
        };
        let of = self.pick(28, of);
        for &x in places {
            self.put(of, x, MIDDLE, self.it.eave(), 0.0);
        }
    }

    /// At a place of the ridge, along the road or away from it.
    fn chimney(&mut self, x: f32, y: f32) {
        let Some(of) = self.pick(29, &[Some("brick"), Some("ashlar"), Some("hood"), None]) else {
            return;
        };
        let straw = if self.it.cover.is_straw() { "_thatch" } else { "" };
        // They are made for the ridge of a roof that lies along the road.
        let (more, turn) = match self.it.shape {
            Shape::Gable => ((self.half - 92.5) * 1.25, PI / 2.0),
            _ => (0.0, 0.0),
        };
        let z = self.it.eave() + more;
        self.put(format!("chimney_{of}{straw}"), x, MIDDLE + y, z, turn);
    }

    /// Whether a turret stands at the corner of two roads.
    fn turret(&self) -> Option<Side> {
        // On a narrow one it would cut the outer of two windows.
        let clear = |floors: usize| self.wide > 0 || self.upper(floors - 2) != 0;
        let floors = usize::from(self.it.floors);
        let fits = floors > 1 && !self.it.cover.is_straw() && clear(floors);
        self.it.corner.filter(|_| fits && self.often(30, 0.75))
    }

    /// What hangs on the front of the floors over the ground.
    fn front(&mut self) {
        let it = self.it;
        if it.floors == 1 {
            return;
        }
        let turret = self.turret();
        if let Some(side) = turret {
            let of = match it.cover {
                Cover::Slate => "turret_slate",
                Cover::Brown => "turret_brown",
                _ => "turret_tile",
            };
            self.put(of, side.sign() * self.half, FRONT, it.eave() - 84.0, 0.0);
        }
        let corner = turret.map(|side| side.sign() * self.half);
        let clear = |x: f32, more: f32| corner.is_none_or(|corner| (corner - x).abs() > more);

        // A bay stands before a whole window, so where goes by the floor, and by the
        // width: none is where a list is empty.
        let bays: [[&[f32]; 3]; 6] = [
            [&[], &[-63.0, 63.0], &[-58.0, 58.0]],
            [&[], &[0.0], &[0.0]],
            [&[0.0], &[0.0], &[]],
            [&[], &[], &[]],
            [&[-33.0, 33.0], &[-51.0, 51.0], &[-77.0, 0.0, 77.0]],
            [&[-36.0, 36.0], &[-50.0, 50.0], &[-82.0, 0.0, 82.0]],
        ];
        let floor = if it.floors == 3 && self.often(31, 0.5) { 1 } else { 0 };
        let upper = self.upper(floor);
        let foot = 100.0 + 84.0 * floor as f32;
        let places: Vec<f32> = bays[upper][self.wide].iter().copied().filter(|&x| clear(x, 75.0)).collect();
        // Not over the hood of a door.
        let hooded = floor == 0 && it.ground == 4;
        let bay = !places.is_empty() && !hooded && self.often(32, 0.4);
        let bay_at = bay.then(|| self.pick(33, &places));
        if let Some(x) = bay_at {
            let tone = [0, 1, 2, 0, 0, 0][upper];
            self.put(format!("oriel_{tone}"), x, FRONT, foot, 0.0);
        }

        // Boxes of flowers under the windows of a floor: how far aside, and how high.
        let boxes: [([&[f32]; 3], f32); 6] = [
            ([&[-44.0, 44.0], &[-63.0, 63.0], &[-58.0, 58.0]], 17.5),
            ([&[0.0], &[-30.0, 30.0], &[-50.0, 50.0]], 15.5),
            ([&[0.0], &[0.0], &[-28.0, 28.0]], 16.5),
            ([&[-17.5, 17.5], &[-38.0, 38.0], &[-20.0, 20.0]], 37.0),
            ([&[-33.0, 33.0], &[-51.0, 51.0], &[-77.0, 0.0, 77.0]], 20.5),
            ([&[-36.0, 36.0], &[-50.0, 50.0], &[-82.0, 0.0, 82.0]], 24.5),
        ];
        let first = self.upper(0);
        if !(bay && floor == 0) && (self.often(34, 0.35) || self.comforts > 0) {
            let (places, high) = boxes[first];
            for &x in places[self.wide].iter().filter(|&&x| clear(x, 52.0)) {
                self.put("flowers", x, FRONT, 100.0 + high, 0.0);
            }
        }

        // A sign, by a shop more than by another, on the side away from the turret.
        let side = turret.map_or(self.pick(35, &[-1.0, 1.0]), |side| -side.sign());
        if !bay && self.often(36, if it.ground == 2 { 0.7 } else { 0.12 }) {
            let of = self.pick(37, &["sign_0", "sign_1", "sign_2", "sign_3"]);
            self.put(of, side * (self.half - 10.0), FRONT, 150.0, 0.0);
        } else if self.comforts > 1 {
            // A banner at a corner, and by four kinds at the other too.
            let of = self.pick(38, &["banner_0", "banner_1", "banner_2"]);
            let high = 100.0 + 84.0 * (usize::from(it.floors) - 1) as f32 - 16.0;
            // Not in a bay on its floor.
            let top = floor + 2 == usize::from(it.floors);
            let free = |side: &f32| {
                let x = side * (self.half - 9.0);
                clear(side * self.half, 60.0) && bay_at.is_none_or(|bay| !top || (bay - x).abs() > 60.0)
            };
            let sides: Vec<f32> = [side, -side].into_iter().filter(free).collect();
            for side in sides.into_iter().take(if self.comforts > 3 { 2 } else { 1 }) {
                self.put(of, side * (self.half - 9.0), FRONT, high, 0.0);
            }
        }
    }

    /// What is before it, at its sides and behind it, where there is room.
    fn ground(&mut self) {
        let (it, wide, wall) = (self.it, self.wide, self.half - 3.0);
        if it.ground == 2 && self.often(40, 0.9) {
            // On a narrow one a pole would stand before its door.
            let all = ["awning_0", "awning_1", "awning_2", "awning_3"];
            let of = self.pick(41, if wide == 0 { &all[2..] } else { &all });
            self.put(of, [20.0, 29.0, 33.0][wide], GROUND_FRONT, 0.0, 0.0);
        }
        // Beside the door, by the ground floor and the width.
        let beside: Option<f32> = match it.ground {
            0 => Some([35.0, 47.0, 42.0][wide]),
            1 => Some([-42.0, -52.0, -62.0][wide]),
            4 => [None, Some(72.0), Some(88.0)][wide],
            5 => Some([36.0, 65.0, 62.0][wide]),
            _ => None,
        };
        if let Some(x) = beside
            && self.often(42, 0.4)
        {
            let of = self.pick(43, &["bench", "bench", "barrels", "crates", "woodpile", "trough"]);
            self.put(of, x, 102.0, 0.0, 0.0);
        }

        if self.comforts > 0 && it.ground != 2 {
            // A tub of flowers by the other corner.
            let side = beside.map_or(self.pick(39, &[-1.0, 1.0]), |x| -x.signum());
            self.put("tub", side * (self.half - 13.0), 101.0, 0.0, 0.0);
        }

        if let Some(side) = it.lean_to {
            // A stair up its side, where there is a floor to go to.
            let stair = it.floors > 1 && it.ground < 3 && self.often(44, 0.35);
            let left = if side == Side::Left { "_left" } else { "" };
            let own = cover(it.cover);
            let of = self.pick(45, &[own, own, "tile", "slate", "thatch", "brown", "grey"]);
            let name = if stair { format!("stair{left}") } else { format!("leanto{left}_{of}") };
            self.put(name, side.sign() * wall, 0.0, 0.0, 0.0);
        }
        for (salt, side) in [(46, Side::Left), (47, Side::Right)] {
            // Under an eave its leaves would come through the roof.
            let under_gable = it.floors > 1 || it.shape == Shape::Side;
            if it.lean_to != Some(side) && under_gable && self.often(salt, 0.15) {
                let y = [40.0, 40.0, 40.0, -40.0, 50.0, 40.0][usize::from(it.ground)];
                self.put("climber", side.sign() * wall, y, 0.0, -side.sign() * PI / 2.0);
            }
        }
        if it.wing {
            self.wing();
        }
    }

    /// The wing behind it, clear of its back door, and the yard beside the wing.
    fn wing(&mut self) {
        let it = self.it;
        let either = self.pick(48, &[-1.0, 1.0]);
        let x = match (self.wide, it.ground) {
            (0, _) => 0.0,
            (1, 1 | 2) => -41.0,
            (1, 0 | 3 | 5) => 41.0,
            (1, _) => 41.0 * either,
            _ => 66.0 * either,
        };
        self.put(format!("wing_{}", cover(it.cover)), x, 0.0, 0.0, 0.0);
        // The line where the two meet is on the wall, or on the slope of a low roof.
        let line = match (it.floors > 1 || it.shape == Shape::Gable, it.cover.is_straw()) {
            (true, false) => "wing_joint",
            (true, true) => "wing_joint_thatch",
            (false, false) => "wing_valley",
            (false, true) => "wing_valley_thatch",
        };
        self.put(line, x, 0.0, 0.0, 0.0);
        if self.wide > 0 && self.often(49, 0.8) {
            let of: &[&str] = &["haycock", "herbs", "hives", "woodpile", "barrels", "handcart", "washing"];
            // Only beside the widest is there room for a line of washing.
            let of = self.pick(50, &of[..if self.wide == 2 { 7 } else { 6 }]);
            // The handles of the cart are to the middle.
            let turn = if of == "handcart" && x < 0.0 { PI } else { 0.0 };
            self.put(of, -x.signum() * 74.0, -152.0, 0.0, turn);
        }
    }
}

fn cover(of: Cover) -> &'static str {
    match of {
        Cover::Tile => "tile",
        Cover::Brown => "brown",
        Cover::Slate => "slate",
        Cover::Thatch => "thatch",
        Cover::Grey => "grey",
    }
}

fn home(it: &Home, id: u32, comforts: u32) -> Vec<Part> {
    let wide = usize::from(it.width);
    let mut builder = Builder {
        it,
        id,
        letter: ["a", "b", "c"][wide],
        wide,
        half: [78.0, 103.0, 128.0][wide],
        parts: Vec::new(),
        comforts,
    };
    builder.walls();
    builder.roof();
    builder.front();
    builder.ground();
    builder.parts
}

/// The part of the time a house is built in that it is drawn in ink, and the part of that
/// which one mesh takes to rise. The rest is for its color, a thin wash and then the whole.
const INKED: f32 = 0.45;
const RISES: f32 = 0.3;
const WASHED: f32 = 0.25;

/// How a mesh of a house that is being built is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// In its lines alone, and how much of its size it has.
    Ink(f32),
    Thin,
    Whole,
}

/// The stage of a mesh when `done` of the building is over, by its places among `many` in
/// the order they are drawn in and in that they are painted in. None is before its first
/// line.
fn stage(done: f32, [drawn, painted]: [usize; 2], many: usize) -> Option<Stage> {
    if done >= 1.0 {
        return Some(Stage::Whole);
    }
    // How far it is, in a time of its own that begins at its turn.
    let far = |done: f32, place: usize, takes: f32| {
        (done - place as f32 / many.max(1) as f32 * (1.0 - takes)) / takes
    };
    let risen = far(done / INKED, drawn, RISES);
    let wash = far((done - INKED) / (1.0 - INKED), painted, WASHED);
    if risen < 0.0 {
        None
    } else if wash < 0.0 {
        let left = 1.0 - risen.min(1.0);
        Some(Stage::Ink(1.0 - 0.9 * left * left * left))
    } else if wash < 1.0 {
        Some(Stage::Thin)
    } else {
        Some(Stage::Whole)
    }
}

/// How much of its building is over, and the height over which it is being built: a
/// house with families in it is having a floor more, and what is under that stands.
fn building(house: &House) -> (f32, f32) {
    let left = (GROWING - house.age.min(GROWING)) as f32;
    match house.kind {
        Kind::Home(home) if house.families > 0 && home.floors > 1 => {
            (1.0 - left / RAISING as f32, 100.0 + 84.0 * f32::from(home.floors - 2))
        }
        _ => (1.0 - left / GROWING as f32, 0.0),
    }
}

/// A mesh with a thin wash, and with its lines alone.
fn unpainted(mesh: &str) -> Option<[&'static str; 2]> {
    let place = UNPAINTED.binary_search_by(|twins| twins.0.cmp(mesh)).ok()?;
    Some(UNPAINTED[place].1)
}

/// How a mesh is drawn, and then where: what is of one mesh is drawn one after another,
/// since the GPU draws those at once.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    Plain,
    Stone,
    Skin,
}

pub fn draw(town: &Town, d: &mut DrawList) {
    draw_houses(&town.houses, town.wind, d);
}

pub fn draw_houses(houses: &[House], wind: f32, d: &mut DrawList) {
    // Where each mesh is: its place, its turn, its scale and its house.
    type Places = Vec<(Vec3, Turn3, f32, u32)>;
    type Drawn = (Way, &'static str, Vec3, Turn3, Option<[usize; 2]>);
    let mut all: BTreeMap<(Way, &'static str), Places> = BTreeMap::new();
    // The meshes of one house, in the order they are drawn and painted in, with which
    // places each has in that, if it is being built.
    let mut meshes: Vec<Drawn> = Vec::new();
    for house in houses {
        let size = house.scale;
        let (done, over) = building(house);
        let mut many = 0;
        // The buildings that are always the same lean in their own shapes.
        let lean = if matches!(house.kind, Kind::Home(_)) { 0.012 } else { 0.0 };
        let stands = Turn3::about_z(house.facing)
            * Turn3::about(vec3(1.0, 0.0, 0.0), either(house.id, 1) * lean)
            * Turn3::about(vec3(0.0, 1.0, 0.0), either(house.id, 2) * lean);
        // A unit over the ground, so that the line of its foot is seen.
        let foot = house.at.at_height(1.0);
        for part in dressed(house.kind, house.id, house.comforts) {
            let Some(shape) = shape(&part.shape) else {
                continue;
            };
            let at = foot + stands.apply(part.at) * size;
            let mut turn = stands * part.turn;
            if part.shape == "waterwheel" {
                turn = turn * Turn3::about(vec3(0.0, 1.0, 0.0), wind * 2.0 + chance(house.id, 3) * PI);
            }
            if part.shape == "sails" {
                let round = wind + chance(house.id, 3) * PI;
                turn = turn * Turn3::about(vec3(0.0, 1.0, 0.0), round);
            }
            let new = done < 1.0 && part.at.z >= over;
            let mut roof = None;
            let mut add = |way: Way, of: &[&'static str]| {
                for mesh in of {
                    // The tiles of a roof are drawn after it, and painted with it.
                    let with = if way == Way::Skin { roof.unwrap_or(many) } else { many };
                    let place = new.then_some([many, with]);
                    roof = roof.or((way == Way::Plain).then_some(many));
                    many += usize::from(new);
                    meshes.push((way, mesh, at, turn, place));
                    if way == Way::Skin && shape.skin.contains(mesh) {
                        // What covers the one slope of a roof covers the other, half round.
                        meshes.push((way, mesh, at, turn * Turn3::about_z(PI), place));
                    }
                }
            };
            // The lines where a wing meets its house are nothing that casts a shadow.
            let lines = part.shape.starts_with("wing_joint") || part.shape.starts_with("wing_valley");
            // From the foot up: the stone, what is on it, and the cover of the roof.
            add(Way::Stone, shape.stone);
            add(if lines { Way::Skin } else { Way::Plain }, shape.plain);
            add(Way::Skin, shape.skin);
        }
        for (way, mesh, at, turn, place) in meshes.drain(..) {
            let stage = place.map_or(Some(Stage::Whole), |place| stage(done, place, many));
            let twins = || unpainted(mesh).unwrap_or([mesh; 2]);
            let (way, mesh, size) = match stage {
                None => continue,
                // Lines on paper have no stones yet, and throw no shadow.
                Some(Stage::Ink(part)) => (Way::Skin, twins()[1], size * part),
                Some(Stage::Thin) => (way, twins()[0], size),
                Some(Stage::Whole) => (way, mesh, size),
            };
            all.entry((way, mesh)).or_default().push((at, turn, size, house.id));
        }
    }
    for ((way, mesh), places) in all {
        for (at, turn, size, id) in places {
            let solid = d.solid(mesh, at).orient(turn).scale(size);
            let solid = match way {
                Way::Plain => solid,
                Way::Stone => solid.surface("stones"),
                Way::Skin => solid.no_shadow(),
            };
            solid.tag("house", id);
        }
    }
}
