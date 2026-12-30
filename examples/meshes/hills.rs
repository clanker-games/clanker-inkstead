//! The hills, as the painters of manuscripts had them: crags in steps that all lean one
//! way, their sides in folds like cloth, grass on the treads and pale rock where they are
//! cut; and what stands on them and round them, rocks, a pine and a bush.
//!
//! A crag is one skin of rings, one over the other, so that no part of it goes through
//! another. It leans to +x, and that is its cut side; the other falls away in steps.

use std::f64::consts::{PI, TAU};

use crate::kit::*;

pub fn parts() -> Vec<(&'static str, Sheet)> {
    let mut all: Vec<(&str, Sheet)> = CRAGS.iter().map(|it| (it.name, crag(it))).collect();
    all.extend([
        ("rock_0", rock(31, [25.0, 19.0], 24.0)),
        ("rock_1", rock(47, [17.0, 20.0], 33.0)),
        ("pine", pine()),
        ("bush", bush()),
    ]);
    all
}

/// Grass where it is level and where it is steep, a little apart from the green's own.
const TREAD: Paint = Paint('G', 2, 4);
const FLANK: Paint = Paint('g', -10, -2);
const ROCK: [Paint; 2] = [Paint('s', 0, -4), Paint('3', 0, 6)];

/// One step of a crag: how far its foot and its top are from its middle, how far the
/// middle has moved to +x there, and how high its top is.
struct Step {
    foot: f64,
    top: f64,
    lean: P,
    high: f64,
}

struct Crag {
    name: &'static str,
    seed: u64,
    /// How many folds go round it, two corners to each.
    folds: usize,
    steps: &'static [Step],
    /// How much lower the back of a tread is than its front, for a unit across.
    fall: f64,
}

const CRAGS: [Crag; 4] = [
    Crag {
        name: "hill_0",
        seed: 11,
        folds: 7,
        steps: &[
            Step { foot: 172.0, top: 140.0, lean: [0.0, 20.0], high: 54.0 },
            Step { foot: 100.0, top: 96.0, lean: [50.0, 72.0], high: 108.0 },
            Step { foot: 52.0, top: 56.0, lean: [100.0, 124.0], high: 142.0 },
        ],
        fall: 0.13,
    },
    Crag {
        name: "hill_1",
        seed: 23,
        folds: 7,
        steps: &[
            Step { foot: 172.0, top: 134.0, lean: [0.0, 22.0], high: 58.0 },
            Step { foot: 98.0, top: 94.0, lean: [50.0, 76.0], high: 124.0 },
            Step { foot: 52.0, top: 58.0, lean: [102.0, 130.0], high: 180.0 },
        ],
        fall: 0.16,
    },
    Crag {
        name: "hill_2",
        seed: 38,
        folds: 7,
        steps: &[
            Step { foot: 174.0, top: 138.0, lean: [0.0, 20.0], high: 56.0 },
            Step { foot: 106.0, top: 100.0, lean: [44.0, 66.0], high: 116.0 },
            Step { foot: 68.0, top: 68.0, lean: [86.0, 110.0], high: 174.0 },
            Step { foot: 34.0, top: 40.0, lean: [128.0, 152.0], high: 216.0 },
        ],
        fall: 0.17,
    },
    Crag {
        name: "hill_3",
        seed: 52,
        folds: 7,
        steps: &[
            Step { foot: 174.0, top: 134.0, lean: [0.0, 20.0], high: 62.0 },
            Step { foot: 104.0, top: 96.0, lean: [44.0, 68.0], high: 138.0 },
            Step { foot: 64.0, top: 64.0, lean: [88.0, 116.0], high: 208.0 },
            Step { foot: 32.0, top: 36.0, lean: [132.0, 158.0], high: 256.0 },
        ],
        fall: 0.18,
    },
];

/// How far the lowest ring is moved back, for the whole to stand over its origin.
const SHIFT: f64 = 14.0;

/// A place moved in until it is inside a ring round (`from`, 0) by a good part.
fn within(ring: &[V], from: f64, [x, y]: P) -> P {
    let v = [x - from, y];
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let (p, d) = ([a[0] - from, a[1]], [b[0] - a[0], b[1] - a[1]]);
        // Where the way from the middle through the place crosses this side.
        let cross = |u: P, v: P| u[0] * v[1] - u[1] * v[0];
        let (t, u) = (cross(p, d) / cross(v, d), cross(p, v) / cross(v, d));
        if t > 0.0 && (0.0..=1.0).contains(&u) {
            let far = (t * 0.88).min(1.0);
            return [from + v[0] * far, y * far];
        }
    }
    [x, y]
}

fn crag(it: &Crag) -> Sheet {
    let mut out = Sheet::default();
    let mut rng = Rng(it.seed);
    let many = it.folds * 2;
    // Where each corner is round it, and whether it is the crest of a fold or between two.
    let turn = rng.range(0.0, 0.4);
    let angles: Vec<f64> = (0..many)
        .map(|k| (k as f64 + turn + rng.range(-0.16, 0.16)) / many as f64 * TAU)
        .collect();
    let folds: Vec<f64> = (0..many)
        .map(|k| if k % 2 == 0 { rng.range(1.04, 1.12) } else { rng.range(0.76, 0.86) })
        .collect();
    let mut rings: Vec<Vec<V>> = Vec::new();
    let mut below = 0.0;
    for (i, step) in it.steps.iter().enumerate() {
        for (at, r, lean, high) in [(0, step.foot, step.lean[0], below), (1, step.top, step.lean[1], step.high)] {
            let mid = lean - SHIFT;
            let ring = (0..many)
                .map(|k| {
                    let (sin, cos) = angles[k].sin_cos();
                    // The folds are deep in the rock and shallow at the foot of it all.
                    let deep = if i == 0 && at == 0 { 0.45 } else { 1.0 };
                    let r = r * (1.0 + (folds[k] - 1.0) * deep) * rng.range(0.97, 1.03);
                    if at == 1 {
                        return [mid + r * cos, r * sin, high + it.fall * r * cos + rng.range(-3.0, 3.0)];
                    }
                    let Some(under) = rings.last() else {
                        return [mid + r * cos, r * sin, 0.0];
                    };
                    // On the tread under it, and well inside the rim of that.
                    let from = it.steps[i - 1].lean[1] - SHIFT;
                    let [x, y] = within(under, from, [mid + r * cos, r * sin]);
                    [x, y, high + it.fall * (x - from)]
                })
                .collect();
            rings.push(ring);
        }
        below = step.high - 1.0;
    }
    let last = rings.len() - 1;
    // Cut where it leans to, and grown over behind.
    let grown = |i: usize, k: usize| {
        let far = angles[(k + 1) % many] + if k + 1 == many { TAU } else { 0.0 };
        ((angles[k] + far) / 2.0).cos() < [0.2, -0.45, -0.8, -2.0][i / 2]
    };
    // On the wall over a ring: along it from one corner to the next, and up it.
    let on = |i: usize, k: usize, t: f64, u: f64| {
        let n = (k + 1) % many;
        let side = |ring: &[V]| add(mul(ring[k], 1.0 - t), mul(ring[n], t));
        add(mul(side(&rings[i]), 1.0 - u), mul(side(&rings[i + 1]), u))
    };
    let mut hang = Rng(it.seed + 1);
    let mut fringe = Vec::new();
    out.edged("I 2.4 crease 34", |piece| {
        piece.fan(&rings[0], FLANK);
        for i in 0..last {
            for k in 0..many {
                let n = (k + 1) % many;
                let [a, b, c, d] = [rings[i][k], rings[i][n], rings[i + 1][n], rings[i + 1][k]];
                if i % 2 == 1 {
                    piece.quad([a, b, c, d], TREAD);
                } else if grown(i, k) {
                    piece.quad([a, b, c, d], FLANK);
                } else {
                    let rock = ROCK[k % 2];
                    // A small top has folds enough.
                    if it.steps[i / 2].top < 50.0 {
                        piece.quad([a, b, c, d], rock);
                        continue;
                    }
                    // The grass hangs over the edge of the rock.
                    let tip = on(i, k, hang.range(0.35, 0.65), hang.range(0.6, 0.78));
                    fringe.push([d, tip, c]);
                    piece.tri([a, b, tip], rock);
                    piece.tri([b, c, tip], rock);
                    piece.tri([d, a, tip], rock);
                    piece.tri([d, c, tip], TREAD);
                }
            }
        }
        piece.fan(&rings[last], TREAD);
    });
    for edge in fringe {
        out.line(&edge, "I 1.5");
    }
    for i in (0..last).step_by(2) {
        for (k, angle) in angles.iter().enumerate() {
            // Where the rock ends and the grass begins.
            if grown(i, k) != grown(i, (k + 1) % many) {
                let n = (k + 1) % many;
                out.line(&[rings[i][n], rings[i + 1][n]], "I 2.4");
            }
            // A stroke down the middle of a fold, off the face by a hair.
            let (sin, cos) = angle.sin_cos();
            let off = |p: V| add(p, [cos * 0.6, sin * 0.6, 0.3]);
            let t = rng.range(0.4, 0.6);
            if grown(i, k) {
                if i == 0 || k % 2 == 0 {
                    out.line(&[off(on(i, k, t, 0.9)), off(on(i, k, t + 0.04, 0.6))], "e 2 fine");
                }
            } else if k % 2 == 0 {
                out.line(&[off(on(i, k, t, 0.45)), off(on(i, k, t - 0.05, 0.12))], "2 2 fine");
            }
        }
    }
    // Tufts on the lowest tread.
    for k in (0..many).step_by(2) {
        if grown(0, k) {
            let p = add(mul(on(1, k, 0.5, 0.45), 1.0), [0.0, 0.0, 0.6]);
            for lean in [-6.0, 0.0, 6.0] {
                out.line(&[add(p, [0.0, lean * 0.5, 0.0]), add(p, [-2.0, lean, 11.0 - lean.abs() * 0.4])], "e 1.8 fine");
            }
        }
    }
    out
}

/// A boulder, half its size each way and its height.
fn rock(seed: u64, [wide, deep]: P, high: f64) -> Sheet {
    let mut out = Sheet::default();
    let mut rng = Rng(seed);
    let many = 7;
    let mut ring = |r: f64, z: f64, lean: f64| -> Vec<V> {
        (0..many)
            .map(|k| {
                let a = (k as f64 + rng.range(-0.2, 0.2)) / many as f64 * TAU;
                let r = r * rng.range(0.9, 1.1);
                [lean + a.cos() * r * wide, a.sin() * r * deep, if z == 0.0 { 0.0 } else { z * high + rng.range(-2.0, 2.0) }]
            })
            .collect()
    };
    let rings = [ring(1.0, 0.0, 0.0), ring(0.95, 0.5, 2.0), ring(0.5, 1.0, 5.0)];
    out.edged("I 1.8 crease 28", |piece| {
        piece.fan(&rings[0], ROCK[1]);
        for i in 0..2 {
            for k in 0..many {
                let n = (k + 1) % many;
                piece.quad([rings[i][k], rings[i][n], rings[i + 1][n], rings[i + 1][k]], ROCK[(k + i) % 2]);
            }
        }
        piece.fan(&rings[2], Paint('4', 0, 0));
    });
    out
}

/// A slender tree in four skirts, the lower ones wider, not quite over one another.
fn pine() -> Sheet {
    let mut out = Sheet::default();
    const SIDES: usize = 7;
    let round = |[x, y]: P, r: f64, z: f64, turn: f64| -> Vec<V> {
        (0..SIDES)
            .map(|k| {
                let a = (k as f64 + turn) / SIDES as f64 * TAU;
                [x + r * a.cos(), y + r * a.sin(), z]
            })
            .collect()
    };
    out.edged("I 1.6 crease 80", |piece| {
        let (a, b) = (round([0.0, 0.0], 5.0, 0.0, 0.0), round([0.5, 0.0], 4.0, 26.0, 0.0));
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            piece.quad([a[k], a[n], b[n], b[k]], Paint('w', 0, -6));
        }
    });
    let skirts = [
        ([0.0, 0.0], 27.0, 20.0, 74.0, -3),
        ([1.5, 0.5], 22.0, 52.0, 102.0, 0),
        ([3.0, 0.0], 17.0, 82.0, 128.0, 3),
        ([4.0, 0.0], 11.0, 110.0, 150.0, 6),
    ];
    for (i, (mid, r, foot, top, light)) in skirts.into_iter().enumerate() {
        let paint = Paint('e', -4, light);
        out.edged("I 1.8 crease 80", |piece| {
            // The hem hangs lower at every second corner.
            let mut hem = round(mid, r, foot, i as f64 * 0.5);
            for (k, p) in hem.iter_mut().enumerate() {
                p[2] += if k % 2 == 0 { -3.0 } else { 2.5 };
            }
            let tip = [mid[0] + 1.0, mid[1], top];
            for k in 0..SIDES {
                piece.tri([hem[k], hem[(k + 1) % SIDES], tip], paint);
            }
            piece.fan(&hem, Paint('e', 0, -10));
        });
    }
    out
}

/// Three clumps close together.
fn bush() -> Sheet {
    let mut out = Sheet::default();
    let clumps = [([-13.0, 3.0], 15.0, 23.0, FLANK), ([12.0, -4.0], 17.0, 30.0, Paint('f', -8, 0)), ([3.0, 12.0], 12.0, 18.0, Paint('g', -6, 4))];
    for ([x, y], r, high, paint) in clumps {
        let around = 7;
        let at = |i: usize, k: usize| {
            let (rise, wide) = [(0.0, 0.8), (0.42, 1.0), (0.82, 0.68)][i];
            let a = (k % around) as f64 / around as f64 * TAU;
            [x + r * wide * a.cos(), y + r * wide * a.sin(), high * rise]
        };
        out.piece(Some(("outline", "e 1.8")), |piece| {
            for k in 0..around {
                for i in 0..2 {
                    piece.quad([at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)], paint);
                }
                piece.tri([at(2, k), at(2, k + 1), [x, y, high]], paint);
            }
            piece.fan(&(0..around).map(|k| at(0, k)).collect::<Vec<V>>(), paint);
        });
        let curl = [-1.0, -0.3, 0.4, 1.0].map(|t: f64| {
            let a = PI * 0.4 + t * 0.4;
            [x + r * 0.95 * a.cos(), y + r * 0.95 * a.sin(), high * (0.58 - 0.12 * (1.0 - t * t))]
        });
        out.line(&curl, "e 1.3 fine");
    }
    out
}
