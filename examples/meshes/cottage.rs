//! The cottage: one low storey of daub under a hipped roof of straw like a hat
//! pulled down, lifted over the door, with a garden in a wattle fence before it.

use crate::houses::*;
use crate::kit::*;
use crate::parts::*;

pub const NAME: &str = "cottage";

const DAUB: Paint = Paint('o', -3, 5);
const STRAW: Paint = Paint('h', -2, -5);
const CAP: Paint = Paint('j', -3, -6);
/// The middle of the door, along the street.
const DOOR: f64 = -20.0;
/// The walls: their least and most x and y.
const WALLS: [f64; 4] = [-82.0, 56.0, -88.0, 18.0];

/// The roof in rings from the inside of the eave up to the ridge: half its size,
/// how much of its corners is cut and its height, and what the band below is of.
const RINGS: [([f64; 4], Paint); 6] = [
    ([60.0, 44.0, 8.0, 70.0], STRAW),
    ([84.0, 67.0, 25.0, 60.0], Paint('u', 0, 0)),
    ([88.0, 71.0, 27.0, 71.0], Paint('j', -10, -11)),
    ([72.0, 51.0, 25.0, 106.0], STRAW),
    ([53.0, 25.0, 14.0, 137.0], STRAW),
    ([42.0, 0.0, 0.0, 150.0], STRAW),
];
const MIDDLE: P = [-13.0, -35.0];

fn thatch(rng: &mut Rng) -> Piece {
    let mut piece = Piece {
        ink: Some(("outline", BOLD)),
        ..Piece::default()
    };
    // Less the narrower the ring, and none at the ridge, where it would cross itself.
    let off = [0; 13].map(|_| [0; 3].map(|_| rng.range(-2.0, 2.0)));
    let rings = RINGS.map(|([hx, hy, cut, z], _)| {
        // How much of the eave's lift over the door is left so high up.
        let lift = 15.0 * (1.0 - (z - 60.0) / 60.0).clamp(0.0, 1.0);
        let door = DOOR - MIDDLE[0];
        let [across, deep] = [hx / RINGS[2].0[0], hy / RINGS[2].0[1]];
        let brow = [(-34.0, 0.0), (-14.0, 1.0), (14.0, 1.0), (34.0, 0.0)];
        let mut ring = vec![[-hx + cut, hy, z]];
        ring.extend(brow.map(|(x, up)| [(door + x) * across, hy, z + up * lift]));
        ring.extend([
            [hx - cut, hy, z],
            [hx, hy - cut, z],
            [hx, -hy + cut, z],
            [hx - cut, -hy, z],
            [0.0, -hy, z - 3.0 * deep],
            [-hx + cut, -hy, z],
            [-hx, -hy + cut, z],
            [-hx, hy - cut, z],
        ]);
        ring.iter()
            .zip(&off)
            .map(|(p, off)| add(add(*p, mul(*off, deep)), [MIDDLE[0], MIDDLE[1], 0.0]))
            .collect::<Vec<V>>()
    });
    for (pair, (_, paint)) in rings.windows(2).zip(&RINGS[1..]) {
        for k in 0..pair[0].len() {
            let n = (k + 1) % pair[0].len();
            piece.quad([pair[0][k], pair[0][n], pair[1][n], pair[1][k]], *paint);
        }
    }
    // The top of the eave's thickness is an edge all round.
    let lip = &rings[2];
    let rim = |k: usize| add(lip[k % lip.len()], [0.0, 0.0, 0.3]);
    piece.lines = (0..lip.len()).map(|k| (rim(k), rim(k + 1), EDGE)).collect();
    piece
}

/// Strokes of straw down the roof, and the ridge sewn down under a darker cap.
fn straw_on(out: &mut Sheet, rng: &mut Rng, roof: &Piece) {
    let over = |x: f64, y: f64, h: f64| height(roof, [x, y]).map(|z| [x, y, z + h]);
    let [cx, cy] = MIDDLE;
    for k in 0..150 {
        let (column, row) = (f64::from(k % 15), f64::from(k / 15));
        let x = cx + 86.0 * ((column + rng.f()) / 7.5 - 1.0);
        let y = cy + 69.0 * ((row + rng.f()) / 5.0 - 1.0);
        // Down is away from the ridge.
        let way = [x - x.clamp(cx - 42.0, cx + 42.0), y - cy];
        let far = way[0].hypot(way[1]);
        let l = rng.range(9.0, 19.0);
        let to = |t: f64| over(x + way[0] / far * l * t, y + way[1] / far * l * t, OVER);
        let nib = match k % 4 {
            0 => "w 1.2 fine",
            1 | 2 => "j 1.4 fine",
            _ => "k 1.6 fine",
        };
        // Not one that would cut through a bend.
        if let (Some(a), Some(m), Some(b)) = (to(0.0), to(0.5), to(1.0))
            && far > 22.0
            && ((a[2] + b[2]) / 2.0 - m[2]).abs() < 0.7
        {
            out.line(&[a, b], nib);
        }
    }

    // Its folds get no line: they are of the straw under it.
    const STITCHES: usize = 7;
    let x = |k: f64| cx - 47.0 + 94.0 * k / STITCHES as f64;
    let top = |k: f64| {
        let sag = 4.0 * (1.0 - (k / STITCHES as f64 * 2.0 - 1.0).powi(2));
        over(x(k).clamp(cx - 41.0, cx + 41.0), cy, 9.0 - sag).expect("on the ridge")
    };
    let cap = |k: f64, y: f64| over(x(k), cy + y, 1.8).expect("on the roof");
    out.piece(Some(("outline", EDGE)), |piece| {
        for s in [-1.0, 1.0] {
            for k in 0..STITCHES {
                let k = k as f64;
                let foot = [
                    cap(k, s * 13.0),
                    cap(k + 0.5, s * 20.0),
                    cap(k + 1.0, s * 13.0),
                ];
                let all = [
                    top(k + 0.5),
                    top(k),
                    foot[0],
                    foot[1],
                    foot[2],
                    top(k + 1.0),
                ];
                piece.fan(&all, CAP);
            }
        }
        // It is folded down over the ridge's two ends.
        for (s, k) in [(-1.0, 0.0), (1.0, STITCHES as f64)] {
            let hem = [[53.0, -8.0], [57.0, 0.0], [53.0, 8.0]]
                .map(|[x, y]| over(cx + s * x, cy + y, 2.6).expect("on the roof"));
            let all = [top(k), cap(k, -13.0), hem[0], hem[1], hem[2], cap(k, 13.0)];
            piece.fan(&all, CAP);
        }
    });
}

/// The stone chimney at the end, on a wide foot.
fn chimney(it: &mut House, roof: &Piece) {
    let stone = Paint('s', -6, -3);
    let (foot, stack, top) = (
        [54.0, 90.0, -64.0, -16.0],
        [58.0, 82.0, -53.0, -27.0],
        166.0,
    );
    let ring =
        |[x0, x1, y0, y1]: [f64; 4], z: f64| [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    let mut whole = Piece {
        ink: Some(("edges", BOLD)),
        ..Piece::default()
    };
    let rings = [
        ring(foot, 0.0),
        ring(foot, 50.0),
        ring(stack, 78.0),
        ring(stack, top - 4.0),
    ];
    whole.quad(rings[0], stone);
    for pair in rings.windows(2) {
        for k in 0..4 {
            let n = (k + 1) % 4;
            whole.quad([pair[0][k], pair[0][n], pair[1][n], pair[1][k]], stone);
        }
    }
    it.base.0.extend([joints(roof, &whole, 0.6), whole]);
    let [x0, x1, y0, y1] = stack;
    it.rest.edged(EDGE, |piece| {
        let (a, b) = ([x0 - 3.5, y0 - 3.5, top - 7.0], [x1 + 3.5, y1 + 3.5, top]);
        piece.cuboid(a, b, Paint('4', 0, -3));
    });
    it.rest.edged(EDGE, |piece| {
        let (a, b) = ([x0 + 3.0, y0 + 3.0, 0.0], [x1 - 3.0, y1 - 3.0, 0.0]);
        piece.level(a, b, top + 0.5, Paint('I', 0, 0));
    });
}

/// Hurdles of woven sticks between stakes, along `points`.
fn wattle(out: &mut Sheet, rng: &mut Rng, points: &[P]) {
    let stakes: Vec<(P, f64)> = points.iter().map(|&p| (p, rng.range(24.0, 31.0))).collect();
    for &([x, y], high) in &stakes {
        let lean = [rng.range(-2.0, 2.0), rng.range(-1.0, 1.0)];
        out.edged(EDGE, |piece| {
            let top = [x + lean[0], y + lean[1], high];
            bar(piece, [x, y, 0.0], top, 4.4, Paint('v', 0, 4));
        });
    }
    for pair in stakes.windows(2) {
        let ([a, b], high) = ([pair[0].0, pair[1].0], rng.range(17.0, 21.0));
        let at = |t: f64, z: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, z];
        let light = rng.range(-3.0, 5.0) as i32;
        out.edged(EDGE, |piece| {
            let top = [at(1.0, high), at(0.5, high - 2.5), at(0.0, high)];
            piece.fan(
                &[top[1], top[2], at(0.0, 0.0), at(1.0, 0.0), top[0]],
                Paint('w', 8, light + 7),
            );
        });
        for (k, z) in [(0, 0.28), (1, 0.52), (0, 0.76)] {
            let bow = if k == 0 { 2.0 } else { -2.0 };
            let twig = [
                at(0.0, high * z),
                at(0.5, high * z + bow),
                at(1.0, high * z),
            ];
            out.line(&twig, "u 1.2 fine");
        }
        out.line(&[at(0.5, 1.0), at(0.5, high + 3.0)], "u 2.2");
    }
}

/// A bed of dark earth with its cabbages in rows.
fn bed(out: &mut Sheet, rng: &mut Rng, [x0, y0, x1, y1]: [f64; 4], columns: usize, rows: usize) {
    out.edged(EDGE, |piece| {
        piece.walls([x0, y0, 0.0], [x1, y1, 3.0], Paint('v', 0, 2));
        piece.level([x0, y0, 0.0], [x1, y1, 0.0], 3.0, Paint('v', 0, 6));
    });
    for k in 0..columns * rows {
        let (column, row) = ((k % columns) as f64, (k / columns) as f64);
        let at = [
            x0 + (x1 - x0) * (column + 0.5) / columns as f64 + rng.range(-1.5, 1.5),
            y0 + (y1 - y0) * (row + 0.5) / rows as f64 + rng.range(-1.5, 1.5),
            3.0,
        ];
        let r = rng.range(8.5, 10.5);
        let hue = rng.range(-6.0, 10.0) as i32;
        // Wide outer leaves, and the head in them.
        out.piece(Some(("edges", EDGE)), |piece| {
            mound(
                piece,
                at,
                [r, r],
                &[[0.5, 0.0], [1.0, 5.0], [0.0, 3.0]],
                7,
                Paint('f', hue, 4),
            );
        });
        out.piece(Some(("outline", EDGE)), |piece| {
            let head = [[0.5, 2.0], [0.62, 7.0], [0.4, 11.0], [0.0, 12.5]];
            mound(piece, at, [r, r], &head, 6, Paint('G', hue, 2));
        });
    }
}

/// A hive of coiled straw on its bench.
fn hive(out: &mut Sheet, [x, y]: P) {
    out.edged(EDGE, |piece| {
        for s in [-1.0, 1.0] {
            let at = x + s * 11.0;
            piece.walls(
                [at - 2.5, y - 9.0, 0.0],
                [at + 2.5, y + 9.0, 12.0],
                Paint('v', 0, 0),
            );
        }
        piece.cuboid(
            [x - 17.0, y - 14.0, 12.0],
            [x + 17.0, y + 14.0, 16.0],
            Paint('w', 0, 4),
        );
    });
    let rings = [
        [0.95, 0.0],
        [1.0, 9.0],
        [0.86, 19.0],
        [0.52, 27.0],
        [0.0, 31.0],
    ];
    let (at, size) = ([x, y, 16.0], [13.5, 13.0]);
    out.piece(Some(("outline", JOINT)), |piece| {
        mound(piece, at, size, &rings, 9, Paint('k', -4, -3));
    });
    // The coils, drawn on the rings' own corners, and the way in.
    let mut coils = Piece {
        ink: None,
        ..Piece::default()
    };
    mound(&mut coils, at, [13.7, 13.2], &rings, 9, STRAW);
    for (points, _) in &coils.faces {
        let [a, b, _] = *points;
        if a[2] == b[2] && a[2] > 16.0 && a[2] < 47.0 {
            out.line(&[a, b], "w 1 fine");
        }
    }
    let front = Wall([x, y + 13.6, 16.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let hole = [[-3.5, 0.5], [3.5, 0.5], [2.5, 6.0], [-2.5, 6.0]];
    out.card(&front, &hole, 0.6, Paint('I', 0, 0), MARK);
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(17 * 7919));
    let roof = thatch(&mut hand.0);
    let [x0, x1, y0, y1] = WALLS;

    // A course of stone, and the daub over it that stands back from it a little.
    it.base.edged(BOLD, |piece| {
        let (a, b) = ([x0 - 2.0, y0 - 2.0, 0.0], [x1 + 2.0, y1 + 2.0, 15.0]);
        piece.walls(a, b, Paint('s', 0, -3));
        piece.level(a, b, 0.0, Paint('s', 0, -3));
        piece.level(a, b, 15.0, Paint('s', 0, -3));
    });
    let out = &mut it.rest;
    out.edged(BOLD, |piece| {
        piece.walls([x0, y0, 14.0], [x1, y1, 75.0], DAUB)
    });
    let x = [1.0, 0.0, 0.0];
    let y = [0.0, 1.0, 0.0];
    let (hw, hd) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let front = Wall([cx, y1, 0.0], x, [0.0, 1.0, 0.0]);
    for (on, half, spots) in [
        (&front, hw, &[-48.0, 40.0][..]),
        (&Wall([cx, y0, 0.0], x, [0.0, -1.0, 0.0]), hw, &[-30.0]),
        (&Wall([x0, cy, 0.0], y, [-1.0, 0.0, 0.0]), hd, &[4.0]),
        (&Wall([x1, cy, 0.0], y, [1.0, 0.0, 0.0]), hd, &[]),
    ] {
        out.plain(|piece| {
            piece.fan(
                &on.all(&rect(-half, 54.0, half, 75.0), 0.7),
                Paint('M', 0, 8),
            )
        });
        for s in [-1.0, 1.0] {
            let post = s * (half - 4.0);
            hand.beam(out, on, [post, 15.0], [post, 74.0], 8.0, 1.8);
        }
        for &at in spots {
            hand.window(out, on, [at, 38.0], [25.0, 21.0], None, false);
        }
    }
    let door = Kind {
        door: Paint('w', 6, -4),
        ..KINDS[2]
    };
    let step = Wall([DOOR, y1 + 1.0, 0.0], x, [0.0, 1.0, 0.0]);
    hand.door(out, &step, 0.0, [42.0, 64.0], &door);

    chimney(&mut it, &roof);
    let out = &mut it.rest;
    straw_on(out, &mut hand.0, &roof);
    out.0.push(roof);

    // The garden: a trodden way to the gate, beds to both sides and the bees.
    out.edged(MARK, |piece| {
        let way = [
            [-38.0, 19.0],
            [-6.0, 19.0],
            [-4.0, 60.0],
            [-7.0, 117.0],
            [-37.0, 117.0],
            [-41.0, 66.0],
        ];
        piece.fan(&way.map(|[x, y]| [x, y, 0.8]), Paint('R', 0, -2));
    });
    bed(out, &mut hand.0, [-112.0, 52.0, -48.0, 100.0], 3, 2);
    bed(out, &mut hand.0, [6.0, 58.0, 62.0, 100.0], 3, 2);
    hive(out, [93.0, 72.0]);
    let left = [
        [-89.0, 14.0],
        [-119.0, 28.0],
        [-120.0, 56.0],
        [-120.0, 84.0],
        [-121.0, 112.0],
        [-93.0, 114.0],
        [-67.0, 113.0],
        [-43.0, 114.0],
    ];
    let right = [
        [-1.0, 114.0],
        [28.0, 113.0],
        [57.0, 114.0],
        [88.0, 113.0],
        [119.0, 112.0],
        [120.0, 84.0],
        [119.0, 56.0],
        [118.0, 28.0],
        [98.0, 0.0],
        [92.0, -24.0],
    ];
    wattle(out, &mut hand.0, &left);
    wattle(out, &mut hand.0, &right);

    // It leans, but its garden lies level.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| {
            [
                x + z * 0.03,
                y - z * 0.02,
                z + x * 0.012 * (z / 60.0).min(1.0),
            ]
        });
    }
    it
}
