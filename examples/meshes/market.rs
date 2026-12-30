//! The market: an open hall on oak posts, a bell turret on its ridge and a gable to
//! the road, and round it stalls under striped cloths, with all that is for sale.

use crate::barn::{strut, turned};
use crate::houses::{Hand, OVER, tiles};
use crate::kit::*;
use crate::parts::{bar, joints, mound};
use crate::townhouse::Saddle;

pub use crate::houses::House;

pub const NAME: &str = "market";

/// The middle of the hall, behind that of its ground: the stalls are before it.
const MIDDLE: f64 = -44.0;
/// Half the way between its posts, along the road and away from it, and the top of
/// the plate they carry.
const HALF: P = [88.0, 45.0];
const PLATE: f64 = 106.0;
/// The step it stands on.
const STEP: f64 = 7.0;
/// Where its posts stand along the road: the way in is the widest.
const POSTS: [f64; 4] = [-88.0, -33.0, 33.0, 88.0];

const ROOF: Saddle = Saddle {
    turned: false,
    z: PLATE,
    half: HALF[1],
    eave: 15.0,
    pitch: 1.5,
    thick: 6.0,
    long: 100.0,
};
/// The gable over the way in: half its width at its eaves, how high they and its
/// ridge are, and how far out it goes from the middle of the hall.
const GABLE: P = [39.0, 65.0];
const GABLE_Z: P = [112.0, 171.0];

/// The turret: half its width, the foot of its opening, its eave and its tip.
const SLIM: f64 = 13.0;
const BELL: f64 = 203.0;
const SPIRE: f64 = 229.0;
const TIP: f64 = 270.0;

const TILE: Paint = Paint('r', 0, 0);
const OAK: Paint = Paint('w', 0, -4);
const POLE: Paint = Paint('w', 0, 5);
const PLANK: Paint = Paint('w', 4, 10);
const DARK: Paint = Paint('u', 0, -4);
const PALE: Paint = Paint('P', 0, 0);
const RED: Paint = Paint('V', 0, 6);
const BLUE: Paint = Paint('A', 0, 10);
const GOLD: Paint = Paint('O', 0, 4);
const LEAF: Paint = Paint('f', 0, 4);
const APPLE: Paint = Paint('V', 0, 8);
const CABBAGE: Paint = Paint('g', 0, 4);
const PUMPKIN: Paint = Paint('O', -10, 0);
const LOAF: Paint = Paint('j', -6, 6);
const WICKER: Paint = Paint('h', -4, -6);
const SACK: Paint = Paint('o', 0, 4);

/// What is small is drawn with lines that pale far off, or it would be a black heap.
const SMALL: Nib = "I 1 fine";

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(4217));
    hall(&mut it, &mut hand);

    let out = &mut it.rest;
    for (stall, at, turn) in [
        (
            Stall {
                half: 43.0,
                high: 80.0,
                cloth: RED,
                goods: [APPLE, CABBAGE, PUMPKIN],
            },
            [-97.0, 38.0],
            0.05,
        ),
        (
            Stall {
                half: 41.0,
                high: 75.0,
                cloth: BLUE,
                goods: [LOAF, PUMPKIN, LOAF],
            },
            [97.0, 41.0],
            -0.07,
        ),
        (
            Stall {
                half: 20.0,
                high: 64.0,
                cloth: LEAF,
                goods: [CABBAGE, APPLE, CABBAGE],
            },
            [122.0, -64.0],
            0.02,
        ),
        (
            Stall {
                half: 19.0,
                high: 66.0,
                cloth: GOLD,
                goods: [LOAF, APPLE, LOAF],
            },
            [-123.0, -52.0],
            -0.03,
        ),
    ] {
        let mut sheet = stall.build(&mut hand);
        put(&mut sheet, at, turn);
        out.0.append(&mut sheet.0);
    }
    ground(out);
    it
}

/// Moves what was made about the origin to its place, turned.
fn put(sheet: &mut Sheet, [x, y]: P, turn: f64) {
    let (sin, cos) = turn.sin_cos();
    sheet.moved(|p| {
        [
            x + p[0] * cos - p[1] * sin,
            y + p[0] * sin + p[1] * cos,
            p[2],
        ]
    });
}

/// The hall about the origin, and then to its place.
fn hall(it: &mut House, hand: &mut Hand) {
    let mut base = Sheet::default();
    let mut out = Sheet::default();
    let [hx, hy] = HALF;
    base.edged(BOLD, |piece| {
        piece.cuboid(
            [-hx - 11.0, -hy - 10.0, 0.0],
            [hx + 11.0, hy + 12.0, STEP],
            Paint('4', 0, -2),
        );
    });

    // The posts on their stones, a brace each way from the head of each.
    for (k, x) in POSTS.into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            let y = s * hy;
            base.edged(JOINT, |piece| {
                piece.walls(
                    [x - 7.5, y - 7.5, STEP],
                    [x + 7.5, y + 7.5, STEP + 10.0],
                    Paint('3', 0, 0),
                );
                piece.level(
                    [x - 7.5, y - 7.5, 0.0],
                    [x + 7.5, y + 7.5, 0.0],
                    STEP + 10.0,
                    Paint('3', 0, 4),
                );
            });
            let lean = hand.0.range(-1.2, 1.2);
            out.edged(JOINT, |piece| {
                bar(
                    piece,
                    [x + lean, y, STEP + 10.0],
                    [x, y, PLATE - 12.0],
                    9.5,
                    OAK,
                );
            });
            for way in [-1.0, 1.0] {
                if (k == 0 && way < 0.0) || (k == 3 && way > 0.0) {
                    continue;
                }
                strut(
                    &mut out,
                    [x + way * 3.0, y, PLATE - 32.0],
                    [x + way * 19.0, y, PLATE - 9.0],
                    5.5,
                    OAK,
                );
            }
        }
    }
    // The plates, low enough to stay under the tiles where the roof sags, and the
    // beams across from post to post.
    for s in [-1.0, 1.0] {
        out.edged(JOINT, |piece| {
            bar(
                piece,
                [-hx - 8.0, s * hy, PLATE - 8.0],
                [hx + 8.0, s * hy, PLATE - 8.0],
                10.0,
                OAK,
            );
        });
    }
    for x in [-hx, hx] {
        strut(
            &mut out,
            [x, -hy, PLATE - 5.0],
            [x, hy, PLATE - 5.0],
            9.0,
            OAK,
        );
        // The end of the roof, of boards.
        let on = Wall(
            [x, 0.0, PLATE],
            [0.0, x.signum(), 0.0],
            [x.signum(), 0.0, 0.0],
        );
        let top = hy * ROOF.pitch - 3.0;
        out.edged(EDGE, |piece| {
            piece.fan(&on.all(&[[-hy, 0.0], [hy, 0.0], [0.0, top]], 0.0), PLANK);
        });
        for k in -4..=4 {
            let y = f64::from(k) * 9.0;
            let high = top * (1.0 - y.abs() / hy) - 5.0;
            out.line(&on.all(&[[y, 1.0], [y + 0.5, high]], 0.5), "v 1 fine");
        }
    }

    // The roof, the near half of its tiles and the far half, half round.
    let mut roof = Sheet::default();
    ROOF.boards(&mut roof, TILE.0, POLE);
    let slope = |s: f64, a: f64, t: f64, h: f64| ROOF.at(s, a, t, h);
    let mut cover = Sheet::default();
    for _ in 0..2 {
        cover.moved(|[x, y, z]| [-x, -y, z]);
        tiles(
            &mut cover,
            &mut hand.0,
            &slope,
            (-ROOF.long, ROOF.long),
            ROOF.length(),
        );
    }
    for piece in &mut cover.0 {
        // The odd tile is a shade of the others: of their own color it would show by
        // its shadow alone.
        for (_, paint) in &mut piece.faces {
            *paint = Paint(TILE.0, 0, if paint.0 == TILE.0 { -4 } else { 4 });
        }
        // No foot of a tile is drawn on that of the turret.
        let by = |p: V| p[0].abs() < SLIM + 2.0 && p[1].abs() < SLIM + 2.0;
        piece
            .lines
            .retain(|&(a, b, nib)| nib.starts_with('I') || !by(a) && !by(b));
    }
    let whole = std::mem::take(&mut roof.0[0]);
    let front = gable(&mut out, &whole);
    turret(&mut out, [&whole, &front]);
    roof.0[0] = whole;
    out.0.append(&mut roof.0);
    out.0.append(&mut cover.0);
    inside(&mut out);

    // It leans, and its ridge is out of level.
    for (sheet, to) in [(&mut base, &mut it.base), (&mut out, &mut it.rest)] {
        sheet.moved(|[x, y, z]| {
            let up = (z - STEP).max(0.0);
            [
                x + up * 0.022,
                MIDDLE + y + up * 0.006,
                z + x * up * 0.00016,
            ]
        });
        to.0.append(&mut sheet.0);
    }
}

/// The gable over the way in, with the scales of the market on it: gives back its roof,
/// which the turret comes out of too.
fn gable(out: &mut Sheet, roof: &Piece) -> Piece {
    let [half, far] = GABLE;
    let [low, high] = GABLE_Z;
    let thick = 5.0;
    let mut body = Piece {
        ink: Some(("edges", BOLD)),
        ..Piece::default()
    };
    for s in [-1.0, 1.0] {
        // Its ridge goes back into the roof, and its eave less far.
        let (a, b) = ([s * half, far, low], [0.0, far, high]);
        let (c, d) = ([0.0, 4.0, high], [s * half, 38.0, low]);
        body.quad([a, b, c, d], TILE);
        let down = |p: V| [p[0], p[1], p[2] - thick * 1.5];
        body.quad([a, b, down(b), down(a)], POLE);
        body.quad([a, d, down(d), down(a)], Paint('r', 0, -12));
        body.quad([down(a), down(b), down(c), down(d)], Paint('u', 0, 0));
    }
    // Rows of tiles down each side of it.
    let steep = high - low;
    for s in [-1.0, 1.0] {
        let n = mul(unit([s * steep, 0.0, half]), OVER);
        let at = |t: f64, y: f64| add([s * half * (1.0 - t), y, low + steep * t], n);
        for (row, t) in [0.24, 0.5, 0.76].into_iter().enumerate() {
            let back = 38.0 - 34.0 * t + 4.0;
            let many = ((far - 2.0 - back) / 13.0).round().max(1.0) as usize;
            let y = |k: f64| back + (far - 2.0 - back) * k / many as f64;
            for k in 0..many {
                let k = k as f64;
                let foot = [
                    at(t + 0.03, y(k)),
                    at(t - 0.03, y(k + 0.5)),
                    at(t + 0.03, y(k + 1.0)),
                ];
                out.line(&foot, "v 1.1 fine");
                if row < 2 {
                    out.line(&[at(t + 0.03, y(k)), at(t + 0.18, y(k))], "v 1.1 fine");
                }
            }
        }
    }
    let line = joints(roof, &body, OVER + 0.2);
    let whole = Piece {
        faces: body.faces.clone(),
        ..Piece::default()
    };
    out.0.push(body);
    out.0.push(line);

    let on = Wall([0.0, far - 8.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let wall = [
        [-half + 7.0, low - 4.0],
        [half - 7.0, low - 4.0],
        [0.0, high - 11.0],
    ];
    // Its foot has no ink: it is behind the beam, and would come through it.
    out.plain(|piece| piece.fan(&on.all(&wall, 0.0), Paint('p', 0, 3)));
    out.line(
        &on.all(
            &[[-half + 11.0, low + 3.0], wall[2], [half - 11.0, low + 3.0]],
            0.3,
        ),
        EDGE,
    );
    out.edged(EDGE, |piece| {
        bar(
            piece,
            [-half + 3.0, far - 4.2, low - 5.0],
            [half - 3.0, far - 4.2, low - 5.0],
            7.0,
            OAK,
        );
    });
    for s in [-1.0, 1.0] {
        out.edged(EDGE, |piece| {
            bar(
                piece,
                [s * 33.0, HALF[1], PLATE - 24.0],
                [s * 33.0, far - 7.0, low - 8.0],
                5.0,
                OAK,
            );
        });
    }
    // A pair of scales, gilded, on a blue round.
    let mid = low + 17.0;
    let disc: Vec<P> = (0..12)
        .map(|k| (f64::from(k) + 0.5) / 12.0 * std::f64::consts::TAU)
        .map(|a| [15.0 * a.cos(), mid + 15.0 * a.sin()])
        .collect();
    out.card(&on, &disc, 1.6, BLUE, EDGE);
    let gilt = "O 2 fine";
    let z = mid + 5.0;
    out.line(&on.all(&[[0.0, z + 5.0], [0.0, mid - 10.0]], 2.4), gilt);
    out.line(&on.all(&[[-9.0, z], [0.0, z + 1.5], [9.0, z]], 2.4), gilt);
    for x in [-8.5, 8.5] {
        out.plain(|piece| {
            piece.fan(
                &on.all(
                    &[[x - 4.5, z - 7.0], [x, z - 11.5], [x + 4.5, z - 7.0]],
                    2.4,
                ),
                GOLD,
            );
        });
        out.line(
            &on.all(&[[x - 4.0, z - 7.0], [x, z], [x + 4.0, z - 7.0]], 2.4),
            "O 1 fine",
        );
    }
    whole
}

/// The bell under its own small roof, and the vane.
fn turret(out: &mut Sheet, roofs: [&Piece; 2]) {
    let w = SLIM;
    let foot = PLATE + 48.0;
    let mut shaft = Piece {
        ink: Some(("edges", JOINT)),
        ..Piece::default()
    };
    shaft.walls([-w, -w, foot], [w, w, BELL], PLANK);
    shaft.level([-w, -w, 0.0], [w, w, 0.0], BELL, DARK);
    let lines = roofs.map(|roof| joints(roof, &shaft, OVER + 0.2));
    out.0.push(shaft);
    out.0.extend(lines);
    // Its boards, from over the roof up.
    for (way, low) in [([1.0, 0.0, 0.0], 176.0), ([0.0, 1.0, 0.0], 184.0)] {
        for s in [-1.0, 1.0] {
            let on = Wall(
                [way[1] * s * w, way[0] * s * w, 0.0],
                way,
                [way[1] * s, way[0] * s, 0.0],
            );
            for x in [-4.4, 4.0] {
                out.line(&on.all(&[[x, low], [x + 0.4, BELL - 4.0]], 0.5), "v 1 fine");
            }
        }
    }
    for x in [-w + 2.0, w - 2.0] {
        for y in [-w + 2.0, w - 2.0] {
            out.edged(EDGE, |piece| {
                bar(piece, [x, y, BELL], [x, y, SPIRE], 4.0, OAK)
            });
        }
    }
    out.piece(Some(("outline", SMALL)), |piece| {
        let bell = [[1.0, 0.0], [0.7, 4.0], [0.55, 11.0], [0.0, 14.0]];
        mound(piece, [0.0, 0.0, BELL + 6.0], [7.5, 7.5], &bell, 8, GOLD);
    });
    // Its roof goes out at its foot, as a bell does.
    let ring = |r: f64, z: f64| [[-r, -r, z], [r, -r, z], [r, r, z], [-r, r, z]];
    let (rim, waist, tip) = (
        ring(w + 9.0, SPIRE - 2.0),
        ring(w - 2.5, SPIRE + 14.0),
        [0.0, 0.0, TIP],
    );
    out.piece(Some(("outline", JOINT)), |piece| {
        piece.quad(rim, DARK);
        for k in 0..4 {
            let n = (k + 1) % 4;
            piece.quad([rim[k], rim[n], waist[n], waist[k]], BLUE);
            piece.tri([waist[k], waist[n], tip], BLUE);
        }
    });
    // Its ribs pale far off, so that it stays blue there.
    for (low, high) in rim.into_iter().zip(waist) {
        out.line(&[low, high, tip], "I 1.2 fine");
    }
    // The vane: a ball, a rod and a pennon that the wind has.
    out.piece(Some(("outline", SMALL)), |piece| {
        mound(
            piece,
            [0.0, 0.0, TIP - 4.0],
            [4.6, 4.6],
            &[[0.5, 0.0], [1.0, 4.0], [0.0, 9.0]],
            6,
            GOLD,
        );
    });
    out.line(
        &[[0.0, 0.0, TIP + 4.0], [0.0, 0.0, TIP + 26.0]],
        "I 1.8 fine",
    );
    out.edged("I 1.1 fine", |piece| {
        let z = TIP + 25.0;
        // From its notch, which sees all of it, or a line would go across.
        piece.fan(
            &[
                [15.0, 3.0, z - 7.5],
                [24.0, 4.8, z - 12.0],
                [0.0, 0.0, z - 14.0],
                [0.0, 0.0, z],
                [24.0, 4.8, z - 3.0],
            ],
            GOLD,
        );
    });
}

/// Two long tables under the hall, seen from the road between its posts.
fn inside(out: &mut Sheet) {
    for (x0, x1, y, cloth) in [
        (-72.0, -14.0, 10.0, Paint('p', 0, 2)),
        (20.0, 74.0, 14.0, Paint('L', 0, 4)),
    ] {
        out.edged(EDGE, |piece| {
            piece.walls([x0, y - 13.0, STEP], [x1, y + 13.0, STEP + 26.0], cloth);
            piece.level([x0, y - 13.0, 0.0], [x1, y + 13.0, 0.0], STEP + 26.0, cloth);
        });
    }
    let top = STEP + 26.0;
    // Cheeses on the one, and bolts of cloth on the other.
    for (x, y, r) in [
        (-62.0, 14.0, 8.5),
        (-43.0, 15.0, 8.5),
        (-24.0, 13.0, 7.5),
        (-52.0, 4.0, 7.0),
    ] {
        out.piece(Some(("edges", "I 1 fine crease 50")), |piece| {
            turned(piece, [x, y], &[[r, top], [r, top + 7.0]], 8, GOLD);
        });
    }
    for (k, paint) in [RED, BLUE, Paint('g', 0, 0), Paint('P', 0, 0), GOLD]
        .into_iter()
        .enumerate()
    {
        let x = 28.0 + 9.6 * k as f64;
        out.edged(SMALL, |piece| {
            piece.walls([x - 4.4, 3.0, top], [x + 4.4, 25.0, top + 7.0], paint);
            piece.level([x - 4.4, 3.0, 0.0], [x + 4.4, 25.0, 0.0], top + 7.0, paint);
        });
    }
}

/// A stall about the middle of the back of its cloth, open to +y.
struct Stall {
    half: f64,
    high: f64,
    cloth: Paint,
    goods: [Paint; 3],
}

/// How far out the cloth goes, and the board of a stall from its back to its front.
const REACH: f64 = 50.0;
const BOARD: P = [22.0, 73.0];
const TABLE: f64 = 30.0;
/// How far a cloth sags in its middle.
const SAGS: f64 = 3.5;

impl Stall {
    fn build(&self, hand: &mut Hand) -> Sheet {
        let mut out = Sheet::default();
        let half = self.half;
        // Its posts go up to the cloth, and their ink ends well under it, or from far
        // off it would come through as a speck.
        for x in [-half + 4.0, half - 4.0] {
            for y in [1.0, REACH - 4.0] {
                let (z, w) = (self.cloth_at(y + 2.2) - 1.0, 2.2);
                let rim = rect(x - w, y - w, x + w, y + w);
                out.plain(|piece| {
                    piece.walls([x - w, y - w, 0.0], [x + w, y + w, z], POLE);
                });
                for (k, [a, b]) in rim.into_iter().enumerate() {
                    let [c, d] = rim[(k + 1) % 4];
                    out.line(&[[a, b, z - 12.0], [a, b, 0.0], [c, d, 0.0]], EDGE);
                }
            }
        }
        self.awning(&mut out);

        // The table: boards before it, and boxes of what is for sale on it.
        let w = half - 7.5;
        out.edged(JOINT, |piece| {
            piece.walls([-w, BOARD[0], 0.0], [w, BOARD[1], TABLE], PLANK);
            piece.level([-w, BOARD[0], 0.0], [w, BOARD[1], 0.0], TABLE, PLANK);
        });
        let front = Wall([0.0, BOARD[1], 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        for z in [10.0, 20.0] {
            out.line(
                &front.all(&[[-w + 1.0, z], [w - 1.0, z + 0.6]], 0.4),
                "v 1 fine",
            );
        }
        let many = if half > 30.0 { 3 } else { 1 };
        let wide = (2.0 * w - 4.0) / many as f64;
        for (k, &paint) in self.goods.iter().take(many).enumerate() {
            let x = -w + 2.0 + wide * (k as f64 + 0.5);
            let (a, b) = (x - wide / 2.0 + 1.2, x + wide / 2.0 - 1.2);
            let (y0, y1) = (BOARD[0] + 15.0, BOARD[1] - 2.0);
            out.edged(EDGE, |piece| {
                piece.walls([a, y0, TABLE], [b, y1, TABLE + 6.0], POLE);
                piece.level([a, y0, 0.0], [b, y1, 0.0], TABLE + 5.0, DARK);
            });
            // Loaves lie across their box, and what is round is two to a row.
            let row = if paint.0 == LOAF.0 { 1 } else { 2 };
            for i in 0..3 * row {
                let place = (f64::from(i % row) + 0.5) / f64::from(row);
                let at = [
                    a + (b - a) * (0.04 + 0.92 * place),
                    y0 + 5.5 + f64::from(i / row) * 10.6 + hand.0.range(-0.7, 0.7),
                    TABLE + 4.0,
                ];
                let size = if row == 1 {
                    [(b - a) * 0.4, 4.4]
                } else {
                    [(b - a) * 0.235; 2]
                };
                heap(&mut out, at, size, paint);
            }
        }
        out
    }

    /// How high its cloth hangs, `y` from the middle of its back: it is of two flat rows.
    fn cloth_at(&self, y: f64) -> f64 {
        let u = (y + 3.0) / (REACH + 3.0);
        self.high - 17.0 * u - SAGS * (1.0 - (u * 2.0 - 1.0).abs())
    }

    fn awning(&self, out: &mut Sheet) {
        let half = self.half;
        let stripes = if half > 30.0 { 7 } else { 5 };
        let at = |k: f64, u: f64, drop: f64| {
            let x = -half + 2.0 * half * k / f64::from(stripes);
            let y = -3.0 + (REACH + 3.0) * u;
            [x, y, self.cloth_at(y) - drop]
        };
        let rows = [(0.0, 0.5), (0.5, 1.0)];
        out.plain(|piece| {
            for k in 0..stripes {
                let paint = if k % 2 == 0 { self.cloth } else { PALE };
                let (p, q) = (f64::from(k), f64::from(k) + 1.0);
                for (u, v) in rows {
                    piece.quad(
                        [at(p, u, 0.0), at(q, u, 0.0), at(q, v, 0.0), at(p, v, 0.0)],
                        paint,
                    );
                }
                let hem = [(p, 0.0), (q, 0.0), (q, 8.0), (p + 0.5, 13.0), (p, 8.0)];
                piece.fan(&hem.map(|(k, drop)| at(k, 1.0, drop)), paint);
            }
        });
        // Its rim is a line that holds, and its seams pale.
        let last = f64::from(stripes);
        out.line(&[at(0.0, 0.0, 0.0), at(last, 0.0, 0.0)], JOINT);
        for k in 0..=stripes {
            let k = f64::from(k);
            let nib = if k == 0.0 || k == last { JOINT } else { SMALL };
            out.line(
                &[
                    at(k, 0.0, 0.0),
                    at(k, 0.5, 0.0),
                    at(k, 1.0, 0.0),
                    at(k, 1.0, 8.0),
                ],
                nib,
            );
            if k < last {
                out.line(&[at(k, 1.0, 0.0), at(k + 1.0, 1.0, 0.0)], SMALL);
                out.line(
                    &[
                        at(k, 1.0, 8.0),
                        at(k + 0.5, 1.0, 13.0),
                        at(k + 1.0, 1.0, 8.0),
                    ],
                    EDGE,
                );
            }
        }
    }
}

/// An apple, a cabbage or a loaf: how far it goes each way.
fn heap(out: &mut Sheet, at: V, size: P, paint: Paint) {
    let high = size[0].min(5.6);
    out.piece(Some(("outline", SMALL)), |piece| {
        mound(
            piece,
            at,
            size,
            &[[1.0, 0.0], [0.8, high * 0.9], [0.0, high * 1.4]],
            5,
            paint,
        );
    });
}

fn round(out: &mut Sheet, at: V, r: f64, paint: Paint) {
    heap(out, at, [r, r], paint);
}

fn barrel(out: &mut Sheet, [x, y]: P, k: f64, full: Option<Paint>) {
    let staves =
        [[10.4, 0.0], [12.6, 9.0], [12.6, 21.0], [10.6, 31.0]].map(|[r, z]| [r * k, z * k]);
    let mut rings = Vec::new();
    out.piece(Some(("outline", JOINT)), |piece| {
        rings = turned(piece, [x, y], &staves, 8, Paint('w', 0, 4));
        piece.faces.truncate(48);
    });
    for ring in &rings[1..3] {
        let mut whole = ring.clone();
        whole.push(ring[0]);
        out.line(&whole, "I 1.6 fine");
    }
    out.edged(EDGE, |piece| {
        piece.fan(&rings[3], if full.is_some() { DARK } else { PLANK });
    });
    if let Some(paint) = full {
        for [a, b] in [[-4.0, -2.6], [4.0, -2.2], [0.0, 4.0]] {
            round(out, [x + a * k, y + b * k, 30.6 * k], 4.6 * k, paint);
        }
    }
}

fn sack(out: &mut Sheet, [x, y]: P, k: f64) {
    out.piece(Some(("outline", JOINT)), |piece| {
        let rings = [
            [0.85, 0.0],
            [1.0, 9.0],
            [0.78, 21.0],
            [0.28, 26.0],
            [0.5, 31.0],
            [0.0, 29.0],
        ];
        mound(
            piece,
            [x, y, 0.0],
            [11.5 * k, 10.5 * k],
            &rings.map(|[r, z]| [r, z * k]),
            7,
            SACK,
        );
    });
}

/// A basket heaped with something.
fn basket(out: &mut Sheet, [x, y]: P, r: f64, paint: Paint) {
    let high = r * 1.05;
    let mut rings = Vec::new();
    out.piece(Some(("outline", EDGE)), |piece| {
        rings = turned(piece, [x, y], &[[r * 0.74, 0.0], [r, high]], 8, WICKER);
    });
    let mut rim = rings[1].clone();
    rim.push(rings[1][0]);
    out.line(&rim, EDGE);
    for k in 0..5 {
        let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 4.0 + 0.5).sin_cos();
        let (off, z) = if k == 4 {
            (0.0, high + 3.0)
        } else {
            (r * 0.5, high - 1.0)
        };
        round(out, [x + off * cos, y + off * sin, z], r * 0.42, paint);
    }
}

/// A crate of slats, open with something in it, or shut.
fn slatted(out: &mut Sheet, [x, y, z]: V, [w, d, h]: V, full: Option<Paint>) {
    out.edged(EDGE, |piece| {
        piece.walls([x - w, y - d, z], [x + w, y + d, z + h], PLANK);
        let lid = if full.is_some() {
            DARK
        } else {
            Paint('w', 4, 13)
        };
        piece.level([x - w, y - d, 0.0], [x + w, y + d, 0.0], z + h, lid);
    });
    let t = z + h * 0.5;
    let around = [[-w, -d], [w, -d], [w, d], [-w, d], [-w, -d]].map(|[a, b]| [x + a, y + b, t]);
    out.line(&around, "u 1.2 fine");
    if let Some(paint) = full {
        for [a, b] in [[-0.42, -0.42], [0.42, -0.4], [-0.41, 0.42], [0.42, 0.41]] {
            round(out, [x + a * w, y + b * d, z + h - 0.4], w * 0.4, paint);
        }
    }
}

/// What stands about on the ground: before the hall, at its sides and behind it.
fn ground(out: &mut Sheet) {
    // Before it, on both sides of the way in.
    slatted(out, [-38.0, 62.0, 0.0], [12.5, 11.0, 17.0], None);
    slatted(out, [-39.0, 62.0, 17.0], [11.5, 10.0, 11.0], Some(CABBAGE));
    basket(out, [-37.0, 89.0], 12.0, APPLE);
    basket(out, [-15.0, 101.0], 10.5, PUMPKIN);
    barrel(out, [39.0, 57.0], 1.0, Some(APPLE));
    sack(out, [36.0, 84.0], 1.0);
    sack(out, [24.0, 97.0], 0.85);
    basket(out, [42.0, 108.0], 10.0, CABBAGE);
    // To its left, behind the stall there.
    barrel(out, [-124.0, -73.0], 1.08, None);
    barrel(out, [-121.0, -101.0], 0.98, None);
    // Behind it.
    sack(out, [-84.0, -112.0], 1.0);
    slatted(out, [-52.0, -112.0, 0.0], [14.0, 10.5, 18.0], None);
    slatted(out, [-23.0, -111.5, 0.0], [12.0, 10.0, 16.0], Some(PUMPKIN));
    barrel(out, [46.0, -111.0], 0.95, None);
    sack(out, [71.0, -112.0], 0.95);
    sack(out, [92.0, -110.0], 0.85);
}
