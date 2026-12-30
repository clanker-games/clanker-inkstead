//! What a house is, as plain data: one of the buildings that are always the same, or a
//! home of its own, whose width, floors, roof and parts go by the room its plot has.
//! How each is put together of meshes is `house_view.rs`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::roads::RoadSize;

/// The frontages of plots, from the narrowest: each holds a home of its width, and one
/// of the width before it with a lean-to or a stair at its side. The widest holds any
/// building.
pub const FRONTS: [f32; 3] = [190.0, 240.0, 290.0];
/// How far back from its front a plot goes, and one with room for a wing.
pub const DEEP: f32 = 242.0;
pub const DEEP_WING: f32 = 322.0;

/// How far a lean-to makes a home wider.
const LEAN_TO: f32 = 41.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    Tile,
    /// Tiles gone brown.
    Brown,
    Slate,
    Thatch,
    /// Old straw.
    Grey,
}

impl Cover {
    pub fn is_straw(self) -> bool {
        matches!(self, Cover::Thatch | Cover::Grey)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// The ridge along the road.
    Side,
    /// The gable to the road.
    Gable,
    /// No gable: all four sides slope.
    Hip,
}

/// A side of a house, as one sees it from the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// Its way along the house's own x.
    pub fn sign(self) -> f32 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }
}

/// What one knows a home by. Its small parts go by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Home {
    /// 0, 1 or 2, of three widths.
    pub width: u8,
    /// 1 to 3.
    pub floors: u8,
    /// The floors it has when the town has done well by it.
    pub most: u8,
    pub shape: Shape,
    pub cover: Cover,
    /// Which of the ground floors it has, 0 to 5: plaster, stone, a shop, a gate, timber
    /// or brick.
    pub ground: u8,
    /// Which of the floors over it, 0 to 5, from below: crosses, studs, bent timbers,
    /// lozenges, boards or plain plaster.
    pub uppers: [u8; 2],
    /// A wing behind it.
    pub wing: bool,
    pub lean_to: Option<Side>,
    /// The side of it that is by another road.
    pub corner: Option<Side>,
}

/// The room there is for a house, and the road it is by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub wide: f32,
    pub deep: f32,
    pub size: RoadSize,
    pub corner: Option<Side>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Home(Home),
    Tiled,
    Slated,
    Thatched,
    Townhouse,
    Shop,
    Cottage,
    Barn,
    /// With its field behind it.
    Windmill,
    Chapel,
    Guildhall,
    Well,
    Market,
    Watermill,
    Fishery,
    Smithy,
    Quarry,
    Inn,
    Square,
    Garden,
    Orchard,
    Cross,
}

/// One of `of`, each by its share.
fn one<T: Copy>(of: &[(T, u32)], rng: &mut Rng) -> T {
    let mut left = rng.index(of.iter().map(|one| one.1 as usize).sum::<usize>().max(1)) as u32;
    for &(it, share) in of {
        if left < share {
            return it;
        }
        left -= share;
    }
    of[0].0
}

/// `path`, `lane` or `street`, by the road.
fn by<T>(size: RoadSize, path: T, lane: T, street: T) -> T {
    match size {
        RoadSize::Path => path,
        RoadSize::Lane => lane,
        RoadSize::Street => street,
    }
}

impl Home {
    fn new(room: &Room, rng: &mut Rng) -> Home {
        let widest = FRONTS.iter().filter(|&&front| front <= room.wide + 0.5).count().max(1) - 1;
        // Out in the fields a home is as often a narrower one with a lean-to.
        let leans = widest > 0 && rng.chance(by(room.size, 0.55, 0.3, 0.08));
        let width = widest - usize::from(leans);
        let most = match width {
            0 => one(&by(room.size, [(1, 2), (2, 3), (3, 0)], [(1, 0), (2, 3), (3, 4)], [(1, 0), (2, 1), (3, 7)]), rng),
            1 => one(&by(room.size, [(1, 4), (2, 2), (3, 0)], [(1, 1), (2, 3), (3, 4)], [(1, 0), (2, 2), (3, 6)]), rng),
            _ => one(&by(room.size, [(1, 5), (2, 1), (3, 0)], [(1, 2), (2, 3), (3, 2)], [(1, 0), (2, 3), (3, 5)]), rng),
        };
        let shape = match (width, most) {
            (0, _) => one(&[(Shape::Gable, 3), (Shape::Side, 1)], rng),
            (_, 3) => one(&[(Shape::Side, 1), (Shape::Gable, 1)], rng),
            (1, _) => one(&[(Shape::Side, 3), (Shape::Gable, 3), (Shape::Hip, 1)], rng),
            _ => one(&[(Shape::Side, 4), (Shape::Gable, 1), (Shape::Hip, 2)], rng),
        };
        // Straw is for low houses, and this is of what it is to be.
        let straw = u32::from(most < 3) * by(room.size, 3, 2, 0);
        let cover = one(
            &[
                (Cover::Tile, by(room.size, 2, 3, 4)),
                (Cover::Brown, by(room.size, 1, 3, 3)),
                (Cover::Slate, by(room.size, 0, 2, 4)),
                (Cover::Thatch, straw),
                (Cover::Grey, straw),
            ],
            rng,
        );
        let gable = shape == Shape::Gable;
        let ground = one(
            &[
                (0, 3),
                (1, 2),
                (2, by(room.size, 0, 2, 5) * u32::from(most > 1)),
                (3, by(room.size, 1, 2, 1)),
                // An eave would hide the hood over its door.
                (4, 2 * u32::from(most > 1 || gable)),
                (5, by(room.size, 0, 2, 3)),
            ],
            rng,
        );
        let mut upper = |last: u8, top: bool| {
            let share = |upper: u8, share: u32| (upper, if upper == last { 0 } else { share });
            // And the windows of the lozenges.
            let lozenges = if top && !gable { 0 } else { 2 };
            let of = [share(0, 3), share(1, 3), share(2, 3), share(3, lozenges), share(4, 2), share(5, 3)];
            one(&of, rng)
        };
        // It is the top one until the house is raised.
        let first = upper(9, true);
        let uppers = [first, upper(first, true)];
        let side = if rng.chance(0.5) { Side::Left } else { Side::Right };
        // It begins low: a street's with two floors, and so one with a shop, or whose
        // hood over its door an eave would hide.
        let tall = room.size == RoadSize::Street || ground == 2 || ground == 4 && !gable;
        Home {
            width: width as u8,
            floors: most.min(if tall { 2 } else { 1 }),
            most,
            shape,
            cover,
            ground,
            uppers,
            // The door at the back of a narrow one of timber is where a wing would be.
            wing: room.deep >= DEEP_WING && (width, ground) != (0, 4) && rng.chance(0.55),
            // Away from the other road, where the corner is seen.
            lean_to: leans.then_some(match room.corner {
                Some(Side::Left) => Side::Right,
                Some(Side::Right) => Side::Left,
                None => side,
            }),
            corner: room.corner,
        }
    }

    /// How much the two look alike, from a little way off and from near.
    fn like(&self, other: &Home) -> u32 {
        let floors = |home: &Home| home.uppers[..usize::from(home.floors) - 1].last().copied();
        let same = [
            self.cover == other.cover,
            self.shape == other.shape,
            self.floors == other.floors,
            self.ground == other.ground,
            floors(self).is_some() && floors(self) == floors(other),
        ];
        same.into_iter().map(u32::from).sum()
    }

    fn half(&self) -> Vec2 {
        let more = if self.lean_to.is_some() { LEAN_TO } else { 0.0 };
        let deep = if self.wing { DEEP_WING } else { DEEP };
        vec2(FRONTS[usize::from(self.width)] + more, deep) * 0.5
    }

    /// Where the middle of its own body is from the middle of what it covers.
    pub fn body(&self) -> Vec2 {
        let aside = self.lean_to.map_or(0.0, |side| -side.sign() * LEAN_TO / 2.0);
        vec2(aside, self.half().y - DEEP / 2.0)
    }

    /// How high its roof begins.
    pub fn eave(&self) -> f32 {
        100.0 + 84.0 * f32::from(self.floors - 1)
    }
}

impl Kind {
    /// Half of what it covers at a scale of 1, along its road and away from it.
    pub fn half(self) -> Vec2 {
        match self {
            Kind::Home(home) => home.half(),
            Kind::Tiled => vec2(121.0, 112.0),
            Kind::Slated => vec2(110.0, 121.0),
            Kind::Townhouse => vec2(88.5, 120.5),
            Kind::Windmill => vec2(200.0, 271.0),
            Kind::Well | Kind::Cross => vec2(56.0, 56.0),
            Kind::Watermill => vec2(130.0, 120.0),
            Kind::Fishery => vec2(100.0, 90.0),
            Kind::Square | Kind::Orchard => vec2(145.0, 145.0),
            Kind::Garden => vec2(120.0, 120.0),
            Kind::Quarry => vec2(145.0, 120.0),
            Kind::Market => vec2(145.0, 125.0),
            _ => vec2(129.0, 121.0),
        }
    }

    /// Whether it feeds its families itself.
    pub fn has_garden(self) -> bool {
        self == Kind::Cottage
    }

    /// The most families that live in it.
    pub fn room(self) -> u32 {
        match self {
            Kind::Home(home) => 1 + u32::from(home.floors) + u32::from(home.width == 2 && home.floors > 1),
            Kind::Cottage => 2,
            Kind::Tiled | Kind::Slated | Kind::Thatched | Kind::Shop => 3,
            Kind::Townhouse => 4,
            _ => 0,
        }
    }

    /// How high it is, for the glass that marks it.
    pub fn high(self) -> f32 {
        match self {
            Kind::Home(home) => home.eave() + 190.0,
            Kind::Cottage => 180.0,
            Kind::Barn => 265.0,
            Kind::Windmill => 370.0,
            Kind::Townhouse => 410.0,
            Kind::Chapel => 470.0,
            Kind::Guildhall => 490.0,
            Kind::Well | Kind::Cross => 160.0,
            Kind::Watermill => 330.0,
            Kind::Fishery => 190.0,
            Kind::Smithy => 290.0,
            Kind::Quarry => 200.0,
            Kind::Inn => 390.0,
            Kind::Square => 160.0,
            Kind::Garden => 90.0,
            Kind::Orchard => 130.0,
            Kind::Market => 310.0,
            Kind::Tiled | Kind::Slated | Kind::Thatched | Kind::Shop => 360.0,
        }
    }

    /// Boxes about what is seen of it, for the pointer: the middle and half of each on
    /// the ground, and its top. The roof's is narrower.
    pub fn bulk(self) -> [(Vec2, Vec2, f32); 2] {
        let (half, high) = (self.half(), self.high());
        match self {
            Kind::Windmill => {
                let mill = vec2(0.0, 150.0);
                [(Vec2::ZERO, half, 30.0), (mill, vec2(85.0, 85.0), 330.0)]
            }
            Kind::Home(home) => [
                (Vec2::ZERO, half, home.eave()),
                (home.body(), vec2(half.x.min(FRONTS[usize::from(home.width)] / 2.0) * 0.7, DEEP * 0.35), high * 0.92),
            ],
            _ => [(Vec2::ZERO, half * 0.95, high * 0.6), (Vec2::ZERO, half * 0.6, high * 0.92)],
        }
    }

    /// How much two houses look alike, 0 to 5.
    pub fn like(self, other: Kind) -> u32 {
        match (self, other) {
            (Kind::Home(home), Kind::Home(other)) => home.like(&other),
            _ => 5 * u32::from(self == other),
        }
    }

    /// One for the room there is, in a town of `houses` houses that has `count` of a
    /// kind.
    pub fn choose(room: &Room, houses: usize, count: impl Fn(Kind) -> usize, rng: &mut Rng) -> Kind {
        let any = room.wide > FRONTS[2] - 0.5;
        let due = |kind: Kind, first: usize, every: usize| {
            houses >= first && count(kind) <= (houses - first) / every
        };
        let of = |kind: Kind, [path, lane, street]: [u32; 3]| (kind, by(room.size, path, lane, street));
        let now_and_then = |kind: Kind, first: usize, every: usize, share: u32| {
            of(kind, [if due(kind, first, every) { share } else { 0 }, 0, 0])
        };
        let home = Kind::Home(Home::new(room, rng));
        if !any {
            // Its stepped gable is known again at once, so there are not many.
            let few = u32::from(count(Kind::Townhouse) * 18 < houses);
            return one(&[(home, 6), of(Kind::Townhouse, [0, few, 2 * few])], rng);
        }
        one(
            &[
                (home, 12),
                of(Kind::Tiled, [0, 2, 1]),
                of(Kind::Slated, [0, 2, 1]),
                of(Kind::Thatched, [2, 1, 0]),
                of(Kind::Shop, [0, 2, 4]),
                of(Kind::Cottage, [5, 1, 0]),
                now_and_then(Kind::Barn, 3, 9, 4),
            ],
            rng,
        )
    }
}
