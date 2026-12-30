//! The well: a ring of eight stones on a floor of flags, two oak posts on it that
//! carry a little roof of tiles, the winch between them with its rope and its bucket
//! in the air, and another bucket that waits.

use std::f64::consts::{FRAC_PI_4, FRAC_PI_8, TAU};

use crate::barn::strut;
use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "well";

/// The ring: how far its faces are from the middle, to the stone, to the slab that
/// covers it and to the hole, and how high the stone and the slab go.
const STONE: f64 = 33.0;
const SLAB: f64 = 37.0;
const HOLE: f64 = 24.0;
const RING: f64 = 29.0;
const TOP: f64 = 36.0;
/// Where the water is, and the floor of flags round it all.
const WATER: f64 = 15.0;
const FLOOR: f64 = 3.0;

/// The posts: their middle, half of them each way, and the plate they carry.
const POST: f64 = 37.0;
const HALF: P = [5.0, 5.5];
const PLATE: f64 = 98.0;
/// The middle of the winch.
const WINCH: f64 = 73.0;

/// The roof: half its length, how far down its slope goes to each side, the height of
/// its ridge, how steep it is, how thick, and how far it sags.
const LONG: f64 = 53.0;
const OUT: f64 = 41.0;
const RIDGE: f64 = 146.0;
const PITCH: f64 = 1.16;
const THICK: f64 = 5.0;
const DIP: f64 = 3.0;
/// How far up the slope the tiles end that cap the ridge.
const CAP: f64 = 0.89;
const TILE: Paint = Paint('B', 0, 8);

const OAK: Paint = Paint('w', 0, 0);
const PALE: Paint = Paint('w', 0, 9);
const HOOP: Paint = Paint('u', 0, 0);
/// The iron of the crank, lighter than the ink round it.
const IRON: Paint = Paint('2', 0, -4);

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(4127));

    flags(&mut it.rest, &mut hand);
    ring(&mut it);
    let out = &mut it.rest;
    for s in [-1.0, 1.0] {
        post(out, s);
    }
    winch(out);
    bucket(out, [0.0, 7.5, 40.0], 9.5, false);
    bucket(out, [-34.0, 35.0, FLOOR], 9.5, true);

    // It leans about its plate, so that the roof keeps its middle over the origin and
    // what lies on its one slope lies on the other, half round.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| [x + (z - PLATE) * 0.022, y - (z - PLATE) * 0.01, z]);
    }
    roof(&mut it, &mut hand);
    it
}

/// A corner of eight, by how far the faces between them are from the middle.
fn corner(k: usize, face: f64, z: f64) -> V {
    let (sin, cos) = ((k % 8) as f64 * FRAC_PI_4 + FRAC_PI_8).sin_cos();
    let r = face / FRAC_PI_8.cos();
    [r * cos, r * sin, z]
}

/// The floor of flags, squarer than a ring, and the joints between them.
fn flags(out: &mut Sheet, hand: &mut Hand) {
    let many = 16;
    let rim: Vec<P> = (0..many)
        .map(|k| {
            let (sin, cos) = (f64::from(k) / f64::from(many) * TAU).sin_cos();
            let square = 1.0 / (cos.powi(4) + sin.powi(4)).powf(0.25);
            let r = 50.5 * square + hand.0.range(-1.5, 1.0);
            [r * cos, r * sin]
        })
        .collect();
    let at = |k: usize, z: f64| [rim[k % rim.len()][0], rim[k % rim.len()][1], z];
    let paint = Paint('4', 0, -3);
    out.edged("I 1.6 crease 50", |piece| {
        for k in 0..rim.len() {
            piece.quad(
                [at(k, 0.0), at(k + 1, 0.0), at(k + 1, FLOOR), at(k, FLOOR)],
                paint,
            );
        }
        piece.fan(&(0..rim.len()).map(|k| at(k, FLOOR)).collect::<Vec<V>>(), paint);
    });
    for k in (0..rim.len()).step_by(2) {
        let to = rim[k];
        let l = to[0].hypot(to[1]);
        let from = to.map(|v| v / l * (STONE + 2.0));
        let off = hand.0.range(-3.0, 3.0);
        let bend = [
            (from[0] + to[0]) / 2.0 - to[1] / l * off,
            (from[1] + to[1]) / 2.0 + to[0] / l * off,
        ];
        let end = to.map(|v| v * 0.97);
        out.line(
            &[from, bend, end].map(|p| [p[0], p[1], FLOOR + 0.3]),
            "2 1.3 fine",
        );
    }
    // Every second flag is two, one before the other.
    for k in (1..rim.len()).step_by(4) {
        let on = |k: usize, t: f64| {
            let to = rim[k % rim.len()];
            let l = to[0].hypot(to[1]);
            let r = (STONE + 2.0) * (1.0 - t) + l * t;
            [to[0] / l * r, to[1] / l * r, FLOOR + 0.3]
        };
        out.line(&[on(k - 1, 0.5), on(k, 0.42), on(k + 1, 0.55)], "2 1.3 fine");
    }
}

/// The ring of stones, the slab on it, and the water.
fn ring(it: &mut House) {
    let stone = Paint('s', 0, -2);
    it.base.edged("I 1.4", |piece| {
        for k in 0..8 {
            piece.quad(
                [
                    corner(k, STONE, FLOOR),
                    corner(k + 1, STONE, FLOOR),
                    corner(k + 1, STONE, RING + 2.0),
                    corner(k, STONE, RING + 2.0),
                ],
                stone,
            );
        }
    });
    // Three courses to a face and a joint in each, moved at every second face.
    for k in 0..8 {
        let on = |t: f64, z: f64| {
            let (a, b) = (corner(k, STONE + 0.3, z), corner(k + 1, STONE + 0.3, z));
            add(mul(a, 1.0 - t), mul(b, t))
        };
        let off = if k % 2 == 0 { 0.0 } else { 0.12 };
        for (z, high, t) in [(FLOOR, 9.0, 0.36), (12.0, 9.0, 0.7), (21.0, 7.5, 0.3)] {
            if z > FLOOR {
                it.base.line(&[on(0.04, z), on(0.5, z + 0.8 - off * 9.0), on(0.96, z)], "2 1.2 fine");
            }
            it.base.line(&[on(t + off, z + 1.0), on(t + off + 0.02, z + high - 1.0)], "2 1.2 fine");
        }
    }
    let out = &mut it.rest;
    out.edged("I 1.6", |piece| {
        let slab = Paint('4', 0, 0);
        for k in 0..8 {
            let at = |face: f64, z: f64| [corner(k, face, z), corner(k + 1, face, z)];
            let mut strip = |[a, b]: [V; 2], [c, d]: [V; 2], paint| piece.quad([a, b, d, c], paint);
            strip(at(STONE - 1.0, RING), at(SLAB, RING), slab);
            strip(at(SLAB, RING), at(SLAB, TOP), slab);
            strip(at(SLAB, TOP), at(HOLE, TOP), slab);
            strip(at(HOLE, TOP), at(HOLE, WATER), Paint('2', 0, -10));
        }
    });
    // The joints of the slab, one to a corner.
    for k in 0..8 {
        out.line(&[corner(k, HOLE + 1.5, TOP), corner(k, SLAB - 1.5, TOP)], "2 1.2 fine");
    }
    out.plain(|piece| {
        let water: Vec<V> = (0..8).map(|k| corner(k, HOLE, WATER)).collect();
        piece.fan(&water, Paint('B', 0, -4));
    });
}

/// A post on one side, with the beam across it that the roof lies on, its braces, and
/// the boards of the gable.
fn post(out: &mut Sheet, s: f64) {
    let [w, d] = HALF;
    out.edged(EDGE, |piece| {
        piece.walls([s * POST - w, -d, FLOOR], [s * POST + w, d, PLATE - 3.0], OAK);
    });
    // Where it goes through the slab.
    let on = |x: f64, y: f64, z: f64| [s * x, y, z];
    for y in [-d, d] {
        out.line(
            &[on(SLAB, y, RING), on(SLAB, y, TOP), on(POST - w, y, TOP)],
            EDGE,
        );
    }
    out.line(&[on(POST - w, -d, TOP), on(POST - w, d, TOP)], EDGE);
    let deep = OUT - 9.0;
    strut(
        out,
        [s * POST, -deep, PLATE + 1.0],
        [s * POST, deep, PLATE + 1.0],
        8.0,
        Paint('w', 0, -4),
    );
    for y in [-1.0, 1.0] {
        strut(
            out,
            [s * POST, y * 3.0, PLATE - 24.0],
            [s * POST, y * 22.0, PLATE - 2.0],
            5.5,
            OAK,
        );
    }
    let x = s * (POST + 2.0);
    out.edged(EDGE, |piece| {
        // Its foot is well inside the beam, so that the beam's edge is the one line there.
        let (half, foot) = (OUT - 9.3, PLATE + 2.0);
        let peak = foot + half * PITCH;
        piece.tri([[x, -half, foot], [x, half, foot], [x, 0.0, peak]], PALE);
    });
    for y in [-14.0, -4.5, 5.0, 14.5_f64] {
        let high = PLATE + 4.0 + (OUT - 13.0 - y.abs()) * PITCH;
        out.line(
            &[[x + s * 0.3, y, PLATE + 6.0], [x + s * 0.3, y, high]],
            "v 1 fine",
        );
    }
}

/// A round bar along x.
fn log(piece: &mut Piece, [from, to]: P, r: f64, paint: Paint) {
    let at = |x: f64, k: usize| {
        let (sin, cos) = (k as f64 * FRAC_PI_4 + FRAC_PI_8).sin_cos();
        [x, r * cos, WINCH + r * sin]
    };
    for k in 0..8 {
        piece.quad([at(from, k), at(to, k), at(to, k + 1), at(from, k + 1)], paint);
    }
    for x in [from, to] {
        piece.fan(&(0..8).map(|k| at(x, k)).collect::<Vec<V>>(), paint);
    }
}

fn winch(out: &mut Sheet) {
    let inner = POST - HALF[0];
    out.edged("I 1.1 crease 50", |piece| log(piece, [-inner, inner], 5.5, PALE));
    out.edged("I 1.1 crease 50", |piece| log(piece, [-10.0, 10.0], 8.0, Paint('k', 0, 0)));
    // The turns of the rope, over the top of it and down its front.
    for x in [-6.0, -2.0, 2.0, 6.0] {
        let turn = |k: usize| {
            let (sin, cos) = (k as f64 * FRAC_PI_4 + FRAC_PI_8).sin_cos();
            [x, 8.2 * cos, WINCH + 8.2 * sin]
        };
        out.line(&[7, 0, 1, 2, 3].map(turn), "v 1 fine");
    }
    out.line(&[[0.0, 8.4, WINCH], [0.0, 7.5, 66.0]], "v 2.4");
    // The crank, on the outside of a post.
    let x = POST + HALF[0];
    let arm = [x + 4.0, 11.0, WINCH - 9.0];
    strut(out, [x, 0.0, WINCH], [x + 5.5, 0.0, WINCH], 4.0, IRON);
    strut(out, [x + 4.0, 0.0, WINCH + 1.0], arm, 3.4, IRON);
    strut(out, arm, [x + 13.0, 11.0, WINCH - 9.0], 4.0, PALE);
}

/// A bucket by the middle of its foot, `r` from its middle to its rim. One that `waits`
/// is full and its handle lies down; the other hangs by its own.
fn bucket(out: &mut Sheet, at: V, r: f64, waits: bool) {
    let high = 16.0;
    let ring = |z: f64, more: f64| -> Vec<V> {
        let r = r * (0.8 + 0.2 * z / high) + more;
        (0..8)
            .map(|k| {
                let (sin, cos) = (k as f64 * FRAC_PI_4 + FRAC_PI_8).sin_cos();
                add(at, [r * cos, r * sin, z])
            })
            .collect()
    };
    let round = |piece: &mut Piece, a: &[V], b: &[V], paint| {
        for k in 0..8 {
            let n = (k + 1) % 8;
            piece.quad([a[k], a[n], b[n], b[k]], paint);
        }
    };
    out.edged("I 1.3 crease 50", |piece| {
        round(piece, &ring(0.0, 0.0), &ring(high, 0.0), PALE);
        piece.fan(&ring(high, 0.0), PALE);
        if !waits {
            piece.fan(&ring(0.0, 0.0), PALE);
        }
    });
    out.plain(|piece| {
        for z in [3.0, 10.5] {
            round(piece, &ring(z, 0.4), &ring(z + 2.6, 0.4), HOOP);
        }
        let inside: Vec<V> = ring(high, -2.0).iter().map(|p| add(*p, [0.0, 0.0, 0.4])).collect();
        piece.fan(&inside, if waits { Paint('b', 0, 0) } else { HOOP });
    });
    let bow = [(-1.0, 0.0), (-0.75, 0.7), (0.0, 1.0), (0.75, 0.7), (1.0, 0.0)];
    let handle = bow.map(|(x, up)| {
        let [y, z] = if waits { [up * 9.0, 0.8 + up * 3.0] } else { [0.0, up * 10.0] };
        add(at, [x * r * 0.92, y, high + z])
    });
    out.line(&handle, "I 1.4");
}

/// The roof, its middle over the origin, and the tiles on its front slope.
fn roof(it: &mut House, hand: &mut Hand) {
    let out = unit([0.0, PITCH, 1.0]);
    // As the houses have it: the side, along the ridge, up from the eave, and over it.
    let slope = move |s: f64, a: f64, t: f64, h: f64| {
        let far = (a / LONG).abs().min(1.0);
        let z = RIDGE - DIP * t * (1.0 - far) - OUT * (1.0 - t) * PITCH;
        if h < 0.0 && t == 1.0 {
            return [a, 0.0, z + h / out[2]];
        }
        [a, s * (OUT * (1.0 - t) + out[1] * h), z + out[2] * h]
    };
    it.rest.edged("I 1.7", |piece| {
        for s in [-1.0, 1.0] {
            for (p, q) in [(-LONG * s, 0.0), (0.0, LONG * s)] {
                let strip = |t: f64, u: f64, h: f64, i: f64| {
                    [slope(s, p, t, h), slope(s, q, t, h), slope(s, q, u, i), slope(s, p, u, i)]
                };
                piece.quad(strip(0.0, 1.0, 0.0, 0.0), TILE);
                piece.quad(strip(0.0, 0.0, 0.0, -THICK), Paint(TILE.0, TILE.1, TILE.2 - 12));
                piece.quad(strip(0.0, 1.0, -THICK, -THICK), Paint('u', 0, 0));
            }
            for a in [-LONG, LONG] {
                let end = [(0.0, 0.0), (1.0, 0.0), (1.0, -THICK), (0.0, -THICK)];
                piece.quad(end.map(|(t, h)| slope(s, a, t, h)), Paint('w', 0, 5));
            }
        }
    });
    let length = OUT * (1.0 + PITCH * PITCH).sqrt();
    let rng = &mut hand.0;
    courses((-LONG, LONG), length, [21.0, 16.0], |row, rows, joints| {
        let mut one = Piece::default();
        for pair in joints.windows(2) {
            let (a, wide) = (pair[0], pair[1] - pair[0]);
            let low = rng.range(-0.05, 0.05);
            let at = |x: f64, y: f64| {
                let t = (row as f64 + y) / rows;
                // Under the cap: a wash on the ridge would lie over its line.
                slope(FRONT, a + wide * x, t.clamp(0.0, CAP - 0.02), OVER)
            };
            let foot = [at(0.0, 0.24), at(0.15, low - 0.08), at(0.5, low - 0.2), at(0.85, low - 0.08), at(1.0, 0.24)];
            if row > 0 {
                if rng.f() < 0.2 {
                    let mut whole = foot.to_vec();
                    whole.extend([at(0.9, 0.92), at(0.1, 0.92)]);
                    one.fan(&whole, Paint(TILE.0, TILE.1, TILE.2 + if rng.f() < 0.6 { -7 } else { 7 }));
                }
                one.lines.extend(foot.windows(2).map(|p| (p[0], p[1], "B 1.3 fine")));
            } else if a > -LONG + SHORT {
                one.lines.push((at(0.0, 0.9), at(0.0, 0.3), "B 1.3 fine"));
            }
        }
        it.skin.0.push(one);
    });
    // The foot of the tiles that cap the ridge.
    let along = [-1.0, 0.0, 1.0].map(|k| slope(FRONT, k * (LONG - SHORT), CAP, OVER));
    it.skin.line(&along, "I 1 fine");
}
