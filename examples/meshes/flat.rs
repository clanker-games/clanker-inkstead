//! What is painted flat on the page: brush strokes that swell and taper, blots with a
//! rim, leaves, flowers and balls of gold. Each thing is its shape in ink, a little
//! larger, with its color over it, so that strokes of one color that cross are one
//! shape with one outline, whatever they are made of.

use std::collections::HashSet;
use std::f64::consts::{PI, TAU};

use crate::kit::*;

/// A place on the page, and half the width of the brush there. For the corner of a
/// blot, over 0 is a sharp one.
pub type Q = [f64; 3];

/// How far one layer of paint lies over another.
const LAYER: f64 = 0.3;

/// A flat face is lit from above, which pales it, so all of these are deeper than theirs.
pub const INK: Paint = Paint('I', 0, -7);
pub const WHITE: Paint = Paint('P', 0, 5);
pub const GOLD: Paint = Paint('O', 0, -2);
pub const RED: Paint = Paint('V', 0, -5);
pub const ROSE: Paint = Paint('V', -4, 18);
pub const BLUE: Paint = Paint('A', 0, -2);
pub const SKY: Paint = Paint('b', 0, 4);
pub const LEAF: Paint = Paint('f', -8, -3);
pub const MOSS: Paint = Paint('g', -6, 0);

/// How wide the ink is round what is painted.
pub const RIM: f64 = 5.0;

/// A shape to paint.
#[derive(Clone)]
pub enum Part {
    /// A stroke of the brush, round at its ends.
    Limb(Vec<Q>),
    /// The same, but cut off square at its beginning, its end or both, to go on in
    /// another mesh.
    Cut(Vec<Q>, [bool; 2]),
    /// A blot, by its rim.
    Blob(Vec<P>),
}

pub fn way(angle: f64) -> P {
    [angle.cos(), angle.sin()]
}

/// A place by the way ahead from `at` and the way to the side of it.
pub fn from(at: P, dir: f64, [x, y]: P) -> P {
    let (sin, cos) = dir.sin_cos();
    [at[0] + x * cos - y * sin, at[1] + x * sin + y * cos]
}

/// A smooth line through places, in `steps` to each length of it.
pub fn curve(points: &[Q], steps: usize) -> Vec<Q> {
    let last = points.len() - 1;
    let mut out = Vec::new();
    for k in 0..last {
        let [a, b, c, d] = [k.saturating_sub(1), k, k + 1, (k + 2).min(last)].map(|i| points[i]);
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            out.push(std::array::from_fn(|n| {
                hermite(b[n], c[n], (c[n] - a[n]) / 2.0, (d[n] - b[n]) / 2.0, t)
            }));
        }
    }
    out.push(points[last]);
    for q in &mut out {
        q[2] = q[2].max(0.0);
    }
    out
}

fn hermite(a: f64, b: f64, from: f64, to: f64, t: f64) -> f64 {
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0) + from * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3)
        + to * (t3 - t2)
}

pub fn limb(points: &[Q], steps: usize) -> Part {
    Part::Limb(curve(points, steps))
}

/// A blot with a smooth rim through places, but for the sharp corners.
pub fn blot(points: &[Q], steps: usize) -> Part {
    let n = points.len();
    let mut out = Vec::new();
    for k in 0..n {
        let [a, b, c, d] = [k + n - 1, k, k + 1, k + 2].map(|i| points[i % n]);
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let at = |i: usize| {
                let from = if b[2] > 0.0 { (c[i] - b[i]) * 0.8 } else { (c[i] - a[i]) / 2.0 };
                let to = if c[2] > 0.0 { (c[i] - b[i]) * 0.8 } else { (d[i] - b[i]) / 2.0 };
                hermite(b[i], c[i], from, to, t)
            };
            out.push([at(0), at(1)]);
        }
    }
    Part::Blob(out)
}

pub fn ring(at: P, r: f64, many: usize) -> Part {
    oval(at, [r, r], 0.0, many)
}

pub fn oval(at: P, [a, b]: P, dir: f64, many: usize) -> Part {
    let place = |k: usize| {
        let [x, y] = way((k as f64 + 0.5) / many as f64 * TAU);
        from(at, dir, [a * x, b * y])
    };
    Part::Blob((0..many).map(place).collect())
}

/// A spiral round `at`, by its angle and its radius at each end and half its width there.
pub fn spiral(at: P, [a, b]: P, [r, s]: P, [w, v]: P, many: usize) -> Vec<Q> {
    (0..=many)
        .map(|k| {
            let t = k as f64 / many as f64;
            let [x, y] = way(a + (b - a) * t);
            // It closes faster at first, as a fern does.
            let r = r + (s - r) * (t * 0.75 + (t * PI / 2.0).sin() * 0.25);
            [at[0] + r * x, at[1] + r * y, w + (v - w) * t]
        })
        .collect()
}

/// The same line moved to its side, for a light on a stem.
pub fn beside(line: &[Q], by: f64, r: f64) -> Vec<Q> {
    let last = line.len() - 1;
    (0..=last)
        .map(|k| {
            let t = tangent(line, k);
            let thin = if k == 0 || k == last { 0.0 } else { r };
            [line[k][0] - t[1] * by, line[k][1] + t[0] * by, thin]
        })
        .collect()
}

pub fn tangent(line: &[Q], k: usize) -> P {
    let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(line.len() - 1)]);
    let way = [b[0] - a[0], b[1] - a[1]];
    let l = way[0].hypot(way[1]).max(1e-6);
    way.map(|v| v / l)
}

fn area(points: &[P]) -> f64 {
    let n = points.len();
    (0..n)
        .map(|k| {
            let (a, b) = (points[k], points[(k + 1) % n]);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum::<f64>()
        / 2.0
}

/// A rim moved out by `by`, its points not drawn out to spikes.
fn grown(points: &[P], by: f64) -> Vec<P> {
    let n = points.len();
    let side = area(points).signum();
    (0..n)
        .map(|k| {
            let [a, b, c] = [k + n - 1, k, k + 1].map(|i| points[i % n]);
            let out = |p: P, q: P| {
                let d = [q[0] - p[0], q[1] - p[1]];
                let l = d[0].hypot(d[1]).max(1e-6);
                [d[1] / l * side, -d[0] / l * side]
            };
            let (u, v) = (out(a, b), out(b, c));
            let m = [u[0] + v[0], u[1] + v[1]];
            let l = m[0].hypot(m[1]).max(1e-6);
            let far = (2.0 / l).min(1.7);
            [b[0] + m[0] / l * by * far, b[1] + m[1] / l * by * far]
        })
        .collect()
}

/// A rim cut into triangles, an ear at a time.
fn ears(points: &[P]) -> Vec<[P; 3]> {
    let mut left: Vec<P> = points.to_vec();
    if area(&left) < 0.0 {
        left.reverse();
    }
    let turn = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = |k: usize| {
            let [a, b, c] = [k + n - 1, k, k + 1].map(|i| left[i % n]);
            let clear = |p: &P| {
                *p == a || *p == b || *p == c
                    || turn(a, b, *p) < 0.0
                    || turn(b, c, *p) < 0.0
                    || turn(c, a, *p) < 0.0
            };
            turn(a, b, c) > 0.0 && left.iter().all(clear)
        };
        // The fattest one, so that there are few slivers.
        let fat = |k: usize| {
            let [a, b, c] = [k + n - 1, k, k + 1].map(|i| left[i % n]);
            let long = |p: P, q: P| (p[0] - q[0]).hypot(p[1] - q[1]);
            turn(a, b, c) / (long(a, b) + long(b, c) + long(c, a)).powi(2)
        };
        let best = (0..n).filter(|&k| ear(k)).max_by(|&a, &b| fat(a).total_cmp(&fat(b)));
        let k = best.unwrap_or(0);
        out.push([k + n - 1, k, k + 1].map(|i| left[i % n]));
        left.remove(k);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

/// A side shoot of a stem, out of the place `k` on it to its left, `s` 1, or its right.
/// The end of it, and the way it goes there, are for a leaf.
pub fn shoot(line: &[Q], k: usize, s: f64, long: f64) -> (Vec<Q>, P, f64) {
    let (t, [x, y, r]) = (tangent(line, k), line[k]);
    let at = |a: f64, b: f64| from([x, y], t[1].atan2(t[0]), [a * long, b * long * s]);
    let (mid, end) = (at(0.5, 0.12), at(0.86, 0.5));
    let line = curve(&[[x, y, r * 0.8], [mid[0], mid[1], r * 0.72], [end[0], end[1], r * 0.5]], 3);
    (line, end, (end[1] - mid[1]).atan2(end[0] - mid[0]))
}

/// A page to paint on, and what is on it so far.
#[derive(Default)]
pub struct Flat(pub Sheet);

impl Flat {
    /// What is painted, the lowest layer first, in as many sheets as it takes for each to
    /// be one mesh.
    ///
    /// The engine takes a thing to be a hair nearer than those drawn before it whose boxes
    /// it touches, by a part of a pixel, and from high up that is more than a layer. So
    /// each sheet has to touch the one before it, or its color may come out under the ink
    /// that it belongs over: a sliver, hidden under its lowest paint, goes down to the page.
    pub fn sheets(self) -> Vec<Sheet> {
        let mut pieces = self.0.0;
        let high = |piece: &Piece| piece.faces.first().map_or(0.0, |(p, _)| p[0][2]);
        pieces.sort_by(|a, b| high(a).total_cmp(&high(b)));
        let mut all: Vec<Sheet> = Vec::new();
        let (mut corners, mut count) = (HashSet::new(), 0);
        for piece in pieces {
            let own: HashSet<Key> = piece.faces.iter().flat_map(|(p, _)| p.map(key)).collect();
            let more = own.difference(&corners).count();
            if all.is_empty() || corners.len() + more > 250 || count + piece.faces.len() > 510 {
                all.push(Sheet::default());
                (corners, count) = (HashSet::new(), 0);
            }
            count += piece.faces.len();
            corners.extend(own);
            all.last_mut().expect("one at the least").0.push(piece);
        }
        for sheet in &mut all {
            let faces = &sheet.0[0].faces;
            let size = |p: &[V; 3]| area(&p.map(|[x, y, _]| [x, y])).abs();
            let ([a, b, c], paint) =
                *faces.iter().max_by(|a, b| size(&a.0).total_cmp(&size(&b.0))).expect("a face");
            if a[2] > 0.0 {
                let [x, y] = [0, 1].map(|n| (a[n] + b[n] + c[n]) / 3.0);
                sheet.plain(|piece| piece.tri([[x, y, a[2]], [x + 0.4, y, 0.0], [x, y + 0.4, 0.0]], paint));
            }
        }
        all
    }

    /// A shape in one color on a layer, its rim moved out by `more`.
    fn lay(&mut self, layer: usize, paint: Paint, part: &Part, more: f64) {
        let z = layer as f64 * LAYER;
        let up = |p: P| [p[0], p[1], z];
        self.0.plain(|piece| match part {
            Part::Blob(rim) => {
                let rim = if more == 0.0 { rim.clone() } else { grown(rim, more) };
                for t in ears(&rim) {
                    piece.tri(t.map(up), paint);
                }
            }
            Part::Limb(_) | Part::Cut(..) => {
                let (line, cut) = match part {
                    Part::Cut(line, cut) => (line, *cut),
                    Part::Limb(line) => (line, [false; 2]),
                    Part::Blob(_) => unreachable!("it is above"),
                };
                let pair = |k: usize| {
                    let (t, [x, y, r]) = (tangent(line, k), line[k]);
                    let r = r + more;
                    [[x - t[1] * r, y + t[0] * r], [x + t[1] * r, y - t[0] * r]]
                };
                let mut before = pair(0);
                for k in 1..line.len() {
                    let now = pair(k);
                    let quad = [before[0], before[1], now[1], now[0]];
                    piece.quad(quad.map(up), paint);
                    before = now;
                }
                for (k, s, cut) in [(0, -1.0, cut[0]), (line.len() - 1, 1.0, cut[1])] {
                    let (t, [x, y, r]) = (tangent(line, k), line[k]);
                    let r = r + more;
                    if cut || r < 1.2 {
                        continue;
                    }
                    let many = if r < 7.0 { 2 } else if r < 20.0 { 4 } else { 6 };
                    let cap: Vec<V> = (0..=many)
                        .map(|i| {
                            let a = (i as f64 / many as f64 - 0.5) * PI;
                            let (out, side) = (a.cos() * r * s, a.sin() * r);
                            up([x + t[0] * out - t[1] * side, y + t[1] * out + t[0] * side])
                        })
                        .collect();
                    piece.fan(&cap, paint);
                }
            }
        });
    }

    /// Shapes of one color with one outline round them all: the ink on a layer and the
    /// color on the next.
    pub fn inked(&mut self, layer: usize, paint: Paint, w: f64, parts: &[Part]) {
        for part in parts {
            self.lay(layer, INK, part, w);
        }
        for part in parts {
            self.lay(layer + 1, paint, part, 0.0);
        }
    }
    /// A shape with no outline.
    pub fn wash(&mut self, layer: usize, paint: Paint, part: &Part) {
        self.lay(layer, paint, part, 0.0);
    }
    /// A stroke with no outline, smooth through its places.
    pub fn stroke(&mut self, layer: usize, paint: Paint, points: &[Q], steps: usize) {
        self.lay(layer, paint, &limb(points, steps), 0.0);
    }
    pub fn dot(&mut self, layer: usize, paint: Paint, at: P, r: f64) {
        let many = if r < 5.0 { 6 } else if r < 12.0 { 8 } else { 10 };
        self.lay(layer, paint, &ring(at, r, many), 0.0);
    }

    /// A ball of gold with its light. It takes three layers.
    pub fn ball(&mut self, layer: usize, at: P, r: f64) {
        let many = if r < 8.0 { 8 } else { 11 };
        self.inked(layer, GOLD, RIM - 0.5, &[ring(at, r, many)]);
        self.wash(layer + 2, WHITE, &oval(from(at, 0.0, [-r * 0.3, -r * 0.3]), [r * 0.32, r * 0.2], -0.8, 6));
    }

    /// The fine hairs of the pen round a ball that stands alone.
    pub fn hairs(&mut self, layer: usize, at: P, r: f64, dirs: &[f64]) {
        for &dir in dirs {
            let [a, b] = [r + 2.0, r + 15.0].map(|r| from(at, dir, [r, 0.0]));
            self.wash(layer, INK, &Part::Limb(vec![[a[0], a[1], 2.0], [b[0], b[1], 0.4]]));
        }
    }

    /// A leaf of ivy with three points, from its foot, `size` long. It takes four layers.
    pub fn ivy(&mut self, layer: usize, at: P, dir: f64, size: f64, paint: Paint) {
        let half = [
            [0.02, 0.10],
            [-0.12, 0.27],
            [0.00, 0.45],
            [0.27, 0.62],
            [0.33, 0.44],
            [0.45, 0.31],
            [0.66, 0.30],
            [0.84, 0.17],
        ];
        let mut rim: Vec<P> = half.to_vec();
        rim.push([1.08, 0.0]);
        rim.extend(half.iter().rev().map(|p| [p[0], -p[1]]));
        let on = |p: P| from(at, dir, [p[0] * size, p[1] * size]);
        self.inked(layer, paint, RIM, &[Part::Blob(rim.into_iter().map(on).collect())]);
        let vein = |points: &[Q]| -> Vec<Q> {
            points
                .iter()
                .map(|q| {
                    let p = on([q[0], q[1]]);
                    [p[0], p[1], q[2] * size]
                })
                .collect()
        };
        self.wash(layer + 2, INK, &Part::Limb(vein(&[[0.0, 0.0, 0.035], [0.8, 0.0, 0.01]])));
        for s in [-1.0, 1.0] {
            self.wash(layer + 2, INK, &Part::Limb(vein(&[[0.1, 0.02 * s, 0.025], [0.23, 0.42 * s, 0.008]])));
            self.wash(layer + 2, WHITE, &Part::Limb(vein(&[[0.33, 0.14 * s, 0.03], [0.68, 0.13 * s, 0.012]])));
        }
    }

    /// Half a leaf of acanthus along a line, its lobes on the one side of it, `s` 1 or
    /// -1, and the line's last places the curl of its tip. The brush's width is how far
    /// the lobes stand out. It takes four layers.
    pub fn acanthus(&mut self, layer: usize, line: &[Q], s: f64, lobes: usize, paint: Paint, light: Paint) {
        let spine = curve(line, 4);
        let last = spine.len() - 1;
        let on = |t: f64, out: f64| {
            let k = (t * last as f64).clamp(0.0, last as f64);
            let i = (k.floor() as usize).min(last - 1);
            let f = k - i as f64;
            let at = |n: usize| spine[i][n] * (1.0 - f) + spine[i + 1][n] * f;
            let (a, b) = (tangent(&spine, i), tangent(&spine, i + 1));
            let way = [a[0] * (1.0 - f) + b[0] * f, a[1] * (1.0 - f) + b[1] * f];
            [at(0) - way[1] * out * at(2) * s, at(1) + way[0] * out * at(2) * s]
        };
        let mut rim: Vec<P> = Vec::new();
        for k in 0..lobes {
            let t = |f: f64| (k as f64 + f) / lobes as f64 * 0.97;
            rim.extend([on(t(0.0), 0.44), on(t(0.12), 0.82), on(t(0.42), 1.04), on(t(0.78), 1.06), on(t(1.04), 0.84)]);
        }
        rim.push(on(1.0, 0.2));
        let many = 7;
        rim.extend((0..=many).rev().map(|k| on(f64::from(k) / f64::from(many) * 0.97, -0.24)));
        self.inked(layer, paint, RIM, &[Part::Blob(rim)]);
        // Its light side, along the spine, and a vein to each lobe.
        let mut inner: Vec<P> = (0..=many).map(|k| on(f64::from(k) / f64::from(many) * 0.93, -0.2)).collect();
        inner.extend((0..=many).rev().map(|k| on(f64::from(k) / f64::from(many) * 0.93, 0.16)));
        self.wash(layer + 2, light, &Part::Blob(inner));
        for k in 0..lobes {
            let t = |f: f64| (k as f64 + f) / lobes as f64 * 0.97;
            let [a, b] = [on(t(0.0), 0.2), on(t(0.5), 0.76)];
            self.wash(layer + 3, INK, &Part::Limb(vec![[a[0], a[1], 1.9], [b[0], b[1], 0.5]]));
            let [a, b] = [on(t(0.5), 0.36), on(t(0.92), 0.76)];
            self.wash(layer + 3, WHITE, &Part::Limb(vec![[a[0], a[1], 1.0], [b[0], b[1], 1.9]]));
        }
    }

    /// A leaf of acanthus that grows from a place and curls over, away from its lobes.
    pub fn frond(&mut self, layer: usize, at: P, dir: f64, size: f64, s: f64, [paint, light]: [Paint; 2]) {
        let line = [
            [0.0, 0.0, 0.1],
            [0.38, 0.13, 0.32],
            [0.83, 0.04, 0.33],
            [1.06, -0.26, 0.2],
            [0.94, -0.46, 0.08],
        ]
        .map(|[x, y, r]| {
            let p = from(at, dir, [x * size, y * size * s]);
            [p[0], p[1], r * size]
        });
        self.acanthus(layer, &line, s, 5, paint, light);
    }

    /// A curl of the pen, with a ball of gold at its end or a dot of ink. It goes to
    /// the left for `s` 1 and to the right for -1.
    pub fn tendril(&mut self, layer: usize, at: P, dir: f64, size: f64, s: f64, gold: bool) {
        let line = [[0.0, 0.0, 2.6], [0.45, 0.06, 2.4], [0.82, 0.28, 2.2], [0.86, 0.66, 2.0], [0.54, 0.78, 1.8], [0.42, 0.52, 1.6]];
        let line = line.map(|[x, y, r]| {
            let p = from(at, dir, [x * size, y * size * s]);
            [p[0], p[1], r]
        });
        self.stroke(layer, INK, &line, 3);
        let end = [line[5][0], line[5][1]];
        if gold {
            self.inked(layer, GOLD, 3.5, &[ring(end, 6.5, 8)]);
        } else {
            self.dot(layer, INK, end, 4.5);
        }
    }

    /// A flower seen from before: petals, the smaller ring of them, and a heart of gold.
    /// It takes six layers.
    pub fn flower(&mut self, layer: usize, at: P, r: f64, petals: usize, paint: Paint, light: Paint) {
        let rim = |r: f64, notch: f64, turn: f64, more: bool| -> Part {
            let mut rim = Vec::new();
            for k in 0..petals {
                let a = |f: f64| (k as f64 + f + turn) / petals as f64 * TAU;
                let steps: &[(f64, f64)] = if more {
                    &[(0.0, 0.0), (0.16, 0.86), (0.36, 1.0), (0.64, 1.0), (0.84, 0.86)]
                } else {
                    &[(0.0, 0.0), (0.27, 1.0), (0.73, 1.0)]
                };
                for &(f, out) in steps {
                    rim.push(from(at, a(f), [r * (notch + (1.0 - notch) * out), 0.0]));
                }
            }
            Part::Blob(rim)
        };
        self.inked(layer, paint, RIM, &[rim(r, 0.56, 0.1, true)]);
        self.wash(layer + 2, light, &rim(r * 0.7, 0.55, 0.1, false));
        for k in 0..petals {
            let dir = (k as f64 + 0.1) / petals as f64 * TAU;
            let [a, b] = [0.3, 0.58].map(|t| from(at, dir, [r * t, 0.0]));
            self.wash(layer + 3, INK, &Part::Limb(vec![[a[0], a[1], 2.4], [b[0], b[1], 1.6]]));
        }
        self.inked(layer + 3, GOLD, RIM - 1.5, &[ring(at, r * 0.25, 9)]);
    }
}
