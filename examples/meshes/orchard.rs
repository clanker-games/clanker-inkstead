//! The orchard: nine apple trees in rows within a wattle fence, a ladder in one of them,
//! and baskets of what is picked.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;
use crate::parts::bar;
use crate::yard::*;

pub const NAME: &str = "orchard";

const FENCE: f64 = 141.0;
const GAP: f64 = 27.0;
const GROUND: f64 = 0.6;
const ROWS: [f64; 3] = [-89.0, 0.0, 87.0];
const APPLE: Paint = Paint('V', 0, 8);

/// The clumps of a crown over the end of its trunk: the middle of each, its size and its
/// tone, the first of them the dark within.
const CLUMPS: [(V, f64, char); 5] = [
    ([0.0, 0.0, 58.0], 27.0, 'f'),
    ([-15.0, 7.0, 66.0], 21.0, 'g'),
    ([14.0, 11.0, 60.0], 20.0, 'g'),
    ([7.0, -14.0, 66.0], 21.0, 'f'),
    ([1.0, 0.0, 81.0], 20.0, 'G'),
];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1604));
    let out = &mut it.rest;
    // It stands on the green itself, with some grass left long.
    for k in 0..26 {
        let (column, row) = (f64::from(k % 5), f64::from(k / 5));
        let x = -118.0 + 57.0 * column + hand.0.range(-12.0, 12.0);
        let y = -115.0 + 46.0 * row + hand.0.range(-10.0, 10.0);
        for lean in [-4.0, 0.5, 5.0] {
            out.line(&[[x + lean * 0.3, y, GROUND], [x + lean, y - 1.0, GROUND + hand.0.range(5.0, 8.0)]], "f 1.4 fine");
        }
    }

    for (k, (&y, &x)) in ROWS.iter().flat_map(|y| ROWS.iter().map(move |x| (y, x))).enumerate() {
        let at = [x + hand.0.range(-5.0, 5.0), y + hand.0.range(-5.0, 5.0), GROUND];
        let size = hand.0.range(0.93, 1.07);
        tree(out, &mut hand, at, [0.0, 1.9, 4.1, 2.8, 0.9, 5.2, 3.5, 1.3, 4.7][k], size);
    }
    // What fell.
    for [x, y] in [[-60.0, 112.0], [-52.0, 34.0], [44.0, 41.0], [118.0, 30.0], [-38.0, -48.0], [52.0, -52.0], [-113.0, 46.0]] {
        fruit(out, [x, y, GROUND], 3.4, APPLE);
    }
    ladder(out, [54.0, 125.0], [80.0, 101.0], 76.0);
    basket(out, [36.0, 112.0, GROUND], 12.0, APPLE);
    basket(out, [32.0, 88.0, GROUND], 10.5, Paint('O', 14, 2));
    basket(out, [-44.0, 116.0, GROUND], 11.5, APPLE);
    fence(out, &mut hand);
    it
}

fn tree(out: &mut Sheet, hand: &mut Hand, at: V, turn: f64, size: f64) {
    let mut one = Sheet::default();
    one.edged("I 1.6", |piece| {
        let rows = [([0.0, 0.0], 6.5, 0.0), ([1.5, 0.0], 4.2, 20.0), ([0.0, 0.0], 5.2, 46.0)];
        let rings = rows.map(|([x, y], r, z)| ring([x, y, z], r, 5, 0.0));
        for pair in rings.windows(2) {
            band(piece, &pair[0], &pair[1], Paint('w', 0, -2));
        }
    });
    for (k, (mid, r, tone)) in CLUMPS.into_iter().enumerate() {
        clump(&mut one, mid, r, Paint(tone, 0, if tone == 'G' { -4 } else { 0 }), k == 0);
        if k == 0 {
            continue;
        }
        // Apples on the outside of each clump, and leaves as curls.
        let far = f64::atan2(mid[1], mid[0]);
        for i in 0..if k > 2 { 2 } else { 3 } {
            let a = far + [-0.85, 0.15, 1.0][i] + hand.0.range(-0.2, 0.2) + if k == 4 { i as f64 * 2.4 } else { 0.0 };
            let t: f64 = [1.4, 0.95, 1.6][i];
            let n = [t.sin() * a.cos(), t.sin() * a.sin(), t.cos()];
            apple(&mut one, add(mid, mul(n, r * 1.02)), n);
        }
        for (a, t) in [(far + 0.3, 1.35_f64), (far - 0.6, 0.8)] {
            let on = |b: f64, t: f64| {
                let n = [t.sin() * (a + b).cos(), t.sin() * (a + b).sin(), t.cos()];
                add(mid, mul(n, r * 1.05))
            };
            one.line(&[on(-0.28, t), on(-0.1, t + 0.17), on(0.12, t + 0.17), on(0.3, t - 0.02)], "e 1.2 fine");
        }
    }
    for piece in &mut one.0 {
        for (points, _) in &mut piece.faces {
            *points = points.map(|p| mul(p, size));
        }
        for (a, b, _) in &mut piece.lines {
            (*a, *b) = (mul(*a, size), mul(*b, size));
        }
    }
    put(&mut one, at, turn);
    out.0.append(&mut one.0);
}

/// A clump, of fewer faces than a forest tree's, and open below, where no one looks.
fn clump(out: &mut Sheet, mid: V, r: f64, tone: Paint, core: bool) {
    let rows: Vec<P> = [0.75, 1.42, 2.2].map(|t: f64| [r * t.sin(), r * 0.95 * t.cos()]).to_vec();
    let ink = (!core).then_some(("outline", "e 1.8"));
    let n = if core { 6 } else { 7 };
    out.piece(ink, |piece| {
        let top = add(mid, [0.0, 0.0, r * 0.95]);
        let rings: Vec<Vec<V>> = rows.iter().map(|&[r, z]| ring(add(mid, [0.0, 0.0, z]), r, n, 0.2)).collect();
        for k in 0..n {
            piece.tri([top, rings[0][k], rings[0][(k + 1) % n]], tone);
        }
        for pair in rings.windows(2) {
            band(piece, &pair[0], &pair[1], tone);
        }
    });
}

/// An apple that hangs out of a clump the way `n`: two caps, rim to rim.
fn apple(out: &mut Sheet, at: V, n: V) {
    let u = unit(cross(n, [0.0, 0.0, 1.0]));
    let v = cross(u, n);
    let on = |a: f64, r: f64, h: f64| add(at, add(add(mul(u, r * a.cos()), mul(v, r * a.sin())), mul(n, h)));
    out.piece(Some(("outline", "I 1 fine")), |piece| {
        let rim: Vec<V> = (0..5).map(|k| on((f64::from(k) + 0.25) / 5.0 * TAU, 4.6, 0.6)).collect();
        band(piece, &rim, &[on(0.0, 0.0, 4.2); 5], APPLE);
        band(piece, &rim, &[on(0.0, 0.0, -4.0); 5], APPLE);
    });
}

/// A ladder from the ground at `foot` up to `top`, `high` over it.
fn ladder(out: &mut Sheet, foot: P, top: P, high: f64) {
    let way = unit([top[0] - foot[0], top[1] - foot[1], 0.0]);
    let side = [-way[1], way[0], 0.0];
    let at = |s: f64, t: f64| {
        let w = 9.0 - 2.5 * t;
        [
            foot[0] + (top[0] - foot[0]) * t + side[0] * s * w,
            foot[1] + (top[1] - foot[1]) * t + side[1] * s * w,
            GROUND + high * t,
        ]
    };
    for s in [-1.0, 1.0] {
        out.edged(EDGE, |piece| bar(piece, at(s, 0.0), at(s, 1.0), 3.0, PLANK));
    }
    for k in 1..8 {
        let t = f64::from(k) / 8.0;
        out.line(&[at(-1.0, t), at(1.0, t)], "v 2.4 fine");
    }
}

/// Wattle round it, as the field has it.
fn fence(out: &mut Sheet, hand: &mut Hand) {
    let h = FENCE;
    let sides: [(P, P, u32); 5] = [
        ([-GAP, h], [-h, h], 4),
        ([-h, h], [-h, -h], 8),
        ([-h, -h], [h, -h], 8),
        ([h, -h], [h, h], 8),
        ([h, h], [GAP, h], 4),
    ];
    let mut posts: Vec<(P, f64)> = Vec::new();
    for (from, to, many) in sides {
        for k in u32::from(!posts.is_empty())..=many {
            let t = f64::from(k) / f64::from(many);
            let mut off = || hand.0.range(-1.5, 1.5);
            let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * t + off());
            posts.push((at, 17.0 + off()));
        }
    }
    out.edged("I 1.4", |piece| {
        for pair in posts.windows(2) {
            let [(a, high), (b, higher)] = [pair[0], pair[1]];
            piece.quad([[a[0], a[1], GROUND], [b[0], b[1], GROUND], [b[0], b[1], higher], [a[0], a[1], high]], Paint('M', 0, -3));
        }
    });
    for (k, pair) in posts.windows(2).enumerate() {
        let [(a, high), (b, higher)] = [pair[0], pair[1]];
        let sway = if k % 2 == 0 { 0.06 } else { -0.06 };
        for t in [0.3, 0.55, 0.8] {
            out.line(&[[a[0], a[1], high * (t - sway)], [b[0], b[1], higher * (t + sway)]], "u 0.9 fine");
        }
    }
    for (k, &(at, high)) in posts.iter().enumerate() {
        if k == 0 || k + 1 == posts.len() {
            // The posts of the gap are stout.
            out.edged(EDGE, |piece| bar(piece, [at[0], at[1], 0.0], [at[0], at[1], 31.0], 6.5, OAK));
        } else {
            out.line(&[[at[0], at[1], GROUND], [at[0], at[1], high + 4.0]], "u 3 fine");
        }
    }
}
