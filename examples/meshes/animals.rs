//! The animals of the town, a cart with its load and a boat with a man in it, all
//! facing +x with their origin on the ground, or on the water, under their middle.

use crate::kit::*;
use crate::people::*;

const FINE: Nib = "I 0.9 fine";

/// A part that is a tube along a path in one paint, closed at its far end: its first
/// place is inside another part.
fn limb(out: &mut Sheet, path: &[(V, f64, f64)], many: usize, nib: Nib, paint: Paint) {
    let rings = tube(path, Y, many);
    out.piece(Some(("outline", nib)), |piece| {
        loft(piece, &rings, |_, _| paint, None);
        piece.fan(&rings[rings.len() - 1], paint);
    });
}

/// Four legs from inside the body to the ground, `x` of the hind ones and the fore
/// ones, how far apart, how high, and how thick at the top.
fn legs(out: &mut Sheet, x: [f64; 2], half: f64, high: f64, thick: f64, paint: Paint) {
    for (k, x) in x.into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            // One a little before the other: it stands, and not as a table does.
            let step = s * if k == 0 { 1.4 } else { -1.4 } * thick / 4.0;
            let path = [
                ([x + step, s * half, 0.0], thick * 0.62, thick * 0.66),
                ([x, s * half * 1.02, high], thick * 0.9, thick * 1.1),
            ];
            let rings = tube(&path, Y, 4);
            out.piece(Some(("outline", THIN)), |piece| loft(piece, &rings, |_, _| paint, None));
        }
    }
}

/// A flat shape seen from both sides, its rim inked.
fn leaf(out: &mut Sheet, points: &[V], paint: Paint, nib: Nib) {
    out.piece(Some(("outline", nib)), |piece| {
        piece.fan(points, paint);
        for k in 0..points.len() {
            piece.lines.push((points[k], points[(k + 1) % points.len()], nib));
        }
    });
}

fn eyes(out: &mut Sheet, [x, y, z]: V, size: f64, nib: Nib) {
    for s in [-1.0, 1.0] {
        out.line(&[[x, s * y, z], [x + size, s * y, z]], nib);
    }
}

fn cow() -> Sheet {
    let mut out = Sheet::default();
    let hide = Paint('t', 4, -4);
    let cream = Paint('P', 0, 0);
    legs(&mut out, [-28.0, 17.0], 7.4, 34.0, 4.6, hide);
    let path = [
        ([-38.0, 0.0, 44.0], 6.5, 7.5),
        ([-31.0, 0.0, 43.0], 12.0, 14.0),
        ([-6.0, 0.0, 40.0], 14.0, 15.0),
        ([16.0, 0.0, 43.0], 12.0, 14.5),
        ([27.0, 0.0, 46.0], 7.5, 9.0),
    ];
    let rings = tube(&path, Y, 6);
    // Its patches, by band and column: 0 is its near side, 1 and 2 its back, 3 its far.
    let patch = [(1, 1), (1, 0), (2, 2), (2, 3), (1, 2), (3, 0), (0, 3), (3, 4), (3, 5)];
    out.piece(Some(("outline", RIM)), |piece| {
        let paint = |band, k| if patch.contains(&(band, k)) { cream } else { hide };
        loft(piece, &rings, paint, None);
        piece.fan(&rings[0], hide);
        piece.fan(&rings[4], hide);
    });
    // The bag of milk.
    limb(&mut out, &[([-20.0, 0.0, 22.0], 4.0, 4.0), ([-19.0, 0.0, 29.0], 6.0, 7.0)], 5, THIN, SKIN);
    limb(&mut out, &[([14.0, 0.0, 45.0], 6.0, 8.0), ([36.0, 0.0, 55.0], 5.0, 5.5)], 5, THIN, hide);
    let head = [([33.0, 0.0, 59.0], 4.4, 4.0), ([39.0, 0.0, 55.0], 5.8, 5.6), ([49.0, 0.0, 47.5], 3.8, 3.6), ([52.0, 0.0, 45.5], 3.6, 3.0)];
    let rings = tube(&head, Y, 6);
    out.piece(Some(("outline", THIN)), |piece| {
        // A blaze down its face, and a pale muzzle.
        let paint = |band, k| match (band, k) {
            (2, _) => SKIN,
            (_, 1 | 2) => cream,
            _ => hide,
        };
        loft(piece, &rings, paint, None);
        piece.fan(&rings[0], hide);
        piece.fan(&rings[3], SKIN);
    });
    eyes(&mut out, [40.0, 5.9, 56.0], 1.8, "I 1.6 fine");
    for s in [-1.0, 1.0] {
        let ear = [[34.5, s * 5.0, 56.0], [31.0, s * 13.0, 55.0], [34.0, s * 12.0, 50.5], [37.0, s * 5.6, 52.5]];
        leaf(&mut out, &ear, hide, THIN);
        let horn = tube(&[([35.0, s * 3.6, 60.0], 2.2, 2.2), ([35.0, s * 9.0, 62.0], 2.0, 2.0)], [1.0, 0.0, 0.0], 3);
        out.piece(Some(("outline", FINE)), |piece| {
            loft(piece, &horn, |_, _| cream, None);
            tip(piece, &horn[1], [38.5, s * 10.0, 68.0], |_| cream);
        });
    }
    out.line(&[[-39.0, 0.0, 49.0], [-43.0, 1.0, 40.0], [-42.0, 1.5, 28.0]], "I 1.8");
    out.line(&[[-42.0, 1.5, 29.0], [-41.5, 1.5, 21.0]], "u 4");
    out
}

/// A leg of the horse that walks, from where it swings.
fn horse_leg() -> Sheet {
    let mut out = Sheet::default();
    let path = [([0.0, 0.0, -43.0], 4.8 * 0.62, 4.8 * 0.66), ([0.0, 0.0, 0.0], 4.8 * 0.9, 4.8 * 1.1)];
    let rings = tube(&path, Y, 4);
    out.piece(Some(("outline", THIN)), |piece| loft(piece, &rings, |_, _| COAT, None));
    out
}

const COAT: Paint = Paint('t', 6, -9);

/// It standing, or without its legs, for one that walks.
fn horse(stands: bool) -> Sheet {
    let mut out = Sheet::default();
    let coat = COAT;
    let mane = Paint('u', 0, -2);
    if stands {
        legs(&mut out, [-29.0, 19.0], 7.0, 43.0, 4.8, coat);
    }
    let path = [
        ([-40.0, 0.0, 53.0], 6.0, 7.0),
        ([-32.0, 0.0, 52.0], 12.0, 13.5),
        ([-6.0, 0.0, 50.0], 12.5, 13.0),
        ([17.0, 0.0, 52.0], 11.5, 14.0),
        ([27.0, 0.0, 55.0], 7.0, 9.0),
    ];
    limb(&mut out, &path, 6, RIM, coat);
    let neck = [([15.0, 0.0, 56.0], 7.5, 13.0), ([28.0, 0.0, 72.0], 5.4, 8.0), ([36.0, 0.0, 84.0], 4.4, 5.4)];
    limb(&mut out, &neck, 6, THIN, coat);
    let head = [([32.0, 0.0, 87.0], 4.0, 4.0), ([39.0, 0.0, 83.0], 4.8, 5.8), ([52.0, 0.0, 71.0], 3.2, 3.4), ([55.0, 0.0, 68.0], 3.2, 2.8)];
    let rings = tube(&head, Y, 6);
    out.piece(Some(("outline", THIN)), |piece| {
        let paint = |band, k| match (band, k) {
            (2, _) => mane,
            (_, 1 | 2) => Paint('P', 0, 0),
            _ => coat,
        };
        loft(piece, &rings, paint, None);
        piece.fan(&rings[0], coat);
        piece.fan(&rings[3], mane);
        // The bridle.
        for at in [1, 2] {
            for k in 0..6 {
                piece.lines.push((rings[at][k], rings[at][(k + 1) % 6], "V 1.3 fine"));
            }
        }
    });
    eyes(&mut out, [40.0, 5.0, 84.5], 1.8, "I 1.6 fine");
    for s in [-1.0, 1.0] {
        out.piece(Some(("outline", THIN)), |piece| {
            let foot = [[33.0, s * 1.2, 88.0], [34.0, s * 4.4, 87.5], [36.5, s * 2.6, 87.5]];
            tip(piece, &foot.to_vec(), [35.0, s * 3.8, 95.5], |_| coat);
        });
    }
    // The mane, a comb of hair that falls to both sides, and the tail.
    out.piece(Some(("outline", THIN)), |piece| {
        let crest = [[36.0, 92.0], [28.0, 90.0], [18.5, 78.0], [8.0, 66.0]];
        let side = [[36.0, 85.0, 4.6], [28.0, 78.0, 6.0], [19.0, 67.0, 7.2], [10.0, 62.0, 6.0]];
        for s in [-1.0, 1.0] {
            for k in 0..3 {
                let [top, next] = [k, k + 1].map(|k: usize| [crest[k][0], 0.0, crest[k][1]]);
                let [low, far] = [k, k + 1].map(|k: usize| [side[k][0], s * side[k][2], side[k][1]]);
                piece.quad([top, next, far, low], mane);
            }
        }
    });
    let tail = [([-39.0, 0.0, 58.0], 2.0, 2.0), ([-47.0, 0.0, 48.0], 4.2, 4.0), ([-47.0, 0.0, 28.0], 3.4, 3.2), ([-45.0, 0.0, 18.0], 0.8, 0.8)];
    limb(&mut out, &tail, 4, THIN, mane);
    // The collar it pulls by, and the band round its back.
    out.piece(Some(("outline", THIN)), |piece| {
        let rows = tube(&[([11.0, 0.0, 54.5], 13.2, 16.5), ([17.0, 0.0, 55.5], 12.2, 15.8)], Y, 6);
        loft(piece, &rows, |_, _| Paint('V', 2, 4), None);
        for row in &rows {
            for k in 0..6 {
                piece.lines.push((row[k], row[(k + 1) % 6], THIN));
            }
        }
    });
    out
}

/// A body of wool: bumps round it, and no line in it but the curls.
fn sheep() -> Sheet {
    let mut out = Sheet::default();
    let wool = Paint('P', 0, 0);
    let dark = Paint('u', 0, 8);
    legs(&mut out, [-11.0, 11.0], 5.4, 18.0, 3.2, dark);
    let many = 8;
    let path = [(-19.0, 25.0, 6.0, 5.5), (-13.0, 24.5, 11.4, 10.8), (0.0, 24.0, 12.8, 12.4), (12.0, 25.0, 11.0, 11.0), (18.0, 27.0, 5.6, 6.0)];
    let path = path.map(|(x, z, wide, high)| ([x, 0.0, z], wide, high));
    let mut rings = tube(&path, Y, many);
    for (i, ring) in rings.iter_mut().enumerate() {
        for (k, point) in ring.iter_mut().enumerate() {
            let out_by = if (i + k) % 2 == 0 { 1.1 } else { 0.95 };
            let z = path[i].0[2];
            *point = [point[0] * (0.6 + 0.4 * out_by), point[1] * out_by, z + (point[2] - z) * out_by];
        }
    }
    out.piece(Some(("outline", RIM)), |piece| {
        loft(piece, &rings, |_, _| wool, None);
        piece.fan(&rings[0], wool);
        piece.fan(&rings[4], wool);
    });
    // The curls, on its sides and its back.
    for (x, a) in [(-10.0, 0.5_f64), (-1.0, 0.1), (8.0, 0.6), (-6.0, 1.3), (4.0, 1.7), (-10.0, 2.7), (0.0, 3.0), (9.0, 2.5)] {
        let at = |along: f64, more: f64| {
            let (sin, cos) = (a + more).sin_cos();
            [x + along, 13.0 * cos, 24.2 + 12.7 * sin]
        };
        out.line(&[at(-2.6, 0.08), at(-1.2, -0.12), at(1.0, -0.12), at(2.4, 0.1)], "3 1.4 fine");
    }
    // Its face, and the wool over its brow.
    let head = [([13.0, 0.0, 34.0], 4.4, 4.6), ([19.0, 0.0, 34.0], 4.8, 5.0), ([22.0, 0.0, 31.6], 3.8, 4.0), ([29.0, 0.0, 26.5], 2.4, 2.4)];
    let head = tube(&head, Y, 5);
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &head, |band, _| if band == 0 { wool } else { dark }, Some(THIN));
        piece.fan(&head[3], dark);
    });
    for s in [-1.0, 1.0] {
        leaf(&mut out, &[[17.0, s * 3.4, 34.0], [16.0, s * 9.5, 32.0], [19.6, s * 8.0, 30.5], [20.0, s * 4.0, 32.0]], dark, THIN);
    }
    out
}

fn pig() -> Sheet {
    let mut out = Sheet::default();
    let pink = Paint('T', -10, 13);
    legs(&mut out, [-14.0, 11.0], 5.4, 14.0, 3.4, pink);
    let path = [
        ([-22.0, 0.0, 20.0], 4.5, 5.0),
        ([-17.0, 0.0, 19.5], 9.4, 9.4),
        ([-2.0, 0.0, 18.5], 11.0, 10.8),
        ([12.0, 0.0, 19.5], 9.2, 9.8),
        ([22.0, 0.0, 18.5], 6.0, 6.8),
        ([30.0, 0.0, 14.5], 3.7, 3.8),
    ];
    let rings = tube(&path, Y, 6);
    out.piece(Some(("outline", RIM)), |piece| {
        // A saddle of brown over the shoulders, as the old breeds had.
        let brown = Paint('w', 0, 2);
        loft(piece, &rings, |band, _| if band == 2 { brown } else { pink }, None);
        piece.fan(&rings[0], pink);
        piece.fan(&rings[5], Paint('t', -8, 4));
        for k in 0..6 {
            piece.lines.push((rings[5][k], rings[5][(k + 1) % 6], THIN));
        }
    });
    eyes(&mut out, [23.0, 5.0, 21.0], 1.4, "I 1.5 fine");
    for s in [-1.0, 1.0] {
        leaf(&mut out, &[[16.0, s * 2.4, 27.0], [16.5, s * 7.4, 25.0], [23.5, s * 6.4, 22.5]], Paint('t', -8, 6), THIN);
    }
    let curl = [[-22.0, 0.0, 23.0], [-26.0, 1.0, 25.0], [-27.0, -1.0, 21.5], [-25.0, -1.0, 21.5], [-27.5, 0.5, 26.0]];
    out.line(&curl, "I 1.2");
    out
}

fn dog() -> Sheet {
    let mut out = Sheet::default();
    let coat = Paint('p', 0, -2);
    let dark = Paint('w', 0, -4);
    legs(&mut out, [-11.0, 9.0], 3.4, 15.0, 2.7, coat);
    let path = [
        ([-14.0, 0.0, 18.5], 3.6, 3.8),
        ([-3.0, 0.0, 18.5], 4.6, 5.0),
        ([8.0, 0.0, 18.0], 5.6, 6.6),
        ([14.0, 0.0, 20.5], 3.2, 3.8),
    ];
    let rings = tube(&path, Y, 6);
    out.piece(Some(("outline", "I 1.3")), |piece| {
        loft(piece, &rings, |band, k| if band == 0 && k < 4 { dark } else { coat }, None);
        piece.fan(&rings[0], dark);
        piece.fan(&rings[3], coat);
    });
    let neck = tube(&[([8.0, 0.0, 18.0], 2.6, 3.4), ([16.0, 0.0, 28.0], 3.0, 3.4)], Y, 4);
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &neck, |_, _| coat, None);
        for k in 0..4 {
            let at = |k: usize| add(mul(neck[0][k % 4], 0.4), mul(neck[1][k % 4], 0.6));
            piece.lines.push((at(k), at(k + 1), "V 2"));
        }
    });
    let head = tube(&[([13.0, 0.0, 30.0], 3.4, 3.2), ([18.0, 0.0, 29.5], 4.0, 3.7), ([21.5, 0.0, 28.0], 2.2, 2.4), ([26.0, 0.0, 26.5], 1.8, 1.8)], Y, 5);
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &head, |band, _| if band == 0 { dark } else { coat }, None);
        piece.fan(&head[0], dark);
        piece.fan(&head[3], Paint('I', 0, 0));
    });
    for s in [-1.0, 1.0] {
        leaf(&mut out, &[[13.5, s * 3.0, 32.0], [17.0, s * 3.8, 32.0], [16.5, s * 5.6, 25.0], [13.0, s * 5.0, 25.0]], dark, THIN);
    }
    // Its tail, up.
    let tail = tube(&[([-13.0, 0.0, 20.0], 1.5, 1.5), ([-20.0, 0.0, 25.0], 1.7, 1.7)], Y, 4);
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &tail, |_, _| coat, None);
        tip(piece, &tail[1], [-20.0, 0.0, 33.0], |_| coat);
    });
    out
}

/// What a goose, a swan and a hen are made alike of: a body from its tail to its breast,
/// a neck, a head and a bill.
struct Bird<'a> {
    body: &'a [(V, f64, f64)],
    tail: V,
    neck: &'a [(V, f64, f64)],
    head: [f64; 2],
    size: f64,
    bill: (f64, Paint),
    paint: Paint,
    throat: Paint,
}

fn bird(out: &mut Sheet, it: &Bird) {
    let rings = tube(it.body, Y, 6);
    out.piece(Some(("outline", "I 1.3")), |piece| {
        loft(piece, &rings, |_, _| it.paint, None);
        tip(piece, &rings[0], it.tail, |_| it.paint);
        piece.fan(&rings[rings.len() - 1], it.paint);
    });
    let neck = tube(it.neck, Y, 4);
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &neck, |_, _| it.throat, None);
        piece.fan(&neck[neck.len() - 1], it.throat);
    });
    let ([x, z], r) = (it.head, it.size);
    limb(out, &[([x - r, 0.0, z + r * 0.2], r * 0.7, r * 0.7), ([x, 0.0, z + r * 0.1], r, r), ([x + r, 0.0, z - r * 0.2], r * 0.6, r * 0.6)], 5, THIN, it.throat);
    let (long, paint) = it.bill;
    out.piece(Some(("outline", "I 0.9")), |piece| {
        let foot = tube(&[([x + r * 0.8, 0.0, z - r * 0.15], r * 0.55, r * 0.55), ([x + r * 0.9, 0.0, z - r * 0.2], r * 0.55, r * 0.55)], Y, 4);
        tip(piece, &foot[0], [x + r * 0.8 + long, 0.0, z - r * 0.7], |_| paint);
    });
    eyes(out, [x + r * 0.1, r * 0.95, z + r * 0.3], 1.0, "I 1.2 fine");
}

/// Both wings, folded, and the back between them: the rim of one from its front to its
/// tip, and the ridge beside it, with the wings round from the one to the other.
fn wings(out: &mut Sheet, rim: [V; 4], ridge: [V; 4], paint: Paint) {
    out.piece(Some(("outline", THIN)), |piece| {
        for s in [-1.0, 1.0] {
            let rows = [0, 1, 2, 3].map(|k| {
                let low = [rim[k][0], s * rim[k][1], rim[k][2]];
                let round = add(mul(low, 0.55), mul(ridge[k], 0.45));
                [low, add(round, [0.0, s * 1.5, 2.9]), ridge[k]]
            });
            for pair in rows.windows(2) {
                for k in 0..2 {
                    piece.quad([pair[0][k], pair[1][k], pair[1][k + 1], pair[0][k + 1]], paint);
                }
                piece.lines.push((pair[0][0], pair[1][0], THIN));
            }
        }
    });
}

const BILL: Paint = Paint('O', -10, 0);

fn goose() -> Sheet {
    let mut out = Sheet::default();
    for s in [-1.0, 1.0] {
        out.line(&[[-1.0, s * 3.0, 9.0], [0.0, s * 3.2, 0.6], [4.0, s * 3.6, 0.6]], "O 2");
    }
    let grey = Paint('3', 0, 2);
    bird(
        &mut out,
        &Bird {
            body: &[([-13.0, 0.0, 15.5], 4.4, 3.2), ([-5.0, 0.0, 13.5], 7.4, 6.6), ([6.0, 0.0, 14.0], 7.0, 6.8), ([12.0, 0.0, 17.0], 3.8, 4.2)],
            tail: [-20.0, 0.0, 18.5],
            neck: &[([9.0, 0.0, 17.0], 3.4, 4.2), ([13.0, 0.0, 25.0], 2.0, 2.2), ([14.0, 0.0, 33.0], 1.9, 1.9)],
            head: [15.0, 34.5],
            size: 2.9,
            bill: (6.0, BILL),
            paint: Paint('P', 0, 0),
            throat: Paint('P', 0, 0),
        },
    );
    // Its grey wings, folded.
    let rim = [[8.0, 5.4, 17.4], [5.0, 7.8, 13.4], [-5.0, 8.2, 12.0], [-18.0, 3.0, 17.6]];
    let ridge = [[8.0, 0.0, 21.4], [3.0, 0.0, 21.4], [-5.0, 0.0, 21.0], [-19.0, 0.0, 19.6]];
    wings(&mut out, rim, ridge, grey);
    out
}

fn hen() -> Sheet {
    let mut out = Sheet::default();
    for s in [-1.0, 1.0] {
        out.line(&[[0.0, s * 1.8, 6.0], [0.0, s * 1.9, 0.5], [2.6, s * 2.2, 0.5]], "O 1.5");
    }
    let red = Paint('t', 4, -4);
    bird(
        &mut out,
        &Bird {
            body: &[([-7.0, 0.0, 11.5], 2.8, 3.4), ([-2.0, 0.0, 9.2], 4.8, 4.8), ([4.0, 0.0, 10.0], 4.0, 4.4)],
            tail: [-11.0, 0.0, 16.0],
            neck: &[([3.6, 0.0, 11.0], 3.0, 3.4), ([6.0, 0.0, 17.0], 1.7, 1.7)],
            head: [6.8, 18.0],
            size: 2.0,
            bill: (3.4, BILL),
            paint: red,
            throat: Paint('T', 4, -2),
        },
    );
    // Its tail, its comb and its wattle.
    leaf(&mut out, &[[-5.0, 0.0, 13.0], [-9.0, 0.0, 19.5], [-13.0, 0.0, 18.0], [-12.0, 0.0, 13.0], [-8.0, 0.0, 9.5]], Paint('u', 0, 4), THIN);
    let comb = Paint('V', 0, 2);
    leaf(&mut out, &[[8.6, 0.0, 19.4], [8.8, 0.0, 22.4], [6.8, 0.0, 21.6], [5.4, 0.0, 22.4], [4.8, 0.0, 19.6]], comb, FINE);
    out.line(&[[8.8, 0.0, 16.8], [8.8, 0.0, 14.8]], "V 1.6");
    for s in [-1.0, 1.0] {
        out.line(&[[3.0, s * 4.9, 11.0], [-2.0, s * 5.4, 8.4], [-6.0, s * 4.2, 11.0]], "r 1.2 fine");
    }
    out
}

/// On the water, which is at 0: what is under it is not drawn.
fn swan() -> Sheet {
    let mut out = Sheet::default();
    let white = Paint('P', 0, 2);
    bird(
        &mut out,
        &Bird {
            body: &[([-19.0, 0.0, 6.0], 5.0, 3.6), ([-10.0, 0.0, 4.0], 10.0, 6.4), ([4.0, 0.0, 4.0], 10.4, 7.4), ([15.0, 0.0, 6.0], 4.4, 5.0)],
            tail: [-28.0, 0.0, 10.0],
            neck: &[
                ([10.0, 0.0, 6.0], 4.0, 5.0),
                ([20.0, 0.0, 12.0], 3.0, 3.6),
                ([19.0, 0.0, 21.0], 2.3, 2.5),
                ([14.0, 0.0, 29.0], 2.1, 2.2),
                ([16.0, 0.0, 36.5], 2.1, 2.2),
                ([20.0, 0.0, 38.0], 2.1, 2.2),
            ],
            head: [22.0, 37.0],
            size: 3.0,
            bill: (7.0, Paint('O', -16, -2)),
            paint: white,
            throat: white,
        },
    );
    // Its wings, a little up.
    let rim = [[10.0, 5.0, 10.4], [6.0, 11.4, 5.6], [-8.0, 12.4, 7.0], [-27.0, 5.0, 14.0]];
    let ridge = [[8.0, 0.0, 12.0], [2.0, 0.0, 13.2], [-10.0, 0.0, 14.4], [-22.0, 0.0, 13.4]];
    wings(&mut out, rim, ridge, Paint('4', 0, 3));
    for s in [-1.0, 1.0] {
        out.line(&[[0.0, s * 10.0, 10.2], [-16.0, s * 8.6, 12.6]], "3 1.3 fine");
    }
    // Where it parts the water.
    out.line(&[[20.0, 5.0, 0.4], [6.0, 13.0, 0.4], [-14.0, 15.0, 0.4]], "b 1.4 fine");
    out.line(&[[20.0, -5.0, 0.4], [6.0, -13.0, 0.4], [-14.0, -15.0, 0.4]], "b 1.4 fine");
    out
}

const OAK: Paint = Paint('w', 0, 2);
const PALE: Paint = Paint('w', 0, 9);

/// A wheel on one side, its rim with four spokes across it and its hub.
fn wheel(out: &mut Sheet, y: f64, r: f64, s: f64) {
    let many = 10;
    let round = |r: f64, y: f64| level_up([0.0, y, r], r, many);
    let hub = [0.0, 0.0, r + 0.6];
    let lift = |ring: Ring, r: f64| -> Ring { ring.iter().map(|&[x, y, z]| [x, y, z - r + hub[2]]).collect() };
    let [a, b] = [y, y + s * 3.6];
    let rows = [
        lift(round(r - 4.4, a), r - 4.4),
        lift(round(r, a), r),
        lift(round(r, b), r),
        lift(round(r - 4.4, b), r - 4.4),
    ];
    out.piece(Some(("outline", "I 1.2")), |piece| {
        loft(piece, &rows, |_, _| OAK, None);
        for row in [&rows[3], &rows[0]] {
            for k in 0..many {
                piece.lines.push((row[k], row[(k + 1) % many], THIN));
            }
        }
    });
    let y = y + s * 1.8;
    for k in 0..4 {
        let (sin, cos) = (f64::from(k) * std::f64::consts::FRAC_PI_4 + 0.2).sin_cos();
        let far = r - 3.6;
        out.line(&[[-far * cos, y, hub[2] - far * sin], [far * cos, y, hub[2] + far * sin]], "v 2.6");
    }
    out.piece(Some(("outline", THIN)), |piece| {
        bar(piece, ([0.0, y - s * 3.0, hub[2]], 3.6), ([0.0, y + s * 3.4, hub[2]], 3.0), 6, PALE);
    });
}

/// A ring that stands, its axle along y.
fn level_up(at: V, r: f64, many: usize) -> Ring {
    ring(at, [r, 0.0, 0.0], [0.0, 0.0, r], many)
}

/// A wheel of the cart, turned about its middle, its outer side to +y.
fn cart_wheel() -> Sheet {
    let mut out = Sheet::default();
    wheel(&mut out, 0.0, 19.0, 1.0);
    out.moved(|[x, y, z]| [x, y, z - 19.6]);
    out
}

/// A cart with its load, and no wheels.
fn cart() -> Sheet {
    let mut out = Sheet::default();
    for s in [-1.0, 1.0] {
        // A shaft, from under the bed to beside a horse or before a man.
        out.edged(THIN, |piece| {
            let at = |x: f64, z: f64| [[x, s * 14.6, z - 1.8], [x, s * 18.0, z - 1.8], [x, s * 18.0, z + 1.8], [x, s * 14.6, z + 1.8]].to_vec();
            let rows = [at(-30.0, 23.0), at(30.0, 24.0), at(92.0, 38.0)];
            loft(piece, &rows, |_, _| OAK, None);
            piece.fan(&rows[0], OAK);
            piece.fan(&rows[2], PALE);
        });
    }
    // The bar between the shafts.
    out.piece(Some(("outline", THIN)), |piece| {
        bar(piece, ([36.0, -16.0, 25.6], 1.6), ([36.0, 16.0, 25.6], 1.6), 4, PALE);
    });
    // The bed, with sides that lean out.
    out.edged("I 1.3", |piece| {
        let low = [[-30.0, -14.0], [30.0, -14.0], [30.0, 14.0], [-30.0, 14.0]].map(|[x, y]| [x, y, 25.0]);
        let high = [[-35.0, -18.0], [34.0, -18.0], [34.0, 18.0], [-35.0, 18.0]].map(|[x, y]| [x, y, 39.0]);
        loft(piece, &[low.to_vec(), high.to_vec()], |_, _| PALE, None);
        piece.fan(&low, PALE);
    });
    for s in [-1.0, 1.0] {
        out.line(&[[-32.0, s * 16.3, 32.0], [31.6, s * 16.3, 32.0]], "v 1.2 fine");
        out.line(&[[-1.0, s * 14.5, 25.6], [-1.0, s * 18.4, 38.6]], "u 1.8 fine");
    }
    // The hay, higher than it should be.
    let hay = Paint('h', -2, 2);
    let many = 8;
    let mut rows = vec![
        level(-1.0, 40.0, 37.0, 21.0, many),
        level(-2.0, 53.0, 35.0, 20.0, many),
        level(-3.0, 65.0, 18.0, 11.0, many),
    ];
    for (i, row) in rows.iter_mut().enumerate() {
        for (k, point) in row.iter_mut().enumerate() {
            let more = [1.05, 0.94, 1.0, 0.92, 1.08, 0.97][(k * 2 + i) % 6];
            *point = [point[0] * more, point[1] * more, point[2] + [1.0, -1.5, 0.0][(k + i) % 3]];
        }
    }
    out.piece(Some(("outline", RIM)), |piece| {
        loft(piece, &rows, |_, _| hay, None);
        tip(piece, &rows[2], [-3.0, 0.0, 69.0], |_| hay);
    });
    let on = |k: usize, i: usize, t: f64| {
        let p = add(mul(rows[i][k % many], 1.0 - t), mul(rows[i + 1][k % many], t));
        add(p, mul(unit([p[0], p[1] * 2.0, 8.0]), 0.5))
    };
    for k in 0..many {
        let far = [0.0, 0.14, 0.05, 0.2][k % 4];
        for (i, t, l, nib) in [(0, 0.12 + far, 0.4, "v 1.3 fine"), (0, 0.4 + far, 0.4, "j 1.6 fine"), (1, 0.1 + far, 0.42, "v 1.3 fine")] {
            // Along the middle of a face, and not down its edge.
            let aside = if nib.starts_with('j') { -0.25 } else { 0.08 };
            let on = |t: f64, side: f64| add(mul(on(k, i, t), 0.5 + side + aside), mul(on((k + 1) % many, i, t), 0.5 - side - aside));
            out.line(&[on(t, 0.18), on(t + l, -0.1)], nib);
        }
    }
    // The rope over it, down to the bed.
    let x = -3.0;
    let bow = [[x, -18.4, 39.0], [x, -22.0, 45.0], [x, -18.4, 57.0], [x, -10.0, 66.2], [x, 0.0, 69.4], [x, 10.0, 66.2], [x, 18.4, 57.0], [x, 22.0, 45.0], [x, 18.4, 39.0]];
    out.line(&bow, "u 1.5 fine");
    out
}

/// A boat with a man who stands in it and pushes it along with a pole. The water is
/// at 0, and what is under it is not drawn but for a little.
fn rowboat() -> Sheet {
    let mut out = Sheet::default();
    let hull = Paint('w', 0, 2);
    let inner = Paint('M', 0, 0);
    // Half of its rim, from the bow to the stern: x, half its width and its height.
    let rim = [(48.0, 0.0, 17.0), (36.0, 9.6, 13.4), (14.0, 16.4, 11.0), (-14.0, 16.8, 10.6), (-36.0, 12.4, 12.4), (-46.0, 7.4, 14.6)];
    let round = |shrink: f64, long: f64, z: &dyn Fn(f64) -> f64| -> Ring {
        let half = |s: f64| rim.iter().map(move |&(x, y, h)| (x, s * y, h));
        half(1.0)
            .chain(half(-1.0).skip(1).collect::<Vec<_>>().into_iter().rev())
            .map(|(x, y, h)| [x * long, y * shrink, z(h)])
            .collect()
    };
    let top = round(1.0, 1.0, &|h| h);
    let low = round(0.74, 0.86, &|_| -2.0);
    let lip = round(0.84, 0.93, &|h| h);
    let floor = round(0.66, 0.84, &|_| 3.0);
    let many = top.len();
    out.piece(Some(("outline", RIM)), |piece| {
        loft(piece, &[low.clone(), top.clone()], |_, _| hull, None);
        for row in [&low, &top] {
            for k in 0..many {
                piece.lines.push((row[k], row[(k + 1) % many], if row[0][2] < 0.0 { THIN } else { "I 1.3" }));
            }
        }
        // The strake along it.
        for k in 0..many {
            let at = |k: usize| add(mul(low[k % many], 0.42), add(mul(top[k % many], 0.58), [0.0, 0.0, 0.0]));
            piece.lines.push((at(k), at(k + 1), "u 1.3 fine"));
        }
    });
    out.piece(Some(("outline", THIN)), |piece| {
        loft(piece, &[top.clone(), lip.clone(), floor.clone()], |band, _| if band == 0 { PALE } else { inner }, None);
        piece.fan(&floor, inner);
        for k in 0..many {
            piece.lines.push((lip[k], lip[(k + 1) % many], FINE));
        }
    });
    for x in [20.0, -36.0] {
        out.edged(THIN, |piece| {
            let half = if x > 0.0 { 11.6 } else { 8.0 };
            piece.cuboid([x - 3.6, -half, 7.4], [x + 3.6, half, 9.4], PALE);
        });
    }
    // A creel with the catch in it.
    limb(&mut out, &[([2.0, 1.0, 3.0], 6.0, 6.0), ([2.0, 1.0, 12.0], 7.6, 7.6)], 7, THIN, Paint('M', -4, 6));
    for (y, x) in [(-2.0, 0.0), (2.6, 3.0), (4.0, -1.0)] {
        leaf(&mut out, &[[x - 4.0, y, 12.4], [x, y - 2.4, 13.0], [x + 5.0, y, 14.4], [x, y + 2.4, 13.0]], Paint('L', 0, 4), FINE);
    }
    let mut man = boatman();
    man.moved(|[x, y, z]| [x - 21.0, y + 3.0, z - 3.0]);
    out.0.append(&mut man.0);
    out.piece(Some(("outline", THIN)), |piece| {
        bar(piece, ([-17.0, 24.0, -2.0], 1.3), ([-2.5, -20.0, 87.0], 1.3), 4, Paint('h', 0, 0));
    });
    // Where it parts the water.
    for s in [-1.0, 1.0] {
        out.line(&[[47.0, s * 5.0, 0.4], [28.0, s * 14.0, 0.4], [2.0, s * 19.0, 0.4], [-20.0, s * 19.0, 0.4]], "b 1.5 fine");
    }
    out
}

pub fn parts() -> Vec<(&'static str, Sheet)> {
    vec![
        ("cow", cow()),
        ("horse", horse(true)),
        ("horse_body", horse(false)),
        ("horse_leg", horse_leg()),
        ("sheep", sheep()),
        ("pig", pig()),
        ("dog", dog()),
        ("goose", goose()),
        ("hen", hen()),
        ("swan", swan()),
        ("cart", cart()),
        ("cart_wheel", cart_wheel()),
        ("rowboat", rowboat()),
    ]
}
