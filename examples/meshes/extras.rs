//! What is added to a house and what stands about it: wings, lean-tos, oriels,
//! turrets, stairs, signs, and the small things of a yard.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;

const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];
const BACK: V = [0.0, -1.0, 0.0];

/// The painted shade under an eave.
const SHADE: Paint = Paint('o', 0, 0);
const STONE: Paint = Paint('s', 0, 0);
const PALE: Paint = Paint('4', 0, 0);
const WOOD: Paint = Paint('w', 0, 0);
const PLANK: Paint = Paint('w', 0, 5);
const OLD: Paint = Paint('v', 0, 0);
/// What is seen in an opening.
const DARK: Paint = Paint('u', 0, -4);
const HAY: Paint = Paint('h', 0, 0);
const APPLE: Paint = Paint('t', -14, -5);

/// What a roof is covered with, as the roofs of the houses have it.
struct Cover {
    name: &'static str,
    roof: Roof,
    wash: Paint,
    /// Two washes, of which a tile here and there has one.
    odd: [Paint; 2],
    /// The boards along its ends, or the cut straw there.
    verge: Paint,
    /// The dark straws, the most, and the light ones.
    straws: [Nib; 3],
}

impl Cover {
    fn thick(&self) -> f64 {
        if self.roof == Roof::Thatch { 13.0 } else { 6.0 }
    }
    /// The edge along its eave.
    fn lip(&self) -> Paint {
        Paint(self.wash.0, self.wash.1, self.wash.2 - 12)
    }
}

const STRAWS: [Nib; 3] = ["w 1.2 fine", "j 1.4 fine", "k 1.6 fine"];

const COVERS: [Cover; 5] = [
    Cover {
        name: "tile",
        roof: Roof::Tile,
        wash: Paint('t', 0, 0),
        odd: [Paint('r', 0, 0), Paint('T', 0, 0)],
        verge: PLANK,
        straws: STRAWS,
    },
    Cover {
        name: "slate",
        roof: Roof::Slate,
        wash: Paint('l', 0, 0),
        odd: [Paint('n', 0, 0), Paint('L', 0, 0)],
        verge: PLANK,
        straws: STRAWS,
    },
    Cover {
        name: "thatch",
        roof: Roof::Thatch,
        wash: Paint('h', 0, 0),
        odd: [HAY; 2],
        verge: Paint('j', 0, -14),
        straws: STRAWS,
    },
    Cover {
        name: "brown",
        roof: Roof::Tile,
        wash: Paint('w', -7, 4),
        odd: [Paint('w', -9, -2), Paint('w', -5, 9)],
        verge: Paint('w', 4, -6),
        straws: STRAWS,
    },
    Cover {
        name: "grey",
        roof: Roof::Thatch,
        wash: Paint('w', 13, 15),
        odd: [Paint('w', 10, 2); 2],
        verge: Paint('w', 10, -6),
        straws: ["w 1.2 fine", "v 1.2 fine", "s 1.4 fine"],
    },
];

pub fn parts() -> Vec<(String, Sheet)> {
    let mut all = Vec::new();
    let mut add = |name: String, sheet: Sheet| all.push((name, sheet));
    for (k, it) in COVERS.iter().enumerate() {
        let name = it.name;
        add(format!("wing_{name}"), wing(it, k));
        add(format!("leanto_{name}"), leanto(it, k));
        add(format!("leanto_left_{name}"), mirrored(leanto(it, k)));
        if it.roof != Roof::Thatch {
            let walls = if name == "brown" { TONES[1].0 } else { TONES[0].0 };
            add(format!("turret_{name}"), turret(it, walls));
        }
    }
    add("wing_joint".into(), wing_joint(&COVERS[0]));
    add("wing_joint_thatch".into(), wing_joint(&COVERS[2]));
    add("wing_valley".into(), wing_valley(&COVERS[0]));
    add("wing_valley_thatch".into(), wing_valley(&COVERS[2]));
    for (k, (tone, _)) in TONES.into_iter().enumerate() {
        add(format!("oriel_{k}"), oriel(tone, &BAYS[k]));
    }
    for (k, paint) in [
        Paint('r', -8, 3),
        Paint('b', 0, -5),
        Paint('f', 0, 4),
        Paint('2', 0, -8),
    ]
    .into_iter()
    .enumerate()
    {
        add(format!("awning_{k}"), awning(paint, k < 2));
    }
    for k in 0..4 {
        add(format!("sign_{k}"), sign(k));
    }
    add("stair".into(), stair());
    add("stair_left".into(), mirrored(stair()));
    for (name, make) in [
        ("hoist", hoist as fn() -> Sheet),
        ("barrels", barrels),
        ("bench", bench),
        ("woodpile", woodpile),
        ("haycock", haycock),
        ("crates", crates),
        ("trough", trough),
        ("herbs", herbs),
        ("washing", washing),
        ("handcart", handcart),
        ("hives", hives),
        ("climber", climber),
        ("flowers", flowers),
        ("tub", tub),
    ] {
        add(name.into(), make());
    }
    for k in 0..3 {
        add(format!("banner_{k}"), banner(k));
    }
    all
}

fn hand(seed: u64) -> Hand {
    Hand(Rng(seed * 7919))
}

fn mirrored(mut sheet: Sheet) -> Sheet {
    sheet.moved(|[x, y, z]| [-x, y, z]);
    sheet
}

/// A square bar from `a`, where it is in something and open, to `b`.
fn bar(piece: &mut Piece, a: V, b: V, w: f64, paint: Paint) {
    let way = unit(add(b, mul(a, -1.0)));
    let up = if way[2].abs() > 0.9 {
        Y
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
    piece.quad(q, paint);
}

/// The corners of a ring of `n` round a place, a side of it square to the front.
fn ring([x, y, z]: V, [rx, ry]: P, n: usize) -> Vec<V> {
    (0..n)
        .map(|k| {
            let (sin, cos) = ((k as f64 + 0.5) / n as f64 * TAU).sin_cos();
            [x + sin * rx, y + cos * ry, z]
        })
        .collect()
}

/// A round thing on `at`: rings from the foot up, each by how much of `size` it is
/// wide and how high it lies, and closed by a last one of 0. Gives back the rings.
fn mound(piece: &mut Piece, at: V, size: P, rows: &[P], n: usize, paint: Paint) -> Vec<Vec<V>> {
    let rings: Vec<Vec<V>> = rows
        .iter()
        .map(|&[wide, z]| ring(add(at, [0.0, 0.0, z]), size.map(|r| r * wide), n))
        .collect();
    for pair in rings.windows(2) {
        band(piece, &pair[0], &pair[1], paint);
    }
    rings
}

/// The faces between two rings, the second of which may be a point.
fn band(piece: &mut Piece, p: &[V], q: &[V], paint: Paint) {
    for k in 0..p.len() {
        let n = (k + 1) % p.len();
        if key(q[k]) == key(q[n]) {
            piece.tri([p[k], p[n], q[k]], paint);
        } else {
            piece.quad([p[k], p[n], q[n], q[k]], paint);
        }
    }
}

fn hoop(out: &mut Sheet, ring: &[V], nib: Nib) {
    let mut whole = ring.to_vec();
    whole.push(ring[0]);
    out.line(&whole, nib);
}

/// Walls that stand on the open line `plan`.
fn shell(piece: &mut Piece, plan: &[P], z0: f64, z1: f64, paint: Paint) {
    for pair in plan.windows(2) {
        let at = |[x, y]: P, z: f64| [x, y, z];
        let (p, q) = (pair[0], pair[1]);
        piece.quad([at(p, z0), at(q, z0), at(q, z1), at(p, z1)], paint);
    }
}

/// What is drawn on a slope: tiles, slates or straw as the plain houses have them,
/// on one whose rows need not be of one length. `at` is a place by how far along
/// and how far up it is, from 0 to 1; `ends` where the row at a height begins and
/// ends.
fn cover(
    out: &mut Sheet,
    rng: &mut Rng,
    it: &Cover,
    at: &dyn Fn(f64, f64) -> V,
    ends: &dyn Fn(f64) -> P2,
    [rows, wide]: P,
) {
    for row in 0..rows as usize {
        let mut one = Piece::default();
        let up = |y: f64| ((row as f64 + y) / rows).clamp(0.0, 1.0);
        let (a0, a1) = ends(up(0.5));
        if it.roof == Roof::Thatch {
            let [dark, most, light] = it.straws;
            let cells = ((a1 - a0) / wide * 1.5).round();
            for k in 0..cells as usize {
                let a = a0 + (a1 - a0) * (k as f64 + rng.range(0.15, 0.85)) / cells;
                let top = rng.range(0.45, 0.95);
                let nib = [dark, most, most, light][(k + row) % 4];
                let foot = at(
                    a + rng.range(-1.2, 1.2),
                    up((top - rng.range(0.5, 0.9)).max(0.1)),
                );
                one.lines.push((at(a, up(top)), foot, nib));
            }
            out.0.push(one);
            continue;
        }
        let columns = ((a1 - a0) / wide).round().max(1.0);
        let wide = (a1 - a0) / columns;
        let odd = (row % 2) as f64 * 0.5;
        let mut joints: Vec<f64> = (0..=columns as usize + 1)
            .map(|k| (a0 + (k as f64 - odd) * wide).clamp(a0, a1))
            .collect();
        joints.dedup();
        let feet: Vec<f64> = joints.iter().map(|_| rng.range(-0.08, 0.08)).collect();
        for k in 1..joints.len() {
            let (a, b) = (joints[k - 1], joints[k]);
            let tile = |x: f64, y: f64| at(a + (b - a) * x, up(y));
            let own = rng.f() < 0.15 && row > 0;
            let odd = it.odd[usize::from(rng.f() >= 0.6)];
            if it.roof == Roof::Slate {
                let foot = [tile(0.0, feet[k - 1]), tile(1.0, feet[k])];
                let foot = if row == 0 {
                    foot.map(|_| tile(1.0, 0.2))
                } else {
                    foot
                };
                if row > 0 {
                    one.lines.push((foot[0], foot[1], "m 1.1 fine"));
                }
                if k + 1 < joints.len() {
                    one.lines.push((foot[1], tile(1.0, 0.92), "m 1.1 fine"));
                }
                if own {
                    let whole = [foot[0], foot[1], tile(1.0, 0.92), tile(0.0, 0.92)];
                    one.fan(&whole, odd);
                }
                continue;
            }
            if row == 0 {
                // The roof's edge is the foot of the lowest row.
                if k > 1 {
                    one.lines
                        .push((tile(0.0, 0.9), tile(0.0, 0.3), "v 1.1 fine"));
                }
                continue;
            }
            let low = feet[k] * 0.6 - 0.14;
            let foot = [
                tile(0.0, 0.24),
                tile(0.24, low),
                tile(0.76, low),
                tile(1.0, 0.24),
            ];
            one.lines
                .extend(foot.windows(2).map(|p| (p[0], p[1], "v 1.1 fine")));
            if own {
                let mut whole = foot.to_vec();
                whole.extend([tile(0.9, 0.95), tile(0.1, 0.95)]);
                one.fan(&whole, odd);
            }
        }
        out.0.push(one);
    }
}

/// Upright boards on a wall from its foot to a top of their own at each place.
fn boards(out: &mut Sheet, hand: &mut Hand, on: &Wall, (x0, x1): P2, top: &dyn Fn(f64) -> f64) {
    let many = ((x1 - x0) / 10.0).round();
    let place = |k: f64| x0 + (x1 - x0) * k / many;
    for k in 0..many as usize {
        let (a, b) = (place(k as f64), place(k as f64 + 1.0));
        if k > 0 {
            let foot = a + hand.0.range(-0.8, 0.8);
            out.line(&on.all(&[[foot, 0.0], [a, top(a) - 0.5]], 0.6), "u 1 fine");
        }
        if hand.0.f() < 0.25 {
            let light = if hand.0.f() < 0.5 { -6 } else { 5 };
            let one = [[a, 0.5], [b, 0.5], [b, top(b) - 1.0], [a, top(a) - 1.0]];
            let paint = Paint(PLANK.0, PLANK.1, PLANK.2 + light);
            out.plain(|piece| piece.fan(&on.all(&one, 0.4), paint));
        }
    }
}

/// The wing: half its width, its back wall, how high its walls are, and where its
/// roof begins, past the back wall.
const HALF: f64 = 58.0;
const REAR: f64 = -190.0;
const WALLS: f64 = 78.0;
const TAIL: f64 = -200.0;
const PITCH: f64 = 1.25;
/// The back of the floors over the ground's, and how high the first of them is.
const HOUSE: f64 = -88.0;
const FLOOR: f64 = 100.0;

/// How far the wing's eaves go past its walls.
fn wing_eave(it: &Cover) -> f64 {
    if it.roof == Roof::Thatch { 17.0 } else { 14.0 }
}

/// A place on the slope `s` of the wing's roof: along y, up from the eave, over it.
fn wing_slope(it: &Cover, s: f64, y: f64, t: f64, h: f64) -> V {
    let thick = it.thick();
    let out = unit([0.0, PITCH, 1.0]);
    let (y0, y1) = wing_ends(t);
    let u = (y - y0) / (y1 - y0);
    let b = (HALF + wing_eave(it)) * (1.0 - t);
    let z = WALLS + thick * 1.6 + (HALF - b) * PITCH - 3.5 * t * (1.0 - (2.0 * u - 1.0).abs());
    if h < 0.0 && t == 1.0 {
        // The undersides meet under the ridge.
        return [0.0, y, z + h / out[2]];
    }
    [s * (b + out[1] * h), y, z + out[2] * h]
}

/// It goes on into the house, the farther the higher up: as far as is under the
/// back slope of a house of one floor, and no farther than within its walls.
fn wing_ends(t: f64) -> P2 {
    (TAIL, -84.0 + 40.0 * t)
}

/// A low wing behind the house. Its roof ends within the house, whether what is
/// behind it is a wall or the slope of a roof.
fn wing(it: &Cover, which: usize) -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand([21, 24, 26, 22, 27][which]);
    let (thick, wash) = (it.thick(), it.wash);
    // Boards in its gable over the tie, and what shutters it has.
    let boarded = which == 2;
    let shut = [
        None,
        Some(Paint('b', 0, -4)),
        None,
        None,
        Some(Paint('r', 0, -4)),
    ][which];
    let (tone, _) = TONES[0];
    let plan = |more: f64| {
        let (x, y) = (HALF + more, REAR - more);
        [[-x, -84.0], [-x, y], [x, y], [x, -84.0]]
    };
    out.edged(JOINT, |piece| {
        shell(piece, &plan(2.0), 0.0, 12.0, STONE);
        for z in [0.0, 12.0] {
            piece.fan(&plan(2.0).map(|[x, y]| [x, y, z]), STONE);
        }
    });
    out.edged(BOLD, |piece| {
        shell(piece, &plan(0.0), 12.0, WALLS, tone);
        let top = WALLS + HALF * PITCH + thick * 0.6;
        piece.tri(
            [[-HALF, REAR, WALLS], [HALF, REAR, WALLS], [0.0, REAR, top]],
            tone,
        );
    });

    // The gable, and the sides with the door and a window.
    let gable = Wall([0.0, REAR, 0.0], X, BACK);
    let rise = HALF * PITCH;
    for s in [-1.0, 1.0] {
        let r = WALLS + rise * 0.985;
        let under = [
            [s * HALF, WALLS - 10.0],
            [s * HALF, WALLS],
            [0.0, r],
            [0.0, r - 18.0],
        ];
        out.plain(|piece| piece.fan(&gable.all(&under, 0.7), SHADE));
        hand.beam(
            &mut out,
            &gable,
            [s * 54.0, 12.0],
            [s * 54.0, 75.0],
            8.0,
            1.8,
        );
    }
    if boarded {
        let planks = [[-49.0, 81.0], [49.0, 81.0], [0.0, 81.0 + 49.0 * PITCH]];
        out.card(&gable, &planks, 1.0, PLANK, EDGE);
        for k in -3..=3 {
            let x = f64::from(k) * 12.0;
            let top = 81.0 + (49.0 - x.abs()) * PITCH - 1.0;
            let foot = x + hand.0.range(-0.8, 0.8);
            out.line(&gable.all(&[[foot, 82.0], [x, top]], 1.0), "u 1 fine");
        }
    } else {
        let head = [0.0, WALLS + rise * 0.82];
        hand.beam(&mut out, &gable, [0.0, 80.0], head, 8.0, 0.9);
    }
    hand.beam(&mut out, &gable, [-HALF, 77.0], [HALF, 77.0], 8.5, 2.7);
    hand.window(&mut out, &gable, [0.0, 46.0], [32.0, 30.0], shut, false);
    let middle = (REAR + HOUSE) / 2.0;
    for s in [-1.0, 1.0] {
        let on = Wall([s * HALF, middle, 0.0], Y, [s, 0.0, 0.0]);
        let under = rect(-51.0, 60.0, 51.0, WALLS);
        out.plain(|piece| piece.fan(&on.all(&under, 0.7), SHADE));
        hand.beam(&mut out, &on, [-47.0, 12.0], [-47.0, 77.0], 8.0, 1.8);
        if s < 0.0 {
            hand.window(&mut out, &on, [4.0, 42.0], [28.0, 26.0], None, false);
        } else {
            let kind = Kind {
                door: Paint('w', 6, -4),
                ..KINDS[0]
            };
            hand.door(&mut out, &on, 0.0, [38.0, 58.0], &kind);
        }
    }

    out.edged(BOLD, |piece| {
        for s in [-1.0, 1.0] {
            let at = |u: f64, t: f64, h: f64| {
                let (y0, y1) = wing_ends(t);
                wing_slope(it, s, y0 + (y1 - y0) * u, t, h)
            };
            for (u, v) in [(0.0, 0.5), (0.5, 1.0)] {
                piece.quad(
                    [
                        at(u, 0.0, 0.0),
                        at(v, 0.0, 0.0),
                        at(v, 1.0, 0.0),
                        at(u, 1.0, 0.0),
                    ],
                    wash,
                );
                let lip = [
                    at(u, 0.0, 0.0),
                    at(v, 0.0, 0.0),
                    at(v, 0.0, -thick),
                    at(u, 0.0, -thick),
                ];
                piece.quad(lip, it.lip());
                let under = [
                    at(u, 0.0, -thick),
                    at(v, 0.0, -thick),
                    at(v, 1.0, -thick),
                    at(u, 1.0, -thick),
                ];
                piece.quad(under, Paint('u', 0, 0));
            }
            let end = [(0.0, 0.0), (1.0, 0.0), (1.0, -thick), (0.0, -thick)];
            piece.quad(end.map(|(t, h)| at(0.0, t, h)), it.verge);
        }
    });
    for s in [-1.0, 1.0] {
        let at = |y: f64, t: f64| wing_slope(it, s, y, t, OVER);
        // As far as it is seen before a wall, or before a slope.
        let ends = |t: f64| (TAIL + SHORT, (-113.0 + 72.0 * t).max(1.0 + HOUSE));
        // Rows a little higher than the house's, for the wing to be one mesh.
        cover(&mut out, &mut hand.0, it, &at, &ends, [4.0, 32.0]);
        out.line(
            &[at(TAIL, 0.93), at(-122.0, 0.93), at(-50.0, 0.93)],
            "I 1 fine",
        );
    }
    out
}

/// The line where the wing's roof meets a wall behind it, clear of its timbers.
fn wing_joint(it: &Cover) -> Sheet {
    let mut out = Sheet::default();
    for s in [-1.0, 1.0] {
        let line = [0.0, 1.0].map(|t| wing_slope(it, s, HOUSE - 2.5, t, OVER + 0.2));
        out.line(&line, JOINT);
    }
    out
}

/// The lines where it meets the back slope of a house of one floor, whose eave is
/// over it: that slope is as steep, so they go in at half a right angle.
fn wing_valley(it: &Cover) -> Sheet {
    let mut out = Sheet::default();
    let reach = HALF + wing_eave(it);
    let deep = HOUSE + (WALLS - FLOOR) / PITCH + HALF;
    let eave = HOUSE - if it.roof == Roof::Thatch { 22.0 } else { 17.0 };
    for s in [-1.0, 1.0] {
        let line = [deep - eave, 0.0]
            .map(|x: f64| wing_slope(it, s, deep - x, 1.0 - x / reach, OVER + 0.2));
        out.line(&line, JOINT);
    }
    out
}

/// A lean-to: how far out its wall is and its eave, half its depth and its roof's.
const LEAN: [f64; 4] = [50.0, 61.0, 55.0, 64.0];

fn leanto(it: &Cover, which: usize) -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(31 + which as u64);
    let [wall, eave, half, reach] = LEAN;
    let (thick, wash) = (it.thick().min(9.0), it.wash);
    // A door in front, or open there with logs in it, or with hay.
    let (door, logs) = ([0, 4].contains(&which), which == 1);
    let slant = 32.0 / wall;
    // Its middle sags, the more the farther out.
    let top = |x: f64, y: f64| 92.0 - slant * x - 2.5 * x / eave * (1.0 - y.abs() / reach);
    let under = |x: f64, y: f64| top(x, y) - thick * slant.hypot(1.0);
    out.edged(BOLD, |piece| {
        for y in [-half, half] {
            let end = [
                [0.0, y, 0.0],
                [wall, y, 0.0],
                [wall, y, under(wall, y)],
                [0.0, y, under(0.0, y)],
            ];
            piece.quad(end, PLANK);
        }
        let side = [
            [-half, 0.0],
            [half, 0.0],
            [half, under(wall, half)],
            [0.0, under(wall, 0.0)],
            [-half, under(wall, half)],
        ];
        piece.fan(&side.map(|[y, z]| [wall, y, z]), PLANK);
        piece.level([0.0, -half, 0.0], [wall, half, 0.0], 0.0, PLANK);
    });
    let front = Wall([0.0, half, 0.0], X, Y);
    let rise = |x: f64| under(x, half);
    boards(
        &mut out,
        &mut hand,
        &Wall([0.0, -half, 0.0], X, BACK),
        (0.0, wall),
        &rise,
    );
    boards(
        &mut out,
        &mut hand,
        &Wall([wall, 0.0, 0.0], Y, X),
        (-half, half),
        &|y| under(wall, y),
    );
    let opening = [
        [7.0, 0.0],
        [44.0, 0.0],
        [44.0, rise(44.0) - 6.0],
        [7.0, rise(7.0) - 8.0],
    ];
    if door {
        boards(&mut out, &mut hand, &front, (0.0, wall), &rise);
        let kind = Kind {
            door: Paint('w', 6, -4),
            ..KINDS[0]
        };
        hand.door(&mut out, &front, 24.0, [30.0, 48.0], &kind);
    } else {
        out.card(&front, &opening, LIFT, DARK, EDGE);
    }
    if logs {
        for (row, many) in [(0, 3), (1, 3), (2, 2)] {
            for k in 0..many {
                let x = 14.0 + f64::from(k) * 11.4 + f64::from(row % 2) * 2.6;
                log(
                    &mut out,
                    &mut hand.0,
                    &front,
                    [x, 6.0 + f64::from(row) * 10.4],
                    5.6,
                );
            }
        }
    } else if !door {
        let heap = [
            [8.0, 0.0],
            [43.0, 0.0],
            [43.0, 16.0],
            [35.0, 29.0],
            [22.0, 35.0],
            [8.0, 30.0],
        ];
        out.card(&front, &heap, LIFT * 1.8, HAY, EDGE);
        for (k, [x, z]) in [
            [14.0, 24.0],
            [22.0, 29.0],
            [30.0, 22.0],
            [18.0, 13.0],
            [26.0, 12.0],
            [37.0, 13.0],
        ]
        .into_iter()
        .enumerate()
        {
            let nib = if k % 2 == 0 {
                "j 1.5 fine"
            } else {
                "w 1.2 fine"
            };
            out.line(
                &front.all(&[[x, z], [x + 2.0 - k as f64, z - 9.0]], LIFT * 1.8),
                nib,
            );
        }
    }
    if !door {
        // Two posts and the rail over the opening.
        for x in [4.5, 46.0] {
            hand.beam(&mut out, &front, [x, 0.0], [x, rise(x) - 1.0], 7.0, 2.2);
        }
        hand.beam(
            &mut out,
            &front,
            [1.0, rise(1.0) - 6.0],
            [wall, rise(wall) - 5.0],
            6.5,
            3.0,
        );
    }

    let at = |x: f64, y: f64, h: f64| {
        [
            x + h * slant / slant.hypot(1.0),
            y,
            top(x, y) + h / slant.hypot(1.0),
        ]
    };
    out.edged(BOLD, |piece| {
        for (p, q) in [(-reach, 0.0), (0.0, reach)] {
            piece.quad(
                [
                    at(0.0, p, 0.0),
                    at(0.0, q, 0.0),
                    at(eave, q, 0.0),
                    at(eave, p, 0.0),
                ],
                wash,
            );
            let lip = [
                at(eave, p, 0.0),
                at(eave, q, 0.0),
                at(eave, q, -thick),
                at(eave, p, -thick),
            ];
            piece.quad(lip, it.lip());
            let low = [
                [0.0, p, under(0.0, p)],
                [0.0, q, under(0.0, q)],
                at(eave, q, -thick),
                at(eave, p, -thick),
            ];
            piece.quad(low, Paint('u', 0, 0));
        }
        for y in [-reach, reach] {
            piece.quad(
                [
                    at(0.0, y, 0.0),
                    at(eave, y, 0.0),
                    at(eave, y, -thick),
                    [0.0, y, under(0.0, y)],
                ],
                it.verge,
            );
        }
    });
    cover(
        &mut out,
        &mut hand.0,
        it,
        &|y, t| at(eave * (1.0 - t), y, 1.0),
        &|_| (SHORT - reach, reach - SHORT),
        [3.0, 25.0],
    );
    out
}

/// The sawn end of a log.
fn log(out: &mut Sheet, rng: &mut Rng, on: &Wall, [x, y]: P, r: f64) {
    let turn = rng.f();
    let round = |r: f64| -> Vec<P> {
        (0..6)
            .map(|k| ((f64::from(k) + turn) / 6.0 * TAU).sin_cos())
            .map(|(sin, cos)| [x + cos * r, y + sin * r])
            .collect()
    };
    out.card(
        on,
        &round(r),
        LIFT * 1.8,
        Paint('M', 0, rng.range(-3.0, 6.0) as i32),
        EDGE,
    );
    let heart = round(r * 0.45);
    out.line(&on.all(&heart[..3], LIFT * 1.8), "v 0.8 fine");
}

/// A bay: half of it at the wall and at its front, how far out that is, and the
/// lights in its front.
struct Bay {
    wide: f64,
    half: f64,
    deep: f64,
    lights: usize,
    roof: Paint,
}

/// One for each tone, each wide enough at the wall to hide the window behind it
/// with its shutters.
const BAYS: [Bay; 3] = [
    Bay {
        wide: 34.0,
        half: 21.0,
        deep: 15.5,
        lights: 2,
        roof: Paint('t', 0, -3),
    },
    Bay {
        wide: 34.0,
        half: 21.0,
        deep: 15.5,
        lights: 2,
        roof: Paint('l', 0, -3),
    },
    Bay {
        wide: 43.0,
        half: 31.0,
        deep: 15.0,
        lights: 3,
        roof: Paint('w', 0, 1),
    },
];

/// A bay window that hangs on an upper floor, tapering to the wall under it.
fn oriel(tone: Paint, bay: &Bay) -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(41);
    let &Bay {
        wide, half, deep, ..
    } = bay;
    let (z0, z1) = (14.0, 57.0);
    let plan = [[-wide, 0.0], [-half, deep], [half, deep], [wide, 0.0]];
    let at = |[x, y]: P, z: f64| [x, y, z];
    out.edged(JOINT, |piece| {
        shell(piece, &plan, z0, z1, tone);
        let foot = [[6.0 - half, 0.0], [half - 6.0, 0.0]];
        let [a, b, c, d] = plan.map(|p| at(p, z0));
        let [e, f] = foot.map(|p| at(p, 0.0));
        piece.quad([b, c, f, e], OLD);
        piece.tri([a, b, e], OLD);
        piece.tri([c, d, f], OLD);
    });
    let front = Wall([0.0, deep, 0.0], X, Y);
    let long = (wide - half).hypot(deep) / 2.0;
    for [y, w] in [[z0 + 3.0, 7.0], [z1 - 3.0, 6.0]] {
        for s in [-1.0, 1.0] {
            let on = bay_side(bay, s);
            hand.beam(&mut out, &on, [-long, y], [long, y], w, 1.0);
        }
        hand.beam(&mut out, &front, [-half - 0.6, y], [half + 0.6, y], w, 1.4);
    }
    // The lights, those of the front in one frame.
    let (frame, glass) = (LIFT * 2.4, LIFT * 3.0);
    let mut lights = |on: &Wall, half: f64, many: usize| {
        let round = hand.shaken(&rect(-half, 22.5, half, 51.5), 0.4);
        out.card(on, &round, frame, Paint('w', 0, -2), EDGE);
        let wide = (half * 2.0 - 3.6) / many as f64;
        for k in 0..many {
            let (x0, y0, y1) = (3.2 - half + wide * k as f64, 26.0, 48.0);
            let x1 = x0 + wide - 2.8;
            out.card(on, &rect(x0, y0, x1, y1), glass, Paint('B', 0, 0), MARK);
            if many > 1 {
                for (a, b) in [(y0, y1), (y1, y0)] {
                    out.line(&on.all(&[[x0, a], [x1, b]], glass), "b 0.5 fine");
                }
            }
        }
    };
    lights(&front, half - 3.0, bay.lights);
    for s in [-1.0, 1.0] {
        lights(&bay_side(bay, s), 6.5, 1);
    }

    // Its roof, hipped, with the ridge on the wall.
    let brim = [[-wide - 5.0, 0.0], [-half - 3.0, 21.0]];
    let lip = [brim[0], brim[1], [half + 3.0, 21.0], [wide + 5.0, 0.0]];
    let (low, high) = (56.5, 75.0);
    let ridge = [[6.0 - half, 0.0, high], [half - 6.0, 0.0, high]];
    let roof = bay.roof;
    out.edged(JOINT, |piece| {
        let [a, b, c, d] = lip.map(|p| at(p, low));
        piece.quad([b, c, ridge[1], ridge[0]], roof);
        piece.tri([a, b, ridge[0]], roof);
        piece.tri([c, d, ridge[1]], roof);
        shell(piece, &lip, low - 4.0, low, Paint(roof.0, 0, roof.2 - 10));
        piece.fan(&lip.map(|p| at(p, low - 4.0)), Paint('u', 0, 0));
    });
    let slope = |a: f64, t: f64| {
        [
            a * (half + 3.0 - 9.0 * t),
            21.0 * (1.0 - t) + 0.6,
            low + (high - low) * t + 0.7,
        ]
    };
    let slates = roof.0 == 'l';
    let nib = if slates { "m 1.1 fine" } else { "v 1.1 fine" };
    for (row, t) in [0.33, 0.66].into_iter().enumerate() {
        let many = (half / 5.0).round() as usize - row;
        let place = |k: f64, y: f64| slope(k / many as f64 * 2.0 - 1.0, t + y);
        if slates {
            out.line(&[place(0.0, 0.0), place(many as f64, 0.0)], nib);
        }
        for k in 0..many {
            let k = k as f64;
            if slates {
                out.line(&[place(k + 0.5, 0.0), place(k + 0.5, -0.3)], nib);
            } else {
                out.line(
                    &[place(k, 0.08), place(k + 0.5, -0.05), place(k + 1.0, 0.08)],
                    nib,
                );
            }
        }
    }
    out
}

/// The side of a bay to the left or the right.
fn bay_side(bay: &Bay, s: f64) -> Wall {
    let way = unit([s * (bay.wide - bay.half), -bay.deep, 0.0]);
    Wall(
        [s * (bay.wide + bay.half) / 2.0, bay.deep / 2.0, 0.0],
        way,
        [-s * way[1], s * way[0], 0.0],
    )
}

/// How high the foot of a turret's cone is, and its tip.
const CONE: P = [139.0, 216.0];
/// The side of a turret that is always within the house, of its eight.
const HIDDEN: usize = 4;

/// A corner of a turret, `r` from its middle; side `k` is from corner `k - 1` to `k`,
/// and side 0 is to the front.
fn eighth(k: usize, r: f64, z: f64) -> V {
    let (sin, cos) = ((k as f64 + 0.5) / 8.0 * TAU).sin_cos();
    [sin * r, cos * r, z]
}

/// A hoop of flat cards round a turret, but for the side that no one sees.
fn girdle(piece: &mut Piece, r: f64, [z0, z1]: P, paint: Paint) {
    for k in (0..8).filter(|k| *k != HIDDEN) {
        let (a, b) = (k + 7, k);
        piece.quad(
            [
                eighth(a, r, z0),
                eighth(b, r, z0),
                eighth(b, r, z1),
                eighth(a, r, z1),
            ],
            paint,
        );
    }
}

/// A turret on a front corner: its foot on the corner of the ground floor, which is
/// back from it, and its cone clear of the slope that goes through it. Under tiles
/// it is of timber and plaster, under slates of stone, with a narrower head.
fn turret(it: &Cover, plaster: Paint) -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(51);
    let eight = |r: f64, y: f64, z: f64| ring([0.0, y, z], [r, r], 8);
    let wash = it.wash;
    let stone = it.roof == Roof::Slate;
    let [low, tip] = CONE;
    let shade = if plaster.0 == 'k' {
        Paint('h', 0, 4)
    } else {
        SHADE
    };
    let (wall, foot) = if stone {
        (Paint('s', 0, 5), STONE)
    } else {
        (plaster, OLD)
    };
    out.edged(JOINT, |piece| {
        let rings = [eight(5.0, -12.0, -16.0), eight(26.0, 0.0, 6.0)];
        piece.fan(&rings[0], foot);
        band(piece, &rings[0], &rings[1], foot);
    });
    // The three sides that are never in the house.
    let face = |turn: f64, r: f64| {
        let (sin, cos): (f64, f64) = (turn * TAU / 8.0).sin_cos();
        let r = r * (TAU / 16.0).cos();
        Wall([sin * r, cos * r, 0.0], [cos, -sin, 0.0], [sin, cos, 0.0])
    };
    if stone {
        let ledge = 104.0;
        out.edged(JOINT, |piece| {
            band(
                piece,
                &eight(26.0, 0.0, 6.0),
                &eight(26.0, 0.0, ledge),
                wall,
            )
        });
        out.edged(EDGE, |piece| {
            let (a, b) = (eight(26.0, 0.0, ledge), eight(20.5, 0.0, ledge + 7.0));
            band(piece, &a, &b, PALE);
        });
        out.edged(JOINT, |piece| {
            let (a, b) = (eight(20.5, 0.0, ledge + 7.0), eight(20.5, 0.0, low + 2.0));
            band(piece, &a, &b, wall);
        });
        for turn in [-1.0, 0.0, 1.0] {
            slit(&mut out, &face(turn, 20.5), [5.0, 125.0], 9.5);
            slit(&mut out, &face(turn, 26.0), [5.0, 46.0], 14.0);
        }
        // A stone here and there.
        for (turn, x, z) in [
            (-1.0, -6.0, 18.0),
            (-1.0, -3.0, 80.0),
            (0.0, -5.0, 74.0),
            (0.0, -4.0, 14.0),
            (1.0, -6.0, 86.0),
            (1.0, -4.0, 20.0),
        ] {
            let w = hand.0.range(8.0, 11.0);
            let mark = [[x, z + 6.0], [x, z], [x + w, z], [x + w, z + 5.5]];
            out.line(&face(turn, 26.0).all(&mark, 0.4), "2 0.9 fine");
        }
    } else {
        out.edged(JOINT, |piece| {
            band(
                piece,
                &eight(26.0, 0.0, 6.0),
                &eight(26.0, 0.0, low + 2.0),
                wall,
            )
        });
        out.plain(|piece| girdle(piece, 26.7, [low - 15.0, low], shade));
        for turn in [-1.0, 0.0, 1.0] {
            let on = face(turn, 26.0);
            if turn != 0.0 {
                let (head, foot) = ([-turn * 8.0, 64.0], [turn * 8.0, 14.0]);
                hand.beam(&mut out, &on, head, foot, 6.0, 0.9);
            }
            slit(&mut out, &on, [5.4, 97.0], 17.0);
        }
        // A post round each corner, but for the two of the side within the house.
        for k in (0..8).filter(|k| ![HIDDEN - 1, HIDDEN].contains(k)) {
            let at = |to: usize, z: f64| {
                let (a, b) = (eighth(k, 27.6, z), eighth(to, 27.6, z));
                add(mul(a, 0.84), mul(b, 0.16))
            };
            let (z0, z1) = (8.0, low + 1.0);
            let light = hand.0.range(-3.0, 3.0) as i32;
            out.plain(|piece| {
                for to in [k + 7, k + 1] {
                    let (a, b) = (eighth(k, 27.6, z0), eighth(k, 27.6, z1));
                    piece.quad([a, at(to, z0), at(to, z1), b], Paint('w', 0, light));
                }
            });
            for to in [k + 7, k + 1] {
                out.line(&[at(to, z0), at(to, z1)], EDGE);
            }
        }
        for z in [5.0, 66.0] {
            out.edged(EDGE, |piece| girdle(piece, 28.1, [z, z + 8.0], WOOD));
        }
    }

    let cone = |k: f64, t: f64, h: f64| {
        let r = 28.0 * (1.0 - t) + h;
        let (a, part) = (k.floor(), k.fract());
        let corner = |a: f64| eighth(a as usize, r, low + (tip - low) * t);
        add(mul(corner(a), 1.0 - part), mul(corner(a + 1.0), part))
    };
    let base = eight(28.0, 0.0, low);
    out.piece(Some(("outline", BOLD)), |piece| {
        band(piece, &base, &[[0.0, 0.0, tip]; 8], wash);
        piece.fan(&base, Paint('u', 0, 0));
    });
    let nib = match it.name {
        "slate" => "m 1.1 fine",
        "brown" => "u 1.1 fine",
        _ => "v 1.1 fine",
    };
    for (row, t) in [0.19, 0.42, 0.65].into_iter().enumerate() {
        for k in 0..8 {
            let k = k as f64;
            let at = |x: f64, y: f64| cone(k + x, t + y, 0.6);
            let low = hand.0.range(-0.012, 0.012);
            if stone {
                out.line(&[at(0.0, low), at(0.999, 0.0)], nib);
                let x = if row % 2 == 0 { 0.36 } else { 0.62 };
                out.line(&[at(x, 0.0), at(x, 0.18)], nib);
            } else {
                // A tile to each side, those of every other row across a corner.
                let foot: &[P] = if row % 2 == 0 {
                    &[[0.0, 0.03], [0.25, -0.03], [0.75, -0.03], [0.999, 0.03]]
                } else {
                    &[[0.0, -0.03], [0.5, 0.03], [0.999, -0.03]]
                };
                let foot: Vec<V> = foot.iter().map(|&[x, y]| at(x, y + low)).collect();
                out.line(&foot, nib);
            }
        }
    }
    out.line(&[[0.0, 0.0, tip - 3.0], [0.0, 0.0, tip + 5.0]], "I 4");
    out.line(&[[0.0, 0.0, tip + 5.0], [0.0, 0.0, tip + 14.0]], "I 1.8");
    // Out from the wall a little, for the corner of the eaves to end within it.
    out.moved(|[x, y, z]| [x, y + 2.5, z]);
    out
}

/// A narrow light with a pointed head, by its middle and half its size.
fn slit(out: &mut Sheet, on: &Wall, [x, y]: P, half: f64) {
    let light = |more: f64| {
        let (x, half) = (x + more, half + more);
        [
            [-x, y - half],
            [x, y - half],
            [x, y + half - 4.0],
            [0.0, y + half],
            [-x, y + half - 4.0],
        ]
    };
    out.card(on, &light(0.0), 0.8, Paint('w', 0, -2), EDGE);
    out.card(on, &light(-2.4), 1.4, Paint('B', 0, 0), MARK);
}

/// The striped cloth over a shop's front, from the wall out, on two poles and with a
/// hem of points, or on two irons from the wall and with a straight one.
fn awning(paint: Paint, poles: bool) -> Sheet {
    const STRIPES: usize = 9;
    let mut out = Sheet::default();
    let at = |k: f64, u: f64, drop: f64| {
        let sag = 3.0 * (1.0 - (u * 2.0 - 1.0).powi(2));
        [
            -55.0 + 110.0 * k / STRIPES as f64,
            0.6 + 33.0 * u,
            88.0 - 17.0 * u - sag - drop,
        ]
    };
    for x in [-50.0, 50.0] {
        if poles {
            out.edged(EDGE, |piece| {
                bar(piece, [x, 30.5, 0.0], [x, 30.5, 70.0], 4.0, WOOD)
            });
        } else {
            out.line(&[[x, 0.6, 56.0], [x, 32.0, 69.0]], "I 2.2");
        }
    }
    out.edged(JOINT, |piece| {
        for k in 0..STRIPES {
            let paint = if k % 2 == 0 { paint } else { Paint('P', 0, 0) };
            let (p, q) = (k as f64, k as f64 + 1.0);
            for (u, v) in [(0.0, 0.5), (0.5, 1.0)] {
                piece.quad(
                    [at(p, u, 0.0), at(q, u, 0.0), at(q, v, 0.0), at(p, v, 0.0)],
                    paint,
                );
            }
            let point = if poles { 12.0 } else { 7.0 };
            let hem = [(p, 0.0), (q, 0.0), (q, 7.0), (p + 0.5, point), (p, 7.0)];
            piece.fan(&hem.map(|(k, drop)| at(k, 1.0, drop)), paint);
        }
    });
    out
}

/// A beam out of a gable with a sack on its rope.
fn hoist() -> Sheet {
    let mut out = Sheet::default();
    out.edged(EDGE, |piece| {
        bar(piece, [0.0, 0.0, 0.0], [0.0, 24.0, 0.0], 7.0, WOOD)
    });
    out.edged(EDGE, |piece| {
        bar(piece, [0.0, 0.0, -17.0], [0.0, 13.0, -3.0], 4.5, OLD)
    });
    let y = 18.0;
    out.edged(EDGE, |piece| {
        mound(
            piece,
            [0.0, y, -10.0],
            [2.6, 3.6],
            &[[0.6, 0.0], [1.0, 3.0], [0.6, 6.5]],
            5,
            OLD,
        );
    });
    out.line(&[[0.0, y, -10.0], [0.0, y, -27.0]], "I 1.6");
    out.piece(Some(("outline", EDGE)), |piece| {
        let rows = [
            [0.6, 0.0],
            [1.0, 5.0],
            [0.85, 13.0],
            [0.25, 19.0],
            [0.45, 23.0],
            [0.0, 21.5],
        ];
        let rings = mound(
            piece,
            [0.0, y, -46.0],
            [10.0, 7.5],
            &rows,
            7,
            Paint('o', 0, 0),
        );
        piece.fan(&rings[0], Paint('o', 0, 0));
    });
    out
}

/// A board that hangs on an iron arm along y: a loaf, a boot, a tankard or a key.
fn sign(which: usize) -> Sheet {
    let mut out = Sheet::default();
    let (y, r) = (19.0, 13.5);
    out.edged(EDGE, |piece| {
        bar(piece, [0.0; 3], [0.0, 33.5, 0.0], 3.0, Paint('u', 0, 0))
    });
    // The iron under the arm, bent as a scroll.
    let scroll = [[0.0, -15.0], [4.0, -9.0], [9.0, -4.0], [15.0, -1.5]];
    out.line(&scroll.map(|[y, z]| [0.0, y, z]), "I 1.8");
    for s in [-7.0, 7.0] {
        out.line(&[[0.0, y + s, -1.0], [0.0, y + s, -9.0]], "I 1.4");
    }
    let middle = -21.0;
    let board: Vec<P> = match which {
        1 => vec![
            [-12.0, 13.0],
            [12.0, 13.0],
            [12.0, -2.0],
            [7.0, -11.0],
            [0.0, -16.0],
            [-7.0, -11.0],
            [-12.0, -2.0],
        ],
        2 => vec![[-12.5, 13.0], [12.5, 13.0], [12.5, -13.0], [-12.5, -13.0]],
        _ => ring([0.0; 3], [r, r], 10)
            .iter()
            .map(|p| [p[0], p[1]])
            .collect(),
    };
    let ground = [
        Paint('f', 0, 0),
        Paint('P', 0, 0),
        Paint('r', 0, 0),
        Paint('b', 0, -6),
    ][which];
    let on = |s: f64| Wall([s * 1.6, y, middle], Y, [s, 0.0, 0.0]);
    out.edged(JOINT, |piece| {
        for k in 0..board.len() {
            let (p, q) = (board[k], board[(k + 1) % board.len()]);
            let [near, far] = [1.0, -1.0].map(&on);
            piece.quad(
                [
                    near.at(p, 0.0),
                    near.at(q, 0.0),
                    far.at(q, 0.0),
                    far.at(p, 0.0),
                ],
                OLD,
            );
        }
        for s in [1.0, -1.0] {
            piece.fan(&on(s).all(&board, 0.0), ground);
        }
    });
    let gilt = Paint('k', 0, 0);
    for s in [1.0, -1.0] {
        let on = on(s);
        // Shapes that lie in one plane and are inked as one.
        let mut drawn = |shapes: &[&[P]], paint: Paint| {
            out.edged(EDGE, |piece| {
                for shape in shapes {
                    piece.fan(&on.all(shape, 0.7), paint);
                }
            });
        };
        match which {
            0 => {
                drawn(
                    &[&[
                        [-9.0, -5.0],
                        [9.0, -5.0],
                        [10.0, 0.0],
                        [6.0, 5.5],
                        [-6.0, 5.5],
                        [-10.0, 0.0],
                    ]],
                    gilt,
                );
                for x in [-4.0, 0.0, 4.0] {
                    out.line(&on.all(&[[x - 1.2, 0.0], [x + 1.2, 4.0]], 0.7), MARK);
                }
            }
            1 => {
                let (leg, foot) = (
                    [[-7.0, 10.0], [0.0, 10.0], [-0.5, -2.0], [-6.5, -2.0]],
                    [
                        [-6.5, -2.0],
                        [-0.5, -2.0],
                        [6.5, -4.0],
                        [9.0, -8.5],
                        [-7.0, -8.5],
                    ],
                );
                drawn(&[&leg, &foot], Paint('v', 0, 4));
                out.line(&on.all(&[[-7.0, 6.5], [-0.2, 6.5]], 0.7), MARK);
            }
            2 => {
                drawn(&[&rect(-7.0, -8.0, 4.0, 6.0)], gilt);
                drawn(
                    &[&[[-7.5, 6.0], [4.5, 6.0], [3.0, 9.5], [-5.5, 9.5]]],
                    Paint('P', 0, 0),
                );
                out.line(
                    &on.all(&[[4.0, 3.5], [8.5, 2.5], [8.5, -4.0], [4.0, -5.0]], 0.7),
                    "k 2.2",
                );
                out.line(&on.all(&[[-7.0, -4.5], [4.0, -4.5]], 0.7), MARK);
            }
            _ => {
                let bow = [
                    [-9.0, 0.0],
                    [-6.5, 3.8],
                    [-2.5, 3.8],
                    [0.0, 0.0],
                    [-2.5, -3.8],
                    [-6.5, -3.8],
                ];
                drawn(&[&bow], gilt);
                drawn(&[&rect(0.0, -1.3, 10.0, 1.3)], gilt);
                drawn(&[&rect(5.2, -5.5, 9.6, -1.3)], gilt);
            }
        }
    }
    out
}

/// Stone steps up along a side wall, from the front to a door of the upper floor.
fn stair() -> Sheet {
    const STEPS: usize = 9;
    let mut out = Sheet::default();
    let mut hand = hand(61);
    // Its width, the landing's two ends, and the foot of the steps.
    let (wide, back, edge, foot) = (38.0, -64.0, -14.0, 78.0);
    let deep = (foot - edge) / (STEPS - 1) as f64;
    let step = |k: usize| {
        (
            edge + deep * k as f64,
            FLOOR * (1.0 - k as f64 / STEPS as f64),
        )
    };
    let on = |y: f64, z: f64| [wide, y, z];
    out.edged(JOINT, |piece| {
        // Its side, of triangles that share their corners, so that no line goes down
        // from each step.
        let mut side = vec![on(back, 0.0), on(foot, 0.0)];
        side.extend((1..STEPS).rev().map(|k| on(step(k - 1).0, step(k).1)));
        side.extend([on(edge, FLOOR), on(back, FLOOR)]);
        piece.fan(&side, STONE);
        for k in 1..STEPS {
            let (y, z) = step(k);
            let below = if k + 1 < STEPS { step(k + 1).1 } else { 0.0 };
            piece.tri([on(step(k - 1).0, z), on(y, z), on(y, below)], STONE);
        }
        let mut from = back;
        for k in 0..STEPS {
            let (y, z) = step(k);
            let below = if k + 1 < STEPS { step(k + 1).1 } else { 0.0 };
            piece.quad(
                [[0.0, from, z], [wide, from, z], [wide, y, z], [0.0, y, z]],
                PALE,
            );
            piece.quad(
                [[0.0, y, z], [wide, y, z], [wide, y, below], [0.0, y, below]],
                Paint('s', 0, -4),
            );
            from = y;
        }
        piece.quad(
            [
                [0.0, back, 0.0],
                [wide, back, 0.0],
                [wide, back, FLOOR],
                [0.0, back, FLOOR],
            ],
            STONE,
        );
        piece.level([0.0, back, 0.0], [wide, foot, 0.0], 0.0, STONE);
    });
    let side = Wall([wide, 0.0, 0.0], Y, X);
    let arch = [
        [-55.0, 0.0],
        [-23.0, 0.0],
        [-23.0, 34.0],
        [-28.0, 46.0],
        [-39.0, 52.0],
        [-50.0, 46.0],
        [-55.0, 34.0],
    ];
    out.card(&side, &arch, 0.6, DARK, JOINT);
    // A stone here and there.
    for [y, z] in [
        [-60.0, 76.0],
        [-36.0, 82.0],
        [-19.0, 60.0],
        [-8.0, 24.0],
        [6.0, 50.0],
        [22.0, 20.0],
        [-20.0, 14.0],
        [42.0, 12.0],
    ] {
        let w = hand.0.range(10.0, 14.0);
        out.line(
            &side.all(&[[y, z + 7.0], [y, z], [y + w, z], [y + w, z + 6.5]], 0.4),
            "2 0.9 fine",
        );
    }

    // The door in a frame deep enough to be before the timbers of any wall.
    let (y0, y1, out_x, top) = (back + 1.0, edge - 5.0, 11.0, FLOOR + 70.0);
    out.edged(EDGE, |piece| {
        shell(
            piece,
            &[[2.0, y0], [out_x, y0], [out_x, y1], [2.0, y1]],
            FLOOR,
            top,
            WOOD,
        );
        piece.level([2.0, y0, 0.0], [out_x, y1, 0.0], top, WOOD);
    });
    let on = Wall([out_x, (y0 + y1) / 2.0, FLOOR], Y, X);
    out.card(
        &on,
        &rect(-16.5, 0.0, 16.5, 63.0),
        0.8,
        Paint('f', 0, -2),
        EDGE,
    );
    for x in [-10.0, -3.5, 3.5, 10.0] {
        out.line(&on.all(&[[x, 1.0], [x + 0.6, 62.0]], 0.8), MARK);
    }
    for z in [14.0, 46.0] {
        out.line(&on.all(&[[-16.5, z], [11.0, z + 0.7]], 0.8), "I 1.8 fine");
    }

    // The rail, on three posts.
    let x = wide - 3.5;
    let posts = [
        (back + 4.0, FLOOR),
        (edge - 3.0, FLOOR),
        (foot - deep * 0.5, FLOOR / STEPS as f64),
    ];
    out.edged(EDGE, |piece| {
        for (y, z) in posts {
            bar(piece, [x, y, z], [x, y, z + 32.0], 5.0, WOOD);
        }
    });
    out.edged(EDGE, |piece| {
        for pair in posts.windows(2) {
            let [p, q] = [pair[0], pair[1]].map(|(y, z)| [x, y, z + 28.0]);
            bar(piece, p, q, 3.6, WOOD);
        }
    });
    out
}

/// A barrel on its end, `k` times as large as most.
fn barrel(out: &mut Sheet, at: V, k: f64, lid: Paint) {
    let staves = [[0.82, 0.0], [1.0, 9.0], [1.0, 20.0], [0.84, 30.0]].map(|[r, z]| [r, z * k]);
    let size = [12.6 * k; 2];
    let mut rings = Vec::new();
    out.edged(EDGE, |piece| {
        rings = mound(piece, at, size, &staves, 8, Paint('w', 0, 4))
    });
    for ring in &rings[1..3] {
        hoop(out, ring, "I 1.8");
    }
    out.edged(EDGE, |piece| piece.fan(&rings[3], lid));
}

fn barrels() -> Sheet {
    let mut out = Sheet::default();
    barrel(&mut out, [-13.5, -1.0, 0.0], 1.05, OLD);
    barrel(&mut out, [14.0, 1.0, 0.0], 0.92, Paint('b', 0, 0));
    out
}

/// A plank on two trestles, with a jug on it.
fn bench() -> Sheet {
    let mut out = Sheet::default();
    for x in [-26.0, 26.0] {
        out.edged(EDGE, |piece| {
            piece.walls([x - 2.5, -7.0, 0.0], [x + 2.5, 7.0, 17.0], OLD)
        });
    }
    out.edged(EDGE, |piece| {
        piece.cuboid([-34.0, -9.0, 17.0], [34.0, 9.0, 21.0], PLANK)
    });
    out.line(&[[-34.0, 0.0, 21.2], [34.0, 1.0, 21.2]], MARK);
    out.piece(Some(("outline", EDGE)), |piece| {
        let jug = [
            [0.6, 0.0],
            [1.0, 5.0],
            [0.5, 12.0],
            [0.7, 15.0],
            [0.0, 13.0],
        ];
        mound(
            piece,
            [20.0, 0.0, 21.0],
            [5.4, 5.4],
            &jug,
            7,
            Paint('b', 0, 0),
        );
    });
    out
}

/// Split logs in three rows, their ends to the front and the back.
fn woodpile() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(71);
    let (deep, r) = (13.0, 5.9);
    for row in 0..3 {
        let many = 5 - row;
        let half = f64::from(many) * r;
        let z = f64::from(row) * 11.0;
        out.edged(EDGE, |piece| {
            piece.walls([-half, -deep, z], [half, deep, z + 11.6], WOOD);
            piece.level([-half, -deep, 0.0], [half, deep, 0.0], z + 11.6, WOOD);
        });
        for k in 0..many {
            let x = (f64::from(k) + 0.5) * r * 2.0 - half;
            for (way, along) in [(Y, deep), (BACK, -deep)] {
                log(
                    &mut out,
                    &mut hand.0,
                    &Wall([0.0, along, 0.0], X, way),
                    [x, z + 5.9],
                    r,
                );
            }
            if k > 0 && row == 2 {
                let x = x - r;
                out.line(&[[x, -deep, z + 11.9], [x, deep, z + 11.9]], MARK);
            }
        }
    }
    out
}

/// Strokes of straw down the faces between rings.
fn strewn(out: &mut Sheet, rng: &mut Rng, rings: &[Vec<V>]) {
    for pair in rings.windows(2) {
        for k in 0..pair[0].len() {
            if rng.f() < 0.8 {
                let n = (k + 1) % pair[0].len();
                let part = rng.range(0.2, 0.8);
                let [low, high] =
                    [0, 1].map(|i| add(mul(pair[i][k], 1.0 - part), mul(pair[i][n], part)));
                let at = |t: f64| add(mul(low, 1.0 - t), mul(high, t));
                let nib = if k % 3 == 0 {
                    "w 1.2 fine"
                } else {
                    "j 1.5 fine"
                };
                out.line(&[at(0.15), at(rng.range(0.5, 0.85))], nib);
            }
        }
    }
}

fn haycock() -> Sheet {
    let mut out = Sheet::default();
    let mut rings = Vec::new();
    out.edged(EDGE, |piece| {
        bar(piece, [0.0, 0.0, 50.0], [2.0, -1.0, 68.0], 4.0, OLD)
    });
    out.piece(Some(("outline", BOLD)), |piece| {
        let heap = [
            [0.9, 0.0],
            [1.0, 11.0],
            [0.86, 27.0],
            [0.58, 42.0],
            [0.22, 53.0],
            [0.0, 55.0],
        ];
        rings = mound(piece, [0.0; 3], [28.0, 28.0], &heap, 10, HAY);
    });
    strewn(&mut out, &mut hand(81).0, &rings[..5]);
    out
}

/// Something round for sale.
fn fruit(out: &mut Sheet, at: V, paint: Paint) {
    out.piece(Some(("outline", EDGE)), |piece| {
        mound(
            piece,
            at,
            [4.6, 4.6],
            &[[1.0, 0.0], [0.8, 4.5], [0.0, 7.0]],
            5,
            paint,
        );
    });
}

/// Three crates, one of them on the others and open, with apples in it.
fn crates() -> Sheet {
    let mut out = Sheet::default();
    for (i, [x, y, z, w, d, h]) in [
        [-13.0, 0.0, 0.0, 12.0, 11.0, 19.0],
        [13.5, -1.0, 0.0, 12.5, 11.5, 17.0],
        [-12.0, 0.0, 19.0, 11.5, 10.5, 12.0],
    ]
    .into_iter()
    .enumerate()
    {
        let light = [0, 5, 2][i];
        out.edged(EDGE, |piece| {
            piece.walls(
                [x - w, y - d, z],
                [x + w, y + d, z + h],
                Paint('w', 0, light),
            );
            let open = i == 2;
            let lid = if open { DARK } else { Paint('w', 0, light + 3) };
            piece.level([x - w, y - d, 0.0], [x + w, y + d, 0.0], z + h, lid);
        });
        // The gaps between its slats.
        let t = z + h * 0.5;
        let round = [
            [x - w, y - d, t],
            [x + w, y - d, t],
            [x + w, y + d, t],
            [x - w, y + d, t],
        ];
        hoop(&mut out, &round, "u 1.2 fine");
        if i == 1 {
            out.line(
                &[[x, y - d, z + h + 0.2], [x, y + d, z + h + 0.2]],
                "u 1.2 fine",
            );
        }
    }
    for [x, y] in [[-17.0, -4.5], [-7.0, -4.8], [-17.0, 5.0], [-7.0, 4.6]] {
        fruit(&mut out, [x, y, 29.5], APPLE);
    }
    out
}

/// A trough of planks with water in it.
fn trough() -> Sheet {
    let mut out = Sheet::default();
    let ring = |x: f64, y: f64, z: f64| [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]];
    for x in [-24.0, 24.0] {
        out.edged(EDGE, |piece| {
            piece.walls([x - 3.0, -9.5, 0.0], [x + 3.0, 9.5, 8.0], OLD)
        });
    }
    let rings = [
        ring(33.0, 7.5, 6.0),
        ring(37.0, 12.0, 24.0),
        ring(33.5, 8.5, 24.0),
        ring(33.0, 8.0, 19.0),
    ];
    out.edged(EDGE, |piece| {
        piece.quad(rings[0], OLD);
        for (pair, paint) in rings.windows(2).zip([WOOD, Paint('w', 0, 7), OLD]) {
            band(piece, &pair[0], &pair[1], paint);
        }
    });
    out.edged(MARK, |piece| piece.quad(rings[3], Paint('b', 0, 3)));
    for [x, y, w] in [[-20.0, -2.0, 13.0], [4.0, 3.0, 16.0]] {
        out.line(&[[x, y, 19.3], [x + w, y + 0.6, 19.3]], "P 1.2 fine");
    }
    for s in [-1.0, 1.0] {
        out.line(&[[-35.0, s * 9.9, 15.0], [35.0, s * 9.9, 15.0]], MARK);
    }
    out
}

/// A bed of herbs within a low fence of woven sticks.
fn herbs() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(91);
    let (x, y) = (36.0, 20.0);
    out.edged(EDGE, |piece| {
        piece.level([-x, -y, 0.0], [x, y, 0.0], 2.5, Paint('v', 0, 4))
    });
    let corners = [[-x, -y], [x, -y], [x, y], [-x, y]];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let at = |t: f64, z: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, z];
        out.edged(EDGE, |piece| {
            piece.quad(
                [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 11.0), at(0.0, 11.0)],
                Paint('w', 8, 4),
            )
        });
        for z in [4.0, 7.6] {
            out.line(&[at(0.0, z), at(1.0, z + 0.6)], "u 1.2 fine");
        }
        let many = if k % 2 == 0 { 5 } else { 3 };
        for i in 1..many {
            let t = f64::from(i) / f64::from(many);
            out.line(&[at(t, 0.5), at(t, 13.5)], "u 2.2");
        }
        let [px, py] = a;
        out.edged(EDGE, |piece| {
            bar(piece, [px, py, 0.0], [px, py, 16.0], 4.0, Paint('v', 0, 4))
        });
    }
    // Bushes before, and what grows tall and flowers behind.
    for k in 0..4 {
        let x = f64::from(k) * 17.0 - 25.5 + hand.0.range(-1.0, 1.0);
        let r = hand.0.range(7.2, 8.4);
        let tone = [
            Paint('g', 0, 0),
            Paint('f', 14, 8),
            Paint('G', 6, 0),
            Paint('f', 0, 4),
        ][k as usize];
        out.piece(Some(("outline", "e 1.4")), |piece| {
            let bush = [[0.75, 0.0], [1.0, 5.0], [0.0, 11.5]];
            mound(piece, [x, 9.0, 2.5], [r, r], &bush, 7, tone);
        });
        let (foot, tip) = ([x, -9.0, 2.5], ["b 2.6", "T 2.6"][k as usize % 2]);
        for i in 0..5 {
            let turn = f64::from(i) / 5.0 * TAU + x;
            let top = add(
                foot,
                [turn.cos() * 6.0, turn.sin() * 5.0, hand.0.range(13.0, 18.0)],
            );
            let bloom = add(mul(foot, 0.25), mul(top, 0.75));
            out.line(&[foot, bloom], "e 1.8");
            out.line(&[bloom, top], tip);
        }
    }
    out
}

/// Linen on a line between two poles.
fn washing() -> Sheet {
    let mut out = Sheet::default();
    let line = |x: f64| [x, 0.0, 60.0 - 5.0 * (1.0 - (x / 52.0).powi(2))];
    for s in [-1.0, 1.0] {
        out.edged(EDGE, |piece| {
            bar(
                piece,
                [s * 54.0, 0.0, 0.0],
                [s * 53.0, 0.0, 64.0],
                4.0,
                WOOD,
            )
        });
        out.line(&[[s * 53.0, 0.0, 60.0], [s * 66.0, 0.0, 0.0]], "I 1 fine");
    }
    out.line(
        &[
            line(-52.0),
            line(-40.0),
            line(-12.0),
            line(-4.0),
            line(20.0),
            line(28.0),
            line(42.0),
            line(52.0),
        ],
        "I 1.2",
    );
    // The wind is in it: it hangs from the line and its foot stands out.
    let mut cloth = |x0: f64, x1: f64, long: f64, blown: f64, paint: Paint| {
        let at = |t: f64, u: f64| {
            let top = line(x0 + (x1 - x0) * t);
            let wave = (t * 7.0 + x0).sin() * 2.0;
            [
                top[0] + u * u * 3.0,
                blown * u * u + wave * u,
                top[2] - long * u,
            ]
        };
        out.edged(EDGE, |piece| {
            for (t, v) in [(0.0, 0.5), (0.5, 1.0)] {
                for (u, w) in [(0.0, 0.5), (0.5, 1.0)] {
                    piece.quad([at(t, u), at(v, u), at(v, w), at(t, w)], paint);
                }
            }
        });
        out.line(&[at(0.3, 0.05), at(0.26, 0.45)], "M 0.9 fine");
    };
    cloth(-40.0, -12.0, 36.0, 9.0, Paint('P', 0, 0));
    cloth(-4.0, 20.0, 27.0, 7.0, Paint('T', 0, 6));
    cloth(28.0, 42.0, 31.0, 8.0, Paint('4', 0, 0));
    out
}

/// A cart to push, with a load of hay, resting on its handles.
fn handcart() -> Sheet {
    let mut out = Sheet::default();
    let bed = |x: f64, y: f64, z: f64| [x, y, z - x * 0.12];
    let ring =
        |x: f64, y: f64, z: f64| [bed(-x, -y, z), bed(x, -y, z), bed(x, y, z), bed(-x, y, z)];
    out.edged(EDGE, |piece| {
        let rings = [ring(27.0, 13.0, 17.0), ring(30.0, 15.5, 31.0)];
        piece.quad(rings[0], OLD);
        band(piece, &rings[0], &rings[1], PLANK);
        piece.quad(ring(28.0, 14.0, 22.0), OLD);
    });
    for y in [-14.5, 14.5] {
        out.line(&[bed(-28.5, y, 24.0), bed(28.5, y, 24.0)], MARK);
        out.edged(EDGE, |piece| {
            bar(
                piece,
                bed(24.0, y * 0.8, 18.0),
                [66.0, y * 0.8, 6.0],
                4.0,
                WOOD,
            )
        });
    }
    for s in [-1.0, 1.0] {
        let on = Wall([-6.0, s * 18.5, 17.0], X, [0.0, s, 0.0]);
        let round = |r: f64| -> Vec<V> {
            let rim: Vec<P> = ring_of(10, r);
            on.all(&rim, 0.0)
        };
        let (rim, felly) = (round(17.0), round(12.8));
        for k in 0..5 {
            out.line(&[on.at([0.0; 2], 0.0), felly[k * 2]], "v 2.4");
        }
        out.edged(EDGE, |piece| band(piece, &rim, &felly, Paint('w', 0, 2)));
        out.line(&[on.at([0.0; 2], -4.0), on.at([0.0; 2], 2.5)], "I 3.4");
    }
    let mut rings = Vec::new();
    out.piece(Some(("outline", JOINT)), |piece| {
        let load = [[0.95, 0.0], [1.0, 9.0], [0.62, 18.0], [0.0, 21.0]];
        rings = mound(piece, bed(0.0, 0.0, 24.0), [27.0, 14.0], &load, 10, HAY);
    });
    strewn(&mut out, &mut hand(111).0, &rings);
    out
}

fn ring_of(n: usize, r: f64) -> Vec<P> {
    ring([0.0; 3], [r, r], n)
        .iter()
        .map(|p| [p[0], p[1]])
        .collect()
}

/// Two hives of coiled straw on a bench.
fn hives() -> Sheet {
    let mut out = Sheet::default();
    out.edged(EDGE, |piece| {
        for x in [-22.0, 22.0] {
            piece.walls([x - 2.5, -9.0, 0.0], [x + 2.5, 9.0, 12.0], OLD);
        }
        piece.cuboid([-34.0, -13.0, 12.0], [34.0, 13.0, 16.0], PLANK);
    });
    for (x, k) in [(-16.5, 1.0), (16.5, 0.9)] {
        let coils = [
            [0.95, 0.0],
            [1.0, 9.0],
            [0.84, 19.0],
            [0.5, 27.0],
            [0.0, 31.0],
        ]
        .map(|[r, z]| [r, z * k]);
        let mut rings = Vec::new();
        out.piece(Some(("outline", JOINT)), |piece| {
            rings = mound(
                piece,
                [x, 0.0, 16.0],
                [13.0 * k, 12.0 * k],
                &coils,
                8,
                Paint('k', -4, -3),
            );
        });
        for ring in &rings[1..4] {
            hoop(&mut out, ring, "w 1 fine");
        }
        let y = 12.0 * k * (TAU / 16.0).cos() + 0.3;
        let hole = Wall([x, y, 16.0], X, Y);
        out.card(
            &hole,
            &[[-3.5, 0.5], [3.5, 0.5], [2.5, 6.0], [-2.5, 6.0]],
            0.4,
            Paint('I', 0, 0),
            MARK,
        );
    }
    out
}

/// A rose up a wall: its leaves in a few ragged masses that swell from it, and its
/// flowers on them.
fn climber() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(101);
    let on = Wall([0.0; 3], X, Y);
    for stem in [
        [[-3.0, 0.0], [-7.0, 16.0], [-2.0, 34.0], [-8.0, 60.0]],
        [[2.0, 0.0], [8.0, 18.0], [5.0, 36.0], [14.0, 62.0]],
    ] {
        out.line(&on.all(&stem, 1.0), "v 3");
    }
    // Each by its middle and half its size, those farther out later.
    for (k, [x, z, w, h]) in [
        [-8.0, 27.0, 15.0, 14.0],
        [10.0, 46.0, 18.0, 17.0],
        [-9.0, 63.0, 19.5, 20.0],
        [9.0, 83.0, 19.5, 19.0],
        [-7.0, 100.0, 20.0, 17.0],
    ]
    .into_iter()
    .enumerate()
    {
        let tone = [Paint('g', 0, 0), Paint('f', 0, 5), Paint('g', 6, 5)][k % 3];
        // The floor over the ground's stands out, and its timbers more.
        let swell = [6.0, 8.5][k % 2] + if z + h > 85.0 { 4.5 } else { 0.0 };
        // Tips of leaves, and what is between two of them.
        let rim: Vec<P> = (0..18)
            .map(|i| {
                let (sin, cos) = (f64::from(i) / 18.0 * TAU).sin_cos();
                let r = hand.0.range(0.95, 1.1) - f64::from(i % 2) * 0.17;
                [x + cos * r * w, z + sin * r * h]
            })
            .collect();
        out.piece(Some(("outline", "e 1.6")), |piece| {
            band(
                piece,
                &on.all(&rim, swell - 4.5),
                &[on.at([x, z], swell); 18],
                tone,
            );
        });
        let leaf = |a: f64, b: f64, more: f64| {
            let out = swell - a.hypot(b).min(1.0) * 4.5 + more;
            on.at([x + a * w, z + b * h], out)
        };
        for [a, b] in [
            [-0.45, 0.35],
            [0.1, 0.5],
            [0.5, 0.05],
            [-0.1, -0.05],
            [-0.5, -0.3],
        ] {
            let bow = [[-0.17, 0.08], [0.0, -0.12], [0.17, 0.08]];
            out.line(&bow.map(|[c, d]| leaf(a + c, b + d, 0.7)), "e 1.1");
        }
        for [a, b] in [[0.42, 0.42], [-0.4, 0.02], [0.3, -0.25]] {
            let (a, b) = (a + hand.0.range(-0.12, 0.12), b + hand.0.range(-0.12, 0.12));
            out.edged("r 1", |piece| piece.fan(&bloom(leaf(a, b, 1.2), 2.7), ROSE));
        }
    }
    out
}

const ROSE: Paint = Paint('T', -12, 2);

/// A flower of five leaves that faces to the front.
fn bloom(at: V, r: f64) -> Vec<V> {
    let rim = ring_of(5, r);
    rim.into_iter().map(|[a, b]| add(at, [a, 0.0, b])).collect()
}

/// A box of flowers that hangs under a window's sill.
fn flowers() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(121);
    let (wide, deep) = (18.0, 11.0);
    out.edged(EDGE, |piece| {
        let plan = [[-wide, 0.0], [-wide, deep], [wide, deep], [wide, 0.0]];
        shell(piece, &plan, -8.0, 0.0, PLANK);
        for (z, paint) in [(-8.0, OLD), (0.0, OLD)] {
            piece.level([-wide, 0.0, 0.0], [wide, deep, 0.0], z, paint);
        }
    });
    for k in 0..4 {
        let x = f64::from(k) * 9.6 - 14.4;
        let tone = [Paint('g', 0, 0), Paint('f', 0, 6)][k as usize % 2];
        let (r, high) = (hand.0.range(5.4, 6.4), hand.0.range(7.0, 9.0));
        out.piece(Some(("outline", "e 1.3")), |piece| {
            let bush = [[1.0, 0.0], [0.0, high]];
            mound(piece, [x, 8.0, 0.0], [r, r * 0.8], &bush, 5, tone);
        });
    }
    // On the bushes and before the box, over which they hang.
    for k in 0..7 {
        let x = f64::from(k) * 5.0 - 15.0;
        let z = if k % 2 == 0 { 4.5 } else { -0.5 } + hand.0.range(-0.8, 0.8);
        let paint = [ROSE, Paint('P', 0, 0), ROSE, Paint('k', 0, 0)][k as usize % 4];
        out.edged("r 0.8", |piece| piece.fan(&bloom([x, 14.0, z], 2.4), paint));
    }
    out
}

/// Half a barrel with flowers in it, that stands by a door.
fn tub() -> Sheet {
    let mut out = Sheet::default();
    let mut hand = hand(131);
    out.piece(Some(("outline", EDGE)), |piece| {
        mound(piece, [0.0; 3], [9.5, 9.5], &[[0.82, 0.0], [1.0, 13.0], [0.0, 12.0]], 8, PLANK);
    });
    for z in [3.5, 9.5] {
        let hoop = ring([0.0, 0.0, z], [8.6 + z * 0.13, 8.6 + z * 0.13], 8);
        for k in 0..8 {
            out.line(&[hoop[k], hoop[(k + 1) % 8]], "u 1.3 fine");
        }
    }
    for (k, [x, y]) in [[-4.6, 3.4], [4.8, 3.0], [0.4, -4.4]].into_iter().enumerate() {
        let tone = [Paint('g', 0, 0), Paint('f', 0, 6), Paint('g', 0, 4)][k];
        let (r, high) = (hand.0.range(6.0, 7.0), hand.0.range(19.0, 23.0));
        out.piece(Some(("outline", "e 1.3")), |piece| {
            mound(piece, [x, y, 0.0], [r, r], &[[0.7, 12.0], [1.0, 15.0], [0.0, high]], 6, tone);
        });
    }
    for k in 0..7 {
        let turn = f64::from(k) / 7.0 * TAU + 0.3;
        let at = [turn.cos() * 8.6, turn.sin() * 8.6 + 1.6, 17.5 + f64::from(k % 3) * 1.8];
        let paint = [ROSE, Paint('P', 0, 0), Paint('k', 0, 0)][k as usize % 3];
        out.edged("r 0.8", |piece| piece.fan(&bloom(at, 2.7), paint));
    }
    out
}

/// A cloth with two tails that hangs on a wall from a pole.
fn banner(which: usize) -> Sheet {
    let mut out = Sheet::default();
    let (cloth, other) = [
        (Paint('A', 0, 8), Paint('O', 0, 4)),
        (Paint('V', 0, 4), Paint('P', 0, 0)),
        (Paint('f', 0, 0), Paint('O', 0, 4)),
    ][which];
    out.edged(EDGE, |piece| bar(piece, [-10.5, 2.4, 0.0], [10.5, 2.4, 0.0], 2.4, Paint('u', 0, 0)));
    // It bellies a little from the wall.
    let at = |x: f64, z: f64| [x, 3.4 + 2.4 * (z / -46.0 * std::f64::consts::PI).sin(), z];
    let (half, long, tails) = (8.0, -38.0, -48.0);
    out.edged("I 1.2", |piece| {
        // By halves, a color each.
        for (from, to, paint) in [(-half, 0.0, cloth), (0.0, half, other)] {
            for (high, low) in [(-0.6, -19.0), (-19.0, long)] {
                piece.quad([at(from, low), at(to, low), at(to, high), at(from, high)], paint);
            }
            let middle = (from + to) / 2.0;
            piece.tri([at(middle, tails), at(to, long), at(from, long)], paint);
        }
    });
    // What it is sewn with: a round of the other color on each.
    out.edged("I 0.9 fine", |piece| {
        let round = ring_of(8, 4.4).into_iter().map(|[x, z]| add(at(x, z - 17.0), [0.0, 0.9, 0.0])).collect::<Vec<_>>();
        piece.fan(&round, if which == 1 { Paint('O', 0, 4) } else { Paint('P', 0, 0) });
    });
    out
}
