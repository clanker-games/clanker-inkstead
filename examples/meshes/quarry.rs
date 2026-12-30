//! The quarry: a hill cut back in steps of pale rock, a crane with a wheel that a man
//! walks in, squared blocks in stacks and one on a sledge at the front.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;
use crate::parts::bar;
use crate::yard::*;

pub const NAME: &str = "quarry";

const ROCK: Paint = Paint('4', -4, -2);
const CUT: Paint = Paint('P', -6, -3);
const TURF: Paint = Paint('G', 0, -3);
const FLOOR: Paint = Paint('R', 0, -1);
const BLOCK: Paint = Paint('4', 0, 2);

/// Where the hill is cut along x and away from the road, and how high each piece of it
/// stands, from the back to the front.
const ACROSS: [f64; 8] = [-141.0, -112.0, -66.0, -18.0, 32.0, 74.0, 112.0, 141.0];
const DEEP: [f64; 7] = [-119.0, -100.0, -74.0, -46.0, -16.0, 16.0, 44.0];
const HIGH: [[f64; 7]; 6] = [
    [62.0, 84.0, 84.0, 62.0, 62.0, 36.0, 36.0],
    [96.0, 126.0, 126.0, 126.0, 104.0, 104.0, 62.0],
    [96.0, 96.0, 78.0, 78.0, 78.0, 62.0, 62.0],
    [62.0, 62.0, 40.0, 40.0, 40.0, 40.0, 26.0],
    [62.0, 40.0, 20.0, 0.0, 0.0, 20.0, 26.0],
    [26.0, 20.0, 0.0, 0.0, 0.0, 0.0, 0.0],
];

/// No corner of the hill is where a rule has it, and every face has the same one.
fn rough([x, y, z]: V) -> V {
    let wave = |a: f64, b: f64, c: f64| (x * a + y * b + z * c).sin();
    let up = if z > 1.0 { 1.0 } else { 0.0 };
    let inner = if x.abs() > 140.0 || y < -118.0 { 0.35 } else { 1.0 };
    [
        x + 3.4 * inner * wave(0.13, 0.31, 0.17),
        y + 3.2 * inner * wave(0.29, 0.11, 0.23),
        z + up * 2.6 * wave(0.21, 0.17, 0.05),
    ]
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1257));
    let out = &mut it.rest;
    ground(out, &mut hand);
    hill(out, &mut hand);
    crane(out);
    stacks(out, &mut hand);
    sledge(out, &mut hand);
    it
}

fn ground(out: &mut Sheet, hand: &mut Hand) {
    // Trodden and white with dust, ragged at its rim.
    let rim: Vec<P> = [
        [-138.0, 20.0], [-134.0, 74.0], [-116.0, 102.0], [-70.0, 110.0], [-30.0, 118.0], [34.0, 119.0], [78.0, 110.0],
        [120.0, 98.0], [138.0, 60.0], [139.0, 6.0], [120.0, -20.0], [-120.0, -20.0],
    ]
    .to_vec();
    out.edged("M 1.4 fine", |piece| {
        piece.fan(&rim.iter().map(|&[x, y]| [x, y, 0.9]).collect::<Vec<V>>(), FLOOR);
    });
    for [x, y] in [[-92.0, 96.0], [-40.0, 60.0], [-8.0, 40.0], [16.0, 60.0], [-36.0, 100.0], [104.0, 92.0], [124.0, 60.0], [30.0, 108.0]] {
        for _ in 0..3 {
            let at = [x + hand.0.range(-9.0, 9.0), y + hand.0.range(-7.0, 7.0)];
            let r = hand.0.range(2.0, 4.2);
            out.piece(Some(("outline", SMALL)), |piece| {
                turned(piece, [at[0], at[1], 0.9], &[[r, 0.0], [r * 0.5, r * 0.9]], 4, hand.0.f(), ROCK);
            });
        }
    }
    // The way the sledge has gone.
    for x in [-9.0, 9.0] {
        out.line(&[[x + 2.0, 24.0, 1.2], [x + 6.0, 56.0, 1.2], [x + 4.0, 76.0, 1.2]], "M 1.6 fine");
    }
}

fn hill(out: &mut Sheet, hand: &mut Hand) {
    let columns = ACROSS.len() - 1;
    let rows = DEEP.len() - 1;
    let high = |i: i32, j: i32| -> f64 {
        if i < 0 || j < 0 || i >= columns as i32 || j >= rows as i32 { 0.0 } else { HIGH[j as usize][i as usize] }
    };
    out.edged("I 1.7 crease 38", |piece| {
        for j in 0..rows as i32 {
            for i in 0..columns as i32 {
                let z = high(i, j);
                if z == 0.0 {
                    continue;
                }
                let (x0, x1) = (ACROSS[i as usize], ACROSS[i as usize + 1]);
                let (y0, y1) = (DEEP[j as usize], DEEP[j as usize + 1]);
                // Grass is left on what no one has cut.
                let top = if j < 2 || z == 96.0 || (i > 5 && z == 62.0) || (i < 2 && z >= 62.0) { TURF } else { CUT };
                piece.quad([[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]].map(rough), top);
                for (di, dj, a, b) in [
                    (0, 1, [x0, y1], [x1, y1]),
                    (0, -1, [x1, y0], [x0, y0]),
                    (1, 0, [x1, y1], [x1, y0]),
                    (-1, 0, [x0, y0], [x0, y1]),
                ] {
                    let low = high(i + di, j + dj);
                    if low < z {
                        piece.quad([[a[0], a[1], low], [b[0], b[1], low], [b[0], b[1], z], [a[0], a[1], z]].map(rough), ROCK);
                    }
                }
            }
        }
    });
    // The beds of the rock, and the marks of the picks, on every face high enough.
    for j in 0..rows as i32 {
        for i in 0..columns as i32 {
            let z = high(i, j);
            let (x0, x1) = (ACROSS[i as usize], ACROSS[i as usize + 1]);
            let (y0, y1) = (DEEP[j as usize], DEEP[j as usize + 1]);
            for (di, dj, a, b) in [
                (0, 1, [x0, y1], [x1, y1]),
                (0, -1, [x1, y0], [x0, y0]),
                (1, 0, [x1, y1], [x1, y0]),
                (-1, 0, [x0, y0], [x0, y1]),
            ] {
                let low = high(i + di, j + dj);
                if z - low > 15.0 {
                    beds(out, hand, [a, b], [low, z], [f64::from(di) * 0.7, f64::from(dj) * 0.7, 0.0]);
                }
            }
        }
    }
    // A row of wedges along a ledge, where the next block comes off.
    for k in 0..6 {
        let x = -8.0 + 6.4 * f64::from(k);
        let [x, y, z] = [x, -28.0, 40.5];
        out.line(&[[x, y, z], [x + 0.4, y, z + 5.0]], "u 2.4 fine");
    }
    // Bushes on the grass at the top.
    for ([x, y, z], r, tone) in [([-92.0, -104.0, 124.0], 15.0, 'f'), ([-76.0, -100.0, 124.0], 11.0, 'g'), ([92.0, -104.0, 102.0], 13.0, 'g'), ([126.0, -72.0, 60.0], 12.0, 'f'), ([-127.0, -70.0, 94.0], 12.0, 'g')] {
        bush(out, [x, y, z], r, r * 1.35, 8, Paint(tone, 0, 0), &[[1.0, 0.9], [2.4, 1.1], [4.4, 0.9]]);
    }
}

/// The lines on one face of the rock, from `a` to `b` and from its foot to its top.
fn beds(out: &mut Sheet, hand: &mut Hand, [a, b]: [P; 2], [low, z]: P, over: V) {
    let corner = |u: f64, v: f64| {
        let [x, y] = if u > 0.5 { b } else { a };
        rough([x, y, if v > 0.5 { z } else { low }])
    };
    // On the two triangles the face is made of.
    let on = |u: f64, v: f64| {
        let (a, b, c, d) = (corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0));
        let mix = if u > v {
            add(mul(a, 1.0 - u), add(mul(b, u - v), mul(c, v)))
        } else {
            add(mul(a, 1.0 - v), add(mul(c, u), mul(d, v - u)))
        };
        add(mix, over)
    };
    let many = ((z - low) / 26.0).round().max(1.0);
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    for k in 1..=many as usize {
        let v = (k as f64 + hand.0.range(-0.2, 0.1)) / (many + 0.9);
        out.line(&[on(0.05, v), on(v, v), on(0.95, v)], "2 1.3 fine");
    }
    for k in 0..(long / 15.0).round() as usize {
        let u = (k as f64 + 0.5 + hand.0.range(-0.25, 0.25)) / (long / 15.0).round();
        let v = (k * 7 % 5) as f64 / 5.0 + 0.05;
        let to = v + (12.0 / (z - low)).min(0.8 - v * 0.8);
        // Not one that would cut through the bend between the two.
        if (u > v) == (u > to) {
            out.line(&[on(u, v), on(u, to)], "2 1.2 fine");
        }
    }
}

/// The crane: a wheel between two frames, its axle with the rope, and the arm.
fn crane(out: &mut Sheet) {
    const HUB: V = [84.0, 44.0, 47.0];
    const R: f64 = 40.0;
    set(out, [HUB[0], HUB[1], 0.0], 0.0, |out| {
        // The sills, and a frame of two legs before the wheel and one behind it.
        for y in [-19.0, 19.0] {
            out.edged(EDGE, |piece| bar(piece, [-40.0, y, 3.5], [38.0, y, 3.5], 7.0, Paint('w', 0, -4)));
            for s in [-1.0, 1.0] {
                out.edged(EDGE, |piece| bar(piece, [s * 32.0, y, 5.0], [s * 2.5, y, 58.0], 6.0, OAK));
            }
        }
        for x in [-36.0, 34.0] {
            out.edged(EDGE, |piece| bar(piece, [x, -21.0, 6.0], [x, 21.0, 6.0], 6.0, Paint('w', 0, -4)));
        }
        // The wheel: two rims and the boards between them that he walks on.
        let at = |r: f64, y: f64| -> Vec<V> {
            ring([0.0, 0.0, HUB[2]], r, 16, 0.5).iter().map(|p| [p[0], y, HUB[2] + p[1]]).collect()
        };
        for y in [-11.0, 11.0] {
            for k in 0..3 {
                let (sin, cos) = (f64::from(k) / 6.0 * TAU + 0.26).sin_cos();
                let r = R - 5.0;
                out.edged("I 1 fine", |piece| {
                    bar(piece, [-r * cos, y * 0.9, HUB[2] - r * sin], [r * cos, y * 0.9, HUB[2] + r * sin], 3.6, OAK);
                });
            }
        }
        out.edged("I 1.3 crease 50", |piece| {
            for y in [-11.0, 11.0] {
                band(piece, &at(R, y), &at(R - 6.5, y), PLANK);
            }
            band(piece, &at(R, 11.0), &at(R, -11.0), PLANK);
            band(piece, &at(R - 6.5, 11.0), &at(R - 6.5, -11.0), Paint('w', 0, -6));
        });
        for p in at(R + 0.3, 0.0) {
            out.line(&[[p[0], -10.0, p[2]], [p[0], 10.0, p[2]]], "u 1 fine");
        }
        out.edged(EDGE, |piece| {
            let hub = |y: f64| -> Vec<V> { ring([0.0; 3], 5.0, 8, 0.5).iter().map(|p| [p[0], y, HUB[2] + p[1]]).collect() };
            band(piece, &hub(-25.0), &hub(25.0), Paint('w', 0, 6));
            piece.fan(&hub(25.0), Paint('w', 0, 10));
            piece.fan(&hub(-25.0), Paint('w', 0, 10));
        });
    });
    // The mast on the hill's side of it, and its arm out over the floor.
    let foot = [62.0, 8.0, 0.0];
    let head = [58.0, 14.0, 132.0];
    let tip = [-6.0, 42.0, 141.0];
    out.edged(JOINT, |piece| bar(piece, foot, head, 9.0, OAK));
    out.edged(JOINT, |piece| {
        let way = unit(add(tip, mul(head, -1.0)));
        bar(piece, add(head, mul(way, -20.0)), tip, 8.0, PLANK);
    });
    out.edged(EDGE, |piece| bar(piece, [61.0, 9.5, 84.0], [22.0, 29.5, 135.0], 6.0, OAK));
    out.edged(EDGE, |piece| bar(piece, [98.0, -2.0, 0.0], [62.0, 11.0, 100.0], 5.5, OAK));
    // The rope: from the axle up the mast, along the arm, and down to a block.
    out.line(&[[84.0, 22.0, 51.0], [57.0, 14.5, 139.0], [-7.0, 42.5, 147.0]], "M 2");
    out.line(&[[-9.0, 43.0, 146.0], [-9.0, 43.0, 78.0]], "M 2.2");
    out.piece(Some(("edges", "I 1 crease 50")), |piece| {
        let at = |s: f64| -> Vec<V> { ring([0.0; 3], 6.5, 8, 0.5).iter().map(|p| [-6.0 + p[0], 43.0 + s, 143.0 + p[1]]).collect() };
        band(piece, &at(-5.5), &at(5.5), IRON);
        piece.fan(&at(5.5), IRON);
        piece.fan(&at(-5.5), IRON);
    });
    let (at, half) = ([-9.0, 43.0], [15.0, 11.0]);
    out.edged(JOINT, |piece| {
        piece.cuboid([at[0] - half[0], at[1] - half[1], 42.0], [at[0] + half[0], at[1] + half[1], 62.0], BLOCK);
    });
    for (sx, sy) in [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let p = [at[0] + sx * half[0] * 0.6, at[1] + sy * (half[1] + 0.4), 62.4];
        out.line(&[[-9.0, 43.0, 79.0], p, [p[0], p[1], 42.0]], "M 1.6");
    }
}

const IRON: Paint = Paint('2', 0, -8);

/// A squared block, turned, with a mark of the mason's.
fn block(out: &mut Sheet, hand: &mut Hand, at: V, [w, d, h]: V, turn: f64) {
    let light = hand.0.range(-3.0, 3.0) as i32;
    set(out, at, turn, |out| {
        out.edged(EDGE, |piece| {
            piece.walls([-w, -d, 0.0], [w, d, h], Paint(BLOCK.0, BLOCK.1, BLOCK.2 + light));
            piece.level([-w, -d, 0.0], [w, d, 0.0], h, Paint(BLOCK.0, BLOCK.1, BLOCK.2 + light));
        });
        let y = d + 0.4;
        let x = hand.0.range(-0.4, 0.2) * w;
        out.line(&[[x, y, h * 0.3], [x + 4.0, y, h * 0.7]], "2 1.2 fine");
        out.line(&[[x + 4.5, y, h * 0.3], [x + 8.0, y, h * 0.65]], "2 1.2 fine");
    });
}

fn stacks(out: &mut Sheet, hand: &mut Hand) {
    // Three, two and one.
    for (x, y, z, turn) in [
        (-116.0, 70.0, 0.9, 0.03),
        (-82.0, 71.0, 0.9, -0.05),
        (-48.0, 73.0, 0.9, 0.04),
        (-99.0, 70.0, 20.9, -0.02),
        (-66.0, 72.0, 20.9, 0.06),
        (-84.0, 71.0, 40.9, 0.1),
    ] {
        block(out, hand, [x, y, z], [15.5, 11.5, 20.0], turn);
    }
    block(out, hand, [112.0, 88.0, 0.9], [13.0, 11.0, 17.0], 0.5);
}

fn sledge(out: &mut Sheet, hand: &mut Hand) {
    set(out, [16.0, 92.0, 0.9], 0.08, |out| {
        for s in [-1.0, 1.0] {
            let y = s * 13.0;
            // A runner, turned up at its front.
            out.edged(EDGE, |piece| {
                let (a, b) = (y - 2.6, y + 2.6);
                let side = [[-38.0, 0.0], [26.0, 0.0], [38.0, 10.0], [36.0, 13.0], [24.0, 6.5], [-38.0, 6.5]];
                for y in [a, b] {
                    piece.fan(&[1, 2, 3, 4, 5, 0].map(|k| [side[k][0], y, side[k][1]]), OAK);
                }
                let [p, q] = [a, b].map(|y| side.map(|[x, z]| [x, y, z]));
                band(piece, &p, &q, OAK);
            });
        }
        for x in [-30.0, -6.0, 18.0] {
            out.edged(EDGE, |piece| piece.cuboid([x - 4.0, -18.0, 6.5], [x + 4.0, 18.0, 10.5], PLANK));
        }
        block(out, hand, [-7.0, 0.0, 10.5], [23.0, 12.0, 21.0], 0.0);
        for x in [-18.0, 5.0] {
            out.line(&[[x, 17.0, 10.0], [x, 12.5, 14.0], [x, 12.5, 32.0], [x, -12.5, 32.0], [x, -17.0, 10.0]], "M 1.8");
        }
        // The rope it is drawn by lies before it.
        out.line(&[[36.0, 13.0, 11.0], [50.0, 6.0, 0.6], [62.0, -2.0, 0.6], [50.0, -8.0, 0.6], [36.0, -13.0, 11.0]], "M 2");
    });
}
