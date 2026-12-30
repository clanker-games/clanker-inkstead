//! The painted border of the page: the bars of its frame, the boss at a corner, the
//! vines that grow out of the bars and single flowers. All of it is flat and seen from
//! high up, so it is drawn large.
//!
//! A bar lies along x and its +y side is the outer one, where the vines are.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::flat::*;
use crate::kit::*;

/// Half the length of a bar and of a vine, and half the width of a bar.
const HALF: f64 = 200.0;
const BAR: f64 = 23.0;
/// Half the width of the stem where one vine goes on into the next, and how high the
/// middle of it runs over y = 0.
const STEM: f64 = 9.0;
const RUN: f64 = 9.0;

/// All the parts of the border by their names.
pub fn parts() -> Vec<(String, Vec<Sheet>)> {
    let mut all = vec![("bar".to_string(), bar()), ("corner".to_string(), corner())];
    all.extend([vine_0(), vine_1(), vine_2()].into_iter().enumerate().map(|(k, it)| (format!("vine_{k}"), it)));
    let blooms = [rose(), sprig(), strawberry(), bluebell()];
    all.extend(blooms.into_iter().enumerate().map(|(k, it)| (format!("bloom_{k}"), it)));
    all
}

fn band(on: impl Fn(P) -> P, a: P, b: P) -> Part {
    Part::Blob(rect(a[0], a[1], b[0], b[1]).map(on).to_vec())
}

/// The three bands of a bar between two places along it, blue on the outer side or red,
/// with the white work on them. It takes three layers.
fn bands(out: &mut Flat, on: impl Fn(P) -> P + Copy, [from, to]: P, blue: bool) {
    out.wash(0, INK, &band(on, [from, -BAR], [to, BAR]));
    out.wash(1, GOLD, &band(on, [from, -5.5], [to, 5.5]));
    for (s, paint) in [(1.0, if blue { BLUE } else { RED }), (-1.0, if blue { RED } else { BLUE })] {
        let (a, b) = ([from, s * 9.0], [to, s * 18.0]);
        out.wash(1, paint, &band(on, a, b));
        // White work: a dash and two dots, over and over.
        let mut x = from + 14.0;
        while x < to - 10.0 {
            out.wash(2, WHITE, &band(on, [x - 7.0, s * 13.5 - 1.7], [x + 7.0, s * 13.5 + 1.7]));
            for d in [15.0, 24.0] {
                if x + d < to - 4.0 {
                    out.dot(2, WHITE, on([x + d, s * 13.5]), 2.7);
                }
            }
            x += 39.0;
        }
    }
}

/// A stop between two lengths of a bar: a gold lozenge on a square of ink.
fn stop(out: &mut Flat, at: P) {
    let square = |r: f64| Part::Blob(vec![[at[0] - r, at[1]], [at[0], at[1] - r], [at[0] + r, at[1]], [at[0], at[1] + r]]);
    out.inked(3, GOLD, 4.0, &[square(23.0)]);
    out.inked(5, RED, 3.0, &[square(8.0)]);
    out.dot(7, WHITE, at, 2.6);
}

fn bar() -> Vec<Sheet> {
    let mut out = Flat::default();
    let on = |p: P| p;
    // It is the same from both ends, so that any two lengths meet well.
    for (from, to, blue) in [(-HALF, -100.0, true), (-100.0, 100.0, false), (100.0, HALF, true)] {
        bands(&mut out, on, [from, to], blue);
    }
    for x in [-100.0, 100.0] {
        stop(&mut out, [x, 0.0]);
    }
    out.sheets()
}

/// The boss at a corner: its bars leave to +x and to +y, and its leaves reach out the
/// other way.
fn corner() -> Vec<Sheet> {
    let mut out = Flat::default();
    // Outer is -y for the bar to +x, and -x for the one to +y.
    bands(&mut out, |[x, y]| [x, -y], [70.0, 160.0], true);
    bands(&mut out, |[x, y]| [-y, x], [70.0, 160.0], true);

    // Leaves under the boss, out to the corner of the page.
    out.acanthus(0, &[[-50.0, -62.0, 20.0], [-82.0, -98.0, 40.0], [-122.0, -112.0, 34.0], [-142.0, -88.0, 20.0], [-126.0, -72.0, 8.0]], 1.0, 4, RED, ROSE);
    out.acanthus(0, &[[-62.0, -50.0, 20.0], [-98.0, -40.0, 38.0], [-126.0, -20.0, 32.0], [-132.0, 14.0, 20.0], [-116.0, 24.0, 8.0]], -1.0, 4, LEAF, MOSS);
    out.acanthus(0, &[[-2.0, -78.0, 16.0], [8.0, -106.0, 32.0], [28.0, -130.0, 28.0], [56.0, -130.0, 19.0], [62.0, -112.0, 8.0]], -1.0, 4, LEAF, MOSS);
    out.ball(0, [100.0, -62.0], 12.0);
    out.ball(0, [-62.0, 100.0], 12.0);
    out.ivy(0, [66.0, 66.0], PI / 4.0, 62.0, BLUE);

    // The boss: a gold quatrefoil, a blue square turned over it and a rose.
    let lobes: Vec<Part> = (0..4)
        .map(|k| ring(from([0.0, 0.0], f64::from(k) * FRAC_PI_2, [44.0, 0.0]), 45.0, 18))
        .collect();
    out.inked(4, GOLD, 6.0, &lobes);
    let square = |r: f64| Part::Blob((0..4).map(|k| from([0.0, 0.0], f64::from(k) * FRAC_PI_2, [r, 0.0])).collect());
    out.inked(6, BLUE, RIM, &[square(82.0)]);
    for k in 0..4 {
        let dir = (f64::from(k) + 0.5) * FRAC_PI_2;
        let at = |x: f64, y: f64| from([0.0, 0.0], dir, [x, y]);
        let line = [at(51.0, -26.0), at(51.0, 26.0)];
        out.wash(8, WHITE, &Part::Limb(line.map(|p| [p[0], p[1], 1.8]).to_vec()));
        out.dot(8, WHITE, from([0.0, 0.0], dir + PI / 4.0, [62.0, 0.0]), 4.5);
        // A pearl in each lobe.
        let [x, y] = from([0.0, 0.0], dir, [70.0, 0.0]);
        out.inked(6, RED, 3.5, &[ring([x, y], 7.5, 8)]);
    }
    out.flower(8, [0.0, 0.0], 43.0, 5, RED, ROSE);
    out.sheets()
}

/// The stem of a vine, in one outline with all its branches, and a light on each.
fn stems(out: &mut Flat, layer: usize, paint: Paint, light: Paint, lines: &[Vec<Q>]) {
    // Where a vine ends, the next one goes on.
    let part = |line: &Vec<Q>| {
        let ends = [line[0], line[line.len() - 1]].map(|q| q[0].abs() == HALF);
        if ends == [false; 2] { Part::Limb(line.clone()) } else { Part::Cut(line.clone(), ends) }
    };
    let parts: Vec<Part> = lines.iter().map(part).collect();
    out.inked(layer, paint, RIM, &parts);
    for line in lines {
        out.wash(layer + 2, light, &Part::Limb(beside(line, line[0][2] * 0.32, 1.7)));
    }
}

const GREEN: Paint = Paint('f', -10, 8);
const PALE: Paint = Paint('G', 0, 14);

/// One great scroll with a flower in it.
fn vine_0() -> Vec<Sheet> {
    let mut out = Flat::default();
    let mid = [2.0, 116.0];
    // From the left along the bar, then up round the flower and in to it.
    let mut main = curve(&[[-HALF, RUN, STEM], [-150.0, RUN + 1.0, STEM], [-90.0, 13.0, STEM], [-40.0, 18.0, STEM]], 3);
    main.pop();
    main.extend(spiral(mid, [-1.7, 7.0], [96.0, 41.0], [STEM, 5.5], 36));
    // And on along the bar to the right.
    let on = curve(&[[-30.0, 18.0, 7.0], [30.0, 14.0, 8.5], [90.0, 10.0, STEM], [150.0, RUN, STEM], [HALF, RUN, STEM]], 3);
    let up = curve(&[[100.0, 10.0, 6.5], [142.0, 30.0, 6.0], [160.0, 66.0, 4.5]], 3);
    let back = curve(&[[-96.0, 14.0, 6.5], [-136.0, 38.0, 6.0], [-150.0, 78.0, 4.5]], 3);
    let (right, right_end, _) = shoot(&main, 17, -1.0, 32.0);
    let (left, left_end, _) = shoot(&main, 26, -1.0, 32.0);
    stems(&mut out, 0, GREEN, PALE, &[main, on, up, back, right, left]);

    out.flower(3, mid, 36.0, 6, RED, ROSE);
    out.frond(3, right_end, 0.42, 84.0, 1.0, [BLUE, SKY]);
    out.frond(3, left_end, 2.72, 84.0, -1.0, [RED, ROSE]);
    out.ivy(3, [160.0, 64.0], 1.75, 62.0, GOLD);
    out.ivy(3, [-150.0, 76.0], 1.75, 62.0, BLUE);
    out.ball(0, [186.0, 48.0], 9.0);
    out.ball(0, [-182.0, 50.0], 9.0);
    out.ball(0, [104.0, 116.0], 9.0);
    out.tendril(0, [-10.0, 190.0], 1.9, 46.0, -1.0, true);
    out.sheets()
}

/// Two scrolls that turn from each other, with leaves of ivy.
fn vine_1() -> Vec<Sheet> {
    let mut out = Flat::default();
    let main = curve(
        &[
            [-HALF, RUN, STEM],
            [-150.0, RUN + 1.0, STEM],
            [-70.0, 16.0, STEM],
            [0.0, 28.0, STEM],
            [70.0, 16.0, STEM],
            [150.0, RUN + 1.0, STEM],
            [HALF, RUN, STEM],
        ],
        3,
    );
    stems(&mut out, 0, GREEN, PALE, &[main]);
    let mut lines = vec![curve(&[[0.0, 48.0, 6.0], [2.0, 100.0, 6.0], [-2.0, 160.0, 5.0]], 3)];
    let mut leaves = Vec::new();
    for s in [-1.0, 1.0] {
        // Up from the middle, over and down on the outside, and in.
        let mid = [s * 94.0, 116.0];
        let mut one = curve(&[[s * 5.0, 48.0, 8.0], [s * 9.0, 68.0, 8.0]], 2);
        one.pop();
        let turn = |a: f64| if s > 0.0 { a } else { PI - a };
        one.extend(spiral(mid, [turn(3.45), turn(-3.9)], [88.0, 28.0], [8.0, 5.0], 32));
        for (k, long, paint, size) in [(12, 30.0, RED, 46.0), (18, 28.0, GOLD, 44.0)] {
            let (line, end, dir) = shoot(&one, k, s, long);
            lines.push(line);
            leaves.push((end, dir, size, paint));
        }
        lines.push(one);
    }
    stems(&mut out, 0, Paint('A', 4, 10), WHITE, &lines);
    for (at, dir, size, paint) in leaves {
        out.ivy(3, at, dir, size, paint);
    }
    // A collar of gold where the blue ones come out of the green.
    out.inked(3, GOLD, 4.5, &[limb(&[[-19.0, 40.0, 6.5], [0.0, 45.0, 7.5], [19.0, 40.0, 6.5]], 2)]);
    out.dot(5, WHITE, [-3.0, 47.0], 2.6);
    out.ivy(3, [-2.0, 152.0], FRAC_PI_2 + 0.05, 80.0, RED);
    for s in [-1.0, 1.0] {
        let dir = |a: f64| if s > 0.0 { a } else { PI - a };
        out.flower(3, [s * 92.0, 113.0], 23.0, 5, if s > 0.0 { GOLD } else { ROSE }, WHITE);
        out.tendril(0, [s * 88.0, 196.0], dir(1.9), 50.0, -s, true);
        out.tendril(0, [s * 60.0, 20.0], dir(1.2), 40.0, s, false);
    }
    out.sheets()
}

/// A great leaf of acanthus that rears over a bunch of gold berries.
fn vine_2() -> Vec<Sheet> {
    let mut out = Flat::default();
    let main = curve(
        &[
            [-HALF, RUN, STEM],
            [-140.0, RUN + 2.0, STEM],
            [-60.0, 26.0, STEM],
            [20.0, 20.0, STEM],
            [110.0, 11.0, STEM],
            [HALF, RUN, STEM],
        ],
        3,
    );
    let mut inner = curve(&[[-70.0, 24.0, 7.0], [-10.0, 36.0, 7.5]], 2);
    inner.pop();
    inner.extend(spiral([14.0, 114.0], [-1.6, 4.4], [78.0, 40.0], [7.5, 5.0], 26));
    let far = curve(&[[86.0, 14.0, 6.5], [138.0, 30.0, 6.0], [164.0, 68.0, 4.5]], 3);
    let (side, side_end, _) = shoot(&inner, 10, -1.0, 32.0);
    stems(&mut out, 0, GREEN, PALE, &[main, inner, far, side]);
    out.frond(3, side_end, 0.5, 84.0, 1.0, [RED, ROSE]);
    out.acanthus(
        5,
        &[
            [-108.0, 16.0, 10.0],
            [-134.0, 62.0, 42.0],
            [-118.0, 136.0, 56.0],
            [-62.0, 188.0, 48.0],
            [6.0, 206.0, 32.0],
            [42.0, 190.0, 20.0],
            [32.0, 170.0, 7.0],
        ],
        1.0,
        9,
        BLUE,
        SKY,
    );
    out.ivy(3, [164.0, 66.0], 1.55, 54.0, LEAF);
    for at in [[-9.0, 118.0], [20.0, 103.0], [16.0, 133.0]] {
        out.ball(3, at, 14.0);
    }
    out.ball(0, [186.0, 44.0], 9.0);
    out.ball(0, [-172.0, 48.0], 9.0);
    out.ball(0, [-66.0, 72.0], 9.0);
    out.ball(0, [196.0 - 12.0, 206.0], 9.0);
    out.sheets()
}

/// A rose on a stem with two leaves.
fn rose() -> Vec<Sheet> {
    let mut out = Flat::default();
    let stem = curve(&[[0.0, 0.0, 5.0], [6.0, 24.0, 5.0], [0.0, 62.0, 4.0]], 3);
    stems(&mut out, 0, GREEN, PALE, &[stem]);
    out.ivy(3, [4.0, 24.0], 0.35, 46.0, LEAF);
    out.ivy(3, [4.0, 18.0], 2.75, 44.0, LEAF);
    out.flower(6, [0.0, 80.0], 36.0, 5, RED, ROSE);
    for at in [[46.0, 82.0], [-46.0, 78.0]] {
        out.ball(0, at, 8.5);
    }
    out.sheets()
}

/// Three leaves of ivy and balls of gold.
fn sprig() -> Vec<Sheet> {
    let mut out = Flat::default();
    let lines = [
        curve(&[[0.0, 0.0, 5.0], [-6.0, 34.0, 4.5], [2.0, 70.0, 3.5]], 3),
        curve(&[[-4.0, 26.0, 4.0], [14.0, 42.0, 3.5], [28.0, 44.0, 3.0]], 2),
        curve(&[[-3.0, 16.0, 4.0], [-20.0, 32.0, 3.5], [-32.0, 34.0, 3.0]], 2),
    ];
    stems(&mut out, 0, GREEN, PALE, &lines);
    out.ivy(3, [2.0, 66.0], 1.45, 52.0, BLUE);
    out.ivy(3, [28.0, 40.0], 0.2, 38.0, RED);
    out.ivy(3, [-30.0, 34.0], 2.7, 40.0, GOLD);
    for at in [[42.0, 88.0], [-38.0, 82.0], [30.0, 12.0]] {
        out.ball(0, at, 8.5);
        out.hairs(0, at, 10.0, &[0.3, 2.4, 4.5]);
    }
    out.sheets()
}

/// A strawberry hanging over, as monks liked to have them.
fn strawberry() -> Vec<Sheet> {
    let mut out = Flat::default();
    let lines = [
        curve(&[[0.0, 0.0, 5.0], [-14.0, 44.0, 4.5], [2.0, 92.0, 4.0], [30.0, 96.0, 3.5], [36.0, 78.0, 3.0]], 3),
        curve(&[[-9.0, 30.0, 4.0], [-30.0, 50.0, 3.5], [-38.0, 62.0, 3.0]], 2),
    ];
    stems(&mut out, 0, GREEN, PALE, &lines);
    let berry = blot(&[[36.0, 84.0, 0.0], [56.0, 78.0, 0.0], [60.0, 56.0, 0.0], [36.0, 22.0, 0.0], [12.0, 56.0, 0.0], [16.0, 78.0, 0.0]], 3);
    out.inked(3, RED, RIM, &[berry]);
    for at in [[24.0, 58.0], [38.0, 60.0], [51.0, 58.0], [30.0, 45.0], [44.0, 45.0], [36.0, 32.0]] {
        out.wash(5, WHITE, &oval(at, [4.2, 2.4], FRAC_PI_2, 6));
    }
    // The leaves at its top.
    let crown: Vec<P> = (0..12)
        .map(|k| {
            let [x, y] = way(f64::from(k) / 12.0 * 2.0 * PI + 0.1);
            let r = if k % 2 == 0 { 24.0 } else { 9.0 };
            [36.0 + x * r, 78.0 + y * r * 0.62]
        })
        .collect();
    out.inked(6, MOSS, 3.5, &[Part::Blob(crown)]);
    out.ivy(3, [-36.0, 58.0], 1.9, 48.0, LEAF);
    out.ball(0, [-32.0, 18.0], 8.5);
    out.sheets()
}

/// A bud of blue acanthus that opens on a red heart.
fn bluebell() -> Vec<Sheet> {
    let mut out = Flat::default();
    let stem = curve(&[[0.0, 0.0, 5.0], [8.0, 26.0, 5.0], [0.0, 56.0, 5.0]], 3);
    stems(&mut out, 0, GREEN, PALE, &[stem]);
    let heart = blot(&[[0.0, 48.0, 0.0], [17.0, 74.0, 0.0], [0.0, 122.0, 1.0], [-17.0, 74.0, 0.0]], 4);
    out.inked(1, RED, RIM, &[heart]);
    for y in [80.0, 92.0, 104.0] {
        out.dot(3, WHITE, [0.0, y], 3.4);
    }
    out.acanthus(3, &[[2.0, 46.0, 14.0], [20.0, 62.0, 20.0], [26.0, 90.0, 20.0], [46.0, 100.0, 14.0], [52.0, 88.0, 5.0]], -1.0, 3, BLUE, SKY);
    out.acanthus(3, &[[-2.0, 46.0, 14.0], [-20.0, 62.0, 20.0], [-26.0, 90.0, 20.0], [-46.0, 100.0, 14.0], [-52.0, 88.0, 5.0]], 1.0, 3, BLUE, SKY);
    out.ball(0, [30.0, 28.0], 8.5);
    out.ball(0, [-26.0, 26.0], 8.5);
    out.sheets()
}
