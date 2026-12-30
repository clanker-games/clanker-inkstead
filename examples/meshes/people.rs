//! The townspeople, and what they carry: each faces +x, its origin on the ground
//! between its feet, and what is carried is in the frame of the one who carries it.
//! A robe ends over the ground and hides the legs, so that a walk is a bob of the
//! body and two shoes. They are drawn in the hundreds: a body is one mesh, few faces
//! and fewer lines.

use std::f64::consts::TAU;

use crate::kit::*;

/// Points round something, in order.
pub type Ring = Vec<V>;

/// `many` points round a middle. Column `k`, between points `k` and `k + 1`, faces
/// `u` turned `k` of `many` parts of the way round to `v` and on.
pub fn ring(at: V, u: V, v: V, many: usize) -> Ring {
    (0..many)
        .map(|k| {
            let (sin, cos) = ((k as f64 - 0.5) / many as f64 * TAU).sin_cos();
            add(at, add(mul(u, cos), mul(v, sin)))
        })
        .collect()
}

/// A level ring that is `rx` and `ry` wide: column 0 is its front, at +x.
pub fn level(x: f64, z: f64, rx: f64, ry: f64, many: usize) -> Ring {
    ring([x, 0.0, z], [rx, 0.0, 0.0], [0.0, ry, 0.0], many)
}

/// Rings square to a path of places, each with how wide it is along `side` and across
/// it. For a path to +x with `side` +y, column 0 is the +y side and the next are up;
/// for a path up, the next are back, at -x.
pub fn tube(path: &[(V, f64, f64)], side: V, many: usize) -> Vec<Ring> {
    (0..path.len())
        .map(|k| {
            let (from, to) = (path[k.saturating_sub(1)].0, path[(k + 1).min(path.len() - 1)].0);
            let way = unit(cross(add(to, mul(from, -1.0)), side));
            let (at, wide, high) = path[k];
            ring(at, mul(side, wide), mul(way, high), many)
        })
        .collect()
}

pub const Y: V = [0.0, 1.0, 0.0];

/// The skin from ring to ring, painted by band and column. With a `seam`, there is a
/// line wherever two paints meet.
pub fn loft(piece: &mut Piece, rings: &[Ring], paint: impl Fn(usize, usize) -> Paint, seam: Option<Nib>) {
    let many = rings[0].len();
    let same = |a: Paint, b: Paint| (a.0, a.1, a.2) == (b.0, b.1, b.2);
    for (band, pair) in rings.windows(2).enumerate() {
        let (low, high) = (&pair[0], &pair[1]);
        for k in 0..many {
            let n = (k + 1) % many;
            piece.quad([low[k], low[n], high[n], high[k]], paint(band, k));
            let Some(nib) = seam else { continue };
            if !same(paint(band, k), paint(band, n)) {
                piece.lines.push((low[n], high[n], nib));
            }
            if band > 0 && !same(paint(band, k), paint(band - 1, k)) {
                piece.lines.push((low[k], low[n], nib));
            }
        }
    }
}

/// From a ring to a point.
pub fn tip(piece: &mut Piece, ring: &Ring, to: V, paint: impl Fn(usize) -> Paint) {
    for k in 0..ring.len() {
        piece.tri([ring[k], ring[(k + 1) % ring.len()], to], paint(k));
    }
}

/// The outline of a part of a figure, and of a small one.
pub const RIM: Nib = "I 1.5";
pub const THIN: Nib = "I 1.1";
const SEAM: Nib = "I 0.9 fine";

const RED: Paint = Paint('V', 2, 6);
const BLUE: Paint = Paint('A', -4, 4);
const GREEN: Paint = Paint('f', -8, 2);
const OCHRE: Paint = Paint('O', -3, 2);
const WHITE: Paint = Paint('P', 0, 1);
pub const SKIN: Paint = Paint('R', -15, -3);
const STRAW: Paint = Paint('k', 0, 2);

/// What is on a head.
#[derive(Clone, Copy)]
enum Hat {
    /// With its cape on the shoulders.
    Hood(Paint),
    Cap(Paint),
    /// White cloth round the face, down to the shoulders.
    Wimple(Paint),
    /// Cloth over the hair, tied behind.
    Kerchief(Paint),
    Straw,
    /// A roll of cloth with a tail of it over one shoulder.
    Roll(Paint),
    Tonsure,
    None,
}

struct Figure {
    name: &'static str,
    robe: Paint,
    sleeves: Paint,
    /// The lines of the folds, and of the belt.
    fold: Nib,
    belt: Nib,
    apron: bool,
    hat: Hat,
    hair: Paint,
    beard: bool,
    /// The robe: half its width at the hem, at the waist, and how high the waist is.
    hem: f64,
    waist: f64,
    high: f64,
    /// A band at the hem.
    band: Option<Paint>,
    /// A tunic that ends over the knees, with leggings under it.
    legs: Option<Paint>,
    child: bool,
    lean: f64,
}

const MAN: Figure = Figure {
    name: "",
    robe: RED,
    sleeves: RED,
    fold: "r 1.2 fine",
    belt: "u 1.7 fine",
    apron: false,
    hat: Hat::None,
    hair: Paint('v', 0, 0),
    beard: false,
    hem: 12.0,
    waist: 8.8,
    high: 34.0,
    band: None,
    legs: None,
    child: false,
    lean: 0.0,
};
const WOMAN: Figure = Figure {
    hem: 14.0,
    waist: 7.4,
    high: 40.0,
    belt: "o 1.8 fine",
    ..MAN
};

const FOLD_RED: Nib = "r 1.3 fine";
const FOLD_BLUE: Nib = "B 1.3 fine";
const FOLD_GREEN: Nib = "e 1.3 fine";
const FOLD_OCHRE: Nib = "M 1.3 fine";
const FOLD_BROWN: Nib = "u 1.3 fine";

fn figures() -> Vec<Figure> {
    let dark = Paint('B', 0, 6);
    vec![
        Figure { name: "man_0", hat: Hat::Hood(dark), fold: FOLD_RED, lean: 0.02, ..MAN },
        Figure {
            name: "man_1",
            robe: BLUE,
            sleeves: BLUE,
            fold: FOLD_BLUE,
            hat: Hat::Cap(RED),
            hair: Paint('j', -6, -8),
            hem: 11.5,
            lean: -0.02,
            ..MAN
        },
        Figure {
            name: "man_2",
            robe: GREEN,
            sleeves: GREEN,
            fold: FOLD_GREEN,
            hat: Hat::Hood(Paint('t', 0, 0)),
            hair: Paint('s', 0, -8),
            beard: true,
            hem: 12.5,
            lean: 0.045,
            ..MAN
        },
        Figure {
            name: "man_3",
            robe: OCHRE,
            sleeves: OCHRE,
            fold: FOLD_OCHRE,
            hat: Hat::Cap(Paint('e', 0, 2)),
            hair: Paint('u', 0, 2),
            beard: true,
            waist: 9.4,
            ..MAN
        },
        Figure {
            name: "woman_0",
            robe: BLUE,
            sleeves: BLUE,
            fold: FOLD_BLUE,
            hat: Hat::Wimple(WHITE),
            lean: 0.02,
            ..WOMAN
        },
        Figure {
            name: "woman_1",
            robe: RED,
            sleeves: Paint('o', 0, 0),
            fold: FOLD_RED,
            apron: true,
            hat: Hat::Kerchief(WHITE),
            hair: Paint('O', -10, -12),
            ..WOMAN
        },
        Figure {
            name: "woman_2",
            robe: GREEN,
            sleeves: GREEN,
            fold: FOLD_GREEN,
            belt: "O 1.8 fine",
            hat: Hat::Wimple(WHITE),
            hem: 13.4,
            lean: -0.025,
            ..WOMAN
        },
        Figure {
            name: "woman_3",
            robe: OCHRE,
            sleeves: Paint('t', 0, 2),
            fold: FOLD_OCHRE,
            belt: "r 2 fine",
            apron: true,
            hat: Hat::Kerchief(RED),
            hem: 14.5,
            lean: 0.03,
            ..WOMAN
        },
        Figure {
            name: "child_0",
            robe: Paint('b', 0, 2),
            sleeves: Paint('b', 0, 2),
            fold: FOLD_BLUE,
            hair: Paint('O', -4, -4),
            child: true,
            ..MAN
        },
        Figure {
            name: "child_1",
            robe: Paint('V', 10, 14),
            sleeves: Paint('V', 10, 14),
            fold: FOLD_RED,
            belt: "o 1.8 fine",
            hat: Hat::Cap(WHITE),
            child: true,
            hem: 13.0,
            ..MAN
        },
        Figure {
            name: "monk",
            robe: Paint('w', 2, 2),
            sleeves: Paint('w', 2, 2),
            fold: FOLD_BROWN,
            belt: "p 1.6 fine",
            hat: Hat::Tonsure,
            hair: Paint('u', 0, 0),
            hem: 12.5,
            waist: 9.8,
            lean: 0.03,
            ..MAN
        },
        Figure {
            name: "farmer_0",
            robe: Paint('p', 0, -4),
            sleeves: Paint('p', 0, -4),
            fold: "M 1.3 fine",
            hat: Hat::Straw,
            legs: Some(Paint('v', 0, 6)),
            hem: 11.5,
            lean: 0.04,
            ..MAN
        },
        Figure {
            name: "farmer_1",
            robe: Paint('g', -14, -6),
            sleeves: Paint('p', 0, 0),
            fold: FOLD_GREEN,
            hat: Hat::Straw,
            hair: Paint('j', -4, -10),
            beard: true,
            legs: Some(Paint('M', 0, -6)),
            hem: 11.5,
            lean: -0.02,
            ..MAN
        },
        Figure {
            name: "merchant",
            robe: Paint('B', 58, -2),
            sleeves: Paint('B', 58, -2),
            fold: "I 1.2 fine",
            belt: "O 2 fine",
            hat: Hat::Roll(RED),
            hair: Paint('v', 0, 4),
            beard: true,
            hem: 14.5,
            waist: 11.0,
            band: Some(Paint('O', 0, 0)),
            ..MAN
        },
    ]
}

/// Where a robe ends, over the ground, and a short tunic.
const HEM: f64 = 6.0;
const SHORT: f64 = 21.0;
/// The hands, together before the belly.
const HANDS: V = [11.0, 0.0, 42.0];
/// The middle of a head.
const HEAD: f64 = 62.0;
const AROUND: usize = 8;

fn body(out: &mut Sheet, it: &Figure) {
    let foot = if it.legs.is_some() { SHORT } else { HEM };
    if let Some(paint) = it.legs {
        for s in [-1.0, 1.0] {
            let path = [([0.0, s * 5.0, 4.0], 3.0, 3.2), ([0.0, s * 4.6, SHORT + 5.0], 4.0, 4.4)];
            out.piece(Some(("outline", THIN)), |piece| {
                loft(piece, &tube(&path, Y, 4), |_, _| paint, None);
            });
        }
    }
    let cape = match it.hat {
        Hat::Hood(paint) | Hat::Wimple(paint) => paint,
        Hat::Roll(_) => WHITE,
        _ => it.robe,
    };
    let mut rings = vec![
        level(0.4, foot, it.hem * 0.92, it.hem, AROUND),
        level(0.0, it.high, it.waist * 0.88, it.waist, AROUND),
        level(-0.6, 51.0, 6.6, 9.8, AROUND),
        level(-0.6, 57.0, 3.6, 4.0, AROUND),
    ];
    // A hem that is not quite level.
    for (k, point) in rings[0].iter_mut().enumerate() {
        point[2] += [0.0, 0.9, 0.2, 1.1, 0.4, 0.0, 1.0, 0.3][k % 8];
    }
    let at = |k: f64, t: f64, over: f64| {
        let on = |ring: &Ring| {
            let (a, f) = (k.floor(), k - k.floor());
            let (p, q) = (ring[a as usize % AROUND], ring[(a as usize + 1) % AROUND]);
            add(mul(p, 1.0 - f), mul(q, f))
        };
        let [x, y, z] = add(mul(on(&rings[0]), 1.0 - t), mul(on(&rings[1]), t));
        let far = x.hypot(y);
        [x + x / far * over, y + y / far * over, z]
    };
    let mut lines = Vec::new();
    // The middle of column k is at k + 0.5.
    for (k, from, to) in [(0.95, 0.03, 0.6), (2.6, 0.03, 0.48), (4.3, 0.03, 0.62), (5.7, 0.03, 0.4), (7.2, 0.03, 0.55)] {
        let fold = if it.apron && !(2.0..7.0).contains(&k) { "3 1.3 fine" } else { it.fold };
        lines.push((at(k, from, 0.3), at(k + 0.08, to, 0.3), fold));
    }
    // Under the arms it would come through the sleeves.
    let bare = |k: usize| it.high < 36.0 || (3..6).contains(&k);
    for k in (0..AROUND).filter(|&k| bare(k)) {
        lines.push((rings[1][k], rings[1][(k + 1) % AROUND], it.belt));
    }
    let apron = |k: usize| it.apron && (k <= 1 || k == AROUND - 1);
    if it.apron {
        for k in [2, AROUND - 1] {
            lines.push((rings[0][k], rings[1][k], SEAM));
        }
    }
    if let Some(paint) = it.band {
        let low: Ring = (0..AROUND).map(|k| at(k as f64, 0.0, 0.5)).collect();
        let high: Ring = (0..AROUND).map(|k| at(k as f64, 0.13, 0.5)).collect();
        out.piece(Some(("outline", THIN)), |piece| loft(piece, &[low, high], |_, _| paint, None));
    }
    out.piece(Some(("outline", RIM)), |piece| {
        let paint = |band, k| match band {
            0 if apron(k) => WHITE,
            2 => cape,
            _ => it.robe,
        };
        loft(piece, &rings, paint, None);
        piece.fan(&rings[0], it.robe);
        piece.lines.append(&mut lines);
        if !matches!(it.hat, Hat::Straw | Hat::Cap(_) | Hat::Kerchief(_) | Hat::None | Hat::Tonsure) {
            for k in 0..AROUND {
                piece.lines.push((rings[2][k], rings[2][(k + 1) % AROUND], SEAM));
            }
        }
    });
}

/// The sleeves, wide at the cuff, and the hands together before the belly.
fn arms(out: &mut Sheet, it: &Figure) {
    let [x, _, z] = HANDS;
    for s in [-1.0, 1.0] {
        let path = [
            ([-0.6, s * 8.0, 50.5], 3.4, 3.6),
            ([1.6, s * 12.0, 40.5], 3.8, 4.0),
            ([x - 1.0, s * 3.8, z - 1.2], 3.0, 4.6),
        ];
        // Across the arm and level, at each of its joints.
        let across = [[1.0, 0.0, 0.0], [0.7, -s * 0.7, 0.0], [0.45, s * 0.9, 0.0]];
        let up = [[0.0, s * 0.7, 0.7], [0.3, s * 0.3, 0.9], [0.0, 0.0, 1.0]];
        let rings: Vec<Ring> = (0..3)
            .map(|k| ring(path[k].0, mul(unit(across[k]), path[k].1), mul(unit(up[k]), path[k].2), 4))
            .collect();
        out.piece(Some(("outline", THIN)), |piece| {
            loft(piece, &rings, |_, _| it.sleeves, None);
            piece.fan(&rings[2], it.sleeves);
        });
    }
    out.piece(Some(("outline", THIN)), |piece| {
        let rings = tube(&[([x - 2.0, 0.0, z], 3.4, 2.6), ([x + 2.6, 0.0, z + 0.4], 2.6, 2.0)], Y, 4);
        loft(piece, &rings, |_, _| SKIN, None);
        piece.fan(&rings[1], SKIN);
    });
}

/// How many columns a head has: 0 and the one at each side of it are its face.
const FACE: usize = 7;

/// A head with what is on it, its middle at the origin.
fn head(out: &mut Sheet, it: &Figure) {
    let face = |k: usize| k <= 1 || k == FACE - 1;
    let hair = match it.hat {
        Hat::Hood(paint) | Hat::Wimple(paint) => paint,
        _ => it.hair,
    };
    let over = match it.hat {
        Hat::Kerchief(paint) => paint,
        _ => hair,
    };
    let beard = if it.beard { it.hair } else { SKIN };
    let mut rings = vec![
        level(0.8, -7.0, 4.8, 4.8, FACE),
        level(0.2, -1.4, 7.4, 7.2, FACE),
        level(-0.2, 4.2, 7.2, 7.2, FACE),
    ];
    if matches!(it.hat, Hat::Wimple(_)) {
        // Down to the shoulders, but for the face.
        for (k, point) in rings[0].iter_mut().enumerate() {
            if k > 2 && k < FACE - 1 {
                *point = [point[0] * 1.5 - 1.0, point[1] * 1.7, -10.5];
            }
        }
    }
    let paint = |band: usize, k: usize| match (face(k), band) {
        (true, 0) => beard,
        (true, _) => SKIN,
        (false, 0) => hair,
        _ => over,
    };
    let top = match it.hat {
        Hat::Hood(_) => [-6.5, 0.0, 9.6],
        Hat::Kerchief(_) => [-2.5, 0.0, 9.0],
        _ => [-0.8, 0.0, 8.6],
    };
    out.piece(Some(("outline", RIM)), |piece| {
        loft(piece, &rings, paint, Some(SEAM));
        match it.hat {
            Hat::Tonsure => {
                let crown = level(-0.6, 7.6, 5.0, 5.0, FACE);
                let rows = [rings[2].clone(), crown.clone()];
                loft(piece, &rows, |_, _| it.hair, None);
                piece.fan(&crown, SKIN);
                for row in &rows {
                    for k in 0..FACE {
                        piece.lines.push((row[k], row[(k + 1) % FACE], SEAM));
                    }
                }
            }
            Hat::Straw | Hat::Cap(_) | Hat::Roll(_) => {}
            _ => {
                tip(piece, &rings[2], top, |_| over);
                for k in [FACE - 1, 0, 1] {
                    piece.lines.push((rings[2][k], rings[2][(k + 1) % FACE], SEAM));
                }
            }
        }
        for s in [-1.0, 1.0] {
            let eye = [7.1, s * 2.5, 0.3];
            piece.lines.push((eye, add(eye, [0.0, 0.0, 1.9]), "I 1.5 fine"));
        }
    });
    out.plain(|piece| {
        let nose = [[7.0, 0.0, 1.8], [6.6, -1.5, -2.2], [9.4, 0.0, -1.9], [6.6, 1.5, -2.2]];
        for [a, b, c] in [[0, 1, 2], [0, 2, 3], [1, 2, 3]] {
            piece.tri([nose[a], nose[b], nose[c]], Paint('R', -24, -11));
        }
    });
    match it.hat {
        Hat::Cap(paint) => out.piece(Some(("outline", THIN)), |piece| {
            let rows = [level(-0.4, 2.8, 7.8, 7.8, FACE), level(-0.8, 6.4, 8.6, 8.6, FACE)];
            loft(piece, &rows, |_, _| paint, None);
            tip(piece, &rows[1], [-2.0, 0.6, 10.2], |_| paint);
        }),
        Hat::Straw => {
            let many = 7;
            let brim = level(0.0, 2.6, 14.0, 13.4, many);
            let crown = [level(-0.2, 4.6, 6.8, 6.8, many), level(-0.8, 9.8, 4.6, 4.6, many)];
            out.piece(Some(("outline", THIN)), |piece| {
                loft(piece, &[brim.clone(), crown[0].clone()], |_, _| STRAW, None);
                for k in 0..many {
                    piece.lines.push((brim[k], brim[(k + 1) % many], THIN));
                }
            });
            out.piece(Some(("outline", THIN)), |piece| {
                loft(piece, &crown, |_, _| STRAW, None);
                piece.fan(&crown[1], STRAW);
                for k in 0..many {
                    piece.lines.push((crown[0][k], crown[0][(k + 1) % many], "r 1.8 fine"));
                }
            });
        }
        Hat::Roll(paint) => {
            let rows = [
                level(-0.4, 2.2, 7.6, 7.6, FACE),
                level(-0.6, 5.4, 11.4, 11.4, FACE),
                level(-0.8, 9.0, 8.0, 8.0, FACE),
            ];
            out.piece(Some(("outline", RIM)), |piece| {
                loft(piece, &rows, |_, _| paint, None);
                piece.fan(&rows[2], paint);
                // The tail of it.
                let tail = [[-2.0, 10.0, 7.0], [-6.0, 9.0, 7.0], [-7.0, 11.0, -13.0], [-2.0, 12.0, -14.0]];
                piece.quad(tail, paint);
                for k in 0..4 {
                    piece.lines.push((tail[k], tail[(k + 1) % 4], THIN));
                }
            });
        }
        Hat::Kerchief(paint) => out.piece(Some(("outline", THIN)), |piece| {
            // The knot and its two ends.
            for s in [-1.0, 1.0] {
                let end = [[-6.6, 0.0, 1.0], [-10.5, s * 4.6, -4.0], [-9.5, s * 1.0, -5.5]];
                piece.tri(end, paint);
                for k in 0..3 {
                    piece.lines.push((end[k], end[(k + 1) % 3], THIN));
                }
            }
        }),
        _ => {}
    }
}

fn figure(it: &Figure) -> Sheet {
    let mut out = Sheet::default();
    body(&mut out, it);
    arms(&mut out, it);
    if matches!(it.hat, Hat::Tonsure) {
        // The hood of the habit, down on the back.
        out.piece(Some(("outline", THIN)), |piece| {
            let rings = [level(-1.0, 51.5, 7.4, 9.0, 6), level(-2.6, 57.5, 6.4, 7.0, 6)];
            loft(piece, &rings, |_, _| it.robe, None);
        });
    }
    let (size, neck) = if it.child { (0.92, 0.61) } else { (1.0, 1.0) };
    out.moved(|p| mul(p, neck));
    let mut top = Sheet::default();
    head(&mut top, it);
    let up = 55.0 * neck + (HEAD - 55.0) * size;
    top.moved(|[x, y, z]| [x * size, y * size, z * size + up]);
    out.0.append(&mut top.0);
    // The hands stay where they are, for what is put in them.
    let lean = it.lean;
    out.moved(|[x, y, z]| [x + if z > 45.0 { (z - 45.0) * lean * 3.0 } else { 0.0 }, y, z]);
    out
}

/// One shoe, its ankle over the origin.
fn shoe() -> Sheet {
    let mut out = Sheet::default();
    let leather = Paint('u', 0, 8);
    out.piece(Some(("outline", THIN)), |piece| {
        let low = [[-4.0, -2.4], [4.0, -3.2], [9.6, 0.0], [4.0, 3.2], [-4.0, 2.4]];
        let high = [[-3.6, -2.2, 6.4], [2.4, -2.4, 6.0], [8.0, 0.0, 2.6], [2.4, 2.4, 6.0], [-3.6, 2.2, 6.4]];
        let low: Ring = low.iter().map(|&[x, y]| [x, y, 0.2]).collect();
        loft(piece, &[low.clone(), high.to_vec()], |_, _| leather, None);
        piece.fan(&high, leather);
        piece.fan(&low, leather);
    });
    out
}

/// A round bar from one end to the other.
pub fn bar(piece: &mut Piece, from: (V, f64), to: (V, f64), many: usize, paint: Paint) {
    let way = unit(add(to.0, mul(from.0, -1.0)));
    let side = unit(cross(way, if way[2].abs() > 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
    let rings = tube(&[(from.0, from.1, from.1), (to.0, to.1, to.1)], side, many);
    loft(piece, &rings, |_, _| paint, None);
    for ring in &rings {
        piece.fan(ring, paint);
    }
}

fn yoke() -> Sheet {
    let mut out = Sheet::default();
    let oak = Paint('w', 0, 4);
    out.piece(Some(("outline", THIN)), |piece| {
        let path = [
            ([-6.5, -31.0, 51.5], 1.5, 1.6),
            ([-6.5, -12.0, 55.5], 2.2, 2.2),
            ([-6.5, 12.0, 55.5], 2.2, 2.2),
            ([-6.5, 31.0, 51.5], 1.5, 1.6),
        ];
        let rings = tube(&path, [1.0, 0.0, 0.0], 4);
        loft(piece, &rings, |_, _| oak, None);
        piece.fan(&rings[0], oak);
        piece.fan(&rings[3], oak);
    });
    for s in [-1.0, 1.0] {
        let at = |x: f64, y: f64, z: f64| [x - 6.5, s * 28.0 + y, z];
        out.piece(Some(("outline", "I 1.2")), |piece| {
            let rings = [level(0.0, 13.0, 6.4, 6.4, 7), level(0.0, 27.0, 8.2, 8.2, 7)]
                .map(|ring| ring.iter().map(|&[x, y, z]| at(x, y, z)).collect::<Ring>());
            loft(piece, &rings, |_, _| oak, None);
            piece.fan(&rings[0], oak);
            let water: Ring = rings[1].iter().map(|&[x, y, z]| [x, y, z - 0.8]).collect();
            piece.fan(&water, Paint('b', 0, 4));
            for k in 0..7 {
                piece.lines.push((rings[1][k], rings[1][(k + 1) % 7], "I 1.2"));
            }
        });
        for y in [-7.6, 7.6] {
            out.line(&[at(0.0, 0.0, 51.5), at(0.0, y, 27.0)], "v 1.4");
        }
    }
    out
}

fn basket() -> Sheet {
    let mut out = Sheet::default();
    let wicker = Paint('M', 0, 0);
    let at = |ring: Ring, x: f64| -> Ring { ring.iter().map(|&p| add(p, [x, 0.0, 0.0])).collect() };
    let rings = [at(level(0.0, 34.0, 6.0, 8.6, 8), 19.5), at(level(0.0, 43.0, 8.0, 11.6, 8), 19.5)];
    out.piece(Some(("outline", "I 1.3")), |piece| {
        loft(piece, &rings, |_, _| wicker, None);
        piece.fan(&rings[0], wicker);
        piece.fan(&rings[1], Paint('v', 0, 0));
        for k in 0..8 {
            piece.lines.push((rings[1][k], rings[1][(k + 1) % 8], "I 1.3"));
            let middle = |k: usize| add(mul(rings[0][k], 0.5), mul(rings[1][k], 0.5));
            piece.lines.push((middle(k), middle((k + 1) % 8), "v 1 fine"));
        }
    });
    for (x, y, turn, up) in [(17.0, -5.0, 0.5_f64, 0.0), (22.0, 5.0, -0.4, 0.4), (19.0, 0.5, 1.2, 3.4)] {
        out.piece(Some(("outline", THIN)), |piece| {
            let (sin, cos) = turn.sin_cos();
            let base = ring([x, y, 43.4 + up], mul([cos, sin, 0.0], 5.6), mul([-sin, cos, 0.0], 4.0), 6);
            let crust = Paint('j', -10, 0);
            let high: Ring = base.iter().map(|p| [x + (p[0] - x) * 0.6, y + (p[1] - y) * 0.6, p[2] + 4.2]).collect();
            loft(piece, &[base, high.clone()], |_, _| crust, None);
            piece.fan(&high, crust);
        });
    }
    out
}

fn sack() -> Sheet {
    let mut out = Sheet::default();
    let cloth = Paint('o', 0, 2);
    let path = [
        ([3.0, 9.5, 58.0], 2.0, 2.0),
        ([-1.0, 10.0, 62.0], 6.0, 5.6),
        ([-9.0, 9.6, 59.0], 8.4, 8.2),
        ([-15.0, 9.0, 49.0], 8.8, 7.4),
        ([-16.0, 9.0, 42.0], 5.0, 4.0),
    ];
    let rings = tube(&path, Y, 6);
    out.piece(Some(("outline", RIM)), |piece| {
        loft(piece, &rings, |_, _| cloth, None);
        piece.fan(&rings[4], cloth);
    });
    // Its neck, tied, that the hand is on.
    out.piece(Some(("outline", THIN)), |piece| {
        let neck = tube(&[([1.5, 9.6, 59.4], 2.4, 2.4), ([6.4, 9.0, 52.0], 1.6, 1.6), ([8.6, 8.4, 47.0], 3.0, 2.6)], Y, 4);
        loft(piece, &neck, |_, _| cloth, None);
        piece.fan(&neck[2], cloth);
        for k in 0..4 {
            piece.lines.push((neck[1][k], neck[1][(k + 1) % 4], "r 1.6 fine"));
        }
    });
    out.line(&[add(rings[1][0], [-2.0, 0.6, 0.0]), add(rings[2][1], [0.0, 0.8, 0.0]), add(rings[3][1], [2.0, 0.5, 2.0])], "M 1.3 fine");
    out
}

/// The shaft of a tool over the shoulder, from the hands up and back.
const GRIP: V = [13.0, 3.0, 40.0];
const OVER: V = [-22.0, 12.5, 70.0];

fn on_shaft(t: f64) -> V {
    add(mul(GRIP, 1.0 - t), mul(OVER, t))
}

fn tools() -> Sheet {
    let mut out = Sheet::default();
    out.piece(Some(("outline", THIN)), |piece| {
        bar(piece, (on_shaft(0.0), 1.5), (on_shaft(1.0), 1.5), 4, Paint('w', 0, 8));
    });
    // The blade of the spade, broad to the side.
    let way = unit(add(OVER, mul(GRIP, -1.0)));
    let flat = unit(cross(way, [0.0, 0.0, 1.0]));
    let at = |along: f64, side: f64, thick: f64| {
        add(on_shaft(0.93), add(mul(way, along), add(mul(flat, side), mul(cross(way, flat), thick))))
    };
    let iron = Paint('n', 0, 8);
    let blade = [[0.0, -6.5], [12.0, -6.0], [18.0, 0.0], [12.0, 6.0], [0.0, 6.5]];
    out.piece(Some(("edges", THIN)), |piece| {
        let [low, high] = [-0.9, 0.9].map(|h| blade.map(|[a, s]| at(a, s, h)).to_vec());
        loft(piece, &[low.clone(), high.clone()], |_, _| iron, None);
        piece.fan(&low, iron);
        piece.fan(&high, iron);
    });
    out
}

fn hammer() -> Sheet {
    let mut out = Sheet::default();
    out.piece(Some(("outline", THIN)), |piece| {
        bar(piece, (on_shaft(0.0), 1.5), (on_shaft(0.9), 1.5), 4, Paint('w', 0, 8));
    });
    let way = unit(add(OVER, mul(GRIP, -1.0)));
    let up = unit(cross(way, unit(cross(way, [0.0, 0.0, 1.0]))));
    let at = |k: f64| add(on_shaft(0.88), mul(up, k));
    out.piece(Some(("edges", "I 1.2 crease 40")), |piece| {
        bar(piece, (at(-8.0), 5.0), (at(8.0), 5.0), 6, Paint('w', 0, -2));
    });
    out
}

/// Three fish on a string, that hangs from the hands.
fn fish() -> Sheet {
    let mut out = Sheet::default();
    for (k, (y, turn)) in [(-6.0, -0.32), (0.0, 0.0), (6.0, 0.32_f64)].into_iter().enumerate() {
        let x = 14.0 + if k == 1 { 2.4 } else { 0.0 };
        let (sin, cos) = turn.sin_cos();
        // Down from the string, head first up.
        let at = |along: f64, side: f64, thick: f64| {
            [x + thick, y * 0.4 + sin * along * 1.0 + cos * side, 39.0 - cos * along + sin * side]
        };
        let paint = |column: usize| if column == 0 { Paint('L', 0, 4) } else { Paint('l', 0, 0) };
        out.piece(Some(("outline", THIN)), |piece| {
            let round = |along: f64, wide: f64, thick: f64| {
                vec![at(along, -wide, 0.0), at(along, 0.0, thick), at(along, wide, 0.0), at(along, 0.0, -thick)]
            };
            let rings = [round(6.0, 3.8, 2.2), round(14.0, 3.0, 1.8), round(18.5, 0.9, 0.7)];
            loft(piece, &rings, |_, k| paint(k / 2), None);
            tip(piece, &rings[0], at(0.0, 0.0, 0.0), |_| Paint('l', 0, -4));
            let tail = [at(17.5, 0.0, 0.0), at(24.0, -4.2, 0.0), at(22.5, 0.0, 0.0), at(24.0, 4.2, 0.0)];
            piece.fan(&tail, Paint('l', 0, -4));
            for k in 0..4 {
                piece.lines.push((tail[k], tail[(k + 1) % 4], THIN));
            }
        });
    }
    out.line(&[[12.0, 0.0, 43.0], [15.0, 0.0, 39.0]], "v 1.4");
    out
}

/// Wheat, bound, held against a shoulder.
fn sheaf() -> Sheet {
    let mut out = Sheet::default();
    let wheat = Paint('h', -2, 0);
    let (foot, way) = ([17.0, -7.0, 24.0], unit([0.02, 0.32, 1.0]));
    let side = [1.0, 0.0, 0.0];
    let on = |t: f64| add(foot, mul(way, t));
    let rings = tube(&[(on(0.0), 6.4, 7.2), (on(19.0), 4.0, 4.4), (on(33.0), 8.0, 9.4), (on(40.0), 6.4, 7.4)], side, 7);
    out.piece(Some(("outline", "I 1.3")), |piece| {
        loft(piece, &rings, |band, _| if band == 2 { Paint('k', 0, 2) } else { wheat }, None);
        piece.fan(&rings[0], wheat);
        tip(piece, &rings[3], on(43.0), |_| Paint('k', 0, 2));
        for k in 0..7 {
            piece.lines.push((rings[1][k], rings[1][(k + 1) % 7], "r 2 fine"));
            let up = |a: f64, k: usize| add(mul(rings[1][k], 1.0 - a), mul(rings[2][k], a));
            piece.lines.push((up(0.2, k), up(1.0, k), "v 1 fine"));
            // The ears over its rim.
            piece.lines.push((rings[2][k], add(rings[3][k], mul(way, 3.0)), "v 1.2 fine"));
        }
    });
    out
}

fn staff() -> Sheet {
    let mut out = Sheet::default();
    let oak = Paint('w', 0, 6);
    out.piece(Some(("outline", THIN)), |piece| {
        let path = [
            ([13.5, -3.5, 1.0], 1.2, 1.2),
            ([13.0, 3.6, 42.0], 1.6, 1.6),
            ([13.5, 9.6, 76.0], 1.7, 1.7),
            ([13.8, 11.0, 82.0], 2.8, 2.8),
        ];
        let rings = tube(&path, Y, 4);
        loft(piece, &rings, |_, _| oak, None);
        tip(piece, &rings[3], [14.0, 11.6, 85.0], |_| oak);
    });
    out
}

/// The one in the boat: a man with no legs, whose hem is on its floor.
pub fn boatman() -> Sheet {
    figure(&Figure {
        robe: Paint('t', 0, 0),
        sleeves: Paint('p', 0, 0),
        fold: "r 1.3 fine",
        hat: Hat::Cap(BLUE),
        beard: true,
        hem: 9.6,
        waist: 8.2,
        ..MAN
    })
}

pub fn parts() -> Vec<(&'static str, Sheet)> {
    let mut all: Vec<_> = figures().iter().map(|it| (it.name, figure(it))).collect();
    all.extend([
        ("shoe", shoe()),
        ("yoke", yoke()),
        ("basket", basket()),
        ("sack", sack()),
        ("tools", tools()),
        ("hammer", hammer()),
        ("fish", fish()),
        ("sheaf", sheaf()),
        ("staff", staff()),
    ]);
    all
}
