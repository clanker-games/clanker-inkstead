//! The square: a star of two stones laid flat in a ring, and on it a fountain on its
//! steps, two benches, and tubs of clipped trees and of flowers in the corners.

use std::f64::consts::{FRAC_PI_4, FRAC_PI_8, TAU};

use crate::houses::House;
use crate::kit::*;
use crate::yard::*;

pub const NAME: &str = "square";

/// Half of the paving, how high it lies, and its lines.
const HALF: f64 = 142.0;
const FLAT: f64 = 0.9;
const LINE: f64 = 1.2;
/// The star: where it comes from under the steps, its valleys, and its long and its
/// short points; and the ring round it.
const INNER: f64 = 50.0;
const VALLEY: f64 = 76.0;
const POINT: P = [124.0, 106.0];
const BAND: P = [127.0, 137.0];

const PALE: Paint = Paint('4', 0, -1);
const COMMON: Paint = Paint('s', -4, 2);
const ROSY: Paint = Paint('T', -4, 9);
const SHADED: Paint = Paint('T', -4, 3);
const STONE: Paint = Paint('4', 0, 0);
const WATER: Paint = Paint('b', 6, 6);

fn on(r: f64, a: f64, z: f64) -> V {
    [r * a.cos(), r * a.sin(), z]
}

pub fn building() -> House {
    let mut it = House::default();
    let out = &mut it.rest;
    paving(out);
    fountain(out);
    for s in [-1.0, 1.0] {
        set(out, [s * 127.0, -6.0, FLAT], s * FRAC_PI_4 * 2.0, |out| {
            bench(out, 29.0, Paint('3', 0, 0), PLANK);
            out.line(&[[-28.0, 0.5, 20.8], [28.0, -0.5, 20.8]], MARK);
        });
        tub_tree(out, [s * 119.0, -118.0, FLAT], Paint('g', 4, 0));
    }
    tub_flowers(out, [-120.0, 119.0, FLAT], [RED, WHITE, RED]);
    tub_flowers(out, [120.0, 119.0, FLAT], [GOLD, BLUE, WHITE]);
    it
}

/// All in one plane, so that nothing of it lies over another part.
fn paving(out: &mut Sheet) {
    let point = |k: usize| on(POINT[k % 2], k as f64 * FRAC_PI_4, FLAT);
    let valley = |k: usize| on(VALLEY, k as f64 * FRAC_PI_4 + FRAC_PI_8, FLAT);
    out.plain(|piece| {
        for k in 0..8 {
            let a = k as f64 * FRAC_PI_4;
            let inner = |b: f64| on(INNER, b, FLAT);
            // Each point is in the light on one side and in the shade on the other.
            piece.fan(&[inner(a), point(k), valley(k), inner(a + FRAC_PI_8)], ROSY);
            piece.fan(&[inner(a - FRAC_PI_8), valley((k + 7) % 8), point(k), inner(a)], PALE);
            let mut field = vec![valley(k), point(k)];
            field.extend((0..=4).map(|i| on(BAND[0], a + FRAC_PI_4 * f64::from(i) / 4.0, FLAT)));
            field.push(point(k + 1));
            piece.fan(&field, COMMON);
        }
        for k in 0..32 {
            let [a, b] = [k, k + 1].map(|k| f64::from(k) / 32.0 * TAU);
            let paint = if k / 2 % 2 == 0 { SHADED } else { PALE };
            piece.quad([on(BAND[0], a, FLAT), on(BAND[1], a, FLAT), on(BAND[1], b, FLAT), on(BAND[0], b, FLAT)], paint);
        }
        for q in 0..4 {
            let a = f64::from(q) * TAU / 4.0;
            let corner = on(HALF * 2.0_f64.sqrt(), a + FRAC_PI_4, FLAT);
            let mut rim = vec![corner, on(HALF, a + TAU / 4.0, FLAT)];
            rim.extend((0..=8).map(|i| on(BAND[1], a + TAU / 4.0 * (1.0 - f64::from(i) / 8.0), FLAT)));
            rim.push(on(HALF, a, FLAT));
            piece.fan(&rim, COMMON);
        }
        // A foot to it, of the ground's height.
        piece.walls([-HALF, -HALF, 0.0], [HALF, HALF, FLAT], COMMON);
    });
    let at = |r: f64, a: f64| on(r, a, LINE);
    for k in 0..8 {
        let a = k as f64 * FRAC_PI_4;
        let [p, q] = [POINT[k % 2], POINT[(k + 1) % 2]];
        out.line(&[at(p, a), at(VALLEY, a + FRAC_PI_8), at(q, a + FRAC_PI_4)], "I 1.2 fine");
        out.line(&[at(INNER, a), at(p, a)], "I 0.8 fine");
        // The joints of the field.
        out.line(&[at(VALLEY, a + FRAC_PI_8), at(BAND[0], a + FRAC_PI_8)], "2 1.1 fine");
        for s in [-1.0, 1.0] {
            let b = a + FRAC_PI_8 + s * 0.16;
            out.line(&[at(103.0, a + FRAC_PI_8), at(104.0, b)], "2 1.1 fine");
            out.line(&[at(105.0, b), at(BAND[0], b + s * 0.02)], "2 1.1 fine");
        }
    }
    for r in BAND {
        let round: Vec<V> = (0..32).map(|k| at(r, f64::from(k) / 32.0 * TAU)).collect();
        hoop(out, &round, "I 1 fine");
    }
    for k in 0..16 {
        let a = f64::from(k) / 16.0 * TAU;
        out.line(&[at(BAND[0], a), at(BAND[1], a)], "I 0.8 fine");
    }
    // The corners: one slab and what is round it.
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        out.line(&[[sx * 97.5, sy * 97.5, LINE], [sx * 140.0, sy * 140.0, LINE]], "2 1 fine");
        out.line(&[[sx * 68.0, sy * 140.0, LINE], [sx * 66.0, sy * 122.0, LINE]], "2 1 fine");
        out.line(&[[sx * 140.0, sy * 68.0, LINE], [sx * 122.0, sy * 66.0, LINE]], "2 1 fine");
    }
    let rim = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, y]| [x * HALF, y * HALF, FLAT]);
    hoop(out, &rim, "I 1.4");
}

fn fountain(out: &mut Sheet) {
    let middle = [0.0, 0.0, 0.0];
    for (r, low, high, light) in [(62.0, FLAT, 8.0, -3), (52.0, 7.0, 15.0, 0)] {
        out.edged(JOINT, |piece| {
            turned(piece, middle, &[[r, low], [r, high]], 8, 0.5, Paint('4', 0, light));
        });
    }
    for k in 0..8 {
        // The joints of the steps.
        let a = (k as f64 + 1.0) * FRAC_PI_4;
        let way = [-a.sin(), a.cos(), 0.0];
        for (r, low, high, x) in [(62.0, 1.4, 7.6, 7.0), (52.0, 8.4, 14.6, -6.0)] {
            let face = r * FRAC_PI_8.cos() + 0.4;
            let wall = Wall([face * a.cos(), face * a.sin(), 0.0], way, [a.cos(), a.sin(), 0.0]);
            let x = if k % 2 == 0 { x } else { -x * 0.6 };
            out.line(&wall.all(&[[x, low], [x, high]], 0.0), "2 1.2 fine");
        }
    }
    // The basin: its wall, the slab on it, and the water.
    out.edged("I 1.6", |piece| {
        let rows = [[41.0, 15.0], [41.0, 36.0], [45.0, 36.0], [45.0, 42.0], [37.0, 42.0], [37.0, 34.0]];
        turned(piece, middle, &rows, 8, 0.5, STONE);
        piece.faces.truncate(80);
    });
    out.plain(|piece| piece.fan(&ring([0.0, 0.0, 35.5], 37.0, 8, 0.5), WATER));
    for k in 0..8 {
        // A panel is cut in each side.
        let a = (k as f64 + 1.0) * FRAC_PI_4;
        let way = [-a.sin(), a.cos(), 0.0];
        let wall = Wall([37.9 * a.cos(), 37.9 * a.sin(), 0.0], way, [a.cos(), a.sin(), 0.0]);
        let mut panel = wall.all(&rect(-10.5, 19.0, 10.5, 32.0), 0.4);
        panel.push(panel[0]);
        out.line(&panel, "2 1.3 fine");
        let b = a + FRAC_PI_8;
        out.line(&[on(38.5, b, 42.3), on(43.5, b, 42.3)], "2 1.2 fine");
    }
    // Rings on the water.
    for (r, n) in [(22.0, 12), (31.0, 14)] {
        hoop(out, &ring([0.0, 0.0, 35.9], r, n, 0.0), "P 1 fine");
    }
    out.piece(Some(("outline", JOINT)), |piece| {
        let rows = [[11.0, 35.0], [11.0, 41.0], [6.0, 46.0], [5.0, 66.0], [7.5, 72.0], [5.5, 77.0]];
        turned(piece, middle, &rows, 8, 0.5, STONE);
    });
    // The bowl, and what is over it.
    let mut rings = Vec::new();
    out.piece(Some(("outline", JOINT)), |piece| {
        rings = turned(piece, middle, &[[6.0, 76.0], [18.0, 82.0], [25.0, 91.0]], 8, 0.5, STONE);
        piece.faces.truncate(32);
    });
    hoop(out, &rings[2], EDGE);
    out.edged(EDGE, |piece| {
        band(piece, &ring([0.0, 0.0, 91.0], 25.0, 8, 0.5), &ring([0.0, 0.0, 91.0], 21.0, 8, 0.5), STONE);
    });
    out.plain(|piece| piece.fan(&ring([0.0, 0.0, 90.0], 22.0, 8, 0.5), WATER));
    out.piece(Some(("outline", JOINT)), |piece| {
        let rows = [[8.0, 90.0], [5.0, 97.0], [4.0, 112.0], [8.0, 117.0], [6.0, 122.0], [2.0, 126.0]];
        turned(piece, middle, &rows, 8, 0.5, STONE);
    });
    out.piece(Some(("outline", EDGE)), |piece| {
        let rows = [[3.0, 125.0], [8.0, 130.0], [8.0, 135.0], [3.0, 140.0], [0.0, 152.0]];
        turned(piece, middle, &rows, 8, 0.5, GOLD);
    });
    // The water that comes over the bowl's rim at its corners.
    for k in 0..8 {
        let a = (k as f64 + 0.5) * FRAC_PI_4;
        let fall = [on(24.0, a, 91.5), on(28.5, a, 90.0), on(31.5, a, 80.0), on(33.0, a, 60.0), on(33.5, a, 36.0)];
        out.line(&fall, "b 2.5");
    }
}
