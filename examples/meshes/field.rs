//! The field of the windmill: strips of wheat, of shoots and of turned earth side by
//! side, one of them reaped with its sheaves standing, and a wattle fence round it with
//! a gap in the middle of its front, where the mill is.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "field";

/// The fence, half of it each way, and half of the gap in its front.
const FENCE: P = [194.0, 144.0];
const GAP: f64 = 36.0;
/// The ground of it, the way in on that, and the foot of the strips.
const GROUND: f64 = 0.6;
const WAY: f64 = 1.0;
const FOOT: f64 = 1.3;
/// Where the strips begin and end: before them is grass, for the plough to turn on.
const FAR: f64 = -134.0;
const NEAR: f64 = 108.0;
/// The steps a strip bends in.
const STEPS: usize = 4;

/// The lines of the strips are of their own colors and pale far off, where so many of
/// them in ink would be a black patch.
const RIM: Nib = "v 1.2 fine";
const EAR: Nib = "v 1 fine";
const SHOOT: Nib = "e 1.2 fine";
const FURROW: Nib = "u 1.1 fine";
const STUBBLE: Nib = "j 1.1 fine";

const WHEAT: Paint = Paint('h', -2, -1);
const STRAW: Paint = Paint('k', 0, 4);
const EARTH: Paint = Paint('w', 6, 8);
const GREEN: Paint = Paint('g', -14, 4);
const WORN: Paint = Paint('M', 0, 0);

#[derive(Clone, Copy, PartialEq)]
enum Crop {
    Wheat,
    Earth,
    Shoots,
    Reaped,
}

/// The strips from the left, and how wide each is.
const STRIPS: [(Crop, f64); 8] = [
    (Crop::Wheat, 45.0),
    (Crop::Earth, 35.0),
    (Crop::Shoots, 37.0),
    (Crop::Reaped, 64.0),
    (Crop::Wheat, 47.0),
    (Crop::Shoots, 35.0),
    (Crop::Earth, 33.0),
    (Crop::Wheat, 42.0),
];
const BETWEEN: f64 = 3.5;

/// How far a strip is out of the straight: a team of oxen begins to turn before the end
/// of a furrow, which gave the old strips their long S.
fn bend(y: f64) -> f64 {
    -6.0 * ((y - 5.0) / 250.0 * TAU * 0.8).sin()
}

/// A strip of the field: its middle, half its width, and how high its crown is over its
/// foot and its sides.
struct Strip {
    mid: f64,
    half: f64,
    side: f64,
    crown: f64,
}

impl Strip {
    /// A place on top of it, `u` across from -1 to 1 and `t` along from its far end.
    fn top(&self, u: f64, t: f64, over: f64) -> V {
        // On the flat pieces it is made of, and not on the bend they follow.
        let y = |t: f64| FAR + (NEAR - FAR) * t;
        let k = (t * STEPS as f64).floor().min(STEPS as f64 - 1.0);
        let [a, b] = [k, k + 1.0].map(|k| bend(y(k / STEPS as f64)));
        let x = self.mid + a + (b - a) * (t * STEPS as f64 - k) + self.half * u;
        [x, y(t), FOOT + self.side + (self.crown - self.side) * (1.0 - u.abs()) + over]
    }

    /// Its middle at a place along it.
    fn middle(&self, y: f64) -> f64 {
        self.top(0.0, (y - FAR) / (NEAR - FAR), 0.0)[0]
    }

    fn body(&self, out: &mut Sheet, paint: Paint) {
        out.edged(RIM, |piece| {
            let at = |u: f64, k: usize| self.top(u, k as f64 / STEPS as f64, 0.0);
            let low = |[x, y, _]: V| [x, y, FOOT];
            for k in 0..STEPS {
                for (u, v) in [(-1.0, 0.0), (0.0, 1.0)] {
                    piece.quad([at(u, k), at(v, k), at(v, k + 1), at(u, k + 1)], paint);
                }
                if self.side > 0.0 {
                    for u in [-1.0, 1.0] {
                        let (a, b) = (at(u, k), at(u, k + 1));
                        piece.quad([low(a), low(b), b, a], paint);
                    }
                }
            }
            for k in [0, STEPS] {
                let (a, top, b) = (at(-1.0, k), at(0.0, k), at(1.0, k));
                if self.side > 0.0 {
                    piece.fan(&[low(a), low(b), b, top, a], paint);
                } else {
                    piece.tri([a, b, top], paint);
                }
            }
        });
    }
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1086));
    let out = &mut it.rest;

    // The grass between the strips and round them, of the green's own paint, so that no
    // seam is seen in the gap. It ends inside the fence, which is not quite straight.
    let [wide, deep] = FENCE.map(|v| v - 2.0);
    out.plain(|piece| {
        piece.level([-wide, -deep, 0.0], [wide, deep, 0.0], GROUND, Paint('G', 0, 0));
    });

    let all: f64 = STRIPS.iter().map(|strip| strip.1 + BETWEEN).sum::<f64>() - BETWEEN;
    let mut x = -all / 2.0;
    for (crop, width) in STRIPS {
        let (side, crown) = match crop {
            Crop::Wheat => (17.0, 20.0),
            _ => (0.0, 3.5),
        };
        let strip = Strip { mid: x + width / 2.0, half: width / 2.0, side, crown };
        x += width + BETWEEN;
        match crop {
            Crop::Wheat => wheat(out, &mut hand, &strip),
            Crop::Earth => earth(out, &mut hand, &strip),
            Crop::Shoots => shoots(out, &mut hand, &strip),
            Crop::Reaped => reaped(out, &mut hand, &strip),
        }
    }
    // Worn by the cart that comes in for the sheaves.
    out.edged("v 1.4 fine", |piece| {
        let rim: [P; 8] = [
            [-31.0, NEAR + 1.0],
            [2.0, NEAR + 1.0],
            [8.0, 124.0],
            [17.0, 141.0],
            [12.0, 147.0],
            [-3.0, 149.0],
            [-17.0, 145.0],
            [-22.0, 128.0],
        ];
        // From a corner that sees all the others.
        let rim: Vec<V> = (0..8).map(|k| rim[(k + 7) % 8]).map(|[x, y]| [x, y, WAY]).collect();
        piece.fan(&rim, WORN);
    });
    fence(out, &mut hand);
    it
}

/// Wheat, a hedge of it, with ears that stand over its edges.
fn wheat(out: &mut Sheet, hand: &mut Hand, strip: &Strip) {
    strip.body(out, WHEAT);
    for s in [-1.0, 1.0] {
        for k in 0..15 {
            let t = (f64::from(k) + 0.5 + hand.0.range(-0.25, 0.25)) / 15.0;
            let foot = strip.top(s, t, -hand.0.range(8.0, 13.0));
            let tip = strip.top(s, t, hand.0.range(1.5, 4.5));
            let out_by = s * 0.6;
            let lean = hand.0.range(-2.5, 2.5);
            out.line(
                &[[foot[0] + out_by, foot[1], foot[2]], [tip[0] + out_by, tip[1] + lean, tip[2]]],
                EAR,
            );
        }
    }
    for u in [-0.62, -0.2, 0.25, 0.66] {
        let [x, y, z] = strip.top(u, 1.0, -hand.0.range(7.0, 11.0));
        let tip = strip.top(u, 1.0, 2.5);
        out.line(&[[x, y + 0.6, z], [tip[0] + hand.0.range(-2.0, 2.0), y + 0.6, tip[2]]], EAR);
    }
    // The ears on top, in no rows, each two strokes of the pen, some along the strip and
    // some across it, so that they are ears from every side.
    for k in 0..16 {
        let u = [-0.5, 0.4, -0.1, 0.6][k % 4] + hand.0.range(-0.1, 0.1);
        let t = (k as f64 + 0.5) / 16.0;
        let foot = strip.top(u, t, 0.4);
        let way = sprout(k, hand);
        for lean in [-3.0, 3.0] {
            out.line(&[foot, add(foot, [lean * way[0], lean * way[1], 4.2])], EAR);
        }
    }
}

/// The way the two strokes of an ear or a shoot part.
fn sprout(k: usize, hand: &mut Hand) -> P {
    let turn = [0.6, -0.6][k % 2] + hand.0.range(-0.25, 0.25);
    [turn.cos(), turn.sin()]
}

/// Turned earth: the furrows along it.
fn earth(out: &mut Sheet, hand: &mut Hand, strip: &Strip) {
    strip.body(out, EARTH);
    for u in [-0.55, 0.0, 0.55] {
        let (from, to) = (hand.0.range(0.02, 0.07), hand.0.range(0.93, 0.98));
        let mut line = vec![strip.top(u, from, 0.4)];
        line.extend((1..STEPS).map(|k| strip.top(u, k as f64 / STEPS as f64, 0.4)));
        line.push(strip.top(u, to, 0.4));
        out.line(&line, FURROW);
    }
}

/// Green shoots in two rows.
fn shoots(out: &mut Sheet, hand: &mut Hand, strip: &Strip) {
    strip.body(out, GREEN);
    for (row, u) in [-0.48, 0.48].into_iter().enumerate() {
        for k in 0..11 {
            let t = (k as f64 + 0.35 + 0.3 * row as f64) / 11.0;
            let foot = strip.top(u + hand.0.range(-0.08, 0.08), t, 0.4);
            let way = sprout(k + row, hand);
            for lean in [-4.0, 4.0] {
                out.line(&[foot, add(foot, [lean * way[0], lean * way[1], hand.0.range(5.0, 7.0)])], SHOOT);
            }
        }
    }
}

/// What is reaped: stubble, and the sheaves set up in stooks to dry.
fn reaped(out: &mut Sheet, hand: &mut Hand, strip: &Strip) {
    strip.body(out, STRAW);
    for k in 0..26 {
        let u = [-0.8, 0.1, 0.8, -0.3][k % 4] + hand.0.range(-0.1, 0.1);
        let foot = strip.top(u, (k as f64 + 0.5) / 26.0, 0.4);
        out.line(&[foot, add(foot, [hand.0.range(-1.0, 1.0), 0.0, 4.0])], STUBBLE);
    }
    for (u, t) in [(-0.42, 0.13), (0.4, 0.27), (-0.4, 0.45), (0.42, 0.6), (-0.42, 0.78), (0.4, 0.92)] {
        stook(out, hand, strip, strip.top(u, t, 0.0));
    }
}

/// Sheaves that lean on one another, bound under their ears.
fn stook(out: &mut Sheet, hand: &mut Hand, strip: &Strip, at: V) {
    const SIDES: usize = 6;
    let (turn, size) = (hand.0.range(0.0, 1.0), hand.0.range(0.92, 1.04));
    let lean = [hand.0.range(-2.0, 2.0), hand.0.range(-2.0, 2.0)];
    let place = |r: f64, z: f64, a: f64| {
        let a = (a + turn) / SIDES as f64 * TAU;
        [
            at[0] + (r * a.cos() + lean[0] * z / 30.0) * size,
            at[1] + (r * a.sin() + lean[1] * z / 30.0) * size,
            at[2] + z * size,
        ]
    };
    let rings = [(12.0, 0.0), (5.2, 17.5), (9.6, 25.0)];
    // Its foot lies on the side of the strip, or its outline breaks where it dips in.
    let fall = (strip.crown - strip.side) / strip.half * (at[0] - strip.middle(at[1])).signum();
    let stands = |[x, y, z]: V| [x, y, z + 0.3 - (x - at[0]) * fall];
    out.piece(Some(("outline", "I 1.3")), |piece| {
        for pair in rings.windows(2) {
            for k in 0..SIDES {
                let [a, b] = [k as f64, k as f64 + 1.0];
                let [(r, z), (s, w)] = [pair[0], pair[1]];
                let foot = |a: f64| if z == 0.0 { stands(place(r, z, a)) } else { place(r, z, a) };
                piece.quad([foot(a), foot(b), place(s, w, b), place(s, w, a)], WHEAT);
            }
        }
        for k in 0..SIDES {
            let (r, z) = rings[2];
            piece.tri([place(r, z, k as f64), place(r, z, k as f64 + 1.0), place(0.0, 28.0, 0.0)], STRAW);
        }
        let floor: Vec<V> = (0..SIDES).map(|k| stands(place(12.0, 0.0, k as f64))).collect();
        piece.fan(&floor, WHEAT);
    });
    let band: Vec<V> = (0..=SIDES).map(|k| place(5.6, 18.0, k as f64)).collect();
    out.line(&band, "r 1.6 fine");
    for k in 0..SIDES {
        let a = k as f64 + 0.5;
        out.line(&[place(10.9, 1.5, a), place(5.1, 16.0, a)], EAR);
        // The ears, from the middle of its top and out over the rim.
        let (over, up) = (hand.0.range(11.0, 13.0), hand.0.range(25.5, 27.5));
        out.line(&[place(3.4, 27.4, a), place(8.6, 25.4, a), place(over, up, a)], EAR);
    }
}

/// Wattle: a band of it between posts, not quite as high from one to the next.
fn fence(out: &mut Sheet, hand: &mut Hand) {
    let [x, y] = FENCE;
    let sides: [(P, P, u32); 5] = [
        ([-GAP, y], [-x, y], 4),
        ([-x, y], [-x, -y], 7),
        ([-x, -y], [x, -y], 9),
        ([x, -y], [x, y], 7),
        ([x, y], [GAP, y], 4),
    ];
    let mut posts: Vec<(P, f64)> = Vec::new();
    for (from, to, many) in sides {
        for k in 0..=many {
            if k == 0 && !posts.is_empty() {
                continue;
            }
            let t = f64::from(k) / f64::from(many);
            let mut off = || hand.0.range(-1.5, 1.5);
            let at = [
                from[0] + (to[0] - from[0]) * t + off(),
                from[1] + (to[1] - from[1]) * t + off(),
            ];
            posts.push((at, 13.5 + off()));
        }
    }
    // One sheet, that is seen from both sides.
    out.edged("I 1.4", |piece| {
        for pair in posts.windows(2) {
            let [(a, high), (b, higher)] = [pair[0], pair[1]];
            piece.quad(
                [
                    [a[0], a[1], GROUND],
                    [b[0], b[1], GROUND],
                    [b[0], b[1], higher],
                    [a[0], a[1], high],
                ],
                Paint('M', 0, -3),
            );
        }
    });
    for (k, pair) in posts.windows(2).enumerate() {
        let [(a, high), (b, higher)] = [pair[0], pair[1]];
        // The rods go over one post and under the next.
        let sway = if k % 2 == 0 { 0.07 } else { -0.07 };
        for t in [0.36, 0.7] {
            out.line(
                &[[a[0], a[1], high * (t - sway)], [b[0], b[1], higher * (t + sway)]],
                "u 0.9 fine",
            );
        }
    }
    for &(at, high) in &posts {
        out.line(&[[at[0], at[1], GROUND], [at[0], at[1], high + 4.0]], "u 3 fine");
    }
}
