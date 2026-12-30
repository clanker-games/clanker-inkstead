//! The watermill: a ground floor of stone at the river's edge, a loft of boards over it
//! under a steep roof of tiles, and under its gable a hood with the hoist that takes the
//! sacks up. Behind it, over the water, the axle that its wheel turns on, a trestle that
//! carries the end of that, and the sluice.

use std::f64::consts::TAU;

use crate::barn::{strut, turned};
use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "watermill";

/// The hub of the wheel, which is a mesh of its own that turns there about y.
pub const HUB: V = [30.0, -150.0, 48.0];

/// The ground floor, and the loft that stands out over it: their least and most x and y.
const LOW: [f64; 4] = [-92.0, 66.0, -114.0, 58.0];
const LOFT: [f64; 4] = [-97.0, 71.0, -117.0, 69.0];
const FLOOR: f64 = 80.0;
const PLATE: f64 = 150.0;
const MID: f64 = (LOFT[0] + LOFT[1]) / 2.0;
const HALF: f64 = (LOFT[1] - LOFT[0]) / 2.0;

const PITCH: f64 = 1.2;
const EAVE: f64 = 15.0;
const VERGE: f64 = 11.0;
const THICK: f64 = 6.0;

const BOARD: Paint = Paint('M', 2, 2);
const OAK: Paint = Paint('w', 0, 0);
const TILE: Paint = Paint('t', 0, 0);
const GLOOM: Paint = Paint('u', 0, -8);
const SACK: Paint = Paint('o', 0, 4);

/// The hood of the hoist: half its width, its front, its floor and its ridge.
const HOOD: f64 = 19.0;
const LIP: f64 = 98.0;
const HOOD_FLOOR: f64 = 172.0;
const HOOD_RIDGE: f64 = 230.0;

const ALONG: V = [1.0, 0.0, 0.0];
const AHEAD: V = [0.0, 1.0, 0.0];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(6131));
    let stone = Paint('s', 0, 0);

    let [x0, x1, y0, y1] = LOW;
    it.base.edged(BOLD, |piece| {
        piece.walls([x0, y0, 0.0], [x1, y1, FLOOR + 4.0], stone);
        piece.level([x0, y0, 0.0], [x1, y1, 0.0], 0.0, stone);
    });
    // What keeps the river off its foot.
    it.base.edged(BOLD, |piece| {
        piece.cuboid([x0 - 5.0, y0 - 7.0, -22.0], [x1 + 5.0, y0 + 8.0, 8.0], Paint('3', 0, 2));
    });

    let out = &mut it.rest;
    walls(out, &mut hand);
    ground(out, &mut hand);
    roof(out, &mut hand);
    hoist(out, &mut hand);
    yard(out, &mut hand);
    water(out);

    // It leans, but not where the axle comes out of it.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| {
            let up = (z - HUB[2]).max(0.0);
            [x + up * 0.018, y - up * 0.008, z + x * up * 0.00012]
        });
    }
    it
}

/// How high the roof's underside is over a wall's top, `x` from the ridge.
fn gable(x: f64) -> f64 {
    PLATE + THICK + (HALF - x.abs()) * PITCH
}

/// The loft: boards that lie, and the timbers they are nailed to.
fn walls(out: &mut Sheet, hand: &mut Hand) {
    let [x0, x1, y0, y1] = LOFT;
    out.edged(BOLD, |piece| {
        piece.walls([x0, y0, FLOOR], [x1, y1, PLATE], BOARD);
        piece.level([x0, y0, 0.0], [x1, y1, 0.0], FLOOR, Paint('v', 0, 0));
        for y in [y0, y1] {
            piece.tri([[x0, y, PLATE], [x1, y, PLATE], [MID, y, gable(0.0)]], BOARD);
        }
    });
    let deep = (y1 - y0) / 2.0;
    let cy = (y0 + y1) / 2.0;
    let front = Wall([MID, y1, FLOOR], ALONG, AHEAD);
    let back = Wall([MID, y0, FLOOR], ALONG, [0.0, -1.0, 0.0]);
    let right = Wall([x1, cy, FLOOR], AHEAD, ALONG);
    let left = Wall([x0, cy, FLOOR], AHEAD, [-1.0, 0.0, 0.0]);
    let high = PLATE - FLOOR;
    for (on, half, end) in [(&front, HALF, true), (&back, HALF, true), (&right, deep, false), (&left, deep, false)] {
        for k in 1..5 {
            let y = high * f64::from(k) / 5.0;
            let ends = [-half + 1.0, half - 1.0].map(|x| [x, y + hand.0.range(-1.0, 1.0)]);
            out.line(&on.all(&ends, 0.4), "v 1 fine");
        }
        if end {
            for k in 0..5 {
                let y = high + 15.0 + 15.0 * f64::from(k);
                let half = HALF - (y - high) / PITCH - 1.0;
                out.line(&on.all(&[[-half, y], [half, y + 0.8]], 0.4), "v 1 fine");
            }
        }
        // The painted shade under the eave.
        if !end {
            out.plain(|piece| {
                piece.fan(&on.all(&rect(-half, high - 18.0, half, high + 2.0), 0.7), Paint('w', 4, 6))
            });
        }
        hand.beam(out, on, [-half, 5.0], [half, 5.0], 10.0, 2.7);
        hand.beam(out, on, [-half, high - 4.0], [half, high - 4.0], 9.0, 2.7);
        let posts: &[f64] = if end { &[-0.96, 0.96] } else { &[-0.965, 0.0, 0.965] };
        for &p in posts {
            hand.beam(out, on, [p * half, 9.0], [p * half, high - 8.0], 9.0, 1.8);
        }
    }
    let shut = Some(Paint('r', 0, 0));
    for x in [-52.0, 52.0] {
        hand.window(out, &front, [x, high * 0.5], [25.0, 28.0], shut, false);
    }
    hand.window(out, &back, [0.0, high * 0.5], [28.0, 28.0], None, false);
    hand.window(out, &back, [0.0, high + 46.0], [22.0, 24.0], None, false);
    for on in [&right, &left] {
        for y in [-46.0, 46.0] {
            hand.window(out, on, [y, high * 0.46], [28.0, 28.0], shut, false);
        }
    }
    // The door of the loft that the sacks go in at, its leaves open.
    out.card(&front, &rect(-15.0, 9.5, 15.0, 60.0), LIFT * 3.0, GLOOM, EDGE);
    for s in [-1.0, 1.0] {
        let hinge = add(front.at([s * 15.0, 0.0], 3.0), [0.0; 3]);
        let leaf = Wall(hinge, unit([s * 0.62, 0.78, 0.0]), unit([s * 0.78, -0.62, 0.0]));
        out.card(&leaf, &rect(0.0, 10.0, 14.0, 59.0), 0.0, Paint('r', 0, 0), EDGE);
    }
}

/// The ground floor: its door, its windows, and the ends of the joists over it.
fn ground(out: &mut Sheet, hand: &mut Hand) {
    let [x0, x1, y0, y1] = LOW;
    let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let front = Wall([mx, y1, 0.0], ALONG, AHEAD);
    let sides = [
        (Wall([x1, my, 0.0], AHEAD, ALONG), 86.0),
        (Wall([x0, my, 0.0], AHEAD, [-1.0, 0.0, 0.0]), 86.0),
    ];
    let shade = Paint('3', 0, 0);
    out.plain(|piece| piece.fan(&front.all(&rect(-78.5, FLOOR - 13.0, 78.5, FLOOR), 0.7), shade));
    for (on, half) in &sides {
        out.plain(|piece| {
            piece.fan(&on.all(&rect(-half + 0.5, FLOOR - 8.0, half - 0.5, FLOOR), 0.7), shade)
        });
        for y in [-40.0, 38.0] {
            hand.window(out, on, [y, 40.0], [28.0, 26.0], None, false);
        }
    }
    let kind = Kind {
        door: Paint('f', 0, -2),
        ..KINDS[2]
    };
    hand.door(out, &front, -30.0, [50.0, 70.0], &kind);
    hand.window(out, &front, [38.0, 42.0], [32.0, 28.0], Some(Paint('r', 0, 0)), false);

    let [a, b, _, y] = LOFT;
    let joist = Wall([0.0, y, 0.0], ALONG, AHEAD);
    out.card(&joist, &rect(a, FLOOR - 6.0, b, FLOOR + 1.0), 0.4, Paint('u', 0, 0), EDGE);
    for k in 0..7 {
        let x = a + (b - a) * (f64::from(k) + 0.5) / 7.0;
        let end = joist.all(&rect(x - 4.6, FLOOR - 5.2, x + 4.6, FLOOR), 1.0);
        out.plain(|piece| piece.fan(&end, Paint('w', 0, 4)));
    }
}

fn roof(out: &mut Sheet, hand: &mut Hand) {
    let (a0, a1) = (LOFT[2] - VERGE, LOFT[3] + VERGE);
    let n = unit([PITCH, 0.0, 1.0]);
    // By the side, along the ridge, up from the eave and over it.
    let slope = |s: f64, a: f64, t: f64, h: f64| {
        let k = (a - a0) / (a1 - a0) * STRIPS as f64;
        let low = k.floor().clamp(0.0, STRIPS as f64 - 1.0);
        let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
        let u = k - low;
        let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
        let far = (HALF + EAVE) * (1.0 - t);
        let z = PLATE + THICK * 1.6 + (HALF - far) * PITCH - sag;
        if h < 0.0 && t == 1.0 {
            return [MID, a, z + h / n[2]];
        }
        [MID + s * (far + n[0] * h), a, z + n[2] * h]
    };
    let step = |k: usize| a0 + (a1 - a0) * k as f64 / STRIPS as f64;
    out.edged(BOLD, |piece| {
        for s in [-1.0, 1.0] {
            for k in 0..STRIPS {
                let (p, q) = (step(k), step(k + 1));
                let strip = |t: f64, u: f64, h: f64, i: f64| {
                    // Cut on the way that the sag is told by.
                    [slope(s, p, t, h), slope(s, q, t, h), slope(s, q, u, i), slope(s, p, u, i)]
                };
                piece.quad(strip(0.0, 1.0, 0.0, 0.0), TILE);
                piece.quad(strip(0.0, 0.0, 0.0, -THICK), Paint('t', 0, -12));
                piece.quad(strip(0.0, 1.0, -THICK, -THICK), Paint('u', 0, 0));
            }
            for a in [a0, a1] {
                let end = [(0.0, 0.0), (1.0, 0.0), (1.0, -THICK), (0.0, -THICK)];
                piece.quad(end.map(|(t, h)| slope(s, a, t, h)), Paint('w', 0, 5));
            }
        }
    });
    let length = (HALF + EAVE) * (1.0 + PITCH * PITCH).sqrt();
    for s in [-1.0, 1.0] {
        let one = |_: f64, a: f64, t: f64, h: f64| slope(s, a, t, h);
        tiles(out, &mut hand.0, &one, (a0, a1), length);
    }
}

/// The hood under the peak of the gable, and the sack on its rope.
fn hoist(out: &mut Sheet, hand: &mut Hand) {
    let y = LOFT[3] - 1.0;
    let eave = HOOD_RIDGE - HOOD * PITCH;
    out.edged("I 1.6", |piece| {
        let (a, b) = ([MID - HOOD, y, HOOD_FLOOR], [MID + HOOD, LIP, eave]);
        piece.walls(a, b, BOARD);
        piece.level(a, b, HOOD_FLOOR, GLOOM);
        piece.tri([[a[0], LIP, eave], [b[0], LIP, eave], [MID, LIP, HOOD_RIDGE]], BOARD);
    });
    let front = Wall([MID, LIP, HOOD_FLOOR], ALONG, AHEAD);
    out.card(&front, &rect(-9.0, 8.0, 9.0, 32.0), LIFT, GLOOM, EDGE);
    for s in [-1.0, 1.0] {
        let cheek = Wall([MID + s * HOOD, (y + LIP) / 2.0, HOOD_FLOOR], AHEAD, [s, 0.0, 0.0]);
        for k in 1..3 {
            let z = 11.0 * f64::from(k) + hand.0.range(-0.8, 0.8);
            out.line(&cheek.all(&[[-13.0, z], [14.0, z]], 0.4), "v 1 fine");
        }
        // It leans on two struts from the wall.
        strut(
            out,
            [MID + s * (HOOD - 3.0), y, HOOD_FLOOR - 24.0],
            [MID + s * (HOOD - 3.0), LIP - 4.0, HOOD_FLOOR],
            5.0,
            OAK,
        );
    }
    let (half, back, lip) = (HOOD + 7.0, LOFT[3] - 1.0, LIP + 7.0);
    let at = |x: f64, y: f64, h: f64| [MID + x, y, HOOD_RIDGE + 4.0 - x.abs() * PITCH + h];
    out.edged("I 1.7", |piece| {
        for s in [-1.0, 1.0] {
            let slab = |h: f64| [at(0.0, back, h), at(0.0, lip, h), at(s * half, lip, h), at(s * half, back, h)];
            piece.quad(slab(0.0), TILE);
            piece.quad(slab(-5.0), Paint('u', 0, 0));
            for (p, q) in [(1, 2), (2, 3)] {
                let (a, b) = (slab(0.0), slab(-5.0));
                piece.quad([a[p], a[q], b[q], b[p]], if p == 1 { Paint('w', 0, 5) } else { Paint('t', 0, -12) });
            }
        }
    });
    for s in [-1.0, 1.0] {
        let on = |x: f64, y: f64| at(s * x, y, 1.6);
        for (k, x) in [9.0, 18.0].into_iter().enumerate() {
            out.line(&[on(x, back + 14.0), on(x, lip - 2.0)], "v 1.1 fine");
            for y in [90.0, 97.0] {
                let y = y - 3.5 * k as f64;
                out.line(&[on(x, y), on(x - 8.0, y)], "v 1.1 fine");
            }
        }
    }
    // The beam, its rope and what hangs on it.
    let x = MID + 1.0;
    let y = LIP + 2.0;
    strut(out, [x, LIP - 2.0, HOOD_FLOOR + 4.0], [x, LIP + 11.0, HOOD_FLOOR + 4.0], 6.0, Paint('v', 0, 0));
    out.line(&[[x, y + 5.0, HOOD_FLOOR + 1.0], [x + 0.5, y + 5.0, 136.0]], "I 1.8");
    sack(out, [x + 0.5, y + 5.0], 106.0, 1.0);
}

/// A sack by the middle of its foot, `k` as large as most.
fn sack(out: &mut Sheet, at: P, z: f64, k: f64) {
    out.piece(Some(("outline", JOINT)), |piece| {
        let rings = [[8.0, 0.0], [11.0, 8.0], [9.5, 19.0], [3.4, 25.0], [5.4, 31.0]];
        turned(piece, at, &rings.map(|[r, up]| [r * k, z + up * k]), 7, SACK);
    });
    out.edged("r 1.6 fine", |piece| {
        turned(piece, at, &[[3.9 * k, z + 24.0 * k], [3.9 * k, z + 26.0 * k]], 6, Paint('r', 0, 0));
    });
}

/// The sacks of the day by the door, a worn stone, and the way to the road.
fn yard(out: &mut Sheet, hand: &mut Hand) {
    let door = MID - 30.0;
    out.edged("v 1.2 fine", |piece| {
        let way = [[door - 27.0, 59.0], [door + 27.0, 59.0], [door + 24.0, 88.0], [door + 30.0, 118.0], [door - 24.0, 118.0], [door - 22.0, 90.0]];
        piece.fan(&way.map(|[x, y]| [x, y, 0.8]), Paint('R', 0, -2));
    });
    for (at, z, k) in [
        ([-1.0, 74.0], 0.0, 1.0),
        ([22.0, 76.0], 0.0, 1.05),
        ([11.0, 92.0], 0.0, 0.92),
        ([11.0, 76.0], 27.0, 0.9),
    ] {
        sack(out, at, z, k);
    }
    let stone = [86.0, 84.0];
    for (z, off) in [(0.0, 0.0), (9.0, 3.0)] {
        out.piece(Some(("edges", "I 1.2 crease 50")), |piece| {
            turned(piece, [stone[0] + off, stone[1]], &[[21.0, z], [21.0, z + 8.6]], 12, Paint('3', 0, 6 + z as i32 / 2));
        });
    }
    out.edged(MARK, |piece| {
        turned(piece, [stone[0] + 3.0, stone[1]], &[[4.6, 18.4]], 6, Paint('I', 0, 6));
    });
    for k in 0..6 {
        let (sin, cos) = (f64::from(k) / 6.0 * TAU + hand.0.range(-0.1, 0.1)).sin_cos();
        let on = |r: f64| [stone[0] + 3.0 + r * cos, stone[1] + r * sin, 18.1];
        out.line(&[on(7.0), on(19.0)], "2 1.2 fine");
    }
}

/// What is in the river: the axle, the trestle under its end, and the sluice.
fn water(out: &mut Sheet) {
    let [x, y, z] = HUB;
    let end = y - 25.0;
    // The box in the wall that the axle comes out of.
    out.edged(EDGE, |piece| {
        piece.cuboid([x - 12.0, LOW[2] - 6.0, z - 12.0], [x + 12.0, LOW[2] + 1.0, z + 12.0], Paint('w', 0, -4));
    });
    strut(out, [x, LOW[2] - 4.0, z], [x, end - 6.0, z], 9.0, Paint('v', 0, 4));
    for s in [-1.0, 1.0] {
        strut(out, [x + s * 27.0, end, -22.0], [x + s * 3.0, end, z - 3.0], 8.0, OAK);
    }
    strut(out, [x - 23.0, end - 0.6, 8.0], [x + 23.0, end - 0.6, 8.0], 6.0, OAK);
    out.edged(EDGE, |piece| {
        piece.cuboid([x - 10.0, end - 5.0, z - 9.0], [x + 10.0, end + 5.0, z - 3.6], Paint('w', 0, 6));
    });

    // The sluice, up the river: two posts, a head beam, and the board between them.
    let gate = -64.0;
    let (near, far) = (LOW[2] - 14.0, end);
    for y in [near, far] {
        strut(out, [gate, y, -22.0], [gate, y, 44.0], 8.0, OAK);
    }
    strut(out, [gate, near + 8.0, 46.0], [gate, far - 8.0, 46.0], 9.0, Paint('w', 0, 5));
    out.edged(EDGE, |piece| {
        piece.cuboid([gate - 2.0, far + 4.0, -14.0], [gate + 2.0, near - 4.0, 20.0], Paint('w', 6, 9));
    });
    let mid = (near + far) / 2.0;
    strut(out, [gate, mid, 20.0], [gate, mid, 66.0], 5.0, Paint('v', 0, 4));
    strut(out, [gate - 13.0, mid, 58.0], [gate + 13.0, mid, 58.0], 4.0, Paint('w', 0, 6));
}

/// The wheel: two rims, the boards between them, and three beams through its hub.
pub fn wheel() -> Sheet {
    let mut out = Sheet::default();
    const MANY: usize = 12;
    const DEEP: f64 = 13.0;
    let at = |r: f64, turn: f64, y: f64| {
        let (sin, cos) = (turn / MANY as f64 * TAU).sin_cos();
        [r * cos, y, r * sin]
    };
    let rim = Paint('w', 0, 2);
    // The beams, let into the one rim's face: from the side of the wall no one sees that
    // the other has none.
    for k in 0..3 {
        let turn = f64::from(k) * 2.0 + 0.5;
        strut(&mut out, at(57.0, turn, -12.0), at(-57.0, turn, -12.0), 7.0, Paint('w', 0, -3));
    }
    for s in [-1.0, 1.0] {
        out.edged("I 1.4 crease 50", |piece| {
            for k in 0..MANY {
                let (a, b) = (k as f64, k as f64 + 1.0);
                let ring = |r: f64, y: f64| [at(r, a, s * y), at(r, b, s * y)];
                let [p, q] = ring(60.0, DEEP);
                let [u, v] = ring(47.0, DEEP);
                let [m, n] = ring(60.0, DEEP - 6.0);
                let [i, j] = ring(47.0, DEEP - 6.0);
                piece.quad([p, q, v, u], rim);
                piece.quad([p, q, n, m], Paint('w', 0, 6));
                piece.quad([u, v, j, i], Paint('w', 0, -6));
            }
        });
    }
    // The boards that the river pushes.
    for k in 0..MANY {
        let turn = k as f64 + 0.5;
        out.edged(EDGE, |piece| {
            let half = 0.055;
            let face = |by: f64, y: f64| [at(46.0, turn + by * 1.3, y), at(66.0, turn + by, y)];
            let [a, b] = face(-half, -17.0);
            let [c, d] = face(-half, 17.0);
            let [e, f] = face(half, -17.0);
            let [g, h] = face(half, 17.0);
            let paint = Paint('M', -2, 1);
            piece.quad([a, b, d, c], paint);
            piece.quad([e, f, h, g], paint);
            piece.quad([b, d, h, f], paint);
            piece.quad([a, b, f, e], paint);
            piece.quad([c, d, h, g], paint);
        });
    }
    out.edged("I 1.2 crease 50", |piece| {
        let ring = |y: f64| -> Vec<V> { (0..8).map(|k| at(11.0, f64::from(k) * 1.5, y)).collect() };
        let (p, q) = (ring(-16.0), ring(16.0));
        for k in 0..8 {
            let n = (k + 1) % 8;
            piece.quad([p[k], p[n], q[n], q[k]], Paint('v', 0, 2));
        }
        piece.fan(&p, Paint('v', 0, 4));
        piece.fan(&q, Paint('v', 0, 4));
    });
    out
}
