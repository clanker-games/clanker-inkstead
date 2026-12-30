//! The fishery: a low hut of weathered boards under a grey thatch, a rack of fish that
//! dry, nets hung over poles, barrels and baskets; and behind it, over the river, a
//! jetty on posts.

use std::f64::consts::TAU;

use crate::barn::strut;
use crate::houses::*;
use crate::kit::*;
use crate::parts::{height, mound};

pub const NAME: &str = "fishery";

/// The hut: its least and most x and y, and how high its walls are.
const WALLS: [f64; 4] = [-90.0, 20.0, -74.0, 14.0];
const PLATE: f64 = 60.0;
const MIDDLE: P = [-35.0, -30.0];

const BOARD: Paint = Paint('w', 11, 9);
const STRAW: Paint = Paint('2', 4, 6);
const CAP: Paint = Paint('2', 2, -4);
const OAK: Paint = Paint('w', 4, -3);
const PLANK: Paint = Paint('w', 8, 12);
const NET: Paint = Paint('M', -8, -10);
const FISH: Paint = Paint('L', 0, 4);

/// The boards of the jetty, half its width, and where its head begins and ends.
const DECK: f64 = 14.0;
const HALF: f64 = 17.0;
const PIER: f64 = 52.0;
const HEAD: f64 = -158.0;
const END: f64 = -190.0;
const SHORE: f64 = -82.0;

const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(3307));
    let out = &mut it.rest;
    hut(out, &mut hand);
    roof(out, &mut hand);
    rack(out, &mut hand);
    nets(out);
    goods(out, &mut hand);
    jetty(out, &mut hand);
    it
}

fn hut(out: &mut Sheet, hand: &mut Hand) {
    let [x0, x1, y0, y1] = WALLS;
    out.edged(BOLD, |piece| {
        piece.walls([x0, y0, 0.0], [x1, y1, PLATE + 8.0], BOARD);
        piece.level([x0, y0, 0.0], [x1, y1, 0.0], 0.0, BOARD);
    });
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hw, hd) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let front = Wall([cx, y1, 0.0], X, Y);
    let back = Wall([cx, y0, 0.0], X, [0.0, -1.0, 0.0]);
    let right = Wall([x1, cy, 0.0], Y, X);
    let left = Wall([x0, cy, 0.0], Y, [-1.0, 0.0, 0.0]);
    for (on, half) in [(&front, hw), (&back, hw), (&right, hd), (&left, hd)] {
        let many = (half / 5.5).round();
        for k in 1..many as usize {
            let x = -half + 2.0 * half * k as f64 / many + hand.0.range(-0.8, 0.8);
            out.line(&on.all(&[[x, 1.0], [x + hand.0.range(-0.8, 0.8), PLATE]], 0.5), "u 1 fine");
        }
        // The painted shade under the eave.
        out.plain(|piece| {
            piece.fan(&on.all(&rect(-half, PLATE - 14.0, half, PLATE + 6.0), 0.7), Paint('w', 6, -4))
        });
        for s in [-1.0, 1.0] {
            let x = s * (half - 3.5);
            hand.beam(out, on, [x, 0.0], [x, PLATE + 4.0], 8.0, 1.8);
        }
        hand.beam(out, on, [-half, 4.5], [half, 4.5], 8.0, 2.7);
    }
    let kind = Kind {
        door: Paint('b', -2, -8),
        ..KINDS[0]
    };
    hand.door(out, &front, 13.0, [34.0, 55.0], &kind);
    hand.window(out, &front, [-26.0, 32.0], [25.0, 20.0], Some(Paint('b', -2, -8)), false);
    hand.window(out, &back, [10.0, 34.0], [26.0, 20.0], None, false);
    hand.window(out, &left, [0.0, 34.0], [26.0, 20.0], None, false);
    // A line of floats by the corner, and the oars.
    for (x, lean) in [(-3.0, 5.0), (8.0, 9.0)] {
        let at = |t: f64| right.at([x + lean * t, 2.0 + 62.0 * t], 9.0 - 6.5 * t);
        strut(out, at(0.32), at(1.0), 2.6, PLANK);
        out.edged(EDGE, |piece| {
            let blade = [at(0.0), at(0.04), at(0.32), at(0.36)];
            let wide = [2.0, 4.4, 4.0, 1.4];
            for k in 0..3 {
                let side = |k: usize, s: f64| add(blade[k], [0.6, s * wide[k], 0.0]);
                piece.quad([side(k, -1.0), side(k, 1.0), side(k + 1, 1.0), side(k + 1, -1.0)], PLANK);
            }
        });
    }
}

/// The roof in rings from the inside of its eave up to its ridge: half its size, how
/// much of its corners is cut, its height, and what the band below is of.
const RINGS: [([f64; 4], Paint); 6] = [
    ([52.0, 40.0, 5.0, 60.0], STRAW),
    ([68.0, 57.0, 17.0, 49.0], Paint('u', 0, 0)),
    ([71.5, 60.5, 19.0, 58.0], Paint('2', 2, -10)),
    ([59.0, 41.0, 15.0, 86.0], STRAW),
    ([46.0, 20.0, 8.0, 113.0], STRAW),
    ([38.0, 0.0, 0.0, 125.0], STRAW),
];

fn roof(out: &mut Sheet, hand: &mut Hand) {
    let mut piece = Piece {
        ink: Some(("outline", BOLD)),
        ..Piece::default()
    };
    let off = [0; 10].map(|_| [0; 3].map(|_| hand.0.range(-1.8, 1.8)));
    let rings = RINGS.map(|([hx, hy, cut, z], _)| {
        let deep = hy / RINGS[2].0[1];
        let ring = [
            [-hx + cut, hy, z],
            [0.0, hy, z - 2.5],
            [hx - cut, hy, z],
            [hx, hy - cut, z],
            [hx, -hy + cut, z],
            [hx - cut, -hy, z],
            [0.0, -hy, z - 2.5],
            [-hx + cut, -hy, z],
            [-hx, -hy + cut, z],
            [-hx, hy - cut, z],
        ];
        let moved = ring.iter().zip(&off);
        moved.map(|(p, off)| add(add(*p, mul(*off, deep)), [MIDDLE[0], MIDDLE[1], 0.0])).collect::<Vec<V>>()
    });
    for (pair, (_, paint)) in rings.windows(2).zip(&RINGS[1..]) {
        for k in 0..pair[0].len() {
            let n = (k + 1) % pair[0].len();
            piece.quad([pair[0][k], pair[0][n], pair[1][n], pair[1][k]], *paint);
        }
    }
    let lip = &rings[2];
    let rim = |k: usize| add(lip[k % lip.len()], [0.0, 0.0, 0.3]);
    piece.lines = (0..lip.len()).map(|k| (rim(k), rim(k + 1), EDGE)).collect();

    let [cx, cy] = MIDDLE;
    let over = |x: f64, y: f64, h: f64| height(&piece, [x, y]).map(|z| [x, y, z + h]);
    for k in 0..110 {
        let (column, row) = (f64::from(k % 11), f64::from(k / 11));
        let x = cx + 70.0 * ((column + hand.0.f()) / 5.5 - 1.0);
        let y = cy + 59.0 * ((row + hand.0.f()) / 5.0 - 1.0);
        let way = [x - x.clamp(cx - 38.0, cx + 38.0), y - cy];
        let far = way[0].hypot(way[1]);
        let l = hand.0.range(8.0, 17.0);
        let to = |t: f64| over(x + way[0] / far * l * t, y + way[1] / far * l * t, OVER);
        let nib = ["2 1.4 fine", "v 1.1 fine", "4 1.5 fine"][k as usize % 3];
        // Not one that would cut through a bend.
        if let (Some(a), Some(m), Some(b)) = (to(0.0), to(0.5), to(1.0))
            && far > 17.0
            && ((a[2] + b[2]) / 2.0 - m[2]).abs() < 0.7
        {
            out.line(&[a, b], nib);
        }
    }
    // The ridge, under a cap of turf.
    out.piece(Some(("edges", "I 1.1 crease 60")), |cap| {
        for s in [-1.0, 1.0] {
            for k in 0..6 {
                let k = k as f64;
                let x = |k: f64| cx - 36.0 + 72.0 * k / 6.0;
                let foot = |k: f64, y: f64| over(x(k), cy + s * y, 1.8).expect("on the roof");
                let top = |k: f64| over(x(k), cy, 5.0).expect("on the ridge");
                cap.fan(&[top(k), foot(k, 11.0), foot(k + 0.5, 17.0), foot(k + 1.0, 11.0), top(k + 1.0)], CAP);
            }
        }
        // It is folded down over the ridge's two ends.
        for s in [-1.0, 1.0] {
            let x = cx + s * 36.0;
            let hem = [-11.0, -6.0, 6.0, 11.0].map(|y: f64| {
                let x = if y.abs() > 10.0 { x } else { cx + s * 45.0 };
                over(x, cy + y, 2.6).expect("on the roof")
            });
            let top = over(x, cy, 5.0).expect("on the ridge");
            cap.fan(&[top, hem[0], hem[1], hem[2], hem[3]], CAP);
        }
    });
    out.0.push(piece);
}

/// A fish that hangs by its tail from `at`, its side to the front.
fn fish(out: &mut Sheet, at: V, k: f64, lean: f64, paint: Paint) {
    let place = |[x, z]: P, y: f64| [at[0] + (x + z * lean) * k, at[1] + y, at[2] + z * k];
    out.edged("I 1 fine", |piece| {
        let body = [[0.0, -3.5], [3.4, -9.0], [3.0, -15.0], [0.0, -21.0], [-3.0, -15.0], [-3.4, -9.0]];
        piece.fan(&body.map(|p| place(p, 0.0)), paint);
        piece.tri([[-3.4, 0.5], [3.4, 0.5], [0.0, -4.5]].map(|p| place(p, 0.0)), Paint('l', 0, 0));
    });
}

/// Two crossed pairs of poles, a rail on them and one lower, and the fish on both.
fn rack(out: &mut Sheet, hand: &mut Hand) {
    let (x0, x1, y) = (4.0, 92.0, 60.0);
    for x in [x0 + 3.0, x1 - 3.0] {
        for s in [-1.0, 1.0] {
            strut(out, [x, y + s * 17.0, 0.0], [x + s * 1.6, y - s * 3.5, 57.0], 4.4, OAK);
        }
    }
    let rail = |t: f64| [x0 - 3.0 + (x1 - x0 + 6.0) * t, y, 49.0 + 1.5 * t];
    strut(out, rail(0.0), rail(1.0), 3.6, PLANK);
    let low = |t: f64| [x0 - 1.0 + (x1 - x0 + 2.0) * t, y + 15.0, 27.0 - t];
    for x in [x0 + 3.0, x1 - 3.0] {
        strut(out, [x, y + 5.0, 28.0], [x, y + 17.0, 26.5], 3.0, OAK);
    }
    strut(out, low(0.0), low(1.0), 3.2, PLANK);
    for k in 0..7 {
        let t = 0.13 + 0.74 * f64::from(k) / 6.0 + hand.0.range(-0.01, 0.01);
        let paint = [FISH, Paint('l', 0, 6), FISH, Paint('T', 6, 8)][k as usize % 4];
        fish(out, add(rail(t), [0.0, 2.6, 0.0]), hand.0.range(0.98, 1.12), hand.0.range(-0.12, 0.12), paint);
    }
    for k in 0..6 {
        let t = 0.17 + 0.66 * f64::from(k) / 5.0 + hand.0.range(-0.01, 0.01);
        let paint = [Paint('l', 0, 6), FISH, FISH][k as usize % 3];
        fish(out, add(low(t), [0.0, 2.4, 0.0]), hand.0.range(0.86, 0.98), hand.0.range(-0.12, 0.12), paint);
    }
}

/// Three poles with nets over them, whose hems hang near the ground.
fn nets(out: &mut Sheet) {
    let poles: [(P, f64); 3] = [([31.0, -20.0], 84.0), ([64.0, -26.0], 92.0), ([95.0, -18.0], 82.0)];
    for (k, &([x, y], high)) in poles.iter().enumerate() {
        let lean = [-2.0, 1.0, 2.0][k];
        strut(out, [x, y, 0.0], [x + lean, y, high], 4.6, OAK);
    }
    for (k, pair) in poles.windows(2).enumerate() {
        let [(a, up), (b, high)] = [pair[0], pair[1]];
        // Down from a rope that sags, and in folds.
        const FOLDS: usize = 5;
        const ROWS: usize = 3;
        let place = |i: usize, row: usize| {
            let t = i as f64 / FOLDS as f64;
            let sag = 1.0 - (t * 2.0 - 1.0).powi(2);
            let top = up + (high - up) * t - 5.0 - 13.0 * sag;
            let low = 16.0 + 7.0 * sag + [0.0, 3.0][(i + k) % 2];
            let v = row as f64 / ROWS as f64;
            let fold = [2.2, -1.4][i % 2] * (0.3 + v);
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t + 3.4 + fold,
                top + (low - top) * v,
            ]
        };
        out.edged("I 1.2 crease 70", |piece| {
            for i in 0..FOLDS {
                for row in 0..ROWS {
                    piece.quad([place(i, row), place(i + 1, row), place(i + 1, row + 1), place(i, row + 1)], NET);
                }
            }
        });
        // Its meshes, crossed in each part of a fold: the second bends where the two
        // triangles of that meet.
        for s in [-0.5, 0.5] {
            for i in 0..FOLDS {
                for row in 0..ROWS {
                    let on = |j: usize, row: usize| add(place(j, row), [0.0, s, 0.0]);
                    let (p, q) = (on(i, row), on(i + 1, row + 1));
                    let mid = mul(add(p, q), 0.5);
                    out.line(&[p, mid, q], "v 1 fine");
                    out.line(&[on(i + 1, row), mid, on(i, row + 1)], "v 1 fine");
                }
            }
        }
        // Its floats, along the top.
        for i in [1, 3, 5] {
            let p = add(place(i, 0), [0.0, 0.6, 0.5]);
            out.edged("I 1 fine", |piece| {
                let disc: Vec<V> = (0..6)
                    .map(|k| {
                        let (sin, cos) = (f64::from(k) / 6.0 * TAU).sin_cos();
                        add(p, [2.9 * cos, 1.6, 2.9 * sin])
                    })
                    .collect();
                piece.fan(&disc, Paint('r', 0, 4));
            });
        }
    }
}

fn barrel(out: &mut Sheet, at: V, k: f64, lid: Paint) {
    let staves = [[0.82, 0.0], [1.0, 9.0], [1.0, 20.0], [0.84, 30.0]].map(|[r, z]| [r, z * k]);
    let r = 12.6 * k;
    out.edged(EDGE, |piece| {
        mound(piece, at, [r, r], &staves, 8, Paint('w', 0, 4));
        let top: Vec<V> = ring(at, r * 0.84, 30.0 * k);
        piece.fan(&top, lid);
    });
    for z in [9.0, 20.0] {
        let mut hoop = ring(at, r, z * k);
        hoop.push(hoop[0]);
        out.line(&hoop, "I 1.8");
    }
}

/// A ring of eight, as `mound` has its own.
fn ring(at: V, r: f64, z: f64) -> Vec<V> {
    (0..8)
        .map(|k| {
            let (sin, cos) = ((f64::from(k) + 0.3) / 8.0 * TAU).sin_cos();
            add(at, [r * cos, r * sin, z])
        })
        .collect()
}

/// A wide basket, full of the morning's catch.
fn basket(out: &mut Sheet, hand: &mut Hand, at: V, r: f64) {
    out.edged(EDGE, |piece| {
        mound(piece, at, [r, r], &[[0.72, 0.0], [1.0, r * 0.85]], 8, Paint('M', 0, -2));
    });
    let weave = ring(at, r * 0.87, r * 0.42);
    out.line(&[weave.as_slice(), &weave[..1]].concat(), "u 1 fine");
    out.plain(|piece| piece.fan(&ring(at, r * 0.95, r * 0.7), Paint('l', 0, -4)));
    // Three fish across it, or two in a small one.
    let places: &[f64] = if r > 12.0 { &[-0.45, 0.0, 0.45] } else { &[-0.3, 0.3] };
    for (k, &y) in places.iter().enumerate() {
        let lean = hand.0.range(-0.25, 0.25);
        let on = |[u, v]: P| add(at, [u * r, (y + v + u * lean) * r, r * 0.7 + 1.2 + k as f64 * 0.7]);
        out.edged("n 1 fine", |piece| {
            let body = [[-0.75, 0.0], [-0.2, -0.24], [0.5, -0.04], [0.8, -0.2], [0.8, 0.2], [0.5, 0.04], [-0.2, 0.24]];
            // From where all of it is seen.
            piece.fan(&[0, 1, 2, 5, 6].map(|i: usize| on(body[i])), FISH);
            piece.tri([on(body[2]), on(body[3]), on(body[4])], FISH);
        });
    }
}

fn goods(out: &mut Sheet, hand: &mut Hand) {
    // The way that is trodden to the door.
    out.edged("v 1.2 fine", |piece| {
        let way = [[-41.0, 15.0], [-3.0, 15.0], [-7.0, 50.0], [-2.0, 88.0], [-44.0, 88.0], [-39.0, 52.0]];
        piece.fan(&way.map(|[x, y]| [x, y, 0.8]), Paint('R', 0, -2));
    });
    barrel(out, [-87.0, 32.0, 0.0], 1.0, Paint('w', 0, -4));
    barrel(out, [8.0, 30.0, 0.0], 0.92, Paint('b', 0, 0));
    basket(out, hand, [-74.0, 62.0, 0.0], 14.0);
    basket(out, hand, [-87.0, 80.0, 0.0], 10.5);
}

fn jetty(out: &mut Sheet, hand: &mut Hand) {
    // Posts first, from the bed of the river up past the boards.
    let foot = -24.0;
    let posts = [
        ([PIER - HALF + 1.0, -100.0], 21.0),
        ([PIER + HALF - 1.0, -100.0], 22.0),
        ([PIER - HALF + 1.0, -134.0], 22.0),
        ([PIER + HALF - 1.0, -134.0], 20.0),
        ([PIER - 34.0, END + 6.0], 34.0),
        ([PIER + 34.0, END + 6.0], 24.0),
        ([PIER - 34.0, HEAD - 4.0], 21.0),
        ([PIER + 34.0, HEAD - 4.0], 31.0),
    ];
    for ([x, y], top) in posts {
        let out_by = 4.6 * (x - PIER).signum();
        strut(out, [x + out_by, y, foot], [x + out_by + hand.0.range(-1.0, 1.0), y, top], 7.6, OAK);
    }
    let thick = 5.0;
    let mut deck = |[x0, x1]: P, [y0, y1]: P, z: f64| {
        out.edged("I 1.4", |piece| piece.cuboid([x0, y0, z - thick], [x1, y1, z], PLANK));
        let many = ((y1 - y0) / 8.0).round();
        for k in 1..many as usize {
            let y = y0 + (y1 - y0) * k as f64 / many;
            let off = hand.0.range(-0.7, 0.7);
            out.line(&[[x0 + 1.0, y + off, z + 0.4], [x1 - 1.0, y - off, z + 0.4]], "u 1.1 fine");
        }
    };
    deck([PIER - HALF, PIER + HALF], [HEAD, SHORE], DECK);
    deck([PIER - 34.0, PIER + 34.0], [END, HEAD - 0.5], DECK + 0.4);
    // The step up to it.
    out.edged(EDGE, |piece| {
        piece.cuboid([PIER - HALF + 2.0, SHORE - 1.0, 0.0], [PIER + HALF - 2.0, SHORE + 9.0, 7.0], OAK);
    });
    // A coil of rope on the mooring post, and a basket that waits for the boat.
    let post = [PIER - 38.6, END + 6.0];
    for z in [26.0, 28.4, 30.8] {
        let coil: Vec<V> = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]]
            .map(|[x, y]: P| [post[0] + 4.3 * x, post[1] + 4.3 * y, z])
            .to_vec();
        out.line(&coil, "k 2 fine");
    }
    basket(out, hand, [PIER + 18.0, -174.0, DECK + 0.4], 11.0);
}
