//! The miniatures: a square frame with a gold rim and a blue ground in a lozenge
//! pattern, and the pictures that lie in it, each a mesh of its own with the same
//! origin, the middle of the frame. Up in a picture is -y.
//!
//! They are drawn with y up, and turned over at the end.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::flat::*;
use crate::kit::*;

/// Half of the frame, and half of the ground inside its rim.
const HALF: f64 = 230.0;
const IN: f64 = 198.0;
/// Half of a picture's own ground, which goes a little over the rim's inner line.
const WIDE: f64 = IN + 2.0;
/// The layer a picture begins on, over the ground of the frame.
const ON: usize = 5;

const THATCH: Paint = Paint('h', 0, -2);
const PLASTER: Paint = Paint('p', 0, -1);
const STONE: Paint = Paint('s', 0, -1);
const TILE: Paint = Paint('V', 6, 2);
const SLATE: Paint = Paint('b', 0, -3);
const OAK: Paint = Paint('w', 0, -5);
const GRASS: Paint = Paint('g', -4, 3);
const WATER: Paint = Paint('b', -6, 9);

pub fn parts() -> Vec<(String, Vec<Sheet>)> {
    [
        ("frame_mini", frame()),
        ("mini_village", village()),
        ("mini_town", town()),
        ("mini_bridge", bridge()),
        ("mini_chapel", chapel()),
        ("mini_guildhall", guildhall()),
        ("mini_harvest", harvest()),
    ]
    .into_iter()
    .map(|(name, mut it)| {
        it.0.moved(|[x, y, z]| [x, -y, z]);
        (name.to_string(), it.sheets())
    })
    .collect()
}

fn boxed(a: f64, b: f64, c: f64, d: f64) -> Part {
    Part::Blob(rect(a, b, c, d).to_vec())
}

fn frame() -> Flat {
    let mut out = Flat::default();
    let square = |r: f64| boxed(-r, -r, r, r);
    out.wash(0, INK, &square(HALF));
    out.wash(1, GOLD, &square(HALF - 6.0));
    out.wash(2, INK, &square(IN + 5.0));
    out.wash(3, BLUE, &square(IN));
    // A lattice, and a flower in each lozenge.
    let light = Paint('A', 0, 13);
    let step = IN / 3.0;
    for k in -5..=5 {
        let c = f64::from(k) * step;
        // The line x + y = c within the square, and the one across it.
        let (a, b) = ((c - IN).max(-IN), (c + IN).min(IN));
        for s in [-1.0, 1.0] {
            out.wash(4, light, &Part::Limb(vec![[a * s, c - a, 1.8], [b * s, c - b, 1.8]]));
        }
    }
    for i in -5..=5_i32 {
        for k in -5..=5_i32 {
            if (i + k) % 2 == 0 {
                continue;
            }
            let at = [f64::from(i) * step / 2.0, f64::from(k) * step / 2.0];
            if (i.rem_euclid(2), k.rem_euclid(2)) == (1, 0) {
                let r = 7.0;
                let four = [[at[0] - r, at[1]], [at[0], at[1] - r], [at[0] + r, at[1]], [at[0], at[1] + r]];
                out.wash(4, GOLD, &Part::Blob(four.to_vec()));
            }
        }
    }
    // Studs at the corners and in the middle of each side of the rim.
    let mid = (HALF + IN) / 2.0;
    for x in [-1.0, 0.0, 1.0] {
        for y in [-1.0, 0.0, 1.0_f64] {
            if (x, y) == (0.0, 0.0) {
                continue;
            }
            let at = [x * mid, y * mid];
            let r = if x * y == 0.0 { 9.0 } else { 14.0 };
            out.inked(2, if x * y == 0.0 { BLUE } else { RED }, 4.0, &[boxed(at[0] - r, at[1] - r, at[0] + r, at[1] + r)]);
            out.dot(4, WHITE, at, r * 0.36);
        }
    }
    // Pearls along the rim between them.
    for s in [-1.0, 1.0] {
        for t in [-0.75, -0.5, -0.25, 0.25, 0.5, 0.75] {
            for at in [[s * mid, t * mid], [t * mid, s * mid]] {
                out.dot(2, INK, at, 4.4);
            }
        }
    }
    out
}

/// The ground of a picture, its top edge through the heights from left to right.
fn ground(out: &mut Flat, layer: usize, paint: Paint, tops: &[f64]) {
    let many = (tops.len() - 1) as f64;
    let mut line: Vec<Q> = (tops.iter().enumerate())
        .map(|(k, &y)| [-WIDE + 2.0 * WIDE * k as f64 / many, y, 0.0])
        .collect();
    line = curve(&line, 4);
    let strip = |by: f64| {
        let mut rim: Vec<P> = line.iter().map(|q| [q[0], q[1] + by]).collect();
        rim.extend([[WIDE, -WIDE], [-WIDE, -WIDE]]);
        Part::Blob(rim)
    };
    out.wash(layer, INK, &strip(RIM));
    out.wash(layer + 1, paint, &strip(0.0));
}

/// Tufts of grass.
fn tufts(out: &mut Flat, layer: usize, places: &[P]) {
    for &[x, y] in places {
        for lean in [-7.0, 1.0, 8.0] {
            out.wash(layer, LEAF, &Part::Limb(vec![[x + lean * 0.4, y, 2.4], [x + lean, y + 15.0 - lean.abs() * 0.5, 0.4]]));
        }
    }
}

/// A tree as they drew them: a trunk and three clumps.
fn tree(out: &mut Flat, layer: usize, [x, y]: P, r: f64, paint: Paint) {
    out.inked(layer, OAK, RIM, &[limb(&[[x, y, r * 0.2], [x + 3.0, y + r, r * 0.13], [x, y + r * 1.8, r * 0.1]], 2)]);
    let clumps = [[-0.62, 1.75, 0.62], [0.62, 1.85, 0.6], [0.02, 2.5, 0.72]];
    let parts: Vec<Part> = clumps.iter().map(|c| ring([x + c[0] * r, y + c[1] * r], c[2] * r, 12)).collect();
    out.inked(layer + 2, paint, RIM, &parts);
    for [a, b] in [[-0.75, 1.72], [0.5, 1.8], [-0.1, 2.6], [0.1, 2.1]] {
        let at = |dx: f64, dy: f64| [x + (a + dx) * r, y + (b + dy) * r];
        let [p, q, s] = [at(-0.18, 0.1), at(0.0, -0.1), at(0.2, 0.08)];
        out.stroke(layer + 4, INK, &[[p[0], p[1], 0.6], [q[0], q[1], 2.0], [s[0], s[1], 0.6]], 2);
    }
}

fn arch(at: P, w: f64, h: f64, pointed: bool) -> Part {
    let [x, y] = at;
    let mut rim = vec![[x - w, y], [x + w, y], [x + w, y + h - w]];
    if pointed {
        rim.extend([[x + w * 0.62, y + h - w * 0.25], [x, y + h + w * 0.35], [x - w * 0.62, y + h - w * 0.25]]);
    } else {
        rim.extend((1..6).map(|k| {
            let a = f64::from(k) / 6.0 * PI;
            [x + w * a.cos(), y + h - w + w * a.sin()]
        }));
    }
    rim.push([x - w, y + h - w]);
    Part::Blob(rim)
}

fn window(out: &mut Flat, layer: usize, [x, y]: P, w: f64, h: f64) {
    out.inked(layer, Paint('B', 0, -4), 4.0, &[boxed(x - w, y - h, x + w, y + h)]);
    out.wash(layer + 2, GOLD, &boxed(x - 1.5, y - h, x + 1.5, y + h));
    out.wash(layer + 2, GOLD, &boxed(x - w, y - 1.5, x + w, y + 1.5));
}

/// A house from its long side: its foot's middle, half its width, its wall, its roof.
struct Home {
    at: P,
    half: f64,
    wall: f64,
    roof: f64,
    paint: Paint,
    cover: Paint,
}

impl Home {
    /// It takes eight layers.
    fn draw(&self, out: &mut Flat, layer: usize) {
        let ([x, y], w) = (self.at, self.half);
        let eave = y + self.wall;
        let top = eave + self.roof;
        out.inked(layer, STONE, RIM, &[boxed(x + w * 0.42, eave, x + w * 0.42 + 24.0, top + 26.0)]);
        out.inked(layer + 1, self.paint, RIM, &[boxed(x - w, y, x + w, eave + 6.0)]);
        // Its timbers.
        for t in [-0.94, 0.94] {
            out.wash(layer + 3, OAK, &boxed(x + w * t - 4.5, y, x + w * t + 4.5, eave));
        }
        out.wash(layer + 3, OAK, &boxed(x - w, eave - 12.0, x + w, eave));
        out.inked(layer + 4, self.cover, RIM, &[blot(
            &[
                [x - w - 20.0, eave - 6.0, 1.0],
                [x, eave - 1.0, 0.0],
                [x + w + 20.0, eave - 6.0, 1.0],
                [x + w * 0.72, top, 1.0],
                [x, top - 6.0, 0.0],
                [x - w * 0.72, top, 1.0],
            ],
            2,
        )]);
        for (row, t) in [0.3, 0.64].into_iter().enumerate() {
            let y = eave + self.roof * t;
            let reach = w * (0.86 - 0.16 * row as f64);
            let mut a = x - reach;
            while a < x + reach - 12.0 {
                out.stroke(layer + 6, INK, &[[a, y + 5.0, 0.6], [a + 7.0, y - 4.0, 2.2], [a + 14.0, y + 4.0, 0.6]], 2);
                a += 26.0;
            }
        }
        out.inked(layer + 3, OAK, 4.0, &[arch([x - w * 0.34, y], 13.0, self.wall * 0.74, false)]);
        window(out, layer + 3, [x + w * 0.42, y + self.wall * 0.5], 12.0, 12.0);
    }
}

fn village() -> Flat {
    let mut out = Flat::default();
    ground(&mut out, ON, Paint('G', 0, 4), &[-30.0, -4.0, -20.0, 8.0, -14.0]);
    tree(&mut out, ON + 2, [136.0, -6.0], 44.0, LEAF);
    Home { at: [-84.0, -34.0], half: 74.0, wall: 60.0, roof: 82.0, paint: PLASTER, cover: THATCH }.draw(&mut out, ON + 2);
    ground(&mut out, ON + 10, GRASS, &[-92.0, -84.0, -108.0, -120.0, -100.0]);
    Home { at: [58.0, -146.0], half: 84.0, wall: 66.0, roof: 90.0, paint: PLASTER, cover: TILE }.draw(&mut out, ON + 12);
    tufts(&mut out, ON + 12, &[[-150.0, -120.0], [-96.0, -160.0], [170.0, -130.0], [-170.0, -174.0]]);
    out
}

/// A tall house behind the wall of a town, its gable to the front.
fn gable(out: &mut Flat, layer: usize, x: f64, w: f64, [foot, eave, top]: [f64; 3], paint: Paint, cover: Paint) {
    out.inked(layer, paint, RIM, &[boxed(x - w, foot, x + w, eave)]);
    out.inked(layer + 2, cover, RIM, &[Part::Blob(vec![[x - w - 12.0, eave - 8.0], [x + w + 12.0, eave - 8.0], [x + 3.0, top]])]);
    window(out, layer + 2, [x, eave - 34.0], 10.0, 13.0);
}

/// A wall or a tower with battlements.
fn battled(out: &mut Flat, layer: usize, [a, b]: P, [foot, top]: P, teeth: usize, paint: Paint) {
    let mut rim = vec![[a, foot], [b, foot]];
    let step = (b - a) / (teeth as f64 * 2.0 - 1.0);
    for k in (0..teeth).rev() {
        let x = a + step * (k as f64 * 2.0);
        rim.extend([[x + step, top], [x, top]]);
        if k > 0 {
            rim.extend([[x, top - 16.0], [x - step, top - 16.0]]);
        }
    }
    out.inked(layer, paint, RIM, &[Part::Blob(rim)]);
}

fn bricks(out: &mut Flat, layer: usize, places: &[P]) {
    for &[x, y] in places {
        out.wash(layer, Paint('2', 0, -6), &boxed(x - 10.0, y - 1.7, x + 10.0, y + 1.7));
        out.wash(layer, Paint('2', 0, -6), &boxed(x - 1.6, y - 12.0, x + 1.6, y - 1.7));
    }
}

fn pennon(out: &mut Flat, layer: usize, [x, y]: P, high: f64, paint: Paint) {
    out.wash(layer, INK, &boxed(x - 2.5, y, x + 2.5, y + high));
    out.inked(layer, paint, 4.0, &[Part::Blob(vec![[x + 3.0, y + high - 2.0], [x + 3.0, y + high - 24.0], [x + 44.0, y + high - 16.0]])]);
}

fn town() -> Flat {
    let mut out = Flat::default();
    ground(&mut out, ON, GRASS, &[-112.0, -100.0, -96.0, -102.0, -110.0]);
    // Houses behind the wall.
    gable(&mut out, ON + 1, -124.0, 36.0, [-60.0, 40.0, 112.0], PLASTER, SLATE);
    gable(&mut out, ON + 1, 122.0, 38.0, [-60.0, 52.0, 120.0], Paint('k', 0, 2), TILE);
    gable(&mut out, ON + 5, -52.0, 40.0, [-60.0, 76.0, 156.0], Paint('k', 0, 2), TILE);
    gable(&mut out, ON + 5, 58.0, 34.0, [-60.0, 60.0, 128.0], PLASTER, SLATE);
    battled(&mut out, ON + 9, [-186.0, 186.0], [-122.0, -8.0], 10, STONE);
    bricks(&mut out, ON + 11, &[[-160.0, -46.0], [-120.0, -78.0], [-86.0, -44.0], [-158.0, -98.0], [96.0, -46.0], [146.0, -72.0], [112.0, -100.0], [170.0, -40.0]]);
    battled(&mut out, ON + 11, [-54.0, 54.0], [-126.0, 44.0], 4, Paint('4', 0, -4));
    out.inked(ON + 13, Paint('u', 0, 0), RIM, &[arch([0.0, -126.0], 28.0, 92.0, false)]);
    out.wash(ON + 15, GOLD, &boxed(-28.0, -86.0, 28.0, -82.0));
    for x in [-14.0, 0.0, 14.0] {
        out.wash(ON + 15, GOLD, &boxed(x - 2.0, -126.0, x + 2.0, -44.0));
    }
    // The arms of the town over its gate.
    out.inked(ON + 13, RED, 4.0, &[blot(&[[-15.0, 22.0, 1.0], [15.0, 22.0, 1.0], [14.0, -2.0, 0.0], [0.0, -18.0, 1.0], [-14.0, -2.0, 0.0]], 2)]);
    out.dot(ON + 15, GOLD, [0.0, 6.0], 6.0);
    out.wash(ON + 11, Paint('R', 0, 2), &Part::Blob(vec![[-28.0, -126.0], [28.0, -126.0], [64.0, -IN], [-64.0, -IN]]));
    tufts(&mut out, ON + 12, &[[-120.0, -166.0], [118.0, -170.0], [-168.0, -186.0], [164.0, -150.0]]);
    out
}

fn bridge() -> Flat {
    let mut out = Flat::default();
    ground(&mut out, ON, Paint('G', 0, 4), &[2.0, -18.0, -40.0, -22.0, 6.0]);
    tree(&mut out, ON + 2, [-142.0, -10.0], 41.0, LEAF);
    // A tower at its far end.
    battled(&mut out, ON + 2, [92.0, 160.0], [-20.0, 120.0], 3, Paint('4', 0, -4));
    out.inked(ON + 4, Paint('B', 0, -6), 4.0, &[arch([126.0, 54.0], 8.0, 30.0, false)]);
    pennon(&mut out, ON + 4, [126.0, 120.0], 58.0, RED);
    // The river, and the bridge over it with two arches.
    ground(&mut out, ON + 4, WATER, &[-66.0, -62.0, -60.0, -62.0, -66.0]);
    let deck = |x: f64| 24.0 - (x / IN) * (x / IN) * 56.0;
    let mut rim: Vec<P> = (0..=12).map(|k| -IN + 2.0 * IN * f64::from(k) / 12.0).map(|x| [x, deck(x)]).collect();
    rim.extend([[IN, -112.0], [168.0, -112.0]]);
    for mid in [90.0, -90.0] {
        rim.extend((0..=8).map(|k| {
            let a = f64::from(k) / 8.0 * PI;
            [mid + 66.0 * a.cos(), -112.0 + 82.0 * a.sin()]
        }));
    }
    rim.extend([[-168.0, -112.0], [-IN, -112.0]]);
    // Only what is over the water and inside the frame.
    out.inked(ON + 6, STONE, RIM, &[Part::Blob(rim.iter().map(|p| [p[0].clamp(-IN + 5.0, IN - 5.0), p[1]]).collect())]);
    let rail: Vec<Q> = (0..=12).map(|k| -186.0 + 31.0 * f64::from(k)).map(|x| [x, deck(x) + 6.0, 6.0]).collect();
    out.inked(ON + 8, Paint('4', 0, 0), 4.5, &[Part::Limb(rail)]);
    bricks(&mut out, ON + 8, &[[0.0, -10.0], [-16.0, -50.0], [14.0, -76.0], [-60.0, -6.0], [66.0, -8.0], [172.0, -52.0], [-170.0, -56.0]]);
    // Waves, and two fish that look out of them.
    for [x, y] in [[-134.0, -136.0], [-60.0, -150.0], [96.0, -134.0], [150.0, -164.0], [-110.0, -180.0], [92.0, -186.0]] {
        out.stroke(ON + 8, BLUE, &[[x - 30.0, y, 0.8], [x - 15.0, y + 8.0, 3.0], [x, y, 3.0], [x + 15.0, y - 8.0, 3.0], [x + 30.0, y, 0.8]], 3);
    }
    out.inked(ON + 8, RED, 4.5, &[blot(
        &[[-24.0, -160.0, 0.0], [6.0, -148.0, 0.0], [34.0, -158.0, 0.0], [56.0, -144.0, 1.0], [52.0, -160.0, 0.0], [56.0, -176.0, 1.0], [34.0, -164.0, 0.0], [6.0, -174.0, 0.0]],
        2,
    )]);
    out.dot(ON + 10, WHITE, [-8.0, -157.0], 4.0);
    out
}

fn chapel() -> Flat {
    let mut out = Flat::default();
    ground(&mut out, ON, GRASS, &[-96.0, -84.0, -78.0, -86.0, -104.0]);
    // Two slender trees.
    for x in [-160.0, 170.0] {
        out.inked(ON + 2, Paint('e', 0, 2), RIM, &[limb(&[[x, -84.0, 13.0], [x, -30.0, 20.0], [x + 2.0, 40.0, 14.0], [x + 3.0, 88.0, 0.5]], 4)]);
    }
    // The nave, with its roof of slates.
    let wall = Paint('4', 0, -2);
    out.inked(ON + 3, wall, RIM, &[boxed(-46.0, -108.0, 136.0, 8.0)]);
    out.inked(ON + 5, SLATE, RIM, &[Part::Blob(vec![[-56.0, 0.0], [148.0, 0.0], [122.0, 84.0], [-46.0, 84.0]])]);
    for (y, a) in [(24.0, -20.0), (48.0, -6.0)] {
        for k in 0..5 {
            let x = a + f64::from(k) * 28.0;
            out.stroke(ON + 7, INK, &[[x, y + 5.0, 0.6], [x + 8.0, y - 5.0, 2.2], [x + 16.0, y + 4.0, 0.6]], 2);
        }
    }
    for x in [24.0, 66.0, 108.0] {
        out.inked(ON + 5, BLUE, 4.5, &[arch([x, -84.0], 11.0, 58.0, true)]);
        out.wash(ON + 7, GOLD, &boxed(x - 1.6, -84.0, x + 1.6, -26.0));
    }
    // The tower with its door, its bell and its spire.
    out.inked(ON + 7, wall, RIM, &[boxed(-122.0, -112.0, -40.0, 66.0)]);
    out.inked(ON + 9, RED, RIM, &[Part::Blob(vec![[-134.0, 60.0], [-28.0, 60.0], [-79.0, 158.0]])]);
    out.inked(ON + 9, OAK, RIM, &[arch([-81.0, -112.0], 20.0, 66.0, true)]);
    out.inked(ON + 9, Paint('B', 0, -6), 4.0, &[arch([-81.0, 0.0], 15.0, 42.0, true)]);
    out.wash(ON + 11, GOLD, &blot(&[[-92.0, 8.0, 1.0], [-70.0, 8.0, 1.0], [-74.0, 26.0, 0.0], [-81.0, 32.0, 0.0], [-88.0, 26.0, 0.0]], 2));
    out.inked(ON + 9, GOLD, 3.5, &[boxed(-82.0, 158.0, -76.0, 190.0), boxed(-91.0, 172.0, -67.0, 178.0)]);
    out.wash(ON + 9, Paint('R', 0, 2), &Part::Blob(vec![[-101.0, -118.0], [-61.0, -118.0], [-20.0, -IN], [-84.0, -IN]]));
    tufts(&mut out, ON + 9, &[[40.0, -150.0], [110.0, -172.0], [-150.0, -150.0], [166.0, -140.0]]);
    out
}

fn guildhall() -> Flat {
    let mut out = Flat::default();
    ground(&mut out, ON, Paint('s', 0, -4), &[-122.0, -120.0, -120.0, -120.0, -122.0]);
    let wall = Paint('k', 0, 3);
    // The roof behind, the great stepped gable before it.
    out.inked(ON + 2, SLATE, RIM, &[Part::Blob(vec![[-170.0, 20.0], [170.0, 20.0], [136.0, 96.0], [-136.0, 96.0]])]);
    // A turret for the bell.
    out.inked(ON + 2, PLASTER, RIM, &[boxed(-20.0, 90.0, 20.0, 146.0)]);
    out.inked(ON + 4, RED, RIM, &[Part::Blob(vec![[-30.0, 142.0], [30.0, 142.0], [0.0, 190.0]])]);
    out.inked(ON + 4, wall, RIM, &[boxed(-160.0, -134.0, 160.0, 26.0)]);
    let steps = [[80.0, 24.0], [80.0, 48.0], [56.0, 48.0], [56.0, 74.0], [32.0, 74.0], [32.0, 100.0], [14.0, 100.0], [14.0, 116.0]];
    let mut rim: Vec<P> = vec![[-80.0, -20.0], [80.0, -20.0]];
    rim.extend(steps);
    rim.extend(steps.iter().rev().map(|p| [-p[0], p[1]]));
    out.inked(ON + 6, PLASTER, RIM, &[Part::Blob(rim)]);
    // A round window in it.
    out.inked(ON + 8, BLUE, RIM, &[ring([0.0, 56.0], 21.0, 12)]);
    for k in 0..4 {
        let [a, b] = [way(f64::from(k) * PI / 4.0), way(f64::from(k) * PI / 4.0 + PI)].map(|p| [p[0] * 20.0, 56.0 + p[1] * 20.0, 1.6]);
        out.wash(ON + 10, GOLD, &Part::Limb(vec![a, b]));
    }
    for x in [-128.0, -48.0, 0.0, 48.0, 128.0] {
        window(&mut out, ON + 8, [x, 2.0], 13.0, 17.0);
    }
    out.inked(ON + 8, OAK, 4.0, &[boxed(-162.0, -36.0, 162.0, -26.0)]);
    // Five arches to the street, the middle one with the door.
    for k in 0..5 {
        let x = -120.0 + 60.0 * f64::from(k);
        let paint = if k == 2 { RED } else { Paint('u', 0, 0) };
        out.inked(ON + 6, paint, RIM, &[arch([x, -134.0], 21.0, 82.0, false)]);
    }
    out.wash(ON + 8, GOLD, &boxed(-1.8, -134.0, 1.8, -53.0));
    // The banners of the guilds.
    for (x, paint) in [(-88.0, BLUE), (88.0, RED)] {
        out.inked(ON + 10, paint, 4.0, &[Part::Blob(vec![[x - 14.0, 28.0], [x + 14.0, 28.0], [x + 14.0, -34.0], [x, -20.0], [x - 14.0, -34.0]])]);
        out.dot(ON + 12, GOLD, [x, 6.0], 7.0);
    }
    for [x, y] in [[-140.0, -160.0], [-70.0, -174.0], [10.0, -158.0], [84.0, -178.0], [146.0, -158.0]] {
        out.stroke(ON + 2, Paint('2', 0, -4), &[[x - 16.0, y, 1.0], [x, y + 8.0, 2.4], [x + 16.0, y, 1.0]], 2);
    }
    out
}

/// A sheaf of wheat, bound in the middle.
fn sheaf(out: &mut Flat, layer: usize, [x, y]: P, size: f64) {
    let on = |a: f64, b: f64| [x + a * size, y + b * size];
    let q = |a: f64, b: f64, s: f64| [x + a * size, y + b * size, s];
    // The ears that stand over it.
    let ears: Vec<Part> = (0..7)
        .map(|k| {
            let t = f64::from(k) / 3.0 - 1.0;
            let (a, b) = (on(t * 0.34, 0.95), on(t * 0.62, 1.42 - t * t * 0.24));
            Part::Limb(vec![[a[0], a[1], 0.07 * size], [b[0], b[1], 0.035 * size]])
        })
        .collect();
    out.inked(layer, Paint('O', 0, 4), RIM, &ears);
    out.inked(layer + 2, Paint('O', 2, 9), RIM, &[blot(
        &[q(-0.44, 0.0, 1.0), q(0.0, -0.05, 0.0), q(0.44, 0.0, 1.0), q(0.17, 0.52, 0.0), q(0.52, 1.02, 1.0), q(0.0, 1.12, 0.0), q(-0.52, 1.02, 1.0), q(-0.17, 0.52, 0.0)],
        2,
    )]);
    for t in [-0.6, -0.2, 0.2, 0.6] {
        let [a, b] = [on(t * 0.62, 0.06), on(t * 0.24, 0.42)];
        out.wash(layer + 4, INK, &Part::Limb(vec![[a[0], a[1], 0.6], [b[0], b[1], 2.2]]));
        let [a, b] = [on(t * 0.78, 0.98), on(t * 0.24, 0.62)];
        out.wash(layer + 4, INK, &Part::Limb(vec![[a[0], a[1], 0.6], [b[0], b[1], 2.2]]));
    }
    let [a, b] = [on(-0.2, 0.53), on(0.2, 0.53)];
    out.inked(layer + 4, RED, 4.0, &[Part::Limb(vec![[a[0], a[1], 5.5], [b[0], b[1], 5.5]])]);
}

fn harvest() -> Flat {
    let mut out = Flat::default();
    // The sun, with its rays.
    let sun = [-112.0, 116.0];
    let rays: Vec<P> = (0..24)
        .map(|k| {
            let r = if k % 2 == 0 { 62.0 } else { 40.0 };
            from(sun, f64::from(k) / 24.0 * 2.0 * PI, [r, 0.0])
        })
        .collect();
    out.inked(ON, GOLD, RIM, &[Part::Blob(rays)]);
    out.inked(ON + 2, Paint('O', 4, 12), 4.0, &[ring(sun, 32.0, 14)]);
    // Wheat that still stands, on a hill.
    ground(&mut out, ON + 4, Paint('h', 0, 2), &[-50.0, -10.0, 4.0, 28.0, 46.0]);
    for k in 0..15 {
        let x = -180.0 + 26.0 * f64::from(k);
        let y = -52.0 + 30.0 * (f64::from(k) * 0.24).sin() + f64::from(k % 3) * 9.0;
        out.wash(ON + 6, Paint('j', 0, -8), &Part::Limb(vec![[x, y - 40.0, 1.8], [x + 3.0, y, 2.4]]));
        out.wash(ON + 6, GOLD, &oval([x + 6.0, y + 17.0], [13.0, 5.5], 1.3, 7));
    }
    ground(&mut out, ON + 7, GRASS, &[-92.0, -84.0, -92.0, -100.0, -92.0]);
    sheaf(&mut out, ON + 9, [-122.0, -158.0], 108.0);
    sheaf(&mut out, ON + 9, [136.0, -176.0], 90.0);
    // The reaper, with his sickle and his hat of straw.
    let skin = Paint('T', 6, 12);
    let l = ON + 14;
    out.inked(l, Paint('l', 0, -4), RIM, &[
        limb(&[[0.0, -92.0, 15.0], [-14.0, -136.0, 12.0], [-20.0, -166.0, 10.0], [2.0, -172.0, 7.0]], 3),
        limb(&[[24.0, -92.0, 15.0], [44.0, -132.0, 12.0], [46.0, -168.0, 10.0], [68.0, -174.0, 7.0]], 3),
    ]);
    out.inked(l, skin, RIM, &[
        limb(&[[26.0, 18.0, 14.0], [72.0, 32.0, 11.0], [90.0, 68.0, 10.0], [92.0, 80.0, 11.0]], 3),
    ]);
    out.inked(l + 2, RED, RIM, &[blot(
        &[[-24.0, 26.0, 0.0], [10.0, 40.0, 0.0], [44.0, 30.0, 0.0], [40.0, -30.0, 0.0], [58.0, -100.0, 1.0], [16.0, -108.0, 0.0], [-26.0, -100.0, 1.0], [-16.0, -30.0, 0.0]],
        2,
    )]);
    out.wash(l + 4, GOLD, &limb(&[[-17.0, -34.0, 5.0], [12.0, -40.0, 5.0], [41.0, -34.0, 5.0]], 2));
    out.inked(l + 4, RED, RIM, &[limb(&[[-14.0, 16.0, 15.0], [-46.0, -8.0, 13.0], [-58.0, -28.0, 11.0]], 3)]);
    out.inked(l + 6, skin, 4.0, &[ring([-62.0, -40.0], 10.0, 8)]);
    out.inked(l + 2, skin, RIM, &[ring([12.0, 66.0], 27.0, 14)]);
    out.dot(l + 4, INK, [24.0, 66.0], 3.6);
    out.stroke(l + 4, INK, &[[18.0, 52.0, 0.6], [26.0, 50.0, 2.0], [32.0, 54.0, 0.6]], 2);
    out.inked(l + 4, Paint('k', 0, 4), RIM, &[
        limb(&[[-34.0, 80.0, 4.0], [10.0, 86.0, 7.0], [56.0, 80.0, 4.0]], 3),
        limb(&[[0.0, 92.0, 17.0], [16.0, 100.0, 15.0]], 1),
    ]);
    // The sickle, high.
    out.inked(l + 3, OAK, 4.0, &[Part::Limb(vec![[92.0, 68.0, 5.0], [96.0, 98.0, 5.0]])]);
    let blade: Vec<Q> = (0..=9)
        .map(|k| {
            let t = f64::from(k) / 9.0;
            let [x, y] = way(-FRAC_PI_2 + t * 4.0);
            [100.0 + 36.0 * x, 138.0 + 36.0 * y, 7.0 * (1.0 - t * 0.9)]
        })
        .collect();
    out.inked(l + 1, Paint('L', 0, 10), 4.5, &[Part::Limb(blade)]);
    out
}
