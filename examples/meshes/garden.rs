//! The garden: a knot of low clipped hedges with flowers between them, four beds round
//! a sundial on paths of sand, in a hedge with a rose arbor over the gate.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::houses::*;
use crate::kit::*;
use crate::parts::bar;
use crate::yard::*;

pub const NAME: &str = "garden";

/// The hedge round it: its middle line, its width and its height; and half of the gate.
const HEDGE: f64 = 110.0;
const THICK: P = [15.0, 27.0];
const GATE: f64 = 21.0;
/// A bed: its near and its far side, and the round that is cut out of it about the dial.
const NEAR: f64 = 15.0;
const FAR: f64 = 86.0;
const ROUND: f64 = 40.0;
/// The hedges of the knot.
const LOW: P = [6.5, 10.0];
/// The middle of the ring in a bed, and its size.
const MIDDLE: f64 = 55.0;
const RING: f64 = 16.0;

const SAND: Paint = Paint('R', 0, -1);
const YEW: [Paint; 2] = [Paint('f', 0, -4), Paint('f', 0, 3)];
const BOX: [Paint; 2] = [Paint('f', 4, 2), Paint('g', 0, 2)];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1390));
    let out = &mut it.rest;
    out.plain(|piece| {
        let h = HEDGE;
        piece.level([-h, -h, 0.0], [h, h, 0.0], 0.7, SAND);
        // The way in goes out through the gate.
        piece.level([-GATE - 1.0, h, 0.0], [GATE + 1.0, 118.0, 0.0], 0.7, SAND);
    });
    out.line(&[[1.0 - GATE, 117.8, 1.0], [GATE - 1.0, 117.8, 1.0]], "M 1.4 fine");
    // Sand is raked.
    for (x, y) in [(-6.0, 88.0), (5.0, 66.0), (-5.0, 50.0), (6.0, -52.0), (-6.0, -70.0), (56.0, 5.0), (76.0, -5.0), (-58.0, -4.0), (-78.0, 5.0)] {
        let l = hand.0.range(4.0, 7.0);
        out.line(&[[x - l, y, 1.0], [x, y + 1.2, 1.0], [x + l, y, 1.0]], "M 1.2 fine");
    }

    let h = HEDGE;
    let round = [[GATE, h], [h, h], [h, -h], [-h, -h], [-h, h], [-GATE, h]];
    hedge(out, &round, false, THICK, YEW, "e 2");
    leaves(out, &mut hand);
    // A ball is clipped on each corner, and one at each side of the gate.
    for [x, y] in [[h, h], [h, -h], [-h, -h], [-h, h]] {
        out.edged("e 1.8", |piece| {
            let w = 10.5;
            piece.walls([x - w, y - w, 0.0], [x + w, y + w, 34.0], YEW[0]);
            piece.level([x - w, y - w, 0.0], [x + w, y + w, 0.0], 34.0, YEW[1]);
        });
        bush(out, [x, y, 33.0], 10.0, 19.0, 8, Paint('g', 0, 0), &[[0.8, 0.9], [2.6, 1.0], [4.4, 0.9]]);
    }

    let beds = [
        (0, RED, GOLD, WHITE),
        (1, BLUE, WHITE, GOLD),
        (2, RED, GOLD, WHITE),
        (3, BLUE, WHITE, GOLD),
    ];
    for (q, most, inner, heart) in beds {
        set(out, [0.0; 3], f64::from(q) * FRAC_PI_2, |out| bed(out, &mut hand, most, inner, heart));
    }
    dial(out);
    arbor(out, &mut hand);
    it
}

/// Tips of leaves on the sides and the top of the hedge.
fn leaves(out: &mut Sheet, hand: &mut Hand) {
    let [wide, high] = THICK;
    for side in 0..4 {
        let turn = f64::from(side) * FRAC_PI_2;
        let mut one = Sheet::default();
        for k in 0..9 {
            let x = -88.0 + 22.0 * f64::from(k) + hand.0.range(-6.0, 6.0);
            if side == 0 && x.abs() < GATE + 12.0 {
                continue;
            }
            let y = HEDGE + hand.0.range(-4.0, 4.0);
            one.line(&[[x - 3.5, y - 1.0, high + 0.4], [x, y + 1.5, high + 0.4], [x + 3.5, y - 1.0, high + 0.4]], "e 1.1 fine");
            let z = hand.0.range(9.0, 19.0);
            for s in [-1.0, 1.0] {
                let y = HEDGE + s * (wide / 2.0 + 0.4);
                one.line(&[[x + 5.0, y, z + 2.0], [x + 8.0, y, z - 1.0], [x + 11.0, y, z + 2.0]], "e 1.1 fine");
            }
        }
        put(&mut one, [0.0; 3], turn);
        out.0.append(&mut one.0);
    }
}

/// One bed of the four, that to +x and +y: earth in a hedge, a ring in the middle with
/// spokes to its corners, and flowers in all of it.
fn bed(out: &mut Sheet, hand: &mut Hand, most: Paint, inner: Paint, heart: Paint) {
    let cut = (ROUND * ROUND - NEAR * NEAR).sqrt();
    let [from, to] = [NEAR.atan2(cut), cut.atan2(NEAR)];
    let mut rim = vec![[FAR, NEAR], [FAR, FAR], [NEAR, FAR]];
    rim.extend(arc([0.0, 0.0], [ROUND, ROUND], [to, from], 4));
    out.plain(|piece| {
        let flat: Vec<V> = (0..rim.len()).map(|k| rim[(k + 1) % rim.len()]).map(|[x, y]| [x, y, 1.6]).collect();
        piece.fan(&flat, Paint('f', 0, -2));
    });
    hedge(out, &rim, true, LOW, BOX, "e 1.4");
    let ring: Vec<P> = arc([MIDDLE, MIDDLE], [RING, RING], [0.0, TAU], 10)[..10].to_vec();
    hedge(out, &ring, true, LOW, BOX, "e 1.4");
    // From the ring to the three far corners and the round.
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let a = [MIDDLE + sx * RING * 0.86, MIDDLE + sy * RING * 0.86];
        let l = if sx + sy < 0.0 { 11.5 } else { 17.0 };
        let b = [a[0] + sx * l, a[1] + sy * l];
        hedge(out, &[a, b], false, [LOW[0], LOW[1] - 0.5], BOX, "e 1.4");
    }
    // The flowers: the most in the four fields, others in the ring, one bush in its heart.
    let mut fields = Vec::new();
    for turn in 0..4 {
        let (sin, cos) = (f64::from(turn) * FRAC_PI_2).sin_cos();
        for [u, v] in [[23.6, -13.8], [23.3, -4.6], [23.7, 4.8], [23.3, 14.0]] {
            let p = [MIDDLE + u * cos - v * sin, MIDDLE + u * sin + v * cos];
            if p[0].hypot(p[1]) > ROUND + 8.0 {
                fields.push(p);
            }
        }
    }
    for [x, y] in fields {
        let off = [hand.0.range(-1.0, 1.0), hand.0.range(-1.0, 1.0)];
        bloom(out, [x + off[0], y + off[1], 11.6], hand.0.range(4.6, 5.2), most);
    }
    for [x, y] in arc([MIDDLE, MIDDLE], [7.8, 7.8], [0.4, TAU + 0.4], 6).into_iter().take(6) {
        bloom(out, [x, y, 11.6], 3.9, inner);
    }
    bloom(out, [MIDDLE, MIDDLE, 13.4], 4.4, heart);
}

fn dial(out: &mut Sheet) {
    let stone = Paint('4', 0, 0);
    out.edged(JOINT, |piece| {
        turned(piece, [0.0; 3], &[[19.0, 0.5], [19.0, 5.0]], 8, 0.5, Paint('s', 0, 4));
    });
    out.edged("I 1.2 crease 40", |piece| {
        let rows = [[9.0, 5.0], [9.0, 10.0], [5.5, 13.0], [5.5, 28.0], [11.5, 33.0], [11.5, 37.0]];
        turned(piece, [0.0; 3], &rows, 8, 0.5, stone);
    });
    out.edged(SMALL, |piece| piece.fan(&ring([0.0, 0.0, 37.6], 8.5, 8, 0.5), GOLD));
    out.edged(EDGE, |piece| piece.tri([[0.0, 7.0, 37.8], [0.0, -6.0, 37.8], [0.0, -6.0, 49.0]], Paint('2', 0, -8)));
}

/// Posts at the gate and hoops from one to the other, with roses on them.
fn arbor(out: &mut Sheet, hand: &mut Hand) {
    let (y0, y1) = (HEDGE - 14.0, HEDGE + 5.0);
    let (w, spring, rise) = (GATE - 2.0, 62.0, 25.0);
    for y in [y0, y1] {
        for s in [-1.0, 1.0] {
            out.edged(EDGE, |piece| bar(piece, [s * w, y, 0.0], [s * w, y, spring], 4.6, OAK));
        }
        out.edged(EDGE, |piece| {
            let [outer, inner] = [w + 2.3, w - 2.3].map(|r| arc([0.0, spring], [r, rise + r - w], OVER_TOP, 6));
            for k in 0..6 {
                let at = |p: P, s: f64| [p[0], y + s * 2.3, p[1]];
                for s in [-1.0, 1.0] {
                    piece.quad([at(outer[k], s), at(outer[k + 1], s), at(inner[k + 1], s), at(inner[k], s)], OAK);
                }
                piece.quad([at(outer[k], 1.0), at(outer[k + 1], 1.0), at(outer[k + 1], -1.0), at(outer[k], -1.0)], OAK);
            }
        });
    }
    for s in [-1.0, 1.0] {
        for z in [18.0, 34.0, 50.0] {
            out.line(&[[s * w, y0, z], [s * w, y1, z]], "v 2 fine");
        }
    }
    // The leaves are heaped on it, one clump after another over the top.
    let clumps = [
        (-1.05, 10.5, 'f'),
        (-0.72, 12.5, 'g'),
        (-0.3, 12.0, 'f'),
        (0.12, 13.0, 'g'),
        (0.52, 12.0, 'f'),
        (0.88, 12.5, 'g'),
    ];
    let mid = (y0 + y1) / 2.0;
    for (k, (t, r, tone)) in clumps.into_iter().enumerate() {
        let a = FRAC_PI_2 - t * FRAC_PI_2;
        let at = [w * a.cos(), mid + hand.0.range(-1.5, 1.5), spring + rise * a.sin() - 7.0];
        out.piece(Some(("outline", LEAFY)), |piece| {
            let rows = [[0.7, 0.0], [1.0, 6.0], [0.8, 12.0], [0.0, 16.0]].map(|[u, z]| [u * r, z]);
            turned(piece, at, &rows, 7, 0.3, Paint(tone, 0, 2));
            // Longer through the arbor than along it.
            for (points, _) in &mut piece.faces {
                *points = points.map(|p| [p[0], mid + (p[1] - mid) * 1.1, p[2]]);
            }
        });
        for i in 0..3 {
            let b = [1.2, 2.2, 4.6][i] + 0.35 * k as f64 % 0.7;
            let p = [at[0] + r * 0.72 * b.cos(), at[1] + r * 0.95 * b.sin(), at[2] + 11.5];
            bloom(out, p, 3.6, if (k + i) % 3 == 0 { WHITE } else { RED });
        }
    }
    // Two stems go up a post each.
    for s in [-1.0, 1.0] {
        let x = s * (w + 3.0);
        out.line(&[[x, y1 + 1.0, 0.0], [x + 2.0 * s, y1 + 2.6, 22.0], [x - s, y1 + 2.6, 44.0], [x, y1 + 2.0, 66.0]], "f 3");
        for z in [20.0, 38.0, 54.0] {
            bloom(out, [x + s, y1 + 3.0, z], 3.4, RED);
        }
    }
}
