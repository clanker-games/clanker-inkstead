//! The walls of the houses that are put together of parts: six ground floors and
//! six upper floors, each in three widths. A ground floor's origin is the house's,
//! and an upper floor's is the same with z 0 at its own floor.

use crate::houses::{Hand, KINDS, Kind, LIFT};
use crate::kit::*;

/// How wide a ground floor is, by the letter in its name.
const WIDTHS: [(char, f64); 3] = [('a', 150.0), ('b', 200.0), ('c', 250.0)];
const LOW: f64 = 100.0;
/// How high the walls of a ground floor go, into the floor or the roof on them.
const WALLS: f64 = 104.0;
const HIGH: f64 = 84.0;

const WOOD: Paint = Paint('w', 0, 0);
/// As the boarded ends of the roofs.
const BOARDS: Paint = Paint('w', 4, 9);
const STONE: Paint = Paint('s', 0, 1);
const PALE: Paint = Paint('4', 0, 1);
const LEAD: Nib = "b 0.5 fine";

/// How far out the timbers lie: braces under posts, and posts under rails.
const BRACE: f64 = 0.9;
const POST: f64 = 1.8;
const RAIL: f64 = 2.7;
/// How far out windows, doors and gates lie, over all timbers.
const FRAME: f64 = LIFT * 3.6;

pub fn parts() -> Vec<(String, Sheet)> {
    let mut all = Vec::new();
    for (k, (letter, wide)) in WIDTHS.into_iter().enumerate() {
        let ground = [plaster, stone, shop, gate, framed, brick];
        for (n, make) in ground.into_iter().enumerate() {
            let [w, d] = [wide / 2.0, 85.0];
            let mut it = Floor::new([-w, w, -d, d], (n * 3 + k) as u64 + 11);
            let body = make(&mut it, k);
            if n == 1 {
                all.push((format!("ground_{letter}_{n}_stone"), body));
            } else {
                it.out.0.extend(body.0);
            }
            all.push((format!("ground_{letter}_{n}"), it.out));
        }
        let upper = [crossed, studded, arched, squared, hung, painted];
        for (n, make) in upper.into_iter().enumerate() {
            let w = wide / 2.0 + 3.0;
            let mut it = Floor::new([-w, w, -88.0, 97.0], (n * 3 + k) as u64 + 41);
            make(&mut it, k);
            it.jetty([4, 4, 6][k]);
            all.push((format!("upper_{letter}_{n}"), it.out));
        }
    }
    all
}

/// One floor of a house as it is drawn: x from and to, and y from and to.
struct Floor {
    out: Sheet,
    hand: Hand,
    ends: [f64; 4],
}

impl Floor {
    fn new(ends: [f64; 4], seed: u64) -> Self {
        let (out, hand) = (Sheet::default(), Hand(Rng(seed * 7919)));
        Floor { out, hand, ends }
    }

    // Its walls to draw on, a place on each being from its middle and its foot.
    fn front(&self) -> Wall {
        let [x0, x1, _, y1] = self.ends;
        Wall([(x0 + x1) / 2.0, y1, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    }
    fn back(&self) -> Wall {
        let [x0, x1, y0, _] = self.ends;
        Wall(
            [(x0 + x1) / 2.0, y0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
        )
    }
    fn sides(&self) -> [Wall; 2] {
        let [x0, x1, y0, y1] = self.ends;
        [(x1, 1.0), (x0, -1.0)]
            .map(|(x, way)| Wall([x, (y0 + y1) / 2.0, 0.0], [0.0, 1.0, 0.0], [way, 0.0, 0.0]))
    }
    /// Its corners, going round: x, y and which way is out by each.
    fn turns(&self) -> [(f64, f64, f64, f64); 4] {
        let [x0, x1, y0, y1] = self.ends;
        [
            (x0, y0, -1.0, -1.0),
            (x1, y0, 1.0, -1.0),
            (x1, y1, 1.0, 1.0),
            (x0, y1, -1.0, 1.0),
        ]
    }
    /// Half of its front, and half of its side.
    fn half(&self) -> P {
        let [x0, x1, y0, y1] = self.ends;
        [(x1 - x0) / 2.0, (y1 - y0) / 2.0]
    }

    /// The four walls, up to `top`, with a floor no one sees: the foot of walls
    /// that have none is the rim of a sheet, which pales from high up.
    fn body(&self, top: f64, wall: Paint, floor: Paint) -> Sheet {
        let [x0, x1, y0, y1] = self.ends;
        let mut out = Sheet::default();
        out.edged(BOLD, |piece| {
            let (a, b) = ([x0, y0, 0.0], [x1, y1, top]);
            piece.walls(a, b, wall);
            piece.level(a, b, 0.0, floor);
        });
        out
    }
    /// A band round all four walls, `foot` out at its foot and `head` at its head.
    fn round(&mut self, [z0, z1]: P, [foot, head]: P, paint: Paint, nib: Option<Nib>) {
        let shake = if nib.is_some() { 0.6 } else { 0.0 };
        let both = self.turns().map(|(x, y, i, j)| {
            [(z0, foot), (z1, head)].map(|(z, out)| {
                [
                    x + i * out,
                    y + j * out,
                    (z + self.hand.0.range(-shake, shake)).max(0.0),
                ]
            })
        });
        self.out.piece(nib.map(|nib| ("edges", nib)), |piece| {
            for k in 0..4 {
                let (p, q) = (both[k], both[(k + 1) % 4]);
                piece.quad([p[0], q[0], q[1], p[1]], paint);
            }
        });
    }
    /// The painted shade under what is over the walls, from `low` up to their top,
    /// whose corners it takes: a timber or the floor above hides where they meet.
    fn shaded(&mut self, low: f64, top: f64, paint: Paint) {
        self.round([low, top], [0.9, 0.0], paint, None);
    }
    /// The posts at the corners, each round both of its walls.
    fn corners(&mut self, [z0, z1]: P, paint: Paint) {
        let lift = LIFT * POST;
        for (x, y, i, j) in self.turns() {
            let (a, b) = (x + i * lift, y + j * lift);
            let mut wide = || self.hand.0.range(8.2, 9.8);
            let feet = [[a - i * wide(), b], [a, b], [a, b - j * wide()]];
            let heads = [[a - i * wide(), b], [a, b], [a, b - j * wide()]];
            self.out.edged(EDGE, |piece| {
                for k in 0..2 {
                    let at = |[x, y]: P, z: f64| [x, y, z];
                    let foot = [at(feet[k], z0), at(feet[k + 1], z0)];
                    piece.quad(
                        [foot[0], foot[1], at(heads[k + 1], z1), at(heads[k], z1)],
                        paint,
                    );
                }
            });
        }
    }
    /// What a timber floor has all round: its posts, its sole, its plate and the
    /// painted shade under what is over it. Its walls go up to `wall`.
    fn timbers(&mut self, top: f64, wall: f64, shade: Paint) {
        self.shaded(top - 19.0, wall, shade);
        self.corners([6.0, top - 5.0], WOOD);
        let rail = [LIFT * RAIL; 2];
        self.round([0.0, 10.0], rail, WOOD, Some(EDGE));
        self.round([top - 9.0, top], rail, Paint('w', 0, 2), Some(EDGE));
    }
    fn beam(&mut self, on: &Wall, a: P, b: P, wide: f64, level: f64) {
        self.hand.beam(&mut self.out, on, a, b, wide, level);
    }
    fn posts(&mut self, on: &Wall, places: &[f64], [z0, z1]: P) {
        for &x in places {
            self.beam(on, [x, z0], [x, z1], 8.5, POST);
        }
    }
    /// A brace bent as a quarter of an oval, upright at `a` and level at `b`.
    fn bent(&mut self, on: &Wall, a: P, b: P, wide: f64) {
        let turn = ((b[0] - a[0]) * (b[1] - a[1])).signum();
        let mut sides = [Vec::new(), Vec::new()];
        for k in 0..4 {
            let (sin, cos) = (f64::from(k) * 30.0).to_radians().sin_cos();
            let p = [b[0] + (a[0] - b[0]) * cos, a[1] + (b[1] - a[1]) * sin];
            // Out of the oval, as both of its axes have it.
            let out = unit([
                cos * (a[0] - b[0]).signum(),
                sin * (b[1] - a[1]).signum(),
                0.0,
            ]);
            for (side, s) in sides.iter_mut().zip([turn, -turn]) {
                let half = wide / 2.0 * s + self.hand.0.range(-0.5, 0.5);
                side.push(on.at([p[0] + out[0] * half, p[1] + out[1] * half], LIFT * BRACE));
            }
        }
        self.out.plain(|piece| {
            for k in 0..3 {
                piece.quad(
                    [sides[0][k], sides[0][k + 1], sides[1][k + 1], sides[1][k]],
                    WOOD,
                );
            }
        });
        for side in &sides {
            self.out.line(side, EDGE);
        }
    }
    /// Two braces across each other, by the middle of their panel and half its size.
    fn cross(&mut self, on: &Wall, [x, y]: P, [w, h]: P) {
        self.beam(on, [x - w, y - h], [x + w, y + h], 7.5, BRACE);
        self.beam(on, [x + w, y - h], [x - w, y + h], 7.5, BRACE + 0.3);
    }

    /// A window of so many lights by its middle and its size. The leads of a light
    /// go through its corners and the middles of its sides. One of a single light has
    /// no sill.
    fn window(&mut self, on: &Wall, [x, y]: P, [w, h]: P, lights: usize, shut: Option<Paint>) {
        let (half, up) = (w / 2.0, h / 2.0);
        if let Some(paint) = shut {
            let leaf = (w * 0.36).clamp(10.0, 15.0);
            for s in [-1.0, 1.0] {
                let (a, b) = (x + s * (half + 1.0), x + s * (half + leaf));
                let points = self
                    .hand
                    .shaken(&rect(a.min(b), y - up, a.max(b), y + up), 0.8);
                self.out.card(on, &points, FRAME, paint, EDGE);
                for t in [-0.28, 0.3] {
                    self.out
                        .line(&on.all(&[[a, y + h * t], [b, y + h * t]], FRAME), MARK);
                }
            }
        }
        let frame = self
            .hand
            .shaken(&rect(x - half, y - up, x + half, y + up), 0.5);
        self.out.card(on, &frame, FRAME, Paint('w', 0, -2), EDGE);
        let (glass, bar) = (FRAME + 0.7, 2.8);
        let wide = (w - 7.2 + bar) / lights as f64;
        for k in 0..lights {
            let x0 = x - half + 3.6 + wide * k as f64;
            let (x1, y0, y1) = (x0 + wide - bar, y - up + 3.6, y + up - 3.6);
            self.out
                .card(on, &rect(x0, y0, x1, y1), glass, Paint('B', 0, 0), MARK);
            let m = (y0 + y1) / 2.0;
            for [a, b] in [[y0, m], [m, y0], [m, y1], [y1, m]] {
                self.out.line(&on.all(&[[x0, a], [x1, b]], glass), LEAD);
            }
        }
        if lights == 1 {
            return;
        }
        let sill = rect(x - half - 3.0, y - up - 4.5, x + half + 3.0, y - up);
        self.out
            .card(on, &sill, FRAME + 1.0, Paint('P', 0, 0), EDGE);
    }
    /// A door by the middle of its foot and its size.
    fn door(&mut self, on: &Wall, x: f64, size: P, door: Paint, arch: bool) {
        let kind = Kind {
            door,
            arch,
            ..KINDS[0]
        };
        self.hand.door(&mut self.out, on, x, size, &kind);
    }
    /// A plain door of three boards.
    fn hatch(&mut self, on: &Wall, x: f64, [w, h]: P, paint: Paint) {
        let half = w / 2.0;
        let jamb = self
            .hand
            .shaken(&rect(x - half - 5.0, 0.0, x + half + 5.0, h + 5.0), 0.5);
        self.out.card(on, &jamb, LIFT * 2.0, WOOD, EDGE);
        let lift = LIFT * 2.0 + 0.8;
        self.out
            .card(on, &rect(x - half, 0.0, x + half, h), lift, paint, EDGE);
        for t in [-0.33, 0.33] {
            self.out.line(
                &on.all(&[[x + t * half, 1.0], [x + t * half, h - 1.0]], lift),
                MARK,
            );
        }
        self.out.line(
            &on.all(&[[x - half, h * 0.7], [x + half * 0.6, h * 0.71]], lift),
            "I 1.8 fine",
        );
    }
    /// A slab that stands out of a wall: its top, its front, its ends and, where it
    /// is off the ground, its underside.
    fn slab(&mut self, on: &Wall, [x0, z0, x1, z1]: [f64; 4], out: f64, paint: Paint, nib: Nib) {
        let at = |x: f64, z: f64, h: f64| on.at([x, z], h);
        self.out.edged(nib, |piece| {
            piece.quad(
                [
                    at(x0, z1, 0.0),
                    at(x1, z1, 0.0),
                    at(x1, z1, out),
                    at(x0, z1, out),
                ],
                paint,
            );
            piece.quad(
                [
                    at(x0, z0, out),
                    at(x1, z0, out),
                    at(x1, z1, out),
                    at(x0, z1, out),
                ],
                paint,
            );
            for x in [x0, x1] {
                piece.quad(
                    [
                        at(x, z0, 0.0),
                        at(x, z0, out),
                        at(x, z1, out),
                        at(x, z1, 0.0),
                    ],
                    paint,
                );
            }
            if z0 > 0.0 {
                piece.quad(
                    [
                        at(x0, z0, 0.0),
                        at(x1, z0, 0.0),
                        at(x1, z0, out),
                        at(x0, z0, out),
                    ],
                    paint,
                );
            }
        });
    }
    /// The pen's shade by a corner, and dashes where the wash is worn.
    fn worn(&mut self, on: &Wall, half: f64, nib: Nib) {
        for k in 0..4 {
            let y = 20.0 + f64::from(k) * 16.0;
            let l = self.hand.0.range(8.0, 21.0);
            self.out.line(
                &on.all(&[[half - 2.0, y], [half - 2.0 - l, y - l * 0.4]], 0.3),
                nib,
            );
        }
        let p = [
            self.hand.0.range(-half * 0.9, half * 0.5),
            self.hand.0.range(22.0, 34.0),
        ];
        self.out
            .line(&on.all(&[p, [p[0] + 11.0, p[1] + 0.7]], 0.3), nib);
    }
    /// The low foot of stones under a plaster wall, with a few of its joints.
    fn foot(&mut self, high: f64) {
        self.round([0.0, high], [1.6; 2], STONE, Some(EDGE));
        let [w, d] = self.half();
        let [right, left] = self.sides();
        for (on, half) in [(self.front(), w), (self.back(), w), (right, d), (left, d)] {
            for t in [-0.78, -0.31, 0.2, 0.66] {
                let x = half * t + self.hand.0.range(-9.0, 9.0);
                self.out
                    .line(&on.all(&[[x, 1.0], [x + 0.6, high - 1.0]], 1.6), "2 1 fine");
            }
        }
    }

    /// Long and short stones up the corners.
    fn quoins(&mut self) {
        for (x, y, i, j) in self.turns() {
            let (a, b) = (x + i, y + j);
            for n in 0..3 {
                let z = 13.0 + 25.0 * f64::from(n) + self.hand.0.range(-0.8, 0.8);
                let (u, v) = if n % 2 == 0 {
                    (17.0, 10.0)
                } else {
                    (10.0, 17.0)
                };
                let way = [[a - i * u, b], [a, b], [a, b - j * v]];
                self.out.edged(MARK, |piece| {
                    for p in way.windows(2) {
                        let at = |p: P, z: f64| [p[0], p[1], z];
                        piece.quad(
                            [
                                at(p[0], z),
                                at(p[1], z),
                                at(p[1], z + 21.0),
                                at(p[0], z + 21.0),
                            ],
                            PALE,
                        );
                    }
                });
            }
        }
    }

    /// The foot of an upper floor: the painted shade it throws on the wall under it,
    /// and the beam along its front with the ends of its joists. The beam stands out
    /// far enough to hide the plate of another upper floor.
    fn jetty(&mut self, joists: usize) {
        let [x0, x1, _, y1] = self.ends;
        // Its back is on the wall below, which is narrower.
        let (half, back) = (x1 - 3.5, 86.0);
        let (y, z) = (y1 + 4.0, -8.0);
        self.out.plain(|piece| {
            let shade = [
                [-half, back, -15.0],
                [half, back, -15.0],
                [half, back, z],
                [-half, back, z],
            ];
            piece.quad(shade, Paint('3', 0, 0));
        });
        self.out.edged(EDGE, |piece| {
            let dark = Paint('u', 0, 0);
            piece.quad([[x0, y, z], [x1, y, z], [x1, y, 1.0], [x0, y, 1.0]], dark);
            piece.quad(
                [[-half, back, z], [half, back, z], [x1, y, z], [x0, y, z]],
                dark,
            );
            for (x, inner) in [(x0, -half), (x1, half)] {
                piece.quad(
                    [[inner, back, z], [x, y, z], [x, y, 1.0], [inner, back, 1.0]],
                    dark,
                );
            }
        });
        let on = Wall([0.0, y, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        for k in 0..joists {
            let x = x0 + (x1 - x0) * (k as f64 + 0.5) / joists as f64;
            let end = self.hand.shaken(&rect(x - 5.5, -6.8, x + 5.5, -0.8), 0.5);
            self.out
                .plain(|piece| piece.fan(&on.all(&end, 0.6), Paint('w', 0, 5)));
        }
    }
}

/// The outline of an opening with an oval head, from its left foot to its right.
fn arch(x: f64, half: f64, spring: f64, rise: f64) -> Vec<P> {
    let head = (0..=8).map(|k| {
        let (sin, cos) = (f64::from(k) * 22.5).to_radians().sin_cos();
        [x - half * cos, spring + rise * sin]
    });
    [[x - half, 0.0]]
        .into_iter()
        .chain(head)
        .chain([[x + half, 0.0]])
        .collect()
}

/// Plaster on a foot of stones, the door to the left and shuttered windows.
fn plaster(it: &mut Floor, k: usize) -> Sheet {
    let (wall, shade) = TONES[0];
    let door = [Paint('r', 0, -4), Paint('f', 0, 2), Paint('l', 4, -8)][k];
    let front = it.front();
    let back = it.back();
    it.shaded(86.0, WALLS, shade);
    it.foot(13.0);
    let (x, wide, windows): (f64, f64, &[P]) = [
        (-36.0, 48.0, &[[35.0, 36.0]][..]),
        (-46.0, 56.0, &[[45.0, 44.0]][..]),
        (-78.0, 56.0, &[[4.0, 42.0], [80.0, 42.0]][..]),
    ][k];
    it.slab(
        &front,
        [x - wide / 2.0 - 9.0, 0.0, x + wide / 2.0 + 9.0, 5.0],
        13.0,
        STONE,
        EDGE,
    );
    it.door(&front, x, [wide, 80.0], door, false);
    for &[x, wide] in windows {
        it.window(&front, [x, 52.0], [wide, 38.0], 2, Some(door));
    }
    let [w, d] = it.half();
    for on in it.sides() {
        it.window(&on, [-20.0, 54.0], [28.0, 30.0], 1, None);
        it.worn(&on, d, "M 0.9 fine");
    }
    it.window(&back, [-w * 0.45, 54.0], [28.0, 30.0], 1, None);
    it.hatch(&back, w * 0.4, [38.0, 70.0], Paint('v', 0, 8));
    it.body(WALLS, wall, STONE)
}

/// All of stones, an arched door to the right and small deep windows.
fn stone(it: &mut Floor, k: usize) -> Sheet {
    let door = [Paint('b', 0, -2), Paint('r', -6, 2), Paint('f', 6, 0)][k];
    let front = it.front();
    let shade = Paint('3', 0, 2);
    it.shaded(87.0, WALLS, shade);
    it.round([0.0, 12.0], [1.6; 2], Paint('3', 0, 6), Some(EDGE));
    it.quoins();
    let (x, wide, windows): (f64, f64, &[f64]) = [
        (30.0, 52.0, &[-34.0][..]),
        (44.0, 58.0, &[-54.0, -14.0][..]),
        (66.0, 60.0, &[-78.0, -18.0][..]),
    ][k];
    it.slab(
        &front,
        [x - wide / 2.0 - 9.0, 0.0, x + wide / 2.0 + 9.0, 5.0],
        13.0,
        STONE,
        EDGE,
    );
    it.door(&front, x, [wide, 84.0], door, true);
    for &x in windows {
        deep(it, &front, [x, 38.0], [20.0, 30.0]);
    }
    let [w, _] = it.half();
    for on in it.sides() {
        deep(it, &on, [-14.0, 40.0], [17.0, 27.0]);
    }
    let back = it.back();
    deep(it, &back, [w * 0.44, 40.0], [17.0, 27.0]);
    it.hatch(&back, -w * 0.36, [38.0, 68.0], Paint('v', 0, 8));
    it.body(WALLS, STONE, STONE)
}

/// A small window deep in stones, by the middle of its foot and its size.
fn deep(it: &mut Floor, on: &Wall, [x, z]: P, [w, h]: P) {
    let shape = |more: f64| -> Vec<P> {
        let half = w / 2.0 + more;
        let bow = [
            (-1.0, 0.0),
            (-0.72, 0.62),
            (0.0, 1.0),
            (0.72, 0.62),
            (1.0, 0.0),
        ];
        let mut points = vec![[x + half, z - more], [x - half, z - more]];
        points.extend(bow.map(|(a, b)| [x + a * half, z + h - w * 0.55 + b * (w * 0.55 + more)]));
        points
    };
    let rim = it.hand.shaken(&shape(5.0), 0.5);
    it.out.card(on, &rim, 1.6, PALE, EDGE);
    it.out.card(on, &shape(0.0), 2.3, Paint('B', 0, -4), EDGE);
    it.out
        .line(&on.all(&[[x, z], [x, z + h]], 2.3), "I 1.2 fine");
    it.out.line(
        &on.all(
            &[[x - w / 2.0, z + h * 0.42], [x + w / 2.0, z + h * 0.42]],
            2.3,
        ),
        "I 1.2 fine",
    );
}

/// A shop: a wide opening with its counter let down, and a narrow door beside it.
fn shop(it: &mut Floor, k: usize) -> Sheet {
    let (wall, shade) = TONES[0];
    let door = [Paint('f', 0, -2), Paint('b', 0, -4), Paint('r', -4, -2)][k];
    let front = it.front();
    it.shaded(84.0, WALLS, shade);
    it.foot(11.0);
    it.corners([4.0, LOW], WOOD);
    // The door's middle, and the opening's ends.
    let (x, [a, b]) = [
        (-41.0, [-8.0, 60.0]),
        (-60.0, [-24.0, 82.0]),
        (-80.0, [-40.0, 106.0]),
    ][k];
    let (low, high) = (40.0, 84.0);
    let [w, d] = it.half();
    it.out
        .plain(|piece| piece.fan(&front.all(&rect(a, low, b, high), 0.9), Paint('u', 0, -4)));
    // A shelf in the dark, with jars.
    let shelf = low + 25.0;
    it.out
        .line(&front.all(&[[a, shelf], [b, shelf]], 1.2), "w 1.6 fine");
    let jars = [
        ('t', 12.0),
        ('o', 9.0),
        ('l', 11.0),
        ('T', 8.0),
        ('h', 12.0),
        ('r', 9.0),
    ];
    for (n, (paint, high)) in jars.into_iter().take(3 + k / 2).enumerate() {
        let x = a + (b - a) * (n as f64 + 0.6) / (3 + k / 2) as f64;
        let points = rect(x - 4.0, shelf, x + 4.0, shelf + high);
        it.out
            .plain(|piece| piece.fan(&front.all(&points, 1.4), Paint(paint, 0, -4)));
    }
    let post = [2.0, 86.0];
    it.posts(&front, &[a - 4.0, b + 4.0], post);
    if k == 2 {
        it.posts(&front, &[(a + b) / 2.0], [low, 86.0]);
    }
    it.beam(&front, [-w, 88.0], [w, 88.0], 9.0, RAIL);
    it.door(&front, x, [38.0, 76.0], door, false);
    // The counter, on two struts, and what is sold.
    for x in [a + 8.0, b - 8.0] {
        it.beam(
            &Wall([x, 85.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            [1.0, 18.0],
            [20.0, low - 4.0],
            4.5,
            0.0,
        );
    }
    it.slab(
        &front,
        [a - 2.0, low - 4.0, b + 2.0, low],
        27.0,
        Paint('w', 0, 9),
        EDGE,
    );
    goods(it, [a, b], low, 3 + k);
    for on in it.sides() {
        it.window(&on, [-18.0, 54.0], [26.0, 30.0], 1, None);
        it.worn(&on, d - 8.0, "M 0.9 fine");
    }
    let back = it.back();
    it.window(&back, [w * 0.42, 54.0], [28.0, 30.0], 1, None);
    it.hatch(&back, -w * 0.4, [38.0, 70.0], Paint('v', 0, 8));
    it.body(WALLS, wall, STONE)
}

/// Loaves, and baskets of apples and of greens, along a counter.
fn goods(it: &mut Floor, [a, b]: P, z: f64, many: usize) {
    for n in 0..many {
        let x = a + (b - a) * (n as f64 + 0.5) / many as f64 + it.hand.0.range(-2.0, 2.0);
        let (y0, y1) = (91.0, 106.0);
        if n % 2 == 1 {
            mound(it, [x, 98.5, z], [10.0, 7.5, 8.0], Paint('h', -8, 0));
            continue;
        }
        let fill = [Paint('r', -4, 4), Paint('g', 0, 0), Paint('T', 6, 0)][n / 2 % 3];
        it.out.edged(MARK, |piece| {
            piece.walls([x - 9.0, y0, z], [x + 9.0, y1, z + 7.0], Paint('j', 0, 4));
        });
        mound(it, [x, 98.5, z + 6.0], [8.0, 6.5, 6.0], fill);
    }
}

/// A round heap by the middle of its foot, half its size both ways and its height.
fn mound(it: &mut Floor, [x, y, z]: V, [w, d, high]: V, paint: Paint) {
    let rim: Vec<V> = (0..6)
        .map(|k| (f64::from(k) * 60.0).to_radians().sin_cos())
        .map(|(sin, cos)| [x + w * cos, y + d * sin, z])
        .collect();
    it.out.piece(Some(("outline", MARK)), |piece| {
        for k in 0..6 {
            piece.tri([rim[k], rim[(k + 1) % 6], [x, y, z + high]], paint);
        }
    });
}

/// A gate for carts under an arch of stones, and a tiny window.
fn gate(it: &mut Floor, k: usize) -> Sheet {
    let (wall, shade) = TONES[1];
    let boards = [Paint('w', 0, 6), Paint('w', -6, 2), Paint('v', 0, 10)][k];
    let front = it.front();
    it.shaded(86.0, WALLS, shade);
    it.foot(13.0);
    let (x, half, small) = [
        (18.0, 42.0, -50.0),
        (26.0, 54.0, -64.0),
        (34.0, 64.0, -80.0),
    ][k];
    let (spring, rise) = [(48.0, 38.0), (46.0, 40.0), (44.0, 42.0)][k];
    let lift = LIFT * 2.0;
    let (rim, hole) = (
        arch(x, half + 9.0, spring, rise + 8.0),
        arch(x, half, spring, rise),
    );
    it.out.card(&front, &rim, lift, PALE, EDGE);
    // The joints of its stones.
    for n in 1..rim.len() - 1 {
        it.out
            .line(&front.all(&[hole[n], rim[n]], lift), "2 1 fine");
    }
    let lift = lift + 0.8;
    it.out.card(&front, &hole, lift, boards, EDGE);
    let top = |t: f64| spring + rise * (1.0 - t * t).sqrt();
    let many = 4 + k as i32;
    for n in (1 - many)..many {
        let t = f64::from(n) / f64::from(many);
        let nib = if n == 0 { "I 1.8 fine" } else { MARK };
        it.out.line(
            &front.all(&[[x + half * t, 1.0], [x + half * t, top(t) - 1.0]], lift),
            nib,
        );
    }
    for s in [-1.0, 1.0] {
        for z in [16.0, 50.0] {
            it.out.line(
                &front.all(
                    &[[x + s * half * 0.97, z], [x + s * half * 0.2, z + 1.0]],
                    lift,
                ),
                "I 1.8 fine",
            );
        }
        // The stones that keep a cart's wheels off the wall.
        let (a, b) = (x + s * (half + 1.0), x + s * (half + 13.0));
        it.out.edged(EDGE, |piece| {
            let foot = [[a, 85.0], [b, 85.0], [b, 97.0], [a, 97.0]].map(|[x, y]| [x, y, 0.0]);
            let head = [
                [(a + b) / 2.0 - 4.0, 85.0, 19.0],
                [(a + b) / 2.0 + 4.0, 85.0, 19.0],
            ];
            let head = if s > 0.0 { head } else { [head[1], head[0]] };
            piece.quad([foot[3], foot[2], head[1], head[0]], STONE);
            piece.tri([foot[0], foot[3], head[0]], STONE);
            piece.tri([foot[1], foot[2], head[1]], STONE);
        });
    }
    it.window(&front, [small, 60.0], [20.0, 24.0], 1, None);
    let [w, d] = it.half();
    for on in it.sides() {
        it.window(&on, [22.0, 56.0], [24.0, 26.0], 1, None);
        it.worn(&on, d, "M 0.9 fine");
    }
    let back = it.back();
    it.window(&back, [-w * 0.45, 56.0], [24.0, 26.0], 1, None);
    it.hatch(&back, w * 0.36, [46.0, 72.0], boards);
    it.body(WALLS, wall, STONE)
}

/// Timbers to the ground, a door in the middle under a little hood.
fn framed(it: &mut Floor, k: usize) -> Sheet {
    let (wall, shade) = TONES[1];
    let door = [Paint('b', -6, -8), Paint('v', 0, 6), Paint('r', 4, -6)][k];
    let front = it.front();
    let [w, d] = it.half();
    it.timbers(LOW, WALLS, shade);
    let x = [14.0, 0.0, 0.0][k];
    let post = [6.0, 94.0];
    it.posts(&front, &[x - 32.0, x + 32.0], post);
    match k {
        0 => {
            it.window(&front, [-44.0, 54.0], [26.0, 34.0], 1, None);
            it.beam(&front, [48.0, 90.0], [70.0, 10.0], 7.5, BRACE);
        }
        1 => {
            for s in [-1.0, 1.0] {
                it.beam(&front, [s * 36.0, 32.0], [s * 96.0, 32.0], 7.5, BRACE);
                it.window(&front, [s * 64.0, 56.0], [38.0, 36.0], 2, None);
            }
        }
        _ => {
            for s in [-1.0, 1.0] {
                it.posts(&front, &[s * 92.0], post);
                it.beam(&front, [s * 36.0, 32.0], [s * 88.0, 32.0], 7.5, BRACE);
                it.window(&front, [s * 62.0, 56.0], [40.0, 36.0], 2, None);
                it.beam(&front, [s * 96.0, 90.0], [s * 118.0, 10.0], 7.5, BRACE);
            }
        }
    }
    it.slab(&front, [x - 34.0, 0.0, x + 34.0, 4.0], 13.0, STONE, EDGE);
    it.door(&front, x, [44.0, 72.0], door, false);
    // The hood: boards on two brackets, with rows of shingles.
    let at = |x: f64, z: f64, h: f64| front.at([x, z], h);
    let (a, b) = (x - 34.0, x + 34.0);
    it.out.edged(BOLD, |piece| {
        let (top, under) = (Paint('t', 0, 2), Paint('v', 0, 0));
        piece.quad(
            [
                at(a, 77.0, 24.0),
                at(b, 77.0, 24.0),
                at(b, 91.0, 0.0),
                at(a, 91.0, 0.0),
            ],
            top,
        );
        piece.quad(
            [
                at(a, 73.5, 24.0),
                at(b, 73.5, 24.0),
                at(b, 77.0, 24.0),
                at(a, 77.0, 24.0),
            ],
            WOOD,
        );
        piece.quad(
            [
                at(a, 87.0, 0.0),
                at(b, 87.0, 0.0),
                at(b, 73.5, 24.0),
                at(a, 73.5, 24.0),
            ],
            under,
        );
        for x in [a, b] {
            piece.quad(
                [
                    at(x, 87.0, 0.0),
                    at(x, 73.5, 24.0),
                    at(x, 77.0, 24.0),
                    at(x, 91.0, 0.0),
                ],
                WOOD,
            );
        }
    });
    it.out
        .line(&[at(a, 84.4, 12.0), at(b, 84.4, 12.0)], "v 1.1 fine");
    for x in [a + 4.0, b - 4.0] {
        it.beam(
            &Wall([x, 85.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            [2.0, 58.0],
            [19.0, 76.0],
            4.5,
            0.0,
        );
    }
    for on in it.sides() {
        it.posts(&on, &[-30.0, 30.0], post);
        it.window(&on, [0.0, 56.0], [28.0, 30.0], 1, None);
        for s in [-1.0, 1.0] {
            it.beam(&on, [s * (d - 6.0), 88.0], [s * 38.0, 10.0], 7.5, BRACE);
        }
    }
    let back = it.back();
    it.posts(&back, [&[-24.0, 20.0][..], &[-30.0, 30.0], &[0.0]][k], post);
    it.window(&back, [w * 0.62, 56.0], [26.0, 30.0], 1, None);
    it.hatch(&back, -w * 0.62, [32.0, 70.0], Paint('v', 0, 8));
    it.body(WALLS, wall, STONE)
}

/// Of bricks with corners of stone, wide windows under flat arches.
fn brick(it: &mut Floor, k: usize) -> Sheet {
    let door = [Paint('f', 4, 0), Paint('b', 0, -6), Paint('v', 0, 6)][k];
    let front = it.front();
    it.shaded(87.0, WALLS, Paint('t', -6, 2));
    it.round([0.0, 12.0], [1.6; 2], STONE, Some(EDGE));
    it.quoins();
    // The door to the left of the middle or in it, and the windows.
    let (x, windows): (f64, &[f64]) = [
        (-32.0, &[30.0][..]),
        (0.0, &[-59.0, 59.0][..]),
        (-22.0, &[-83.0, 36.0, 86.0][..]),
    ][k];
    it.slab(&front, [x - 33.0, 0.0, x + 33.0, 5.0], 13.0, STONE, EDGE);
    it.door(&front, x, [48.0, 80.0], door, true);
    let wide = [42.0, 36.0, 34.0][k];
    for &x in windows {
        let half = wide / 2.0;
        let head = [
            [x - half - 1.0, 65.0],
            [x + half + 1.0, 65.0],
            [x + half + 5.0, 75.0],
            [x - half - 5.0, 75.0],
        ];
        it.out.card(&front, &head, LIFT * 2.0, PALE, EDGE);
        it.window(&front, [x, 48.0], [wide, 36.0], 2, None);
    }
    let [w, d] = it.half();
    let [right, left] = it.sides();
    let back = it.back();
    for on in [&right, &left] {
        it.window(on, [-20.0, 52.0], [26.0, 30.0], 1, None);
    }
    it.window(&back, [-w * 0.42, 52.0], [26.0, 30.0], 1, None);
    it.hatch(&back, w * 0.36, [38.0, 70.0], Paint('v', 0, 8));
    // A few bricks where nothing hides them: under the windows in front.
    let under: Vec<P> = windows
        .iter()
        .flat_map(|x| [[x - 16.0, 21.0], [x + 3.0, 15.0]])
        .collect();
    bricks(it, &front, &under);
    bricks(
        it,
        &back,
        &[[-w * 0.05, 60.0], [-w * 0.6, 24.0], [0.0, 30.0]],
    );
    for on in [&right, &left] {
        bricks(
            it,
            on,
            &[[d * 0.2, 66.0], [d * 0.45, 34.0], [-d * 0.6, 24.0]],
        );
    }
    it.body(WALLS, Paint('T', -6, 4), STONE)
}

/// Single bricks by their left feet: the foot of each, and the joint at its end.
fn bricks(it: &mut Floor, on: &Wall, places: &[P]) {
    for place in places {
        let [x, z] = place.map(|v| v + it.hand.0.range(-2.0, 2.0));
        it.out.line(
            &on.all(&[[x, z], [x + 13.0, z + 0.4], [x + 13.4, z + 6.0]], 0.3),
            "r 1.5 fine",
        );
    }
}

const PANEL: P = [9.0, 77.0];

/// Big crossed braces between shuttered windows.
fn crossed(it: &mut Floor, k: usize) {
    let (wall, shade) = TONES[0];
    it.out.0.extend(it.body(HIGH, wall, Paint('v', 0, 0)).0);
    it.timbers(HIGH, HIGH, shade);
    let shut = [Paint('f', 0, 0), Paint('r', 0, -2), Paint('b', 0, -4)][k];
    let front = it.front();
    let (windows, posts, crosses): (P, &[f64], &[P]) = [
        ([44.0, 28.0], &[-16.0, 16.0][..], &[[0.0, 13.0]][..]),
        ([63.0, 34.0], &[-31.0, 31.0][..], &[[0.0, 28.0]][..]),
        (
            [58.0, 34.0],
            &[-26.0, 26.0, -90.0, 90.0][..],
            &[[0.0, 22.0], [-106.0, 12.0], [106.0, 12.0]][..],
        ),
    ][k];
    for &[x, w] in crosses {
        it.cross(&front, [x, 43.0], [w, 34.0]);
    }
    it.posts(&front, posts, PANEL);
    for s in [-1.0, 1.0] {
        it.window(
            &front,
            [s * windows[0], 41.0],
            [windows[1], 38.0],
            2,
            Some(shut),
        );
    }
    for on in it.sides() {
        it.cross(&on, [-56.0, 43.0], [26.0, 34.0]);
        it.beam(&on, [80.0, 76.0], [34.0, 10.0], 7.5, BRACE);
        it.posts(&on, &[-28.0, 28.0], PANEL);
        it.window(&on, [0.0, 41.0], [28.0, 32.0], 1, None);
    }
    plain_back(it, k, 0.36);
}

/// Where the back of an upper floor has its window, clear of the roof of a wing:
/// to one side in a narrow house, whose wing is in its middle, and in the middle of
/// a wider one, whose wing is to one side.
const BEHIND: [f64; 3] = [50.0, 0.0, 0.0];

/// The back of an upper floor: a post on each side at a part of its half, a brace
/// at each end that has no window, and the window.
fn plain_back(it: &mut Floor, k: usize, post: f64) {
    let (back, [w, _]) = (it.back(), it.half());
    for s in [-1.0, 1.0] {
        if s < 0.0 || k > 0 {
            it.beam(
                &back,
                [s * (w - 8.0), 74.0],
                [s * w * 0.58, 10.0],
                7.5,
                BRACE,
            );
        }
    }
    it.posts(&back, &[-post * w, post * w], PANEL);
    it.window(&back, [BEHIND[k], 41.0], [28.0, 32.0], 1, None);
}

/// Upright studs close to each other, and a low band of windows.
fn studded(it: &mut Floor, k: usize) {
    let (wall, shade) = TONES[1];
    it.out.0.extend(it.body(HIGH, wall, Paint('v', 0, 0)).0);
    it.timbers(HIGH, HIGH, shade);
    let front = it.front();
    let [w, d] = it.half();
    let evenly = |half: f64, many: usize| -> Vec<f64> {
        (1..many)
            .map(|n| (n as f64 / many as f64 * 2.0 - 1.0) * (half - 3.0))
            .collect()
    };
    it.posts(&front, &evenly(w, [6, 8, 10][k]), PANEL);
    it.window(
        &front,
        [0.0, 36.0],
        [[80.0, 106.0, 158.0][k], 32.0],
        [4, 5, 7][k],
        None,
    );
    for on in it.sides() {
        it.posts(&on, &evenly(d, 6), PANEL);
        it.window(&on, [0.0, 38.0], [36.0, 30.0], 2, None);
    }
    let back = it.back();
    it.posts(&back, &evenly(w, [4, 5, 6][k]), PANEL);
    it.window(&back, [BEHIND[k], 40.0], [28.0, 30.0], 1, None);
}

/// Bent braces that make arches, and windows in the middle.
fn arched(it: &mut Floor, k: usize) {
    let (wall, shade) = TONES[2];
    it.out.0.extend(it.body(HIGH, wall, Paint('v', 0, 0)).0);
    it.timbers(HIGH, HIGH, shade);
    let front = it.front();
    let shut = if k == 1 {
        Paint('l', 0, -6)
    } else {
        Paint('r', 0, -4)
    };
    let [w, d] = it.half();
    let post = [30.0, 40.0, 58.0][k];
    for s in [-1.0, 1.0] {
        it.bent(&front, [s * (w - 9.0), 12.0], [s * post, 70.0], 8.0);
        if k > 0 {
            it.bent(&front, [s * (post + 5.0), 12.0], [s * (w - 6.0), 70.0], 8.0);
        }
    }
    it.posts(&front, &[-post, post], PANEL);
    match k {
        2 => {
            for s in [-1.0, 1.0] {
                it.window(&front, [s * 28.0, 41.0], [32.0, 38.0], 2, Some(shut));
            }
        }
        _ => it.window(
            &front,
            [0.0, 41.0],
            [[34.0, 46.0][k], 40.0],
            2 + k,
            (k == 1).then_some(shut),
        ),
    }
    for on in it.sides() {
        for s in [-1.0, 1.0] {
            it.bent(&on, [s * (d - 9.0), 12.0], [s * 26.0, 70.0], 8.0);
        }
        it.posts(&on, &[-26.0, 26.0], PANEL);
        it.window(&on, [0.0, 41.0], [28.0, 32.0], 1, None);
    }
    plain_back(it, k, 0.24);
}

/// Square panels, with lozenges below the windows.
fn squared(it: &mut Floor, k: usize) {
    let (wall, shade) = TONES[0];
    it.out.0.extend(it.body(HIGH, wall, Paint('v', 0, 0)).0);
    it.timbers(HIGH, HIGH, shade);
    let front = it.front();
    let [w, d] = it.half();
    let many = 4 + k;
    let wide = (w - 8.0) * 2.0 / many as f64;
    let at = |n: f64| 8.0 - w + wide * n;
    let posts: Vec<f64> = (1..many).map(|n| at(n as f64)).collect();
    it.posts(&front, &posts, PANEL);
    it.beam(&front, [-w + 6.0, 36.0], [w - 6.0, 36.0], 7.5, RAIL - 0.4);
    for n in 0..many {
        let x = at(n as f64 + 0.5);
        for (half, up, lift, paint) in [(wide * 0.4, 11.0, 1.2, WOOD), (wide * 0.2, 5.0, 1.9, wall)]
        {
            let points = it.hand.shaken(
                &[
                    [x - half, 21.0],
                    [x, 21.0 - up],
                    [x + half, 21.0],
                    [x, 21.0 + up],
                ],
                0.5,
            );
            it.out.card(
                &front,
                &points,
                lift,
                paint,
                if up > 6.0 { EDGE } else { MARK },
            );
        }
    }
    let windows: &[usize] = [&[1, 2][..], &[1, 3][..], &[0, 2, 3, 5][..]][k];
    for &n in windows {
        it.window(
            &front,
            [at(n as f64 + 0.5), 57.5],
            [wide - 7.0, 32.0],
            2,
            None,
        );
    }
    for on in it.sides() {
        it.posts(&on, &[-45.0, 0.0, 45.0], PANEL);
        it.beam(&on, [6.0 - d, 36.0], [d - 6.0, 36.0], 7.5, RAIL - 0.4);
        it.window(&on, [22.5, 57.5], [30.0, 30.0], 1, None);
    }
    let back = it.back();
    it.posts(&back, &[-w * 0.33, w * 0.33], PANEL);
    it.beam(&back, [6.0 - w, 36.0], [w - 6.0, 36.0], 7.5, RAIL - 0.4);
    it.window(&back, [BEHIND[k], 60.0], [30.0, 30.0], 1, None);
}

/// Hung with tiles, or with upright boards, and small windows.
fn hung(it: &mut Floor, k: usize) {
    let tiled = k == 1;
    let wash = [BOARDS, Paint('r', -2, 1), BOARDS][k];
    it.out.0.extend(it.body(HIGH, wash, Paint('v', 0, 0)).0);
    // It stands out at its foot, for the rain to drip off.
    it.round([0.0, 13.0], [LIFT * RAIL + 1.6, 0.4], wash, Some(EDGE));
    it.round([HIGH - 9.0, HIGH], [LIFT * RAIL; 2], WOOD, Some(EDGE));
    let [w, d] = it.half();
    let [right, left] = it.sides();
    let windows: [&[f64]; 3] = [&[-0.42, 0.42], &[-0.5, 0.5], &[-0.6, 0.0, 0.6]];
    let faces: [(Wall, f64, &[f64]); 4] = [
        (it.front(), w, windows[k]),
        (right, d, &[0.0]),
        (left, d, &[0.0]),
        (it.back(), w, &[BEHIND[k] / w]),
    ];
    for (n, (on, half, windows)) in faces.into_iter().enumerate() {
        let size = [30.0, 34.0];
        let windows: Vec<f64> = windows.iter().map(|x| x * half).collect();
        // What a window hides is not drawn.
        let hid = |x: f64, z: f64| {
            (z - 42.0).abs() < size[1] / 2.0
                && windows.iter().any(|w| (x - w).abs() < size[0] / 2.0 - 2.0)
        };
        if tiled {
            rows(it, &on, half, hid);
        } else {
            let many = (half / 8.5).round();
            for n in 1..many as usize {
                let x = (n as f64 / many * 2.0 - 1.0) * half + it.hand.0.range(-1.0, 1.0);
                it.out
                    .line(&on.all(&[[x, 13.0], [x + 0.6, 75.0]], 0.3), "v 1.1 fine");
            }
        }
        for x in windows {
            it.window(&on, [x, 42.0], size, if n == 0 { 2 } else { 1 }, None);
        }
    }
}

/// The feet of three rows of tiles on a wall.
fn rows(it: &mut Floor, on: &Wall, half: f64, hid: impl Fn(f64, f64) -> bool) {
    let many = (half * 2.0 / 25.0).round();
    let wide = half * 2.0 / many;
    for (row, z) in [19.0, 39.0, 59.0].into_iter().enumerate() {
        let odd = (row % 2) as f64 * 0.5;
        for n in 0..many as usize {
            let x = -half + wide * (n as f64 + odd);
            if hid(x + wide / 2.0, z) || x + wide > half + 1.0 {
                continue;
            }
            let low = z + it.hand.0.range(-1.0, 1.0);
            let foot = [
                [x, z + 5.0],
                [x + wide * 0.25, low],
                [x + wide * 0.75, low],
                [x + wide, z + 5.0],
            ];
            if row < 2 && it.hand.0.f() < 0.16 {
                let [a, b, c, d] = foot;
                let whole = [a, b, c, d, [d[0], z + 20.0], [a[0], z + 20.0]];
                it.out
                    .plain(|piece| piece.fan(&on.all(&whole, 0.5), Paint('r', 0, -6)));
            }
            it.out.line(&on.all(&foot, 0.5), "u 1.1 fine");
        }
    }
}

/// Plain plaster with no timbers, and a painted vine under its shuttered windows.
fn painted(it: &mut Floor, k: usize) {
    let (wall, shade) = TONES[0];
    let shut = [Paint('l', 4, -8), Paint('b', 0, -6), Paint('f', 0, 0)][k];
    it.out.0.extend(it.body(HIGH, wall, Paint('v', 0, 0)).0);
    it.shaded(HIGH - 19.0, HIGH, shade);
    let rail = [LIFT * RAIL; 2];
    it.round([0.0, 7.0], rail, WOOD, Some(EDGE));
    it.round([HIGH - 9.0, HIGH], rail, Paint('w', 0, 2), Some(EDGE));
    let front = it.front();
    let [w, d] = it.half();
    vine(it, &front, w - 7.0, [3, 4, 5][k]);
    let windows: &[f64] = [&[-36.0, 36.0][..], &[-50.0, 50.0], &[-82.0, 0.0, 82.0]][k];
    for &x in windows {
        it.window(&front, [x, 46.0], [32.0, 34.0], 2, Some(shut));
    }
    for on in it.sides() {
        it.window(&on, [0.0, 43.0], [28.0, 32.0], 1, None);
        it.worn(&on, d, "M 0.9 fine");
    }
    let back = it.back();
    it.window(&back, [BEHIND[k], 43.0], [28.0, 32.0], 1, None);
    it.worn(&back, w, "M 0.9 fine");
}

/// A stem that goes up and down along a wall's foot, with a leaf in each bend.
fn vine(it: &mut Floor, on: &Wall, half: f64, waves: usize) {
    let (mid, high) = (15.5, 3.0);
    let many = waves * 8;
    let at = |t: f64| {
        let turn = t * waves as f64 * std::f64::consts::TAU;
        [(t * 2.0 - 1.0) * half, mid + high * turn.sin()]
    };
    let stem: Vec<P> = (0..=many).map(|n| at(n as f64 / many as f64)).collect();
    it.out.line(&on.all(&stem, 0.5), "f 1.6 fine");
    for n in 0..waves * 2 {
        let [x, z] = at((n as f64 + 0.5) / (waves * 2) as f64);
        let way = if n % 2 == 0 { -1.0 } else { 1.0 };
        let paint = Paint(if n % 2 == 0 { 'r' } else { 'g' }, 0, 0);
        let leaf = [
            [x, z],
            [x + 4.5, z + way * 3.0],
            [x, z + way * 6.5],
            [x - 4.5, z + way * 3.0],
        ];
        it.out.plain(|piece| piece.fan(&on.all(&leaf, 0.6), paint));
    }
}
