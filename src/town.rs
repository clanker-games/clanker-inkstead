//! What stands: the houses and the trees, as plain data in the state. How each is
//! drawn is `view.rs`. So far it is a hamlet that is there from the start, and
//! nothing can be built.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How far a house's middle is from the lane's, which runs along x at y 0, and how
/// far one house of a row is from the next.
pub const ROW: f32 = 190.0;
pub const COLUMN: f32 = 262.0;

/// What a house is roofed with, which its walls go by too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Tiled,
    Slated,
    Thatched,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Tiled, Kind::Slated, Kind::Thatched];
}

/// A house: its foot, and the way its front faces, in radians from +y.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub id: u32,
    pub kind: Kind,
    pub at: Vec2,
    pub facing: f32,
    /// How large it is, near 1.
    pub scale: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub id: u32,
    pub at: Vec2,
    pub turn: f32,
    pub scale: f32,
    /// How light its leaves are: 0, 1 or 2.
    pub tone: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub houses: Vec<House>,
    pub trees: Vec<Tree>,
}

impl Town {
    /// The hamlet a game begins with: a row of houses on each side of a lane, no two
    /// of a kind side by side, one plot left empty, and trees behind them.
    pub fn hamlet(rng: &mut Rng) -> Town {
        let mut town = Town {
            houses: Vec::new(),
            trees: Vec::new(),
        };
        let empty = 1 + rng.index(3);
        let mut last = 0;
        for (row, side) in [(0, -1.0), (1, 1.0)] {
            for column in 0..4 {
                let x = (column as f32 - 1.5) * COLUMN;
                let id = row * 4 + column as u32;
                last = (last + 1 + rng.index(2)) % 3;
                if !(row == 1 && column == empty) {
                    let face = if row == 1 {
                        std::f32::consts::PI
                    } else {
                        0.0
                    };
                    town.houses.push(House {
                        id,
                        kind: Kind::ALL[last],
                        at: vec2(x + rng.range_f32(-9.0, 9.0), side * ROW + rng.range_f32(-9.0, 9.0)),
                        facing: face + rng.range_f32(-0.06, 0.06),
                        scale: rng.range_f32(0.94, 1.07),
                    });
                }
                town.trees.push(Tree {
                    id,
                    at: vec2(
                        x + 0.34 * COLUMN + rng.range_f32(-40.0, 40.0),
                        side * (ROW + 178.0 + rng.range_f32(-22.0, 22.0)),
                    ),
                    turn: rng.range_f32(0.0, std::f32::consts::TAU),
                    scale: rng.range_f32(0.85, 1.15),
                    tone: rng.index(3) as u32,
                });
            }
        }
        town
    }
}
