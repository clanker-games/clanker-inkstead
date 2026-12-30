//! What stands about in the places of a street, the square, the garden, the orchard and
//! the yards of the inn and the smithy: clipped hedges, flowers, tubs, benches, barrels,
//! baskets and wheels, and the small gable over a front.

use std::f64::consts::{PI, TAU};

use crate::houses::OVER;
use crate::kit::*;
use crate::parts::{bar, joints};

/// The lines of what is small, which pale far off.
pub const SMALL: Nib = "I 1 fine";
pub const LEAFY: Nib = "e 1.6";

pub const RED: Paint = Paint('V', 0, 6);
pub const BLUE: Paint = Paint('A', 0, 16);
pub const GOLD: Paint = Paint('O', 0, 4);
pub const WHITE: Paint = Paint('P', 0, 2);
pub const ROSE: Paint = Paint('T', -12, 4);
pub const OAK: Paint = Paint('w', 0, 0);
pub const PLANK: Paint = Paint('w', 4, 10);
pub const WICKER: Paint = Paint('h', -4, -6);

/// The corners of a ring round a place, the first of them `turn` of a step round.
pub fn ring(at: V, r: f64, n: usize, turn: f64) -> Vec<V> {
    (0..n)
        .map(|k| {
            let (sin, cos) = ((k as f64 + turn) / n as f64 * TAU).sin_cos();
            [at[0] + r * cos, at[1] + r * sin, at[2]]
        })
        .collect()
}

/// The faces between two rings, the second of which may be a point.
pub fn band(piece: &mut Piece, p: &[V], q: &[V], paint: Paint) {
    for k in 0..p.len() {
        let n = (k + 1) % p.len();
        if key(q[k]) == key(q[n]) {
            piece.tri([p[k], p[n], q[k]], paint);
        } else {
            piece.quad([p[k], p[n], q[n], q[k]], paint);
        }
    }
}

/// A round thing on `at`: rings from its foot up, each a radius and a height, the last
/// one closed over. Gives back the rings.
pub fn turned(piece: &mut Piece, at: V, rows: &[P], n: usize, turn: f64, paint: Paint) -> Vec<Vec<V>> {
    let rings: Vec<Vec<V>> =
        rows.iter().map(|&[r, z]| ring(add(at, [0.0, 0.0, z]), r, n, turn)).collect();
    for pair in rings.windows(2) {
        band(piece, &pair[0], &pair[1], paint);
    }
    if rows[rows.len() - 1][0] > 0.0 {
        piece.fan(&rings[rings.len() - 1], paint);
    }
    rings
}

pub fn hoop(out: &mut Sheet, ring: &[V], nib: Nib) {
    let mut whole = ring.to_vec();
    whole.push(ring[0]);
    out.line(&whole, nib);
}

/// Moves what was made about the origin to its place, turned.
pub fn put(sheet: &mut Sheet, [x, y, z]: V, turn: f64) {
    let (sin, cos) = turn.sin_cos();
    sheet.moved(|p| [x + p[0] * cos - p[1] * sin, y + p[0] * sin + p[1] * cos, z + p[2]]);
}

/// A thing made about the origin, set down at its place.
pub fn set(out: &mut Sheet, at: V, turn: f64, make: impl FnOnce(&mut Sheet)) {
    let mut one = Sheet::default();
    make(&mut one);
    put(&mut one, at, turn);
    out.0.append(&mut one.0);
}

/// A round bush, as wide as `r` and as high as `high`, with a few leaves drawn on it.
pub fn bush(out: &mut Sheet, at: V, r: f64, high: f64, n: usize, tone: Paint, curls: &[P]) {
    let rows = [[0.78, 0.0], [1.0, 0.36], [0.72, 0.78], [0.0, 1.0]].map(|[w, z]| [w * r, z * high]);
    out.piece(Some(("outline", LEAFY)), |piece| {
        turned(piece, at, &rows, n, 0.3, tone);
    });
    for &[a, t] in curls {
        // On a ball a little over it, `t` down from its top.
        let on = |a: f64, t: f64| {
            let up = 0.36 + 0.64 * t.cos();
            let out = 1.03 * t.sin();
            add(at, [out * r * a.cos(), out * r * a.sin(), up * high * 1.03])
        };
        let curl = [on(a - 0.3, t), on(a - 0.12, t + 0.2), on(a + 0.12, t + 0.2), on(a + 0.3, t)];
        out.line(&curl, "e 1.1 fine");
    }
}

/// The line round a flower, a darker shade of its own.
fn petal(paint: Paint) -> Nib {
    match paint.0 {
        'A' => "B 0.9 fine",
        'O' => "r 0.9 fine",
        'P' => "2 0.9 fine",
        _ => "I 0.8 fine",
    }
}

/// A flower, or a tuft of them, from above.
pub fn bloom(out: &mut Sheet, at: V, r: f64, paint: Paint) {
    out.piece(Some(("outline", petal(paint))), |piece| {
        turned(piece, at, &[[r, 0.0], [0.0, r * 0.7]], 5, 0.25, paint);
    });
}

/// A clipped hedge along `points`, and round to the first of them if `closed`: its
/// sides, and its top in the light.
pub fn hedge(out: &mut Sheet, points: &[P], closed: bool, [wide, high]: P, [side, top]: [Paint; 2], nib: Nib) {
    let n = points.len();
    let way = |a: P, b: P| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    // Its two rims, which go round a corner as far from the line as on the straight.
    let rims: Vec<[P; 2]> = (0..n)
        .map(|k| {
            let before = (closed || k > 0).then(|| way(points[(k + n - 1) % n], points[k]));
            let after = (closed || k + 1 < n).then(|| way(points[k], points[(k + 1) % n]));
            let (p, q) = (before.or(after).unwrap_or([1.0, 0.0]), after.or(before).unwrap_or([1.0, 0.0]));
            let sum = [-p[1] - q[1], p[0] + q[0]];
            let by = wide / (1.0 + p[0] * q[0] + p[1] * q[1]);
            [1.0, -1.0].map(|s| [points[k][0] + sum[0] * by / 2.0 * s, points[k][1] + sum[1] * by / 2.0 * s])
        })
        .collect();
    out.edged(nib, |piece| {
        let at = |[x, y]: P, z: f64| [x, y, z];
        for k in 0..if closed { n } else { n - 1 } {
            let (a, b) = (rims[k], rims[(k + 1) % n]);
            piece.quad([at(a[0], high), at(a[1], high), at(b[1], high), at(b[0], high)], top);
            for s in 0..2 {
                piece.quad([at(a[s], 0.6), at(b[s], 0.6), at(b[s], high), at(a[s], high)], side);
            }
        }
        if !closed {
            for [a, b] in [rims[0], rims[n - 1]] {
                piece.quad([at(a, 0.6), at(b, 0.6), at(b, high), at(a, high)], side);
            }
        }
    });
}

/// A bench along x.
pub fn bench(out: &mut Sheet, half: f64, leg: Paint, seat: Paint) {
    out.edged(EDGE, |piece| {
        for s in [-1.0, 1.0] {
            let x = s * (half - 7.0);
            piece.walls([x - 3.5, -6.0, 0.0], [x + 3.5, 6.0, 15.5], leg);
        }
        piece.cuboid([-half, -9.0, 15.5], [half, 9.0, 20.5], seat);
    });
}

/// A barrel by its foot's middle, `k` as big as a common one.
pub fn barrel(out: &mut Sheet, at: V, k: f64, lid: Paint) {
    let staves = [[10.6, 0.0], [13.0, 9.5], [13.0, 21.0], [10.8, 31.0]].map(|[r, z]| [r * k, z * k]);
    let mut rings = Vec::new();
    out.piece(Some(("outline", JOINT)), |piece| {
        rings = turned(piece, at, &staves, 8, 0.5, Paint('w', 0, 4));
        piece.faces.truncate(48);
    });
    for ring in &rings[1..3] {
        hoop(out, ring, "I 1.6 fine");
    }
    out.edged(EDGE, |piece| piece.fan(&rings[3], lid));
}

/// An apple or the like, of ten faces.
pub fn fruit(out: &mut Sheet, at: V, r: f64, paint: Paint) {
    out.piece(Some(("outline", SMALL)), |piece| {
        turned(piece, at, &[[r, 0.0], [r * 0.9, r * 0.9], [0.0, r * 1.5]], 5, 0.2, paint);
    });
}

/// A basket heaped with something.
pub fn basket(out: &mut Sheet, at: V, r: f64, paint: Paint) {
    let high = r * 1.05;
    let mut rings = Vec::new();
    out.piece(Some(("outline", EDGE)), |piece| {
        rings = turned(piece, at, &[[r * 0.74, 0.0], [r, high]], 8, 0.5, WICKER);
    });
    hoop(out, &rings[1], EDGE);
    for (a, off, z) in [(0.5, 0.5, 0.9), (2.1, 0.5, 0.9), (3.7, 0.5, 0.9), (5.2, 0.5, 0.9), (0.0, 0.0, 1.35)] {
        let (sin, cos) = f64::sin_cos(a);
        fruit(out, add(at, [off * r * cos, off * r * sin, high * z]), r * 0.42, paint);
    }
}

/// A round tub, and the earth in it.
pub fn tub(out: &mut Sheet, at: V, [r, high]: P, paint: Paint) {
    let mut rings = Vec::new();
    out.edged("I 1.3 crease 50", |piece| {
        rings = turned(piece, at, &[[r * 0.8, 0.0], [r, high]], 8, 0.5, paint);
    });
    for t in [0.28, 0.78] {
        let hoops = ring(add(at, [0.0, 0.0, high * t]), r * (0.8 + 0.2 * t) + 0.5, 8, 0.5);
        hoop(out, &hoops, "I 1.6 fine");
    }
    out.plain(|piece| piece.fan(&ring(add(at, [0.0, 0.0, high + 0.5]), r - 2.2, 8, 0.5), Paint('u', 0, 4)));
}

/// A small tree clipped round, in its tub.
pub fn tub_tree(out: &mut Sheet, at: V, tone: Paint) {
    tub(out, at, [15.0, 21.0], PLANK);
    out.edged(EDGE, |piece| {
        bar(piece, add(at, [0.0, 0.0, 20.0]), add(at, [1.0, 0.0, 46.0]), 5.0, OAK);
    });
    out.piece(Some(("outline", "e 2")), |piece| {
        let rows = [[8.0, 0.0], [21.0, 11.0], [24.5, 26.0], [16.5, 42.0], [0.0, 50.0]];
        turned(piece, add(at, [0.0, 0.0, 40.0]), &rows, 9, 0.3, tone);
    });
    let on = |a: f64, r: f64, z: f64| add(at, [r * a.cos(), r * a.sin(), 40.0 + z]);
    for a in [0.6, 1.7, 3.0, 4.2, 5.4] {
        for (r, z, step) in [(18.8, 37.5, 0.0), (23.4, 22.0, 0.6)] {
            let a = a + step;
            out.line(&[on(a - 0.2, r, z), on(a, r + 0.8, z - 3.0), on(a + 0.2, r, z)], "e 1.2 fine");
        }
    }
}

/// A tub of flowers.
pub fn tub_flowers(out: &mut Sheet, at: V, paints: [Paint; 3]) {
    tub(out, at, [15.0, 17.0], Paint('t', 0, 6));
    bush(out, add(at, [0.0, 0.0, 15.0]), 16.0, 13.0, 8, Paint('f', 0, 5), &[]);
    for (many, r, z, paint) in [(8, 14.0, 22.0, 0), (5, 7.4, 26.0, 1), (1, 0.0, 28.0, 2)] {
        for p in ring(add(at, [0.0, 0.0, z]), r, many, 0.2) {
            bloom(out, p, 4.3, paints[paint]);
        }
    }
}

/// A wheel that faces y, `r` round, with its middle at the origin: `deep` through, its
/// felloes `rim` wide and its spokes.
pub fn wheel(out: &mut Sheet, r: f64, rim: f64, deep: f64, spokes: usize, paint: Paint, nib: Nib) {
    const SIDES: usize = 14;
    let at = |r: f64, y: f64| -> Vec<V> {
        ring([0.0; 3], r, SIDES, 0.0).iter().map(|p| [p[0], y, p[1]]).collect()
    };
    let (h, inner) = (deep / 2.0, r - rim);
    for k in 0..spokes {
        let (sin, cos) = ((k as f64 + 0.5) / spokes as f64 * TAU).sin_cos();
        out.line(&[[cos * 2.0, 0.0, sin * 2.0], [cos * (inner + 1.0), 0.0, sin * (inner + 1.0)]], nib);
    }
    out.edged("I 1.2 crease 50", |piece| {
        band(piece, &at(r, h), &at(inner, h), paint);
        band(piece, &at(r, -h), &at(inner, -h), paint);
        band(piece, &at(r, h), &at(r, -h), paint);
        band(piece, &at(inner, h), &at(inner, -h), paint);
    });
}

/// A small gable over a front, its ridge along y, which goes back into `roof`: half its
/// width, its front, and how high its eaves and its ridge are.
pub struct Gablet {
    pub x: f64,
    pub half: f64,
    pub far: f64,
    pub low: f64,
    pub high: f64,
    /// Where its ridge and its eaves end within the roof.
    pub back: P,
    pub wash: Paint,
    pub nib: Nib,
}

impl Gablet {
    /// Gives back its face, to draw on, and its roof.
    pub fn build(&self, out: &mut Sheet, roof: &Piece, wall: Paint) -> (Wall, Piece) {
        let &Gablet { x, half, far, low, high, back: [ridge, eave], wash, nib } = self;
        let thick = 5.0;
        let mut body = Piece { ink: Some(("edges", BOLD)), ..Piece::default() };
        for s in [-1.0, 1.0] {
            let (a, b) = ([x + s * half, far, low], [x, far, high]);
            let (c, d) = ([x, ridge, high], [x + s * half, eave, low]);
            body.quad([a, b, c, d], wash);
            let down = |p: V| [p[0], p[1], p[2] - thick * 1.5];
            body.quad([a, b, down(b), down(a)], Paint('w', 0, 5));
            body.quad([a, d, down(d), down(a)], Paint(wash.0, wash.1, wash.2 - 12));
            body.quad([down(a), down(b), down(c), down(d)], Paint('u', 0, 0));
        }
        let steep = high - low;
        for s in [-1.0, 1.0] {
            let n = mul(unit([s * steep, 0.0, half]), OVER);
            let at = |t: f64, y: f64| add([x + s * half * (1.0 - t), y, low + steep * t], n);
            for (row, t) in [0.26, 0.52, 0.78].into_iter().enumerate() {
                let from = eave + (ridge - eave) * t + 4.0;
                let many = ((far - 2.0 - from) / 15.0).round().max(1.0) as usize;
                let y = |k: f64| from + (far - 2.0 - from) * k / many as f64;
                out.line(&[at(t, y(0.0)), at(t, y(many as f64))], nib);
                for k in 1..many {
                    let k = k as f64 - 0.5 * (row % 2) as f64;
                    out.line(&[at(t, y(k)), at(t + 0.2, y(k))], nib);
                }
            }
        }
        let line = joints(roof, &body, OVER + 0.2);
        let whole = Piece { faces: body.faces.clone(), ..Piece::default() };
        out.0.extend([body, line]);
        let on = Wall([x, far - 7.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let face = [[-half + 5.0, low - 5.0], [half - 5.0, low - 5.0], [0.0, high - 10.0]];
        out.plain(|piece| piece.fan(&on.all(&face, 0.0), wall));
        out.line(&on.all(&[face[0], face[2], face[1]], 0.3), EDGE);
        (on, whole)
    }
}

/// A stone chimney over the ground's `[x, y]`, half of it each way, from under a roof to
/// its top, with the line where it comes out.
pub fn chimney(it: &mut crate::houses::House, roof: &Piece, [x, y]: P, [w, d]: P, [foot, top]: P, brick: Paint) {
    let mut shaft = Piece { ink: Some(("edges", BOLD)), ..Piece::default() };
    shaft.walls([x - w, y - d, foot], [x + w, y + d, top - 4.0], brick);
    it.base.0.push(joints(roof, &shaft, OVER + 0.2));
    it.base.0.push(shaft);
    let rim = |more: f64, z: f64| ([x - w - more, y - d - more, z], [x + w + more, y + d + more, z]);
    it.rest.edged(EDGE, |piece| piece.cuboid(rim(3.5, top - 9.0).0, rim(3.5, top).1, Paint('4', 0, 0)));
    let (a, b) = rim(-3.5, top);
    it.rest.edged(EDGE, |piece| piece.level(a, b, top + 0.5, Paint('I', 0, 0)));
}

/// Cuts off what is hidden of the lines on a roof, where something stands on it: a line
/// that ends just under a face comes through it as a tick.
pub fn trim(sheet: &mut Sheet, hidden: impl Fn(V) -> bool) {
    const STEPS: usize = 16;
    for piece in &mut sheet.0 {
        piece.lines.retain_mut(|(a, b, _)| {
            let at = |k: usize| add(mul(*a, 1.0 - k as f64 / STEPS as f64), mul(*b, k as f64 / STEPS as f64));
            let seen = |k: &usize| !hidden(at(*k));
            let Some(from) = (0..=STEPS).find(seen) else { return false };
            let to = (from..=STEPS).take_while(seen).last().unwrap_or(from);
            (*a, *b) = (at(from), at(to));
            to > from
        });
    }
}

/// Whether a place is within a shaft by its middle and half of it each way, or close by.
pub fn within([x, y]: P, [w, d]: P) -> impl Fn(V) -> bool {
    move |p| (p[0] - x).abs() < w + 1.6 && (p[1] - y).abs() < d + 1.6
}

/// Points of an arc in a plane, from one angle to another.
pub fn arc([x, y]: P, r: P, [from, to]: P, steps: usize) -> Vec<P> {
    (0..=steps)
        .map(|k| from + (to - from) * k as f64 / steps as f64)
        .map(|a| [x + r[0] * a.cos(), y + r[1] * a.sin()])
        .collect()
}

/// Half a turn, over the top from the right to the left.
pub const OVER_TOP: P = [0.0, PI];
