//! The windmill: a house of boards that turns on one great post, over a trestle on
//! four stone piers, with a ladder up its back and four sails of cloth.

use crate::barn::{strut, turned};
use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "windmill";

/// The hub of the sails, which are a mesh of their own that turns there.
pub const HUB: V = [0.0, 84.0, 220.0];

/// The house on the post: half its width, its back and its front, its floor and
/// the plate its roof is on.
const HALF: f64 = 45.0;
const BACK: f64 = -40.0;
const FRONT: f64 = 64.0;
const FLOOR: f64 = 106.0;
const PLATE: f64 = 254.0;
/// Its roof is round as a boat's keel: how far out and how far up over the plate,
/// from the eave to the ridge.
const KEEL: [P; 5] = [
    [53.0, -6.0],
    [49.0, 24.0],
    [37.0, 54.0],
    [19.0, 79.0],
    [0.0, 93.0],
];
const VERGE: f64 = 9.0;
const THICK: f64 = 5.0;

/// The middle of the trestle, how far out its feet are, and how high the piers' tops
/// are, and the mound that lifts it into the wind.
const POST: P = [0.0, 10.0];
const FEET: f64 = 80.0;
const PIER: f64 = 24.0;
const MOUND: f64 = 9.0;

const BOARD: Paint = Paint('M', 2, 2);
const OAK: Paint = Paint('w', 0, 0);

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(9103));
    let out = &mut it.rest;

    mound(out, &mut hand);

    // The trestle: two sleepers crossed on the piers, the post on them, and a brace
    // from the end of each up to it. They do not cross square to the house: the light
    // would run along their sides.
    let foot = |quarter: usize, r: f64, z: f64| {
        let turn = 0.65 + quarter as f64 * std::f64::consts::FRAC_PI_2;
        [POST[0] + r * turn.cos(), POST[1] + r * turn.sin(), z]
    };
    for quarter in 0..4 {
        let [x, y, _] = foot(quarter, FEET - 4.0, 0.0);
        it.base.edged(BOLD, |piece| {
            piece.cuboid(
                [x - 13.0, y - 13.0, 0.0],
                [x + 13.0, y + 13.0, PIER],
                Paint('s', 0, 0),
            );
        });
        let (a, b) = (
            foot(quarter, FEET - 10.0, PIER + 12.0),
            foot(quarter, 7.0, FLOOR - 8.0),
        );
        strut(out, a, b, 9.0, OAK);
    }
    for k in 0..2 {
        let z = PIER + 4.6 + 0.6 * k as f64;
        let (a, b) = (foot(k, FEET + 5.0, z), foot(k + 2, FEET + 5.0, z));
        strut(out, a, b, 11.0, Paint('w', 0, -4));
    }
    let post = |z: f64| [POST[0], POST[1], z];
    strut(out, post(PIER), post(FLOOR + 2.0), 18.0, Paint('w', 0, 4));

    // The house, its gables as round as its roof.
    let within: Vec<P> = KEEL[1..]
        .iter()
        .map(|p| [p[0] - 4.0, PLATE + p[1] - 4.0])
        .collect();
    out.edged(BOLD, |piece| {
        piece.walls([-HALF, BACK, FLOOR], [HALF, FRONT, PLATE], BOARD);
        piece.level(
            [-HALF, BACK, 0.0],
            [HALF, FRONT, 0.0],
            FLOOR,
            Paint('u', 0, 0),
        );
        for y in [BACK, FRONT] {
            let mut head = vec![[HALF, y, PLATE]];
            head.extend(within.iter().map(|p| [p[0], y, p[1]]));
            head.extend(within[..3].iter().rev().map(|p| [-p[0], y, p[1]]));
            head.push([-HALF, y, PLATE]);
            piece.fan(&head, BOARD);
        }
    });
    let (mid, deep) = ((BACK + FRONT) / 2.0, (FRONT - BACK) / 2.0);
    let (along, ahead) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let high = PLATE - FLOOR;
    let front = Wall([0.0, FRONT, FLOOR], along, ahead);
    let back = Wall([0.0, BACK, FLOOR], along, [0.0, -1.0, 0.0]);
    for on in [&front, &back] {
        for (half, y) in [(42.0, 17.0), (35.0, 34.0), (27.0, 51.0), (15.0, 68.0)] {
            out.line(
                &on.all(&[[-half, high + y], [half, high + y + 1.0]], 0.4),
                "v 1 fine",
            );
        }
    }
    let sides = [1.0, -1.0].map(|s| Wall([s * HALF, mid, FLOOR], ahead, [s, 0.0, 0.0]));
    let walls = [
        (&front, HALF),
        (&back, HALF),
        (&sides[0], deep),
        (&sides[1], deep),
    ];
    for (on, half) in walls {
        // Boards that lie, where the barn's stand.
        for k in 1..10 {
            let y = high * f64::from(k) / 10.0;
            let ends = [
                [-half + 1.0, y + hand.0.range(-1.0, 1.0)],
                [half - 1.0, y + hand.0.range(-1.0, 1.0)],
            ];
            out.line(&on.all(&ends, 0.4), "v 1 fine");
        }
        hand.beam(out, on, [-half, 5.0], [half, 5.0], 11.0, 2.7);
        hand.beam(out, on, [-half, high - 4.0], [half, high - 4.0], 9.0, 2.7);
    }
    // The posts are square and stand at the corners, to be whole from every side.
    for x in [-HALF, HALF] {
        for y in [BACK, FRONT] {
            out.edged(JOINT, |piece| {
                let (a, b) = (x - 7.0 * x.signum(), y - 7.0 * y.signum());
                let (x, y) = (x + 1.8 * x.signum(), y + 1.8 * y.signum());
                piece.walls(
                    [a.min(x), b.min(y), FLOOR],
                    [a.max(x), b.max(y), PLATE],
                    OAK,
                );
            });
        }
    }
    for on in &sides {
        hand.window(
            out,
            on,
            [0.0, high * 0.58],
            [30.0, 32.0],
            Some(Paint('r', 0, 0)),
            false,
        );
    }
    hand.window(out, &front, [0.0, high * 0.36], [28.0, 28.0], None, false);
    let kind = Kind {
        door: Paint('r', 0, -4),
        ..KINDS[0]
    };
    hand.door(out, &back, 0.0, [36.0, 74.0], &kind);

    roof(out, &mut hand);
    ladder(out);

    // The shaft of the sails comes out of a block in the gable.
    out.edged(EDGE, |piece| {
        let (w, z) = (12.0, HUB[2]);
        piece.cuboid(
            [-w, FRONT - 1.0, z - w],
            [w, FRONT + 6.0, z + w],
            Paint('w', 0, -4),
        );
    });
    strut(
        out,
        [0.0, FRONT, HUB[2]],
        [0.0, HUB[1] - 1.0, HUB[2]],
        11.0,
        Paint('v', 0, 0),
    );

    // A millstone that is worn out, and the sacks of the day.
    out.edged(EDGE, |piece| {
        turned(
            piece,
            STONE,
            &[[18.0, MOUND - 1.0], [18.0, MOUND + 8.0]],
            12,
            Paint('3', 0, 4),
        );
    });
    out.edged(MARK, |piece| {
        turned(piece, STONE, &[[5.0, MOUND + 8.7]], 6, Paint('I', 0, 6));
    });
    for (at, k) in [
        ([87.0, 31.0], 1.0),
        ([93.0, 11.0], 0.85),
        ([74.0, 15.0], 0.92),
    ] {
        out.piece(Some(("outline", JOINT)), |piece| {
            let sack = [
                [9.0, 0.0],
                [11.0, 9.0],
                [8.5, 21.0],
                [3.0, 25.0],
                [5.0, 30.0],
            ];
            turned(
                piece,
                at,
                &sack.map(|[r, z]| [r * k, MOUND - 0.5 + z * k]),
                7,
                Paint('o', 0, 4),
            );
        });
    }

    // The whole of it leans, but the hub is where the sails turn.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| [x + (z - HUB[2]) * 0.02, y, z + x * z * 0.00012]);
    }
    it
}

/// Where the worn millstone lies.
const STONE: P = [-79.0, 34.0];

/// The mound, of the green of the leaves so that it is seen on the meadow.
fn mound(out: &mut Sheet, hand: &mut Hand) {
    let many = 20;
    let rings: Vec<[V; 2]> = (0..many)
        .map(|k| {
            let turn = f64::from(k) / f64::from(many) * std::f64::consts::TAU;
            let foot = 114.0 + 3.0 * (turn * 3.0).sin() + hand.0.range(-1.5, 1.5);
            [[foot, 0.0], [foot - 12.0, MOUND]].map(|[r, z]| [r * turn.cos(), r * turn.sin(), z])
        })
        .collect();
    let green = Paint('G', 4, -4);
    out.piece(Some(("outline", EDGE)), |piece| {
        for (k, a) in rings.iter().enumerate() {
            let b = rings[(k + 1) % rings.len()];
            piece.quad([a[0], b[0], b[1], a[1]], green);
        }
        piece.fan(&rings.iter().map(|r| r[1]).collect::<Vec<V>>(), green);
    });
    for _ in 0..26 {
        let (turn, r) = (
            hand.0.range(0.0, std::f64::consts::TAU),
            hand.0.range(70.0, 100.0),
        );
        let foot = [r * turn.cos(), r * turn.sin(), MOUND + 0.4];
        let tip = add(foot, [hand.0.range(-2.0, 2.0), 0.0, 8.0]);
        out.line(&[foot, tip], "f 1.4 fine");
    }
}

/// The round roof and its shingles.
fn roof(out: &mut Sheet, hand: &mut Hand) {
    let (y0, y1) = (BACK - VERGE, FRONT + VERGE);
    let wash = Paint('r', 0, 2);
    // Down one side and up the other.
    let round = |inner: f64| -> Vec<P> {
        let half = KEEL.map(|[x, z]| {
            [
                (x - inner).max(0.0),
                PLATE + z - if x == 0.0 { inner } else { inner * 0.4 },
            ]
        });
        let left = half.iter().map(|p| [-p[0], p[1]]);
        left.chain(half[..4].iter().rev().copied()).collect()
    };
    let (over, under) = (round(0.0), round(THICK));
    out.piece(Some(("edges", "I 2 crease 50")), |piece| {
        for k in 0..over.len() - 1 {
            let strip = |line: &[P]| {
                let (p, q) = (line[k], line[k + 1]);
                [
                    [p[0], y0, p[1]],
                    [p[0], y1, p[1]],
                    [q[0], y1, q[1]],
                    [q[0], y0, q[1]],
                ]
            };
            piece.quad(strip(&over), wash);
            piece.quad(strip(&under), Paint('u', 0, 0));
            for y in [y0, y1] {
                let end = [over[k], over[k + 1], under[k + 1], under[k]];
                piece.quad(end.map(|p| [p[0], y, p[1]]), Paint('w', 0, 5));
            }
        }
        for k in [0, over.len() - 1] {
            let (p, q) = (over[k], under[k]);
            piece.quad(
                [
                    [p[0], y0, p[1]],
                    [p[0], y1, p[1]],
                    [q[0], y1, q[1]],
                    [q[0], y0, q[1]],
                ],
                wash,
            );
        }
    });
    // A course to half a strip, its joints not over those of the next.
    for pair in over.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let way = [q[0] - p[0], q[1] - p[1]];
        let l = way[0].hypot(way[1]);
        let n = [-way[1] / l * OVER, way[0] / l * OVER];
        let at = |t: f64, y: f64| [p[0] + way[0] * t + n[0], y, p[1] + way[1] * t + n[1]];
        for (row, t) in [0.03, 0.5].into_iter().enumerate() {
            out.line(&[at(t, y0 + SHORT), at(t, y1 - SHORT)], "u 1 fine");
            for k in 0..5 {
                let y = y0
                    + (y1 - y0)
                        * (f64::from(k) + 0.35 + 0.4 * row as f64 + hand.0.range(-0.1, 0.1))
                        / 5.0;
                out.line(&[at(t, y), at(t + 0.45, y)], "u 1 fine");
            }
        }
    }
}

/// The ladder from the ground to the door in the back.
fn ladder(out: &mut Sheet) {
    let (low, high) = ([-112.0, 4.0], [BACK - 3.0, FLOOR]);
    for x in [-20.0, 20.0] {
        strut(
            out,
            [x, low[0], low[1] + 3.0],
            [x, high[0], high[1] + 1.0],
            6.0,
            OAK,
        );
    }
    for k in 1..9 {
        let t = f64::from(k) / 9.0;
        let (y, z) = (
            low[0] + (high[0] - low[0]) * t,
            low[1] + (high[1] - low[1]) * t + 3.0,
        );
        out.edged(EDGE, |piece| {
            piece.level(
                [-18.0, y - 5.0, 0.0],
                [18.0, y + 5.0, 0.0],
                z,
                Paint('w', 0, 7),
            )
        });
    }
}

/// How far the cloth is behind the middle of the hub: just clear of the stocks' backs,
/// or the lines of those would come through it.
const CLOTH: f64 = -3.2;

/// The four sails, in the plane of x and z round the hub, their face to +y.
pub fn sails() -> Sheet {
    let mut out = Sheet::default();
    for k in 0..4 {
        let turn = f64::from(k) * std::f64::consts::FRAC_PI_2;
        let (way, side) = (
            [turn.cos(), 0.0, turn.sin()],
            [-turn.sin(), 0.0, turn.cos()],
        );
        let at = |a: f64, b: f64, h: f64| add(add(mul(way, a), mul(side, b)), [0.0, h, 0.0]);
        // The cloth on its bars, the last of its fields dyed: that ring is what is
        // seen of a mill from far off.
        out.edged(EDGE, |piece| {
            for (a, b, paint) in [
                ([24.0, 31.0], [100.0, 36.0], Paint('P', 0, 0)),
                ([100.0, 36.0], [117.0, 37.0], Paint('T', 0, 0)),
            ] {
                piece.quad(
                    [
                        at(a[0], 0.0, CLOTH),
                        at(b[0], 0.0, CLOTH),
                        at(b[0], b[1], CLOTH),
                        at(a[0], a[1], CLOTH),
                    ],
                    paint,
                );
            }
        });
        for a in [43.0, 62.0, 81.0] {
            out.line(
                &[at(a, 4.0, CLOTH + 0.4), at(a, 33.0, CLOTH + 0.4)],
                "w 1.3 fine",
            );
        }
        out.line(
            &[at(25.0, 18.0, CLOTH + 0.4), at(116.0, 20.0, CLOTH + 0.4)],
            "w 1.3 fine",
        );
        strut(
            &mut out,
            at(6.0, 0.0, 1.0),
            at(121.0, 0.0, 1.0),
            7.0,
            Paint('w', 0, -3),
        );
    }
    out.edged(EDGE, |piece| {
        let w = 9.0;
        piece.cuboid([-w, -4.0, -w], [w, 9.0, w], Paint('v', 0, 0));
    });
    out
}
