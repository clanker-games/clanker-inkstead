//! The tithe barn: long and low, of upright planks on a foot of stone, under one
//! great roof of old thatch with its ends cut back, and a tall porch for the carts.

use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "barn";

/// Half its length, the line its ridge is over, and half its depth.
const LONG: f64 = 105.0;
const MID: f64 = -30.0;
const HALF: f64 = 70.0;
const PLATE: f64 = 108.0;
/// So steep that the light, which grazes a slope of 1.6, is off the whole of the back.
const PITCH: f64 = 1.8;
const EAVE: f64 = 19.0;
const VERGE: f64 = 17.0;
/// How far down through the straw it is, straight down.
const THICK: f64 = 15.0;
/// How far up its slope the ends are cut back, and by how much at the ridge.
const CUT: f64 = 0.56;
const BACK: f64 = 36.0;
/// How high the foot is, and how far it stands out.
const FOOT: f64 = 20.0;
const PROUD: f64 = 4.0;

/// The porch: half its width, its front, its walls, and its doorway.
const PORCH: f64 = 45.0;
const DOORS: f64 = 88.0;
const PORCH_PLATE: f64 = 114.0;
const PORCH_PITCH: f64 = 1.85;
const PORCH_EAVE: f64 = 12.0;
const WAY: P = [31.0, 104.0];

const PLANK: Paint = Paint('w', 4, 9);
const STRAW: Paint = Paint('u', 12, 27);
const GLOOM: Paint = Paint('u', 0, -10);

/// A square timber in the air from `a` to `b`.
pub fn strut(out: &mut Sheet, a: V, b: V, w: f64, paint: Paint) {
    let way = unit(add(b, mul(a, -1.0)));
    let flat = if way[2].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        unit(cross(way, [0.0, 0.0, 1.0]))
    };
    let (u, v) = (mul(flat, w / 2.0), mul(cross(way, flat), w / 2.0));
    let ring = |p: V| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(s, t)| add(p, add(mul(u, s), mul(v, t))))
    };
    let (p, q) = (ring(a), ring(b));
    out.edged(EDGE, |piece| {
        for k in 0..4 {
            let next = (k + 1) % 4;
            piece.quad([p[k], p[next], q[next], q[k]], paint);
        }
        piece.quad(p, paint);
        piece.quad(q, paint);
    });
}

/// Rings one over another round an upright line, each a radius and a height, the
/// last closed over: gives back the rings.
pub fn turned(piece: &mut Piece, at: P, rings: &[P], sides: usize, paint: Paint) -> Vec<Vec<V>> {
    let places: Vec<Vec<V>> = rings
        .iter()
        .map(|&[r, z]| {
            (0..sides)
                .map(|k| {
                    let turn = (k as f64 + 0.5) / sides as f64 * std::f64::consts::TAU;
                    [at[0] + r * turn.cos(), at[1] + r * turn.sin(), z]
                })
                .collect()
        })
        .collect();
    for pair in places.windows(2) {
        for k in 0..sides {
            let next = (k + 1) % sides;
            piece.quad(
                [pair[0][k], pair[0][next], pair[1][next], pair[1][k]],
                paint,
            );
        }
    }
    piece.fan(&places[places.len() - 1], paint);
    places
}

/// How high the highest of the faces is over a place on the ground.
fn height(faces: &[[V; 3]], x: f64, y: f64) -> Option<f64> {
    let over = |[a, b, c]: &[V; 3]| {
        let area = |p: P, q: P, r: P| (q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1]);
        let flat = |v: &V| [v[0], v[1]];
        let (p, q, r) = (flat(a), flat(b), flat(c));
        let whole = area(p, q, r);
        let parts = [area(q, r, [x, y]), area(r, p, [x, y]), area(p, q, [x, y])].map(|v| v / whole);
        (parts.iter().all(|&v| v > -1e-6))
            .then(|| parts[0] * a[2] + parts[1] * b[2] + parts[2] * c[2])
    };
    faces.iter().filter_map(over).reduce(f64::max)
}

/// A roof of straw by its upper faces and the rim round them: as thick all over.
fn thatch(out: &mut Sheet, faces: &[[V; 3]], rim: &[V]) {
    let down = |p: V| [p[0], p[1], p[2] - THICK];
    // Its eave turns by no more than the slope is steep.
    out.edged("I 2 crease 20", |piece| {
        for &face in faces {
            piece.tri(face, STRAW);
            piece.tri(face.map(down), Paint('u', 0, 0));
        }
        for (k, &p) in rim.iter().enumerate() {
            let q = rim[(k + 1) % rim.len()];
            piece.quad(
                [down(p), down(q), q, p],
                Paint(STRAW.0, STRAW.1, STRAW.2 - 12),
            );
        }
    });
}

/// Upright planks on a wall, from `foot` to a top of its own at each place, with
/// one here and there of another wash.
fn planks(
    out: &mut Sheet,
    hand: &mut Hand,
    on: &Wall,
    half: f64,
    foot: f64,
    top: impl Fn(f64) -> f64,
) {
    let many = (half / 7.5).round();
    let wide = half * 2.0 / many;
    for k in 0..many as usize {
        let a = -half + wide * k as f64;
        let b = a + wide;
        if hand.0.f() < 0.22 {
            let light = if hand.0.f() < 0.5 { -7 } else { 6 };
            let points = [[a, foot], [b, foot], [b, top(b)], [a, top(a)]];
            out.plain(|piece| {
                piece.fan(
                    &on.all(&points, 0.7),
                    Paint(PLANK.0, PLANK.1, PLANK.2 + light),
                )
            });
        }
        if k > 0 {
            let x = a + hand.0.range(-0.8, 0.8);
            out.line(
                &[on.at([x, foot], 0.9), on.at([x, top(x)], 0.9)],
                "u 1 fine",
            );
        }
    }
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(4211));
    let (back, front) = (MID - HALF, MID + HALF);

    // The foot, with a gap in the porch's where the carts go in.
    let sill = |a: V, b: V, base: &mut Sheet| {
        base.edged(BOLD, |piece| piece.cuboid(a, b, Paint('s', 0, 0)));
    };
    sill(
        [-LONG - PROUD, back - PROUD, 0.0],
        [LONG + PROUD, front + PROUD, FOOT],
        &mut it.base,
    );
    for s in [-1.0, 1.0] {
        let (a, b) = (s * (WAY[0] + 1.0), s * (PORCH + PROUD));
        sill(
            [a.min(b), front, 0.0],
            [a.max(b), DOORS + PROUD, FOOT],
            &mut it.base,
        );
    }

    // The great roof: how high it is so far from its ridge, and its corners by
    // the column along it, the slope and how far up that.
    let top = PLATE + THICK - 3.0 + HALF * PITCH;
    let reach = |t: f64| LONG + VERGE - BACK * ((t - CUT) / (1.0 - CUT)).max(0.0);
    let place = |k: usize, s: f64, t: f64| {
        let u = k as f64 / STRIPS as f64 * 2.0 - 1.0;
        let far = (HALF + EAVE) * (1.0 - t);
        let sag = SAG * 1.3 * (1.0 - u * u) * t;
        [u * reach(t), MID + s * far, top - far * PITCH - sag]
    };
    let mut great: Vec<[V; 3]> = Vec::new();
    for s in [-1.0, 1.0] {
        for k in 0..STRIPS {
            for (t, u) in [(0.0, CUT), (CUT, 1.0)] {
                let [a, b, c, d] = [
                    place(k, s, t),
                    place(k + 1, s, t),
                    place(k + 1, s, u),
                    place(k, s, u),
                ];
                great.extend([[a, b, c], [a, c, d]]);
            }
        }
    }
    for k in [0, STRIPS] {
        great.push([place(k, 1.0, CUT), place(k, -1.0, CUT), place(k, 1.0, 1.0)]);
    }
    let mut rim: Vec<V> = (0..=STRIPS).map(|k| place(k, 1.0, 0.0)).collect();
    rim.extend([place(STRIPS, 1.0, CUT), place(STRIPS, -1.0, CUT)]);
    rim.extend((0..=STRIPS).rev().map(|k| place(k, -1.0, 0.0)));
    rim.extend([place(0, -1.0, CUT), place(0, 1.0, CUT)]);

    // The porch's roof runs back into the great one, to where that is as high.
    let peak = PORCH_PLATE + THICK - 3.0 + PORCH * PORCH_PITCH;
    let into = |x: f64| {
        let z = peak - x.abs() * PORCH_PITCH;
        let (mut near, mut far) = (MID, front + EAVE);
        for _ in 0..30 {
            let y = (near + far) / 2.0;
            if height(&great, x, y).is_some_and(|over| over > z) {
                near = y;
            } else {
                far = y;
            }
        }
        [x, far, z]
    };
    // Its own back edge is well under the great one, or its line would show through.
    let under = |x: f64| add(into(x), [0.0, -12.0, 0.0]);
    let (side, lip) = (PORCH + PORCH_EAVE, DOORS + 14.0);
    let mut small: Vec<[V; 3]> = Vec::new();
    for s in [-1.0, 1.0] {
        let z = peak - side * PORCH_PITCH;
        let [eave, ridge] = [under(s * side), under(0.0)];
        let (a, b) = ([s * side, lip, z], [0.0, lip, peak]);
        small.extend([[a, b, ridge], [a, ridge, eave]]);
    }
    let edge = |s: f64| [s * side, lip, peak - side * PORCH_PITCH];

    // The walls.
    let gable = |y: f64| top - THICK * 0.5 - (y - MID).abs() * PITCH;
    let cut = place(0, 1.0, CUT)[2] - THICK * 0.5;
    let brow = (top - THICK * 0.5 - cut) / PITCH;
    it.rest.edged(BOLD, |piece| {
        piece.walls([-LONG, back, FOOT - 4.0], [LONG, front, PLATE], PLANK);
        for x in [-LONG, LONG] {
            piece.quad(
                [
                    [x, back, PLATE],
                    [x, front, PLATE],
                    [x, MID + brow, cut],
                    [x, MID - brow, cut],
                ],
                PLANK,
            );
        }
    });
    it.rest.edged(BOLD, |piece| {
        piece.walls(
            [-PORCH, front - 4.0, FOOT - 4.0],
            [PORCH, DOORS, PORCH_PLATE],
            PLANK,
        );
        piece.tri(
            [
                [-PORCH, DOORS, PORCH_PLATE],
                [PORCH, DOORS, PORCH_PLATE],
                [0.0, DOORS, peak - THICK * 0.6],
            ],
            PLANK,
        );
    });
    let ahead = [0.0, 1.0, 0.0];
    let along = [1.0, 0.0, 0.0];
    let walls = [
        (Wall([0.0, front, 0.0], along, ahead), LONG),
        (Wall([0.0, back, 0.0], along, [0.0, -1.0, 0.0]), LONG),
        (Wall([LONG, MID, 0.0], ahead, along), HALF),
        (Wall([-LONG, MID, 0.0], ahead, [-1.0, 0.0, 0.0]), HALF),
    ];
    for (on, half) in &walls {
        let end = *half == HALF;
        let head = |x: f64| if end { gable(MID + x).min(cut) } else { PLATE };
        planks(&mut it.rest, &mut hand, on, *half, FOOT, head);
        let posts: &[f64] = if end {
            &[-0.95, 0.0, 0.95]
        } else {
            &[-0.965, -0.5, 0.0, 0.5, 0.965]
        };
        for &p in posts {
            hand.beam(
                &mut it.rest,
                on,
                [p * half, FOOT],
                [p * half, PLATE - 4.0],
                9.0,
                1.8,
            );
        }
        hand.beam(
            &mut it.rest,
            on,
            [-half, PLATE - 7.0],
            [*half, PLATE - 7.0],
            9.0,
            2.7,
        );
        if end {
            // The door of the loft.
            let hatch = hand.shaken(&rect(-17.0, PLATE + 2.0, 17.0, PLATE + 40.0), 0.8);
            it.rest.card(on, &hatch, LIFT * 3.5, GLOOM, EDGE);
            let leaf = hand.shaken(&rect(-17.0, PLATE + 2.0, 1.0, PLATE + 40.0), 0.8);
            it.rest.card(on, &leaf, LIFT * 4.2, Paint('w', 0, -6), EDGE);
        }
    }

    let gate = Wall([0.0, DOORS, 0.0], along, ahead);
    let slope = |x: f64| peak - THICK * 0.6 - x.abs() * (peak - THICK * 0.6 - PORCH_PLATE) / PORCH;
    planks(&mut it.rest, &mut hand, &gate, PORCH, FOOT, slope);
    for s in [-1.0, 1.0] {
        let cheek = Wall(
            [s * PORCH, (front + DOORS) / 2.0, 0.0],
            ahead,
            [s, 0.0, 0.0],
        );
        planks(
            &mut it.rest,
            &mut hand,
            &cheek,
            (DOORS - front) / 2.0,
            FOOT,
            |_| PORCH_PLATE,
        );
    }
    it.rest.card(
        &gate,
        &rect(-WAY[0], 0.0, WAY[0], WAY[1]),
        LIFT * 2.0,
        GLOOM,
        EDGE,
    );
    // The hay within, as far as the light reaches.
    let heap = [
        [-25.0, 0.5],
        [25.0, 0.5],
        [20.0, 24.0],
        [9.0, 41.0],
        [-4.0, 46.0],
        [-17.0, 33.0],
    ];
    it.rest
        .card(&gate, &heap, LIFT * 2.7, Paint('j', 0, 0), EDGE);
    for [x, y] in [[-14.0, 14.0], [-5.0, 31.0], [3.0, 17.0], [12.0, 24.0]] {
        it.rest.line(
            &gate.all(&[[x, y], [x + 2.0, y - 9.0]], LIFT * 2.9),
            "u 1.2 fine",
        );
    }
    for s in [-1.0, 1.0] {
        let x = s * (WAY[0] + 4.5);
        hand.beam(&mut it.rest, &gate, [x, FOOT], [x, WAY[1] + 4.0], 9.0, 2.7);
    }
    let lintel = WAY[1] + 4.0;
    hand.beam(
        &mut it.rest,
        &gate,
        [-PORCH, lintel],
        [PORCH, lintel],
        10.0,
        3.6,
    );
    hand.beam(
        &mut it.rest,
        &gate,
        [0.0, lintel + 5.0],
        [0.0, peak - 26.0],
        8.0,
        1.8,
    );

    // The two leaves, one further open than the other.
    for (s, open) in [(-1.0, 1.2f64), (1.0, 0.85)] {
        let way = [-s * open.cos(), open.sin(), 0.0];
        let leaf = Wall(
            [s * WAY[0], DOORS + 3.0, 0.0],
            way,
            [-s * open.sin(), -open.cos(), 0.0],
        );
        let (w, h) = (WAY[0] - 1.0, WAY[1] - 3.0);
        it.rest
            .card(&leaf, &rect(0.0, 2.0, w, h), 0.0, Paint('w', 0, -3), EDGE);
        for k in 1..4 {
            let x = w * f64::from(k) / 4.0;
            it.rest
                .line(&leaf.all(&[[x, 3.0], [x, h - 1.0]], 0.0), MARK);
        }
        let brace = [
            [[1.0, 16.0], [w - 1.0, 16.0]],
            [[1.0, 76.0], [w - 1.0, 76.0]],
            [[2.0, 19.0], [w - 2.0, 73.0]],
        ];
        for pair in brace {
            it.rest.line(&leaf.all(&pair, 0.0), "I 1.8 fine");
        }
    }

    thatch(&mut it.rest, &great, &rim);
    thatch(
        &mut it.rest,
        &small,
        &[
            under(side),
            edge(1.0),
            [0.0, lip, peak],
            edge(-1.0),
            under(-side),
        ],
    );
    // It bends often, as the great roof does under it.
    let valley: Vec<V> = (-6..=6)
        .map(|k| add(into(f64::from(k) / 6.0 * side), [0.0, 1.4, OVER + 0.8]))
        .collect();
    it.rest.line(&valley, JOINT);
    // And goes on down the thickness of the porch's eaves.
    for s in [-1.0, 1.0] {
        let bend = add(into(s * side), [s, 1.4, OVER]);
        let down = add(bend, [0.0, THICK / PITCH, -THICK]);
        it.rest.line(&[bend, down], JOINT);
    }

    // Straw on the great roof's slopes, but for where the porch's covers it.
    for s in [-1.0, 1.0] {
        for k in 0..78 {
            let (column, row) = (f64::from(k % 13), f64::from(k / 13));
            let t = 0.05 + 0.7 * (row + hand.0.range(0.0, 1.0)) / 6.0;
            let x = (reach(t) - 6.0) * ((column + hand.0.range(0.1, 0.9)) / 6.5 - 1.0);
            let far = (HALF + EAVE) * (1.0 - t);
            let stroke = [far, far + hand.0.range(8.0, 17.0)].map(|far| {
                let y = MID + s * far.min(HALF + EAVE - 2.0);
                let z = height(&great, x, y)?;
                (height(&small, x, y).is_none_or(|over| over + 2.0 < z)).then_some([x, y, z + OVER])
            });
            if let [Some(a), Some(b)] = stroke {
                it.rest.line(&[a, b], NIBS[k as usize % 4]);
            }
        }
    }
    for s in [-1.0, 1.0] {
        for k in 0..21 {
            // Down the porch's own slope, in as far as it goes at that height.
            let (column, row) = (f64::from(k % 7), f64::from(k / 7));
            let x = side * (0.24 + 0.2 * (row + hand.0.range(0.0, 1.0)));
            let foot = (x + hand.0.range(7.0, 13.0)).min(side - 2.0);
            let far = into(foot)[1] + 5.0;
            let y = lip - 5.0 - (lip - 5.0 - far) * (column + hand.0.range(0.1, 0.9)) / 7.0;
            let on = |x: f64| [s * x, y, peak - x * PORCH_PITCH + OVER];
            it.rest.line(&[on(x), on(foot)], NIBS[k as usize % 4]);
        }
    }
    // And on the ends that are cut back.
    for s in [-1.0, 1.0] {
        for k in 0..8 {
            let back = hand.0.range(9.0, 20.0);
            let half = (HALF + EAVE) * (1.0 - CUT) * (1.0 - back / BACK) - 4.0;
            let (x, y) = (
                s * (LONG + VERGE - back),
                MID + (f64::from(k) / 3.5 - 1.0) * half,
            );
            let stroke = [x, x + s * hand.0.range(4.0, 7.0)]
                .map(|x| height(&great, x, y).map(|z| [x, y, z + OVER]));
            if let [Some(a), Some(b)] = stroke {
                it.rest.line(&[a, b], NIBS[k as usize % 4]);
            }
        }
    }
    // The ridge is sewn down under a band of its own.
    let sewn = 0.86;
    let up = |p: V| [p[0], p[1], p[2] + OVER + 0.6];
    it.rest.edged(EDGE, |piece| {
        for s in [-1.0, 1.0] {
            for k in 0..STRIPS {
                let band = [
                    place(k, s, sewn),
                    place(k + 1, s, sewn),
                    place(k + 1, s, 1.0),
                    place(k, s, 1.0),
                ];
                piece.quad(band.map(up), Paint(STRAW.0, STRAW.1, STRAW.2 - 13));
            }
        }
    });

    let low = |s: f64| s * side * (1.0 - sewn) * 1.4;
    it.rest.edged(EDGE, |piece| {
        for s in [-1.0, 1.0] {
            let z = peak - low(1.0) * PORCH_PITCH;
            let band = [[low(s), lip, z], into(low(s)), into(0.0), [0.0, lip, peak]];
            piece.quad(band.map(up), Paint(STRAW.0, STRAW.1, STRAW.2 - 13));
        }
    });

    for s in [-1.0, 1.0] {
        // Down at each column and up half way to the next.
        let stitches: Vec<V> = (0..=STRIPS * 2)
            .map(|k| {
                let t = if k % 2 == 0 { sewn + 0.02 } else { 0.98 };
                let (a, b) = (place(k / 2, s, t), place(k.div_ceil(2), s, t));
                up(mul(add(a, b), 0.5))
            })
            .collect();
        it.rest.line(&stitches, "u 1.1 fine");
    }

    yard(&mut it.rest, &mut hand);

    // It leans a little, and the ridge goes the way the ground does.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| [x + z * 0.018, y + z * 0.006, z + z * x * 0.00022]);
    }
    it
}

/// Where the haycock is.
const COCK: P = [-87.0, 77.0];

/// The strokes of straw, one after another.
const NIBS: [Nib; 4] = ["v 1.2 fine", "w 1.4 fine", "u 1.1 fine", "o 1.5 fine"];

/// What stands before it: a haycock with a wheel against it, and two barrels.
fn yard(out: &mut Sheet, hand: &mut Hand) {
    let hay = Paint('h', 0, 0);
    let mut rings = Vec::new();
    out.piece(Some(("outline", BOLD)), |piece| {
        let heap = [
            [29.0, 0.0],
            [32.0, 12.0],
            [28.0, 30.0],
            [19.0, 47.0],
            [7.0, 60.0],
        ];
        rings = turned(piece, COCK, &heap, 10, hay);
    });
    for pair in rings.windows(2) {
        for k in 0..10 {
            if hand.0.f() < 0.75 {
                let part = hand.0.range(0.2, 0.8);
                let on =
                    |ring: &[V], t: f64| add(mul(ring[k], 1.0 - t), mul(ring[(k + 1) % 10], t));
                let (low, high) = (on(&pair[0], part), on(&pair[1], part));
                let at = |t: f64| add(mul(low, 1.0 - t), mul(high, t));
                out.line(
                    &[at(0.15), at(hand.0.range(0.5, 0.85))],
                    if k % 3 == 0 {
                        "w 1.2 fine"
                    } else {
                        "j 1.5 fine"
                    },
                );
            }
        }
    }
    strut(
        out,
        [COCK[0], COCK[1], 56.0],
        [COCK[0] + 2.0, COCK[1] - 1.0, 76.0],
        4.0,
        Paint('v', 0, 0),
    );

    for (at, k) in [([72.0, 80.0], 1.05), ([99.0, 73.0], 0.92)] {
        let mut rings = Vec::new();
        out.edged(EDGE, |piece| {
            let staves = [[10.0, 0.0], [12.6, 9.0], [12.6, 21.0], [10.0, 30.0]];
            rings = turned(
                piece,
                at,
                &staves.map(|p| p.map(|v| v * k)),
                8,
                Paint('w', 0, 6),
            );
        });
        for ring in &rings[1..3] {
            let mut hoop = ring.clone();
            hoop.push(ring[0]);
            out.line(&hoop, "I 1.8");
        }
    }

    let on = |[u, v]: P| [COCK[0] + 6.0 + u, COCK[1] + 38.0 - v * 0.34, v];
    let ring = |r: f64| -> Vec<V> {
        (0..12)
            .map(|k| f64::from(k) / 12.0 * std::f64::consts::TAU)
            .map(|turn| on([r * turn.cos(), 20.0 + r * turn.sin()]))
            .collect()
    };
    let (rim, felly) = (ring(20.0), ring(15.0));
    for k in 0..6 {
        out.line(&[on([0.0, 20.0]), felly[k * 2]], "v 2.6");
    }
    out.edged(EDGE, |piece| {
        for k in 0..12 {
            let next = (k + 1) % 12;
            piece.quad([rim[k], rim[next], felly[next], felly[k]], Paint('w', 0, 2));
        }
    });
    let nave = ring(4.5)
        .into_iter()
        .step_by(2)
        .map(|p| add(p, [0.0, 1.4, 0.0]));
    out.edged(EDGE, |piece| {
        piece.fan(&nave.collect::<Vec<V>>(), Paint('w', 0, 2))
    });
}
