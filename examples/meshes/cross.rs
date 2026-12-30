//! The cross: carved stone on three steps, for a corner of grass, with flowers at its
//! foot.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;
use crate::yard::*;

pub const NAME: &str = "cross";

/// The steps: half of each, and where it ends.
const STEPS: [P; 3] = [[40.0, 9.0], [29.0, 18.0], [19.5, 27.0]];
/// The middle of its head, half of its arms' length, and half of its depth.
const HEAD: f64 = 107.0;
const ARM: f64 = 25.0;
const DEEP: f64 = 5.6;

const STONE: Paint = Paint('4', 0, -2);
const HEWN: Paint = Paint('s', 0, 2);

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1348));
    let mut low = 0.0;
    let turns = [0.02, -0.03, 0.025];
    for (k, [half, high]) in STEPS.into_iter().enumerate() {
        set(&mut it.rest, [0.0; 3], turns[k], |out| {
            out.edged("I 1.6", |piece| {
                // Each goes a little into the one under it.
                piece.walls([-half, -half, low], [half, half, high], HEWN);
                piece.level([-half, -half, 0.0], [half, half, 0.0], high, STONE);
            });
            // The joints of its front, its sides and its top.
            for q in 0..4 {
                set(out, [0.0; 3], f64::from(q) * TAU / 4.0, |out| {
                    for t in [-0.36, 0.3] {
                        let x = half * (t + hand.0.range(-0.12, 0.12));
                        out.line(&[[x, half + 0.3, low + 1.0], [x, half + 0.3, high - 0.8]], "2 1.2 fine");
                        out.line(&[[x, half - 1.0, high + 0.3], [x * 0.94, half - 10.0, high + 0.3]], "2 1.2 fine");
                    }
                });
            }
        });
        low = high - 0.4;
    }

    let mut one = Sheet::default();
    let out = &mut one;
    out.edged(JOINT, |piece| {
        turned(piece, [0.0; 3], &[[17.0, 26.8], [17.0, 35.0], [12.0, 40.0]], 4, 0.5, HEWN);
    });
    out.edged(JOINT, |piece| {
        turned(piece, [0.0; 3], &[[10.4, 39.5], [8.0, HEAD - 22.0]], 4, 0.5, STONE);
    });
    head(out);
    // Knots cut down the shaft, front and back.
    for s in [-1.0, 1.0] {
        let at = |x: f64, z: f64| {
            let t = (z - 39.5) / (HEAD - 61.5);
            [x, s * ((10.4 - 2.4 * t) * std::f64::consts::FRAC_1_SQRT_2 + 0.4), z]
        };
        for side in [-1.0, 1.0] {
            let weave: Vec<V> = (0..=8)
                .map(|k| at(side * 3.4 * [0.0, 1.0, 0.0, -1.0][k % 4], 45.0 + 4.4 * k as f64))
                .collect();
            out.line(&weave, "2 1.3 fine");
        }
    }
    // It has stood long, and leans.
    out.moved(|[x, y, z]| [x + (z - 27.0) * 0.035, y - (z - 27.0) * 0.012, z]);
    it.rest.0.append(&mut one.0);
    flowers(&mut it.rest, &mut hand);
    it
}

/// The head: four arms that widen to their ends, in a ring, its front and its back.
fn head(out: &mut Sheet) {
    // One arm, from the crook on its one side to that on its other.
    let arm = [[5.6, 5.6], [6.6, 15.0], [9.6, ARM], [-9.6, ARM], [-6.6, 15.0]];
    let mut rim: Vec<P> = Vec::new();
    for q in 0..4 {
        let (sin, cos) = (f64::from(q) * TAU / 4.0).sin_cos();
        rim.extend(arm.iter().map(|[x, y]| [x * cos - y * sin, x * sin + y * cos]));
    }
    // The lowest arm is the shaft's top, which comes up to it.
    let at = |p: P, y: f64| [p[0], y, HEAD + p[1]];
    // The ring goes behind the arms, thinner than they are.
    out.edged(EDGE, |piece| {
        let round = |r: f64, y: f64| -> Vec<V> {
            arc([0.0, 0.0], [r, r], [0.0, TAU], 16)[..16].iter().map(|&p| at(p, y)).collect()
        };
        let d = DEEP - 2.8;
        band(piece, &round(20.0, d), &round(14.5, d), HEWN);
        band(piece, &round(20.0, -d), &round(14.5, -d), HEWN);
        band(piece, &round(20.0, d), &round(20.0, -d), HEWN);
        band(piece, &round(14.5, d), &round(14.5, -d), HEWN);
    });
    out.edged(JOINT, |piece| {
        for y in [DEEP, -DEEP] {
            band(piece, &rim.iter().map(|&p| at(p, y)).collect::<Vec<V>>(), &vec![at([0.0, 0.0], y); rim.len()], STONE);
        }
        let [front, back] = [DEEP, -DEEP].map(|y| rim.iter().map(|&p| at(p, y)).collect::<Vec<V>>());
        band(piece, &front, &back, STONE);
    });
    for s in [-1.0, 1.0] {
        let on = Wall([0.0, 0.0, HEAD], [1.0, 0.0, 0.0], [0.0, s, 0.0]);
        // A boss in its middle, and a line cut along inside the rim.
        out.edged(SMALL, |piece| {
            let boss = on.all(&arc([0.0, 0.0], [4.6, 4.6], [0.0, TAU], 8)[..8], DEEP + 0.6);
            piece.fan(&boss, Paint('3', 0, 4));
        });
        for q in 0..4 {
            let (sin, cos) = (f64::from(q) * TAU / 4.0).sin_cos();
            let cut = [[2.8, 8.0], [3.6, 15.0], [6.0, 21.6], [-6.0, 21.6], [-3.6, 15.0], [-2.8, 8.0]];
            let cut = cut.map(|[x, y]| [x * cos - y * sin, x * sin + y * cos]);
            out.line(&on.all(&cut, DEEP + 0.4), "2 1.2 fine");
        }
    }
}

fn flowers(out: &mut Sheet, hand: &mut Hand) {
    // Tufts round the lowest step, and what someone laid on the others.
    let tufts: [(P, f64, [Paint; 2]); 7] = [
        ([-39.0, 43.0], 11.0, [RED, WHITE]),
        ([-20.0, 47.0], 8.0, [GOLD, WHITE]),
        ([37.0, 44.0], 11.0, [BLUE, WHITE]),
        ([46.0, 24.0], 8.5, [GOLD, RED]),
        ([-46.0, 14.0], 8.5, [BLUE, GOLD]),
        ([-42.0, -41.0], 10.5, [WHITE, RED]),
        ([42.0, -42.0], 10.5, [RED, GOLD]),
    ];
    for (k, ([x, y], r, paints)) in tufts.into_iter().enumerate() {
        bush(out, [x, y, 0.0], r, r * 0.95, 7, Paint(['f', 'g'][k % 2], 0, 4), &[]);
        for i in 0..5 {
            let a = f64::from(i) * 2.4 + k as f64;
            let off = r * [0.0, 0.6, 0.66, 0.6, 0.7][i as usize];
            let at = [x + off * a.cos(), y + off * a.sin(), r * [0.92, 0.72, 0.66, 0.72, 0.64][i as usize]];
            bloom(out, at, 4.0, paints[(i % 2) as usize]);
        }
    }
    // A wreath leans on the foot of the shaft, and a posy lies on a step.
    let mid = [1.0, 18.0, 34.0];
    let on = |a: f64, r: f64| add(mid, [r * a.cos(), -0.42 * r * a.sin(), r * a.sin() * 0.88]);
    out.edged("e 1.2", |piece| {
        let [p, q] = [8.6, 4.6].map(|r| (0..10).map(|k| on(f64::from(k) / 10.0 * TAU, r)).collect::<Vec<V>>());
        band(piece, &p, &q, Paint('f', 0, 2));
    });
    for k in 0..5 {
        bloom(out, add(on(f64::from(k) / 5.0 * TAU + 0.3, 6.6), [0.0, 0.8, 0.0]), 2.5, [RED, WHITE][k as usize % 2]);
    }
    for (k, x) in [-20.0, -15.5, -17.0].into_iter().enumerate() {
        let y = 22.5 + hand.0.range(-1.0, 1.0) + 3.0 * (k % 2) as f64;
        out.line(&[[x + 8.0, y - 3.0, 18.8], [x, y, 19.2]], "f 1.6 fine");
        bloom(out, [x, y, 18.6], 2.8, [ROSE, GOLD, ROSE][k]);
    }
}
