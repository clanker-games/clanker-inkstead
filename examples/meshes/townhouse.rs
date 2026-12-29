//! The townhouse: a merchant's house, narrow and tall. Its three storeys jut each
//! over the last, and its roof lies between two gables that go up in steps.

use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "townhouse";

/// Rose, which no plain house has, and the grey-green of its door and shutters.
const WALL: Paint = Paint('T', -8, 17);
const SHADE: Paint = Paint('T', -8, 11);
const GREEN: Paint = Paint('2', 75, -2);
const COPING: Paint = Paint('P', 0, 0);

/// Where the storeys begin and the last one ends.
const FLOORS: [f64; 4] = [0.0, 102.0, 188.0, 264.0];
const HALF: f64 = 72.0;
/// The gables' two faces, as far from the middle at the back as at the front.
const GABLE: P = [94.0, 104.0];
/// How far from the middle each step begins, the last of them the top's, and how
/// far the first one's foot is under the top of the wall.
const STEPS: [f64; 4] = [84.0, 62.0, 40.0, 18.0];
const FOOT: f64 = 16.0;
const LEAN: P = [0.03, 0.018];

/// A roof of two slopes about the origin, its ridge along x, or along y if turned.
pub struct Saddle {
    pub turned: bool,
    /// The top of the walls, and half the way between them.
    pub z: f64,
    pub half: f64,
    pub eave: f64,
    pub pitch: f64,
    pub thick: f64,
    /// Half the length of the ridge.
    pub long: f64,
}

impl Saddle {
    pub fn place(&self, a: f64, b: f64, z: f64) -> V {
        if self.turned { [b, a, z] } else { [a, b, z] }
    }
    /// Where strip `k` begins along the ridge.
    pub fn step(&self, k: usize) -> f64 {
        self.long * (k as f64 / STRIPS as f64 * 2.0 - 1.0)
    }
    /// A place on the slope `s`: how far along the ridge, how far up from the eave,
    /// from 0 to 1, and how far over it. It sags as the roof of a plain house does.
    pub fn at(&self, s: f64, a: f64, t: f64, h: f64) -> V {
        let k = (a + self.long) / (2.0 * self.long) * STRIPS as f64;
        let low = k.floor().clamp(0.0, STRIPS as f64 - 1.0);
        let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
        let u = k - low;
        let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
        let out = unit([0.0, self.pitch, 1.0]);
        let b = (self.half + self.eave) * (1.0 - t);
        let z = self.z + self.thick * 1.6 + (self.half - b) * self.pitch - sag;
        if h < 0.0 && t == 1.0 {
            return self.place(a, 0.0, z + h / out[2]);
        }
        self.place(a, s * (b + out[1] * h), z + out[2] * h)
    }
    /// How far up its slope the roof is over a place `b` from the ridge.
    pub fn up(&self, b: f64) -> f64 {
        1.0 - b.abs() / (self.half + self.eave)
    }
    /// The line where a shaft with its middle at `[a, b]` comes out of the roof, which
    /// has no edge there: over the slates, and bent where a strip begins or the ridge is.
    pub fn foot(&self, out: &mut Sheet, [a, b]: P, [w, d]: P) {
        let on = |a: f64, b: f64, h: f64| self.at(b.signum(), a, self.up(b), h);
        let within = |mid: f64, half: f64, bends: &[f64]| {
            let mut all = vec![mid - half, mid + half];
            all.extend(bends.iter().filter(|k| (*k - mid).abs() < half));
            all.sort_by(f64::total_cmp);
            all
        };
        let strips: Vec<f64> = (1..STRIPS).map(|k| self.step(k)).collect();
        for s in [-1.0, 1.0] {
            let along = within(a, w, &strips);
            out.line(
                &along
                    .iter()
                    .map(|&a| on(a, b + s * d, OVER + 0.2))
                    .collect::<Vec<V>>(),
                JOINT,
            );
            // Up the slope it is seen from its side: it lies on the shaft, down on the roof.
            let across = within(b, d, &[0.0]);
            out.line(
                &across
                    .iter()
                    .map(|&b| on(a + s * (w + 0.4), b, 0.4))
                    .collect::<Vec<V>>(),
                JOINT,
            );
        }
    }
    pub fn length(&self) -> f64 {
        (self.half + self.eave) * self.pitch.hypot(1.0)
    }
    pub fn boards(&self, out: &mut Sheet, wash: char, end: Paint) {
        out.edged(BOLD, |piece| {
            for s in [-1.0, 1.0] {
                for k in 0..STRIPS {
                    // The far slope is the near one half round, triangle by triangle.
                    let (p, q) = if s == FRONT {
                        (self.step(k), self.step(k + 1))
                    } else {
                        (self.step(STRIPS - k), self.step(STRIPS - k - 1))
                    };
                    let strip = |t: f64, u: f64, h: f64, i: f64| {
                        [(p, t, h), (q, t, h), (q, u, i), (p, u, i)]
                            .map(|(a, t, h)| self.at(s, a, t, h))
                    };
                    piece.quad(strip(0.0, 1.0, 0.0, 0.0), Paint(wash, 0, 0));
                    piece.quad(strip(0.0, 0.0, 0.0, -self.thick), Paint(wash, 0, -12));
                    piece.quad(strip(0.0, 1.0, -self.thick, -self.thick), Paint('u', 0, 0));
                }
                for a in [-self.long, self.long] {
                    let rim = [
                        (0.0, 0.0),
                        (1.0, 0.0),
                        (1.0, -self.thick),
                        (0.0, -self.thick),
                    ];
                    piece.quad(rim.map(|(t, h)| self.at(s, a, t, h)), end);
                }
            }
        });
    }
}

/// Moves what stands under `top` as a crooked house does, and what is over it as one,
/// with the roof's middle over the origin.
pub fn lean(top: f64, [lx, ly]: P) -> impl Fn(V) -> V {
    move |[x, y, z]| {
        let low = z.min(top);
        let floor = x * ly * 4.0 * low * (top - low) / (top * top);
        [
            x + (low - top) * lx + y * ly * 0.8,
            y + (low - top) * ly * 0.6,
            z + floor,
        ]
    }
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(7 * 7919));
    let [_, z1, z2, z3] = FLOORS;
    let roof = Saddle {
        turned: true,
        z: z3,
        half: HALF,
        eave: 10.0,
        pitch: 1.6,
        thick: 6.0,
        long: GABLE[0] + 2.0,
    };

    // Each storey: half its width, its back, its front, its foot and its top.
    let storeys = [
        (HALF - 6.0, -88.0, 82.0, 0.0, z1 + 4.0),
        (HALF - 3.0, -93.0, 92.0, z1, z2 + 4.0),
        (HALF, -98.0, 101.0, z2, z3),
    ];
    for (k, &(w, y0, y1, low, high)) in storeys.iter().enumerate() {
        let (sheet, wall, floor) = if k == 0 {
            (&mut it.base, Paint('s', 0, 2), Paint('s', 0, 2))
        } else {
            (&mut it.rest, WALL, Paint('v', 0, 0))
        };
        sheet.edged(BOLD, |piece| {
            piece.walls([-w, y0, low], [w, y1, high], wall);
            piece.level([-w, y0, low], [w, y1, low], low, floor);
        });
    }

    ground_floor(&mut it.rest, &mut hand, storeys[0]);
    for (k, &(w, y0, y1, low, _)) in storeys.iter().enumerate().skip(1) {
        // The gables come down over the top of the last storey.
        let high = FLOORS[k + 1] - low;
        let ends = if k == 2 { high - FOOT } else { high };
        let (mid, deep) = ((y0 + y1) / 2.0, (y1 - y0) / 2.0);
        let front = Wall([0.0, y1, low], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let back = Wall([0.0, y0, low], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
        joists(&mut it.rest, &front, w);
        if k == 1 {
            storey(
                &mut it.rest,
                &mut hand,
                &front,
                [w, ends],
                &[-0.955, 0.955],
                &[],
            );
            for x in [-0.42, 0.42] {
                let at = [w * x, 45.0];
                hand.window(&mut it.rest, &front, at, [48.0, 44.0], None, true);
            }
        } else {
            let posts = [-0.955, -0.32, 0.32, 0.955];
            storey(
                &mut it.rest,
                &mut hand,
                &front,
                [w, ends],
                &posts,
                &[-0.64, 0.64],
            );
            hand.window(&mut it.rest, &front, [0.0, 32.0], [36.0, 34.0], None, true);
        }
        if k == 2 {
            let loft = Wall([0.0, -GABLE[1], z3], back.1, back.2);
            hand.window(&mut it.rest, &loft, [0.0, 46.0], [30.0, 34.0], None, false);
        }
        storey(
            &mut it.rest,
            &mut hand,
            &back,
            [w, ends],
            &[-0.955, 0.0, 0.955],
            &[-0.48],
        );
        hand.window(
            &mut it.rest,
            &back,
            [w * 0.46, ends * 0.52],
            [32.0, 30.0],
            None,
            false,
        );
        for s in [-1.0, 1.0] {
            let side = Wall([s * w, mid, low], [0.0, 1.0, 0.0], [s, 0.0, 0.0]);
            if k == 2 {
                // The painted shade under the eave.
                let shade = side.all(&rect(-deep, high - 24.0, deep, high), 0.7);
                it.rest.plain(|piece| piece.fan(&shade, SHADE));
            }
            let posts = [-0.955, -0.33, 0.33, 0.955];
            storey(
                &mut it.rest,
                &mut hand,
                &side,
                [deep, high],
                &posts,
                &[-0.64, 0.64],
            );
            hand.window(
                &mut it.rest,
                &side,
                [0.0, high * 0.47],
                [38.0, 32.0],
                None,
                false,
            );
        }
    }

    for s in [-1.0, 1.0] {
        gable(&mut it.rest, &roof, s);
    }
    hoist(&mut it.rest, &mut hand);
    chimney(&mut it, &roof, [-34.0, 30.0], 400.0);

    let mut top = Sheet::default();
    roof.boards(&mut top, 'l', Paint('w', 0, 5));
    let slope = |s: f64, a: f64, t: f64, h: f64| roof.at(s, a, t, h);
    let ends = (1.0 - GABLE[0], GABLE[0] - 1.0);
    slates(&mut it.skin, &mut hand.0, &slope, ends, roof.length());
    // A roof is moved as one, so that what lies on one slope lies on the other.
    let bent = lean(z3, LEAN);
    it.base.moved(&bent);
    it.rest.moved(&bent);
    for sheet in [&mut it.skin, &mut top] {
        sheet.moved(|[x, y, z]| {
            let [x, y, _] = bent([x, y, z3]);
            [x, y, z]
        });
    }
    it.rest.0.append(&mut top.0);
    it
}

/// The door, the windows and the shade under the floor that juts over them.
fn ground_floor(out: &mut Sheet, hand: &mut Hand, (w, y0, y1, _, _): (f64, f64, f64, f64, f64)) {
    let z = FLOORS[1];
    let kind = Kind {
        door: GREEN,
        ..KINDS[1]
    };
    let front = Wall([0.0, y1, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let under = front.all(&rect(0.5 - w, z - 13.0, w - 0.5, z), 0.7);
    out.plain(|piece| piece.fan(&under, Paint('3', 0, 0)));
    hand.door(out, &front, -31.0, [46.0, 78.0], &kind);
    hand.window(
        out,
        &front,
        [31.0, z * 0.5],
        [36.0, 38.0],
        Some(GREEN),
        true,
    );
    let (mid, deep) = ((y0 + y1) / 2.0, (y1 - y0) / 2.0);
    for (place, along, way, half) in [
        ([w, mid, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], deep),
        ([-w, mid, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], deep),
        ([0.0, y0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], w),
    ] {
        let on = Wall(place, along, way);
        hand.window(out, &on, [-half * 0.3, z * 0.52], [32.0, 32.0], None, false);
        for k in 0..5 {
            let y = 10.0 + f64::from(k) * 15.0;
            let l = hand.0.range(8.0, 21.0);
            let ends = [[half - 2.0, y], [half - 2.0 - l, y - l * 0.4]];
            out.line(&on.all(&ends, 0.3), "2 0.9 fine");
        }
    }
}

/// The ends of the joists that carry a floor which juts, on the wall over them.
fn joists(out: &mut Sheet, on: &Wall, w: f64) {
    out.card(on, &rect(-w, -4.0, w, 5.0), 0.5, Paint('u', 0, 0), EDGE);
    for k in 0..5 {
        let x = w * ((f64::from(k) + 0.5) / 2.5 - 1.0);
        let end = on.all(&rect(x - 5.0, -2.8, x + 5.0, 3.8), 1.1);
        out.plain(|piece| piece.fan(&end, Paint('w', 0, 4)));
    }
}

/// The timbers of one wall of a storey: posts, rails, and a brace in the bays given.
fn storey(
    out: &mut Sheet,
    hand: &mut Hand,
    on: &Wall,
    [half, high]: P,
    posts: &[f64],
    braced: &[f64],
) {
    let (sole, plate) = (9.0, high - 4.0);
    for &x in braced {
        let s = if x < 0.0 { 1.0 } else { -1.0 };
        let (a, b) = (
            [(x - s * 0.24) * half, sole],
            [(x + s * 0.24) * half, plate],
        );
        hand.beam(out, on, a, b, 7.0, 0.9);
    }
    for &x in posts {
        hand.beam(out, on, [x * half, sole], [x * half, plate], 8.5, 1.8);
    }
    hand.beam(out, on, [-half, sole], [half, sole], 8.5, 2.7);
    hand.beam(out, on, [-half, plate], [half, plate], 8.5, 2.7);
}

/// The gable at one end of the roof: a wall that goes up over the slates in steps,
/// each with a pale stone laid on it.
fn gable(out: &mut Sheet, roof: &Saddle, s: f64) {
    let tops = [STEPS[1], STEPS[2], STEPS[3], 0.0]
        .map(|b| roof.at(1.0, roof.long, roof.up(b), 0.0)[2] + 8.0);
    // From the foot on the right round the steps to the foot on the left.
    let mut right = vec![[STEPS[0], roof.z - FOOT]];
    for (k, &top) in tops.iter().enumerate() {
        right.push([STEPS[k], top]);
        if let Some(&next) = STEPS.get(k + 1) {
            right.push([next, top]);
        }
    }
    let mut rim = right.clone();
    rim.extend(right.iter().rev().map(|p| [-p[0], p[1]]));
    let at = |p: P, y: f64| [p[0], s * y, p[1]];
    out.edged(BOLD, |piece| {
        for y in GABLE {
            for (k, &top) in tops.iter().enumerate() {
                let low = if k == 0 { roof.z - FOOT } else { tops[k - 1] };
                // It has the corners of the step over it, or a line would run between.
                let next = STEPS.get(k + 1).map_or(0.0, |b| *b);
                let mut course = rect(-STEPS[k], low, STEPS[k], top).to_vec();
                if next > 0.0 {
                    course.splice(3..3, [[next, top], [-next, top]]);
                }
                let course: Vec<V> = course.iter().map(|&p| at(p, y)).collect();
                piece.fan(&course, WALL);
            }
        }
        for k in 0..rim.len() {
            let (p, q) = (rim[k], rim[(k + 1) % rim.len()]);
            piece.quad(
                [
                    at(p, GABLE[0]),
                    at(q, GABLE[0]),
                    at(q, GABLE[1]),
                    at(p, GABLE[1]),
                ],
                WALL,
            );
        }
    });
    for (k, &top) in tops.iter().enumerate() {
        let inner = STEPS.get(k + 1).map_or(-STEPS[k] - 3.0, |b| *b);
        for side in [-1.0, 1.0] {
            let (a, b) = (side * (STEPS[k] + 3.0), side * inner);
            let (y0, y1) = (s * (GABLE[0] - 2.0), s * (GABLE[1] + 2.0));
            if side > 0.0 || k + 1 < STEPS.len() {
                out.edged(EDGE, |piece| {
                    piece.cuboid(
                        [a.min(b), y0.min(y1), top - 1.0],
                        [a.max(b), y0.max(y1), top + 5.0],
                        COPING,
                    )
                });
            }
        }
    }
    // The course of stone it stands on, out over the storey under it.
    out.edged(EDGE, |piece| {
        let (y0, y1) = (s * (GABLE[0] + 1.0), s * (GABLE[1] + 3.0));
        let (w, z) = (STEPS[0] + 2.0, roof.z - FOOT);
        piece.cuboid([-w, y0.min(y1), z - 1.0], [w, y0.max(y1), z + 5.0], COPING);
    });
    // Where the slates end against it.
    for side in [-1.0, 1.0] {
        let foot = [0.0, 1.0].map(|t| roof.at(side, s * (GABLE[0] - 0.4), t, OVER + 0.2));
        out.line(&foot, JOINT);
    }
}

/// Points round a middle, the first of them half a step on from the right.
pub fn ring([x, y]: P, r: f64, many: u32) -> Vec<P> {
    let turn = std::f64::consts::TAU / f64::from(many);
    (0..many)
        .map(|k| (f64::from(k) + 0.5) * turn)
        .map(|a| [x + r * a.cos(), y + r * a.sin()])
        .collect()
}

/// The loft's open hatch, the beam over it that wares are drawn up by, and a small
/// round light over both.
fn hoist(out: &mut Sheet, hand: &mut Hand) {
    let on = Wall([0.0, GABLE[1], FLOORS[3]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let hatch = hand.shaken(&rect(-18.0, 2.0, 18.0, 53.0), 0.6);
    out.card(&on, &hatch, 1.4, Paint('w', 0, 0), EDGE);
    out.card(
        &on,
        &rect(-14.0, 5.0, 14.0, 49.0),
        2.2,
        Paint('u', 0, -4),
        EDGE,
    );
    for s in [-1.0, 1.0] {
        let (a, b): (f64, f64) = (s * 19.0, s * 34.0);
        let leaf = hand.shaken(&rect(a.min(b), 4.0, a.max(b), 51.0), 0.8);
        out.card(&on, &leaf, 2.2, GREEN, EDGE);
        for z in [14.0, 41.0] {
            out.line(&on.all(&[[a, z], [b, z]], 2.2), MARK);
        }
    }
    out.card(&on, &ring([0.0, 92.0], 11.0, 8), 1.4, COPING, EDGE);
    out.card(&on, &ring([0.0, 92.0], 7.0, 8), 2.2, Paint('B', 0, 0), MARK);
    let z = FLOORS[3] + 66.0;
    let end = GABLE[1] + 16.0;
    out.edged(EDGE, |piece| {
        piece.cuboid(
            [-4.5, GABLE[1] - 3.0, z],
            [4.5, end, z + 9.0],
            Paint('w', 0, 0),
        )
    });
    let mut root = on.all(&rect(-4.5, 66.0, 4.5, 75.0), 0.4);
    root.push(root[0]);
    out.line(&root, JOINT);
    let y = end - 6.0;
    out.line(&[[0.0, y, z], [0.0, y, z - 24.0]], "I 1.6");
    out.edged(EDGE, |piece| {
        let (a, b) = ([-9.0, y - 6.0, z - 40.0], [9.0, y + 6.0, z - 24.0]);
        piece.cuboid(a, b, Paint('h', 0, 0));
    });
    let cord = [
        [0.0, y, z - 23.8],
        [0.0, y + 6.2, z - 23.8],
        [0.0, y + 6.2, z - 40.0],
    ];
    out.line(&cord, MARK);
}

/// A chimney through the slope that its place `[a, b]` is over, `a` along the ridge.
fn chimney(it: &mut House, roof: &Saddle, [a, b]: P, top: f64) {
    let (cw, cd) = (14.0, 12.0);
    let under = roof.at(1.0, a, roof.up(b.abs() + cd), 0.0)[2] - 12.0;
    // It ends within its cap, or its rim would lie in the cap's top and break there.
    it.base.edged(BOLD, |piece| {
        let (p, q) = (
            roof.place(a - cw, b - cd, under),
            roof.place(a + cw, b + cd, top - 4.0),
        );
        piece.walls(p, q, Paint('s', -10, -4));
    });
    roof.foot(&mut it.base, [a, b], [cw, cd]);
    let rim = |more: f64, z: f64| {
        let corner = |s: f64| roof.place(a + s * (cw + more), b + s * (cd + more), z);
        (corner(-1.0), corner(1.0))
    };
    let (p, q) = (rim(3.5, top - 8.0).0, rim(3.5, top).1);
    it.rest
        .edged(EDGE, |piece| piece.cuboid(p, q, Paint('4', 0, 0)));
    let (p, q) = rim(-3.0, top);
    it.rest
        .edged(EDGE, |piece| piece.level(p, q, top + 0.5, Paint('I', 0, 0)));
}
