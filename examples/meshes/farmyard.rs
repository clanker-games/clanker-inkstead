//! What stands in the fields and round them: a shock of sheaves, a hedge and a gate by
//! the length, a scarecrow and a cart of hay.

use std::f64::consts::TAU;

use crate::barn::strut;
use crate::houses::{Hand, LIFT};
use crate::kit::*;
use crate::parts::{bar, mound};

const HAY: Paint = Paint('h', 0, 0);
const EARS: Paint = Paint('k', 0, 0);
const WOOD: Paint = Paint('w', 0, 0);
const PLANK: Paint = Paint('w', 0, 6);
const OLD: Paint = Paint('v', 0, 2);

pub fn parts() -> Vec<(&'static str, Sheet)> {
    vec![
        ("shock", shock()),
        ("hedge", hedge()),
        ("gate", gate()),
        ("scarecrow", scarecrow()),
        ("haycart", haycart()),
    ]
}

/// Five sheaves stood together, their ears up, each bound under them.
fn shock() -> Sheet {
    let mut out = Sheet::default();
    let mut rng = Rng(515);
    const SIDES: usize = 5;
    for k in 0..5 {
        let turn = (k as f64 + 0.3) / 5.0 * TAU + rng.range(-0.12, 0.12);
        let way = [turn.cos(), turn.sin()];
        let size = rng.range(0.94, 1.02);
        // It leans in at its foot and its ears fall out again.
        let ring = |far: f64, r: f64, z: f64| -> Vec<V> {
            (0..SIDES)
                .map(|i| {
                    let (sin, cos) = (turn + (i as f64 + 0.5) / SIDES as f64 * TAU).sin_cos();
                    [way[0] * far + r * cos, way[1] * far + r * sin, z * size]
                })
                .collect()
        };
        let rings = [ring(11.0, 7.6, 0.0), ring(5.4, 4.2, 23.0), ring(8.2, 6.0, 32.5)];
        let tip = [way[0] * 7.4, way[1] * 7.4, 37.5 * size];
        out.piece(Some(("outline", "I 1.2")), |piece| {
            for (pair, paint) in rings.windows(2).zip([HAY, EARS]) {
                for i in 0..SIDES {
                    let n = (i + 1) % SIDES;
                    piece.quad([pair[0][i], pair[0][n], pair[1][n], pair[1][i]], paint);
                }
            }
            for i in 0..SIDES {
                piece.tri([rings[2][i], rings[2][(i + 1) % SIDES], tip], EARS);
            }
        });
        // The band, on the side that is seen, and the straw over and under it.
        let out_by = |p: V, by: f64| add(p, [way[0] * by, way[1] * by, 0.0]);
        let band: Vec<V> = [SIDES - 2, SIDES - 1, 0, 1].iter().map(|&i| out_by(rings[1][i], 0.6)).collect();
        out.line(&band, "r 2 fine");
        for i in [SIDES - 1, 0] {
            let at = |t: f64| out_by(add(mul(rings[0][i], 1.0 - t), mul(rings[1][i], t)), 0.5);
            out.line(&[at(0.1), at(rng.range(0.6, 0.85))], "v 1 fine");
        }
        // The ears, from the middle of its top and out over the rim.
        for i in [SIDES - 2, SIDES - 1, 0, 1] {
            let rim = add(rings[2][i], [0.0, 0.0, 0.5]);
            let mid = add(mul(add(rim, tip), 0.5), [0.0, 0.0, 0.4]);
            let away = add(rim, mul(tip, -1.0));
            out.line(&[mid, rim, add(rim, [away[0] * 0.35, away[1] * 0.35, rng.range(1.0, 3.5)])], "w 1.1 fine");
        }
    }
    out
}

/// A length of hedge along x: a row of clumps as the trees have them, as far from one to
/// the next as from the last to the first of the next length, so no seam is seen.
fn hedge() -> Sheet {
    let mut out = Sheet::default();
    const SIDES: usize = 6;
    let clumps = [
        (-22.0, 0.6, 1.0, 14.5, Paint('f', 4, 6)),
        (-7.5, -1.0, 1.06, 16.5, Paint('f', 8, 9)),
        (7.0, 0.9, 0.92, 13.2, Paint('f', 2, 4)),
        (22.5, -0.6, 1.04, 15.6, Paint('f', 7, 8)),
    ];
    for (k, (x, y, size, high, leaf)) in clumps.into_iter().enumerate() {
        let at = |r: f64, z: f64, turn: f64| {
            let (sin, cos) = ((turn + 0.25 * k as f64) / SIDES as f64 * TAU).sin_cos();
            [x + 12.0 * size * r * cos, y + 8.8 * size * r * sin, high * z]
        };
        out.piece(Some(("outline", "e 1.6 part")), |piece| {
            let rings = [[0.86, 0.0], [1.0, 0.42], [0.66, 0.84]];
            for i in 0..SIDES {
                let (a, b) = (i as f64, i as f64 + 1.0);
                for pair in rings.windows(2) {
                    let [[r, z], [s, w]] = [pair[0], pair[1]];
                    piece.quad([at(r, z, a), at(r, z, b), at(s, w, b), at(s, w, a)], leaf);
                }
                piece.tri([at(0.66, 0.84, a), at(0.66, 0.84, b), at(0.0, 1.0, 0.0)], leaf);
            }
        });
        // A leaf to its front, one to its back and one on top, as curls.
        for (turn, r, z) in [(1.4, 0.9, 0.62), (4.4, 0.9, 0.62), (0.2 + 1.3 * k as f64, 0.44, 0.94)] {
            let over = |r: f64, z: f64, turn: f64| {
                let p = at(r, z, turn - 0.25 * k as f64);
                add(p, [0.0, (p[1] - y).signum() * 0.8, 0.9])
            };
            out.line(&[over(r, z - 0.08, turn - 0.24), over(r - 0.05, z + 0.06, turn), over(r, z - 0.1, turn + 0.22)], "e 1.2 fine");
        }
    }
    out
}

/// A gate of five bars between two posts, along x.
fn gate() -> Sheet {
    let mut out = Sheet::default();
    for (x, high, lean) in [(-26.5, 27.0, -0.8), (26.5, 25.0, 1.0)] {
        out.edged(EDGE, |piece| {
            bar(piece, [x, 0.0, 0.0], [x + lean, 0.0, high], 6.6, OLD);
        });
    }
    let bars = [[4.5, 5.0], [9.6, 9.8], [14.6, 14.4], [20.6, 19.4]];
    for (k, [a, b]) in bars.into_iter().enumerate() {
        let thick = if k == 3 { 3.6 } else { 2.6 };
        out.edged("I 0.9 fine", |piece| {
            bar(piece, [-24.0, 0.6, a], [24.0, 0.6, b], thick, PLANK);
        });
    }
    out.edged("I 0.9 fine", |piece| {
        bar(piece, [-21.0, 2.8, 4.0], [20.0, 2.8, 19.6], 2.6, WOOD);
    });
    for x in [-20.6, 21.0] {
        out.edged("I 0.9 fine", |piece| bar(piece, [x, 3.0, 3.0], [x, 3.0, 22.0], 3.0, WOOD));
    }
    out
}

/// An old coat on two sticks, with a sack for a head.
fn scarecrow() -> Sheet {
    let mut out = Sheet::default();
    let coat = Paint('r', 0, 5);
    let arm = |x: f64| [x, 0.0, 45.0 + x * 0.09];
    out.edged(EDGE, |piece| bar(piece, [0.0, 0.0, 0.0], [0.0, 0.0, 54.0], 3.8, OLD));
    out.edged(EDGE, |piece| bar(piece, arm(-31.0), arm(31.0), 3.0, OLD));
    // The skirt of the coat, wider at its hem, which is torn.
    let front = [
        [-7.0, 47.0],
        [7.5, 48.0],
        [9.0, 34.0],
        [13.0, 17.0],
        [7.5, 20.0],
        [3.0, 14.5],
        [-2.0, 19.0],
        [-7.0, 14.0],
        [-12.5, 18.0],
        [-8.5, 34.0],
    ];
    let deep = |z: f64| 4.6 + (48.0 - z) * 0.09;
    out.edged("I 1.3", |piece| {
        // From the middle, which sees all of them.
        for s in [-1.0, 1.0] {
            let at = |[x, z]: P| [x, s * deep(z), z];
            for k in 0..front.len() {
                piece.tri([at([0.0, 32.0]), at(front[k]), at(front[(k + 1) % front.len()])], coat);
            }
        }
        for k in 0..front.len() {
            let [p, q] = [front[k], front[(k + 1) % front.len()]];
            let at = |[x, z]: P, s: f64| [x, s * deep(z), z];
            // The hem is open.
            if p[1].min(q[1]) > 16.5 && p[1].max(q[1]) > 21.0 || k == 2 || k == 8 || k == 7 {
                piece.quad([at(p, -1.0), at(q, -1.0), at(q, 1.0), at(p, 1.0)], coat);
            }
        }
    });
    for s in [-1.0, 1.0] {
        // A sleeve that hangs from the arm, and straw out of its end.
        let (a, b) = (arm(s * 5.0), arm(s * 24.0));
        out.edged("I 1.3", |piece| {
            let ring = |p: V, up: f64, down: f64, half: f64| {
                [
                    add(p, [0.0, -half, up]),
                    add(p, [0.0, half, up]),
                    add(p, [s * -1.5, half, -down]),
                    add(p, [s * -1.5, -half, -down]),
                ]
            };
            let (p, q) = (ring(a, 3.0, 7.0, 3.4), ring(b, 3.2, 9.5, 3.8));
            for k in 0..4 {
                let n = (k + 1) % 4;
                piece.quad([p[k], p[n], q[n], q[k]], Paint('r', 0, 1));
            }
            piece.quad(q, Paint('u', 0, 0));
        });
        for (x, z) in [(9.0, 3.5), (10.5, -0.5), (9.0, -5.0)] {
            out.line(&[add(b, [0.0, 1.0, -1.0]), add(b, [s * x, 2.5, z - 1.0])], "h 2 fine");
        }
    }
    // A patch, and a rope for a belt.
    let on = Wall([0.0, 5.8, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    out.card(&on, &[[1.5, 24.0], [7.5, 23.0], [8.0, 29.0], [2.5, 30.0]], 1.4, HAY, MARK);
    out.line(&[[-8.8, 6.6, 34.0], [0.0, 6.8, 32.6], [9.2, 6.6, 34.0]], "k 1.8 fine");
    // The head, and the hat over one eye.
    out.piece(Some(("outline", "I 1.3")), |piece| {
        let head = [[0.35, 0.0], [0.95, 4.0], [1.0, 9.0], [0.6, 14.0], [0.0, 15.0]];
        mound(piece, [0.0, 0.0, 47.5], [7.0, 6.6], &head, 7, Paint('o', 0, 4));
    });
    let face = Wall([0.0, 7.0, 47.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    for x in [-2.8, 2.4] {
        out.line(&face.all(&[[x - 0.8, 7.6], [x + 0.8, 8.4]], 0.0), "I 1.4 fine");
    }
    out.line(&face.all(&[[-2.6, 4.0], [0.0, 3.2], [2.8, 4.4]], 0.0), "I 1 fine");
    out.piece(Some(("edges", "I 1.2 crease 50")), |piece| {
        let tip = |[x, y, z]: V| [x + (z - 58.0) * 0.12, y, z - x * 0.12];
        let ring = |r: f64, z: f64| -> Vec<V> {
            (0..8)
                .map(|k| {
                    let (sin, cos) = (f64::from(k) / 8.0 * TAU).sin_cos();
                    tip([r * cos, r * sin, z])
                })
                .collect()
        };
        let hat = Paint('j', -2, -4);
        let (brim, foot, top) = (ring(13.0, 57.5), ring(7.2, 59.5), ring(4.2, 70.0));
        for (p, q) in [(&brim, &foot), (&foot, &top)] {
            for k in 0..8 {
                let n = (k + 1) % 8;
                piece.quad([p[k], p[n], q[n], q[k]], hat);
            }
        }
        piece.fan(&top, hat);
    });
    out
}

/// A cart of two wheels, its shafts to +x and down on the ground, with a load of hay.
fn haycart() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = Hand(Rng(733));
    const AXLE: f64 = 24.0;
    // It is made level, and tips about its axle until the shafts are on the ground.
    let tip: f64 = -0.2;
    let (sin, cos) = tip.sin_cos();
    let at = move |[x, y, z]: V| [x * cos - (z - AXLE) * sin - 18.0, y, AXLE + x * sin + (z - AXLE) * cos];

    let mut bed = Sheet::default();
    let ring = |x: P, y: f64, z: f64| [[x[0], -y, z], [x[1], -y, z], [x[1], y, z], [x[0], y, z]];
    bed.edged(EDGE, |piece| {
        let (low, high) = (ring([-42.0, 38.0], 16.0, 27.0), ring([-47.0, 42.0], 19.0, 43.0));
        piece.quad(low, OLD);
        for k in 0..4 {
            let n = (k + 1) % 4;
            piece.quad([low[k], low[n], high[n], high[k]], PLANK);
        }
    });
    for s in [-1.0, 1.0] {
        bed.line(&[[-44.5, s * 18.2, 35.0], [40.0, s * 18.2, 35.0]], "v 1 fine");
        bed.edged(EDGE, |piece| bar(piece, [30.0, s * 12.0, 26.0], [104.0, s * 11.0, 24.5], 4.2, WOOD));
    }
    let load = [[0.82, 0.0], [1.0, 12.0], [0.97, 26.0], [0.72, 39.0], [0.3, 46.0], [0.0, 47.0]];
    let (middle, size) = ([-4.0, 0.0, 40.0], [50.0, 25.0]);
    let mut hay = Piece::default();
    mound(&mut hay, middle, size, &load, 9, HAY);
    // Wisps down its sides, on its faces.
    let faces = hay.faces.clone();
    bed.piece(Some(("outline", "I 1.6")), |piece| piece.faces = hay.faces);
    for (k, (face, _)) in faces.iter().enumerate() {
        if k * 7 % 18 > 9 || k >= 74 {
            continue;
        }
        let mid = mul(add(add(face[0], face[1]), face[2]), 1.0 / 3.0);
        let out_by = unit(cross(
            add(face[1], mul(face[0], -1.0)),
            add(face[2], mul(face[0], -1.0)),
        ));
        let s = if out_by[2] * (mid[2] - 48.0) + out_by[0] * (mid[0] + 4.0) + out_by[1] * mid[1] < 0.0 { -0.7 } else { 0.7 };
        let l = hand.0.range(0.35, 0.6);
        let high = add(mid, mul(add(face[2], mul(mid, -1.0)), l));
        let low = add(mid, mul(add(face[0], mul(mid, -1.0)), l * 1.4));
        let nib = if k % 2 == 0 { "w 1.4 fine" } else { "j 1.7 fine" };
        bed.line(&[high, low].map(|p| add(p, mul(out_by, s))), nib);
    }
    // The fork that is left in it.
    bed.edged(EDGE, |piece| bar(piece, [14.0, 4.0, 76.0], [34.0, 8.0, 112.0], 2.8, PLANK));
    bed.moved(at);
    out.0.append(&mut bed.0);

    for s in [-1.0, 1.0] {
        let on = Wall([-18.0, s * 24.0, AXLE], [1.0, 0.0, 0.0], [0.0, s, 0.0]);
        let ring = |r: f64, h: f64| -> Vec<V> {
            (0..10)
                .map(|k| {
                    let (sin, cos) = ((f64::from(k) + 0.5) / 10.0 * TAU).sin_cos();
                    on.at([r * cos, r * sin], h)
                })
                .collect()
        };
        let (rim, back, felly) = (ring(AXLE, 0.0), ring(AXLE, -4.0), ring(18.5, 0.0));
        for k in 0..5 {
            out.line(&[on.at([0.0; 2], 0.0), felly[k * 2]], "v 2.8");
        }
        out.edged("I 1.2 crease 50", |piece| {
            for k in 0..10 {
                let n = (k + 1) % 10;
                piece.quad([rim[k], rim[n], felly[n], felly[k]], PLANK);
                piece.quad([rim[k], rim[n], back[n], back[k]], OLD);
            }
        });
        strut(&mut out, on.at([0.0; 2], -6.0), on.at([0.0; 2], LIFT * 2.0), 6.4, OLD);
    }
    out
}
