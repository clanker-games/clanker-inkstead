//! What a field is laid with: a tile of each crop, 60 by 60 with its middle over the
//! origin and its foot at z = 0, its rows along x. A row goes in at one end as it goes
//! out at the other and the rows lie the same to both sides of the middle, so a tile
//! meets the next one, and meets it as well when it is turned half round.
//!
//! A town has thousands of them, so each is a few planes, and what is drawn on them is
//! fine lines of the crop's own colors, few, which pale far off: in ink they would be a
//! black patch. No line is on a side of the tile, or a field would show its tiles.

use std::f64::consts::TAU;

use crate::kit::*;

/// Half of a tile.
const HALF: f64 = 30.0;

/// Where the rows are of a crop that has four.
const ROWS: [f64; 4] = [-22.5, -7.5, 7.5, 22.5];

const EARTH: Paint = Paint('w', 4, 2);
const SHOOT: Paint = Paint('g', 8, -5);
const FURROW: Nib = "u 1.2 fine";
/// The blue of the flax.
const BLOOM: Paint = Paint('A', 2, 21);
const WHEAT: Paint = Paint('h', -4, -1);
const EAR: Nib = "v 1 fine";

pub fn parts() -> Vec<(&'static str, Sheet)> {
    vec![
        ("crop_ploughed", ploughed()),
        ("crop_sprout", sprout()),
        ("crop_green", green()),
        ("crop_wheat", wheat()),
        ("crop_stubble", stubble()),
        ("crop_flax", flax()),
        ("crop_cabbage", cabbage()),
    ]
}

/// A row by the places across it, each a y and a z from its middle, between two
/// places along x.
fn row(piece: &mut Piece, [from, to]: [V; 2], across: &[P], paint: Paint) {
    let at = |end: V, [y, z]: P| [end[0], end[1] + y, end[2] + z];
    for pair in across.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        piece.quad([at(from, a), at(to, a), at(to, b), at(from, b)], paint);
    }
}

/// The ends of the rows, which are seen where a field ends. No line goes round them.
fn ends(out: &mut Sheet, middles: &[f64], across: &[P], paint: Paint) {
    out.plain(|piece| {
        for x in [-HALF, HALF] {
            for &y in middles {
                let face: Vec<V> = across.iter().map(|p| [x, y + p[0], p[1]]).collect();
                piece.fan(&face, paint);
            }
        }
    });
}

fn ploughed() -> Sheet {
    let mut out = Sheet::default();
    const ROWS: usize = 5;
    let wide = HALF * 2.0 / ROWS as f64;
    let middle = |k: usize| -HALF + wide * (k as f64 + 0.5);
    let bend = [1.5, -1.3, 1.2, -1.5, 1.1];
    out.plain(|piece| {
        // The furrows are straight, and the crest between them is not.
        for (k, bend) in bend.into_iter().enumerate() {
            let y = middle(k);
            for s in [-1.0, 1.0] {
                let foot = |x: f64| [x, y + s * wide / 2.0, 0.6];
                let (a, b, c) = ([-HALF, y, 5.0], [0.0, y + bend, 4.4], [HALF, y, 5.0]);
                piece.quad([foot(-HALF), foot(0.0), b, a], EARTH);
                piece.quad([foot(0.0), foot(HALF), c, b], EARTH);
            }
        }
    });
    for (k, bend) in bend.into_iter().enumerate() {
        let y = middle(k);
        out.line(&[[-HALF, y, 5.2], [0.0, y + bend, 4.6], [HALF, y, 5.2]], FURROW);
    }
    out
}

/// Bare earth between rows, which covers the tile.
fn earth(out: &mut Sheet, paint: Paint) {
    out.plain(|piece| piece.level([-HALF, -HALF, 0.0], [HALF, HALF, 0.0], 0.6, paint));
}

fn sprout() -> Sheet {
    let mut out = Sheet::default();
    let earth = Paint(EARTH.0, EARTH.1 + 2, EARTH.2 + 7);
    out.plain(|piece| {
        for y in ROWS {
            let across = [[-7.5, 0.6], [0.0, 4.0], [7.5, 0.6]];
            row(piece, [[-HALF, y, 0.0], [HALF, y, 0.0]], &across, earth);
        }
    });
    for y in ROWS {
        out.line(&[[-HALF, y, 4.2], [HALF, y, 4.2]], "v 1 fine");
    }
    // Two leaves each that fall to both sides, not quite in line.
    let mut rng = Rng(311);
    out.plain(|piece| {
        for (k, y) in ROWS.into_iter().enumerate() {
            for column in 0..4 {
                let x = -22.5 + 15.0 * f64::from(column) + [0.6, -0.6][k % 2] + rng.range(-0.8, 0.8);
                let y = y + rng.range(-0.8, 0.8);
                let (way, high) = (rng.range(-1.6, 1.6), rng.range(8.0, 10.0));
                for s in [-1.0, 1.0] {
                    piece.tri([[x, y - 3.8, 3.4], [x, y + 3.8, 3.4], [x + s * 6.6, y + s * way, high]], SHOOT);
                }
            }
        }
    });
    out
}

/// The rows of a crop that stands: three of them, half as wide at the foot as this.
const STANDS: [f64; 3] = [-20.0, 0.0, 20.0];
const FOOT: f64 = 7.6;
const PARTS: [f64; 5] = [-9.0, 7.0, 11.0, -3.0, -12.0];

/// Rows of leaves with the earth between them: a ridge that goes from side to side and up
/// and down by `crest`, each a y and a z, the first and the last of which are alike. The
/// faces to both sides of it are of two washes by turns, as leaves in the light and not.
fn leafy(out: &mut Sheet, crest: [&[P]; 3], [light, dark]: [Paint; 2]) {
    earth(out, Paint(EARTH.0, EARTH.1, EARTH.2 - 6));
    out.plain(|piece| {
        for (row, (y, crest)) in STANDS.into_iter().zip(crest).enumerate() {
            let last = crest.len() - 1;
            for (side, s) in [-1.0, 1.0].into_iter().enumerate() {
                // The leaves part from a place on the ground that is not the same in each
                // row, or a field has a stripe across its rows at every tile.
                let feet = [-HALF, PARTS[(row * 2 + side) % 5], HALF].map(|x| [x, y + s * FOOT, 0.6]);
                let near = |k: usize| {
                    let x = on_crest(y, crest, k)[0] + HALF / last as f64;
                    let far = |i: &usize| (feet[*i][0] - x).abs();
                    (0..3).min_by(|a, b| far(a).total_cmp(&far(b))).expect("three")
                };
                for k in 0..last {
                    let paint = if (k + row + side) % 2 == 0 { light } else { dark };
                    piece.tri([feet[near(k)], on_crest(y, crest, k), on_crest(y, crest, k + 1)], paint);
                    if k > 0 && near(k) != near(k - 1) {
                        piece.tri([feet[near(k - 1)], feet[near(k)], on_crest(y, crest, k)], dark);
                    }
                }
            }
        }
    });
    ends(out, &STANDS, &[[-FOOT, 0.6], crest[0][0], [FOOT, 0.6]], dark);
}

fn on_crest(y: f64, crest: &[P], k: usize) -> V {
    let [aside, z] = crest[k];
    [-HALF + HALF * 2.0 * k as f64 / (crest.len() - 1) as f64, y + aside, z]
}

fn green() -> Sheet {
    let mut out = Sheet::default();
    let crest: [[P; 7]; 3] = [
        [[0.0, 12.0], [-2.6, 14.5], [2.2, 9.5], [-1.6, 13.5], [2.8, 14.5], [-1.0, 9.0], [0.0, 12.0]],
        [[0.0, 12.0], [2.4, 9.0], [-2.0, 14.0], [2.8, 12.0], [-2.4, 9.5], [1.8, 14.5], [0.0, 12.0]],
        [[0.0, 12.0], [-1.8, 14.0], [2.6, 13.0], [-2.8, 9.0], [1.4, 14.5], [-2.4, 10.0], [0.0, 12.0]],
    ];
    leafy(&mut out, crest.each_ref().map(|row| row.as_slice()), [Paint('g', -2, 1), Paint('f', 4, 6)]);
    for (y, crest) in STANDS.into_iter().zip(&crest) {
        let line: Vec<V> = (0..7).map(|k| add(on_crest(y, crest, k), [0.0, 0.0, 0.3])).collect();
        out.line(&line, "e 1 fine");
    }
    out
}

/// The tops of the wheat in a row, along x: how high, and how far aside.
const EARS: [[P; 7]; 3] = [
    [[22.0, 0.0], [26.0, 1.0], [19.5, -1.0], [25.0, 1.5], [20.0, 0.0], [26.0, -1.5], [22.0, 0.0]],
    [[22.0, 0.0], [18.5, 1.0], [25.5, -1.0], [20.5, 0.5], [26.0, 1.5], [21.0, -0.5], [22.0, 0.0]],
    [[22.0, 0.0], [25.5, -1.5], [21.0, 0.0], [18.5, 1.0], [24.5, -1.0], [20.0, 1.0], [22.0, 0.0]],
];

fn wheat() -> Sheet {
    let mut out = Sheet::default();
    const LOW: f64 = 15.0;
    let crest = |row: usize, k: usize| {
        let [z, off] = EARS[row][k];
        // The ears are not at even steps either.
        let along = [0.0, 1.5, -1.0, 1.0, -1.5, 1.0, 0.0][k];
        [-HALF + 10.0 * k as f64 + along, -20.0 + 20.0 * row as f64 + off, z]
    };
    out.plain(|piece| {
        for row in 0..3 {
            for s in [-1.0, 1.0] {
                let y = -20.0 + 20.0 * row as f64 + s * 10.0;
                let (a, b) = ([-HALF, y, LOW], [HALF, y, LOW]);
                for k in 0..6 {
                    let foot = if k < 3 { a } else { b };
                    piece.tri([foot, crest(row, k), crest(row, k + 1)], WHEAT);
                }
                piece.tri([a, b, crest(row, 3)], WHEAT);
            }
        }
        for s in [-HALF, HALF] {
            piece.quad([[-HALF, s, 0.0], [HALF, s, 0.0], [HALF, s, LOW], [-HALF, s, LOW]], WHEAT);
            piece.quad([[s, -HALF, 0.0], [s, HALF, 0.0], [s, HALF, LOW], [s, -HALF, LOW]], WHEAT);
            for row in 0..3 {
                let y = -20.0 + 20.0 * f64::from(row);
                piece.tri([[s, y - 10.0, LOW], [s, y + 10.0, LOW], [s, y, 22.0]], WHEAT);
            }
        }
    });
    for row in 0..3 {
        let line: Vec<V> = (0..7).map(|k| add(crest(row, k), [0.0, 0.0, 0.3])).collect();
        out.line(&line, EAR);
    }
    out
}

fn stubble() -> Sheet {
    let mut out = Sheet::default();
    let ground = Paint('k', 0, 2);
    out.plain(|piece| {
        for y in ROWS {
            let across = [[-7.5, 0.6], [0.0, 2.4], [7.5, 0.6]];
            row(piece, [[-HALF, y, 0.0], [HALF, y, 0.0]], &across, ground);
        }
    });
    // The feet of the straw, cut on the slant, and what the rake has left lying.
    let mut rng = Rng(97);
    out.plain(|piece| {
        for (k, y) in ROWS.into_iter().enumerate() {
            for column in 0..5 {
                let x = -24.0 + 12.0 * f64::from(column) + [2.0, -2.0][k % 2] + rng.range(-1.2, 1.2);
                let y = y + [3.7, -3.7][(k + column as usize) % 2] + rng.range(-0.8, 0.8);
                let lean = rng.range(-2.0, 2.0);
                piece.tri(
                    [[x - 2.6, y - 1.0, 1.6], [x + 2.6, y + 1.0, 1.6], [x + lean, y, rng.range(7.0, 9.0)]],
                    Paint('j', 0, 4),
                );
            }
        }
    });
    for y in ROWS {
        out.line(&[[-HALF, y, 2.7], [HALF, y, 2.7]], "j 1.1 fine");
    }
    out
}

fn flax() -> Sheet {
    let mut out = Sheet::default();
    let crest: [[P; 5]; 3] = [
        [[0.0, 13.0], [-2.4, 15.5], [2.0, 11.0], [-1.4, 14.5], [0.0, 13.0]],
        [[0.0, 13.0], [2.2, 11.5], [-2.2, 15.0], [1.8, 12.0], [0.0, 13.0]],
        [[0.0, 13.0], [-1.2, 14.5], [2.4, 14.0], [-2.4, 11.0], [0.0, 13.0]],
    ];
    leafy(&mut out, crest.each_ref().map(|row| row.as_slice()), [Paint('g', 10, 3), Paint('g', 14, -5)]);
    // Flowers along the ridge at even steps, that no gap is seen where tiles meet, and
    // larger than life: they are what tells it from any other green.
    let mut rng = Rng(54);
    out.plain(|piece| {
        for ((y, crest), off) in STANDS.into_iter().zip(&crest).zip([-4.0, 3.0, 0.0]) {
            for k in 0..3 {
                let x = -20.0 + 20.0 * f64::from(k) + off + rng.range(-1.5, 1.5);
                let t = (x + HALF) / HALF * 2.0;
                let (p, q) = (on_crest(y, crest, t as usize), on_crest(y, crest, t as usize + 1));
                let [_, y, z] = add(mul(p, 1.0 - t.fract()), mul(q, t.fract()));
                let (z, r) = (z + rng.range(2.0, 3.4), rng.range(5.2, 5.9));
                // Each is turned to the sun as it likes.
                let (u, v) = (rng.range(-1.6, 1.6), rng.range(-1.6, 1.6));
                piece.quad([[x - r, y, z - u], [x, y + r, z - v], [x + r, y, z + u], [x, y - r, z + v]], BLOOM);
            }
        }
    });
    out
}

fn cabbage() -> Sheet {
    let mut out = Sheet::default();
    earth(&mut out, Paint(EARTH.0, EARTH.1, EARTH.2 + 2));
    let mut rng = Rng(1201);
    for k in 0..9 {
        let x = -20.0 + 20.0 * f64::from(k % 3) + rng.range(-0.8, 0.8);
        let y = -20.0 + 20.0 * f64::from(k / 3) + rng.range(-0.8, 0.8);
        let turn = rng.range(0.0, TAU);
        let ring = |many: usize, r: f64, z: f64| -> Vec<V> {
            (0..many)
                .map(|k| {
                    let (sin, cos) = (turn + k as f64 / many as f64 * TAU).sin_cos();
                    [x + r * cos, y + r * sin, z]
                })
                .collect()
        };
        let hue = rng.range(-4.0, 5.0) as i32;
        // The points of three wide leaves of dark green, and the head in them.
        out.plain(|piece| piece.fan(&ring(3, 13.0, 2.6), Paint('f', hue, 5)));
        out.piece(Some(("outline", "f 1.2 fine")), |piece| {
            let foot = ring(5, 7.6, 1.6);
            for k in 0..5 {
                piece.tri([foot[k], foot[(k + 1) % 5], [x, y, 9.5]], Paint('G', hue + 2, 5));
            }
        });
    }
    out
}
