//! The shop: a low house with its counter to the street under a striped awning, and
//! a narrow tall one across its end, gable to the street, with the door and the sign.

use crate::houses::*;
use crate::kit::*;
use crate::parts::*;

pub const NAME: &str = "shop";

const STONE: Paint = Paint('s', 0, 2);
const LIME: Paint = Paint('4', 28, -4);
const SHADE: Paint = Paint('s', 28, 0);
const ROOF: Paint = Paint('w', -14, 1);
const RED: Paint = Paint('r', -8, 3);
const APPLE: Paint = Paint('t', -14, -5);
/// Where the upper walls begin, and the way the house leans.
const FLOOR: f64 = 96.0;
const LEAN: P = [0.022, 0.012];

/// A roof of two slopes with its ridge along x, or along y when `turned`.
struct Gabled {
    ends: P2,
    mid: f64,
    /// Half the walls under it, and how far its eaves go past them.
    half: f64,
    eave: f64,
    /// How high the walls are.
    walls: f64,
    pitch: f64,
    turned: bool,
}

const THICK: f64 = 6.0;

impl Gabled {
    fn at(&self, a: f64, b: f64, z: f64) -> V {
        if self.turned { [b, a, z] } else { [a, b, z] }
    }
    fn reach(&self) -> f64 {
        self.half + self.eave
    }
    fn ridge(&self) -> f64 {
        self.walls + THICK * 1.6 + self.half * self.pitch
    }
    /// A place on the slope `s`: how far along the ridge, how far up from the
    /// eave, from 0 to 1, and how far over the tiles.
    fn slope(&self, s: f64, a: f64, t: f64, h: f64) -> V {
        let (a0, a1) = self.ends;
        let k = ((a - a0) / (a1 - a0)).clamp(0.0, 1.0) * STRIPS as f64;
        let low = k.floor().min(STRIPS as f64 - 1.0);
        let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
        // On the two triangles of its strip, as the plain houses have it.
        let u = k - low;
        let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
        let b = self.reach() * (1.0 - t);
        let z = self.ridge() - b * self.pitch - sag;
        let out = unit([0.0, self.pitch, 1.0]);
        if h < 0.0 && t == 1.0 {
            return self.at(a, self.mid, z + h / out[2]);
        }
        self.at(a, self.mid + s * (b + out[1] * h), z + out[2] * h)
    }
    fn solid(&self) -> Piece {
        let mut piece = Piece {
            ink: Some(("edges", BOLD)),
            ..Piece::default()
        };
        let (a0, a1) = self.ends;
        let step = |k: usize| a0 + (a1 - a0) * k as f64 / STRIPS as f64;
        for s in [-1.0, 1.0] {
            for k in 0..STRIPS {
                let (p, q) = (step(k), step(k + 1));
                let strip = |t: f64, u: f64, h: f64, i: f64| {
                    [(p, t, h), (q, t, h), (q, u, i), (p, u, i)]
                        .map(|(a, t, h)| self.slope(s, a, t, h))
                };
                piece.quad(strip(0.0, 1.0, 0.0, 0.0), ROOF);
                piece.quad(strip(0.0, 0.0, 0.0, -THICK), Paint('v', -14, -6));
                piece.quad(strip(0.0, 1.0, -THICK, -THICK), Paint('u', 0, 0));
            }
            for a in [a0, a1] {
                let end = [(0.0, 0.0), (1.0, 0.0), (1.0, -THICK), (0.0, -THICK)];
                piece.quad(end.map(|(t, h)| self.slope(s, a, t, h)), Paint('w', 0, 5));
            }
        }
        piece
    }
    /// The tiles of both slopes, along the ridge between `ends`.
    fn tiled(&self, out: &mut Sheet, rng: &mut Rng, ends: P2) {
        let length = self.reach() * self.pitch.hypot(1.0);
        for s in [-1.0, 1.0] {
            let mut slope = Sheet::default();
            tiles(
                &mut slope,
                rng,
                &|_, a, t, h| self.slope(s, a, t, h),
                ends,
                length,
            );
            // Other washes than the plain house has, on a darker roof, and darker lines.
            for piece in &mut slope.0 {
                for (_, paint) in &mut piece.faces {
                    *paint = if paint.0 == 'r' {
                        Paint('w', -14, -4)
                    } else {
                        Paint('w', -12, 6)
                    };
                }
                for (_, _, nib) in piece.lines.iter_mut().filter(|l| l.2 != "I 1 fine") {
                    *nib = "u 1.1 fine";
                }
            }
            out.0.append(&mut slope.0);
        }
    }
}

/// The timbers of an upper wall `half` to each side and `high`, and its painted
/// shade; with a `rise` it is a gable.
fn frame(out: &mut Sheet, hand: &mut Hand, on: &Wall, half: f64, high: f64, rise: Option<f64>) {
    let (b, sole, plate) = (9.0, 5.0, high - 4.0);
    if let Some(rise) = rise {
        for s in [-1.0, 1.0] {
            let r = high + rise * 0.985;
            let band = [
                [s * half, high - 12.0],
                [s * half, high],
                [0.0, r],
                [0.0, r - 24.0],
            ];
            out.plain(|piece| piece.fan(&on.all(&band, 0.7), SHADE));
        }
        let tie = high + rise * 0.36;
        hand.beam(out, on, [0.0, tie], [0.0, high + rise * 0.82], b * 0.9, 0.9);
        hand.beam(
            out,
            on,
            [-half * 0.58, tie],
            [half * 0.58, tie],
            b * 0.9,
            1.8,
        );
    } else {
        let band = rect(-half, high - 22.0, half, high + 2.0);
        out.plain(|piece| piece.fan(&on.all(&band, 0.7), SHADE));
    }
    if high > 60.0 {
        for s in [-1.0, 1.0] {
            let brace = [[s * half * 0.92, high * 0.9], [s * half * 0.55, sole]];
            hand.beam(out, on, brace[0], brace[1], b * 0.8, 0.9);
            let post = s * (half - 3.0);
            hand.beam(out, on, [post, sole], [post, plate], b, 1.8);
        }
    }
    // The rails lie out from the walls, and go on past them to meet at the corners.
    let end = half + LIFT * 2.7;
    hand.beam(out, on, [-end, sole], [end, sole], b * 1.1, 2.7);
    hand.beam(out, on, [-end, plate], [end, plate], b, 2.7);
}

/// The striped cloth over the counter, from the wall out to its two poles.
fn awning(out: &mut Sheet) {
    const STRIPES: usize = 9;
    let (x0, x1) = (-114.0, -5.0);
    let (back, front) = ([44.5, 95.0], [90.0, 75.0]);
    let at = |k: f64, u: f64, drop: f64| {
        let sag = 3.0 * (1.0 - (u * 2.0 - 1.0).powi(2));
        let [y, z] = [0, 1].map(|i| back[i] + (front[i] - back[i]) * u);
        [x0 + (x1 - x0) * k / STRIPES as f64, y, z - sag - drop]
    };
    for x in [x0 + 5.0, x1 - 4.0] {
        out.edged(EDGE, |piece| {
            bar(
                piece,
                [x, 83.0, 0.0],
                [x, 83.0, 73.0],
                5.0,
                Paint('w', 0, 0),
            );
        });
    }
    out.edged(JOINT, |piece| {
        for k in 0..STRIPES {
            let paint = if k % 2 == 0 { RED } else { Paint('P', 0, 0) };
            let (p, q) = (k as f64, k as f64 + 1.0);
            for (u, v) in [(0.0, 0.5), (0.5, 1.0)] {
                piece.quad(
                    [at(p, u, 0.0), at(q, u, 0.0), at(q, v, 0.0), at(p, v, 0.0)],
                    paint,
                );
            }
            let hem = [(p, 0.0), (q, 0.0), (q, 8.0), (p + 0.5, 13.0), (p, 8.0)];
            piece.fan(&hem.map(|(k, drop)| at(k, 1.0, drop)), paint);
        }
    });
}

/// An apple or the like.
fn round(out: &mut Sheet, at: V, paint: Paint) {
    let rings = [[1.0, 0.0], [0.8, 5.5], [0.0, 8.0]];
    out.piece(Some(("outline", EDGE)), |piece| {
        mound(piece, at, [5.4, 5.4], &rings, 6, paint);
    });
}

/// A barrel of apples and a sack of flour by the door, under the sign.
fn stores(out: &mut Sheet) {
    let at = [80.0, 74.0, 0.0];
    let staves = [[0.84, 0.0], [1.0, 11.0], [1.0, 20.0], [0.86, 30.0]];
    out.piece(Some(("outline", JOINT)), |piece| {
        mound(piece, at, [13.5, 13.5], &staves, 10, Paint('w', 0, 2));
    });
    // The hoops, just over the staves.
    let mut hoops = Piece::default();
    mound(&mut hoops, at, [13.8, 13.8], &staves[1..3], 10, STONE);
    for ([a, b, _], _) in hoops.faces.iter().step_by(2) {
        for z in [0.0, staves[2][1] - staves[1][1]] {
            out.line(&[*a, *b].map(|p| add(p, [0.0, 0.0, z])), EDGE);
        }
    }
    out.edged(EDGE, |piece| {
        let lid = [[0.86, 30.0], [0.0, 30.0]];
        mound(piece, at, [13.5, 13.5], &lid, 10, Paint('u', 0, 0));
    });
    for [x, y] in [[-5.0, -4.0], [5.5, -3.0], [0.0, 5.0]] {
        round(out, add(at, [x, y, 29.0]), APPLE);
    }
    out.piece(Some(("outline", JOINT)), |piece| {
        let rings = [
            [0.9, 0.0],
            [1.0, 8.0],
            [0.78, 20.0],
            [0.3, 26.0],
            [0.5, 31.0],
            [0.0, 29.0],
        ];
        mound(
            piece,
            [104.0, 66.0, 0.0],
            [12.0, 10.5],
            &rings,
            8,
            Paint('o', 0, 4),
        );
    });
}

/// The board let down to the street, and what is for sale on it.
fn counter(out: &mut Sheet, rng: &mut Rng) {
    let (x0, x1, y0, y1, top) = (-103.0, -14.0, 42.0, 103.0, 41.0);
    for x in [x0 + 8.0, x1 - 8.0] {
        out.edged(EDGE, |piece| {
            bar(
                piece,
                [x, y1 - 7.0, 0.0],
                [x, y1 - 7.0, top - 3.0],
                6.0,
                Paint('v', 0, 0),
            );
        });
    }
    out.edged(JOINT, |piece| {
        piece.cuboid([x0, y0, top - 5.0], [x1, y1, top], Paint('w', 0, 4));
    });

    // Two boxes of fruit, loaves between them, and pots at the end.
    for (x, fruit) in [(-88.0, APPLE), (-62.0, Paint('g', 0, 0))] {
        out.edged(EDGE, |piece| {
            piece.cuboid(
                [x - 11.0, 66.0, top],
                [x + 11.0, 99.0, top + 6.0],
                Paint('v', 0, 6),
            );
        });
        for k in 0..6 {
            let (column, row) = (f64::from(k % 2), f64::from(k / 2));
            let at = [
                x - 5.0 + column * 10.0,
                72.5 + row * 10.0 + rng.range(-0.8, 0.8),
                top + 4.0,
            ];
            round(out, at, fruit);
        }
    }
    for (x, y) in [(-39.0, 95.0), (-39.0, 82.0), (-39.0, 69.0)] {
        out.piece(Some(("outline", EDGE)), |piece| {
            let rings = [[1.0, 0.0], [0.95, 5.0], [0.6, 9.0], [0.0, 10.0]];
            mound(
                piece,
                [x, y, top],
                [10.5, 5.6],
                &rings,
                8,
                Paint('j', -6, 4),
            );
        });
    }
    for (y, paint) in [(92.0, Paint('b', 0, 0)), (74.0, Paint('T', 0, 0))] {
        out.piece(Some(("outline", EDGE)), |piece| {
            let rings = [
                [0.6, 0.0],
                [1.0, 6.0],
                [0.55, 13.0],
                [0.75, 16.0],
                [0.0, 14.0],
            ];
            mound(piece, [-21.5, y, top], [6.5, 6.5], &rings, 7, paint);
        });
    }
}

/// A round board on an iron arm from the tall house's corner: a loaf on green.
fn sign(out: &mut Sheet) {
    let (x, y, z, r) = (108.0, 64.0, 134.0, 17.0);
    out.edged(EDGE, |piece| {
        bar(
            piece,
            [86.0, y, z + 28.0],
            [x + 14.0, y, z + 28.0],
            4.5,
            Paint('u', 0, 0),
        );
        bar(
            piece,
            [86.0, y, z + 6.0],
            [x - 7.0, y, z + 27.0],
            3.5,
            Paint('u', 0, 0),
        );
    });
    for s in [-8.0, 8.0] {
        out.line(&[[x + s, y, z + 12.0], [x + s, y, z + 26.0]], "I 1.6");
    }
    let round = |r: f64, y: f64| -> Vec<V> {
        (0..12)
            .map(|k| {
                let (sin, cos) = (f64::from(k) / 12.0 * std::f64::consts::TAU).sin_cos();
                [x + cos * r, y, z + sin * r]
            })
            .collect()
    };
    out.edged(JOINT, |piece| {
        let (near, far) = (round(r, y + 2.0), round(r, y - 2.0));
        for k in 0..12 {
            let n = (k + 1) % 12;
            piece.quad([far[k], far[n], near[n], near[k]], Paint('v', 0, 0));
        }
        piece.fan(&near, Paint('f', 0, 0));
        piece.fan(&far, Paint('f', 0, 0));
    });
    for s in [-1.0, 1.0] {
        let on = Wall([x, y + s * 2.0, z], [1.0, 0.0, 0.0], [0.0, s, 0.0]);
        let loaf = [
            [-11.0, -5.0],
            [11.0, -5.0],
            [12.5, 0.0],
            [8.0, 6.0],
            [0.0, 8.0],
            [-8.0, 6.0],
            [-12.5, 0.0],
        ];
        out.card(&on, &loaf, 0.8, Paint('k', 0, 0), EDGE);
        for x in [-5.0, 0.0, 5.0] {
            out.line(&on.all(&[[x - 1.5, -0.5], [x + 1.5, 4.0]], 0.8), MARK);
        }
    }
}

/// A window with a roof of its own in the front slope of the low house.
fn dormer(out: &mut Sheet, hand: &mut Hand, roof: &Piece) {
    let (x, half, y, eave, ridge) = (-62.0, 21.0, 36.0, 161.0, 183.0);
    let foot = |x: f64, y: f64| height(roof, [x, y]).expect("within the roof");
    // How far back a level line at this height goes before it is in the roof.
    let back = |x: f64, z: f64| {
        let mut at = y;
        while foot(x, at) < z {
            at -= 0.5;
        }
        at
    };
    let sill = foot(x, y) - 3.0;
    let mut walls = Piece {
        ink: Some(("edges", JOINT)),
        ..Piece::default()
    };
    let front = [
        [x - half, y, sill],
        [x + half, y, sill],
        [x + half, y, eave],
        [x, y, ridge],
        [x - half, y, eave],
    ];
    walls.fan(&front, LIME);
    for s in [-1.0, 1.0] {
        let x = x + s * half;
        let end = back(x, eave) - 4.0;
        walls.quad(
            [
                [x, y, sill],
                [x, y, eave],
                [x, end, eave - 2.5],
                [x, end, sill],
            ],
            LIME,
        );
    }
    let on = Wall([x, y, sill], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    hand.window(out, &on, [0.0, 22.0], [27.0, 24.0], None, false);
    // The roof goes on into the big one's.
    let (low, top, lip) = (eave - 3.0, ridge + 5.0, y + 8.0);
    let out_x = half + 6.0;
    let mut cover = Piece {
        ink: Some(("edges", JOINT)),
        ..Piece::default()
    };
    for s in [-1.0, 1.0] {
        let edge = x + s * out_x;
        let (b0, b1) = (back(edge, low), back(x, top));
        let slope = [
            [edge, lip, low],
            [x, lip, top],
            [x, b1 - 3.0, top],
            [edge, b0 - 3.0, low],
        ];
        cover.quad(slope, Paint('w', -14, 4));
        let down = |p: V| add(p, [0.0, 0.0, -4.0]);
        cover.quad(
            [slope[0], slope[1], down(slope[1]), down(slope[0])],
            Paint('w', 0, 5),
        );
        cover.quad(
            [slope[0], slope[3], down(slope[3]), down(slope[0])],
            Paint('v', -14, -6),
        );
        for t in [0.33, 0.66] {
            let along = |y: f64| [edge + (x - edge) * t, y, low + (top - low) * t + 0.8];
            cover.lines.push((
                along(lip - 1.0),
                along(b0 + (b1 - b0) * t + 2.0),
                "v 1.1 fine",
            ));
        }
    }
    for part in [walls, cover] {
        out.0.push(joints(roof, &part, 2.4));
        out.0.push(part);
    }
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(11 * 7919));
    let low = Gabled {
        // It ends within the tall house's wall.
        ends: (-121.0, -3.0),
        mid: -21.5,
        half: 67.5,
        eave: 16.0,
        walls: 114.0,
        pitch: 1.1,
        turned: false,
    };
    let tall = Gabled {
        ends: (-106.0, 82.0),
        mid: 42.0,
        half: 46.0,
        eave: 12.0,
        walls: 212.0,
        pitch: 1.45,
        turned: true,
    };

    for (a, b) in [
        ([-106.0, -86.0, 0.0], [3.0, 43.0, FLOOR + 4.0]),
        ([0.0, -91.0, 0.0], [84.0, 56.0, FLOOR + 4.0]),
    ] {
        it.base.edged(BOLD, |piece| {
            piece.walls(a, b, STONE);
            piece.level(a, b, 0.0, STONE);
        });
    }
    it.base
        .line(&[[-0.3, 43.3, 0.0], [-0.3, 43.3, FLOOR]], JOINT);
    it.base
        .line(&[[-0.3, -86.3, 0.0], [-0.3, -86.3, FLOOR]], JOINT);
    for (roof, a, b) in [
        (&low, [-109.0, -89.0], [-2.0, 46.0]),
        (&tall, [-4.0, -94.0], [88.0, 70.0]),
    ] {
        it.rest.edged(BOLD, |piece| {
            piece.walls([a[0], a[1], FLOOR], [b[0], b[1], roof.walls], LIME);
            piece.level(
                [a[0], a[1], 0.0],
                [b[0], b[1], 0.0],
                FLOOR,
                Paint('v', 0, 0),
            );
            let k = usize::from(roof.turned);
            for end in [a[k], b[k]] {
                let top = roof.ridge() - THICK;
                piece.tri(
                    [
                        roof.at(end, roof.mid - roof.half, roof.walls),
                        roof.at(end, roof.mid + roof.half, roof.walls),
                        roof.at(end, roof.mid, top),
                    ],
                    LIME,
                );
            }
        });
    }

    let x = [1.0, 0.0, 0.0];
    let y = [0.0, 1.0, 0.0];
    let (front, back) = ([0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
    let (left, right) = ([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let out = &mut it.rest;

    // The ground floor: the open shop, the door, and small windows round it.
    let street = Wall([-55.0, 43.0, 0.0], x, front);
    out.card(
        &street,
        &rect(-49.0, 36.0, 41.0, 93.0),
        LIFT,
        Paint('w', 0, -2),
        EDGE,
    );
    out.card(
        &street,
        &rect(-44.0, 38.0, 36.0, 88.0),
        LIFT * 1.8,
        Paint('u', 0, -4),
        EDGE,
    );
    out.card(
        &street,
        &rect(-44.0, 62.0, 36.0, 65.0),
        LIFT * 2.6,
        Paint('w', 0, 0),
        MARK,
    );
    let porch = Wall([42.0, 56.0, 0.0], x, front);
    let under = rect(-41.5, FLOOR - 15.0, 41.5, FLOOR);
    out.plain(|piece| piece.fan(&porch.all(&under, 0.7), Paint('3', 0, 0)));
    let door = Kind {
        door: Paint('f', 0, 0),
        ..KINDS[2]
    };
    hand.door(out, &porch, -6.0, [50.0, 80.0], &door);
    out.edged(EDGE, |piece| {
        piece.cuboid([6.0, 56.0, 0.0], [66.0, 70.0, 5.0], Paint('4', 0, 0));
    });
    for (place, along, way, at) in [
        ([-106.0, -21.0, 0.0], y, left, -18.0),
        ([84.0, -18.0, 0.0], y, right, 12.0),
        ([-52.0, -86.0, 0.0], x, back, 0.0),
        ([42.0, -91.0, 0.0], x, back, 0.0),
    ] {
        let on = Wall(place, along, way);
        hand.window(out, &on, [at, 52.0], [34.0, 32.0], None, false);
    }

    // The upper walls.
    let high = tall.walls - FLOOR;
    let rise = tall.half * tall.pitch;
    let gable = Wall([42.0, 70.0, FLOOR], x, front);
    frame(out, &mut hand, &gable, 46.0, high, Some(rise));
    hand.window(
        out,
        &gable,
        [0.0, 60.0],
        [46.0, 48.0],
        Some(Paint('f', 0, 0)),
        true,
    );
    let rear = Wall([42.0, -94.0, FLOOR], x, back);
    frame(out, &mut hand, &rear, 46.0, high, Some(rise));
    hand.window(out, &rear, [0.0, 58.0], [34.0, 36.0], None, false);
    for (at, way) in [(88.0, right), (-4.0, left)] {
        let on = Wall([at, -12.0, FLOOR], y, way);
        frame(out, &mut hand, &on, 82.0, high, None);
        if at > 0.0 {
            hand.beam(out, &on, [0.0, 5.0], [0.0, high - 4.0], 9.0, 1.8);
            hand.window(out, &on, [-28.0, 58.0], [30.0, 32.0], None, false);
        }
    }
    let loft = low.walls - FLOOR;
    let end = Wall([-109.0, low.mid, FLOOR], y, left);
    frame(
        out,
        &mut hand,
        &end,
        low.half,
        loft,
        Some(low.half * low.pitch),
    );
    for s in [-1.0, 1.0] {
        hand.beam(
            out,
            &end,
            [s * 38.0, loft],
            [s * 22.0, loft + 26.0],
            7.0,
            0.9,
        );
    }
    for (at, way) in [(46.0, front), (-89.0, back)] {
        let on = Wall([-55.5, at, FLOOR], x, way);
        frame(out, &mut hand, &on, 53.5, loft, None);
    }

    awning(out);
    counter(out, &mut hand.0);
    sign(out);
    stores(out);

    // The roofs, and the lines where the low one runs into the tall wall.
    let slopes = low.solid();
    dormer(out, &mut hand, &slopes);
    for s in [-1.0, 1.0] {
        let wall = [0.0, 1.0].map(|t| low.slope(s, -5.0, t, 1.0));
        out.line(&wall, JOINT);
    }
    low.tiled(out, &mut hand.0, (low.ends.0, -4.0));
    tall.tiled(out, &mut hand.0, tall.ends);

    // The chimney, in the back slope, its sides clear of the seams of the roof's strips.
    let (a, b, top) = ([-90.0, -66.0], [-64.0, -44.0], low.ridge() + 34.0);
    let brick = Paint('s', -10, -4);
    let mut stack = Piece {
        ink: Some(("edges", BOLD)),
        ..Piece::default()
    };
    stack.walls([a[0], a[1], 130.0], [b[0], b[1], top - 4.0], brick);
    it.base.0.extend([joints(&slopes, &stack, 1.8), stack]);
    let rim = |more: f64, z: f64| ([a[0] - more, a[1] - more, z], [b[0] + more, b[1] + more, z]);
    it.rest.edged(EDGE, |piece| {
        piece.cuboid(rim(3.5, top - 8.0).0, rim(3.5, top).1, Paint('4', 0, 0));
    });
    let (a, b) = rim(-3.0, top);
    it.rest
        .edged(EDGE, |piece| piece.level(a, b, top + 0.5, Paint('I', 0, 0)));
    it.rest.0.push(slopes);
    it.rest.0.push(tall.solid());

    // It leans as one, and stands with its ground's middle at the origin.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| {
            let floor = (x * 0.02).sin() * 2.0 * (z / FLOOR).min(1.0);
            [
                x + z * LEAN[0] + y * 0.012 - 3.5,
                y + z * LEAN[1],
                z + floor,
            ]
        });
    }
    it
}
