//! What the shop and the cottage both take: bars, round things in rings, the height
//! of a roof over a place, and the lines where something comes out of it.

use crate::kit::*;

/// A square bar from `a` to `b`, `w` thick, with its ends.
pub fn bar(piece: &mut Piece, a: V, b: V, w: f64, paint: Paint) {
    let way = unit(add(b, mul(a, -1.0)));
    let up = if way[2].abs() > 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = mul(unit(cross(way, up)), w / 2.0);
    let v = mul(unit(cross(way, u)), w / 2.0);
    let ring = |p: V| {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .map(|(s, t)| add(p, add(mul(u, s), mul(v, t))))
    };
    let (p, q) = (ring(a), ring(b));
    for k in 0..4 {
        let n = (k + 1) % 4;
        piece.quad([p[k], p[n], q[n], q[k]], paint);
    }
    piece.quad(p, paint);
    piece.quad(q, paint);
}

/// A round thing on `at` of `sides` sides: rings from the foot up, each by how
/// much of `size` it is wide and how high it lies, and closed by a last one of 0.
pub fn mound(piece: &mut Piece, at: V, size: P, rings: &[P], sides: usize, paint: Paint) {
    let ring = |[wide, z]: P| -> Vec<V> {
        (0..sides)
            .map(|k| {
                let (sin, cos) =
                    ((k as f64 + 0.3) / sides as f64 * std::f64::consts::TAU).sin_cos();
                add(at, [cos * size[0] * wide, sin * size[1] * wide, z])
            })
            .collect()
    };
    for pair in rings.windows(2) {
        let (p, q) = (ring(pair[0]), ring(pair[1]));
        for k in 0..sides {
            let n = (k + 1) % sides;
            if pair[1][0] == 0.0 {
                piece.tri([p[k], p[n], q[k]], paint);
            } else {
                piece.quad([p[k], p[n], q[n], q[k]], paint);
            }
        }
    }
}

/// How high the topmost face is over a place on the ground, if one is there.
pub fn height(piece: &Piece, [x, y]: P) -> Option<f64> {
    let over = |[a, b, c]: [V; 3]| {
        let side = |p: V, q: V| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
        let (u, v, w) = (side(b, c), side(c, a), side(a, b));
        let whole = u + v + w;
        let inside = whole.abs() > 1e-6 && [u, v, w].iter().all(|s| s / whole >= -1e-9);
        inside.then(|| (a[2] * u + b[2] * v + c[2] * w) / whole)
    };
    (piece.faces.iter())
        .filter_map(|&(points, _)| over(points))
        .reduce(f64::max)
}

/// Where something comes out of a roof: a line along each place where a face of the
/// one goes through a face of the other, `over` higher than it. The undersides,
/// which are of the darkest wood, have none.
pub fn joints(roof: &Piece, through: &Piece, over: f64) -> Piece {
    let mut piece = Piece::default();
    for (a, _) in roof.faces.iter().filter(|(_, paint)| paint.0 != 'u') {
        for (b, _) in &through.faces {
            let ends: Vec<V> = pierced(a, b).chain(pierced(b, a)).collect();
            if let [p, .., q] = ends[..] {
                let [p, q] = [p, q].map(|p| add(p, [0.0, 0.0, over]));
                // Two crumbs by a corner may be one in the file, which takes one line.
                let same = |l: &(V, V, Nib)| {
                    let ends = [key(l.0), key(l.1)];
                    ends == [key(p), key(q)] || ends == [key(q), key(p)]
                };
                if !piece.lines.iter().any(same) {
                    piece.lines.push((p, q, JOINT));
                }
            }
        }
    }
    piece
}

/// The places where the sides of one triangle go through another.
fn pierced<'a>(sides: &'a [V; 3], face: &'a [V; 3]) -> impl Iterator<Item = V> + 'a {
    let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let from = |a: V, b: V| add(b, mul(a, -1.0));
    let out = cross(from(face[0], face[1]), from(face[0], face[2]));
    (0..3).filter_map(move |k| {
        let (p, q) = (sides[k], sides[(k + 1) % 3]);
        let (over, under) = (dot(from(face[0], p), out), dot(from(face[0], q), out));
        if over * under >= 0.0 {
            return None;
        }
        let at = add(p, mul(from(p, q), over / (over - under)));
        let within = |n: usize| {
            let (a, b) = (face[n], face[(n + 1) % 3]);
            dot(cross(from(a, b), from(a, at)), out) >= 0.0
        };
        (0..3).all(within).then_some(at)
    })
}
