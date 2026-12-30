//! The smithy: low, of stone under dark slates, its front open on a forge that glows
//! under a great chimney, a horseshoe in the gable over it, and the anvil before it.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;
use crate::parts::{bar, height};
use crate::townhouse::Saddle;
use crate::yard::*;

pub const NAME: &str = "smithy";

/// The walls: their ends along the street, their back and their front, how thick and how
/// high they are, and where the closed part ends and the shed begins.
const ENDS: P = [-106.0, 104.0];
const BACK: f64 = -88.0;
const FRONT_Y: f64 = 34.0;
const THICK: f64 = 9.0;
const PLATE: f64 = 104.0;
const SHED: f64 = -36.0;

/// The hearth: its least and most x and y, and its top.
const HEARTH: [f64; 4] = [-22.0, 34.0, -38.0, 6.0];
const FIRE: f64 = 34.0;

const STONE: Paint = Paint('s', -4, -3);
const SOOT: Paint = Paint('2', 0, -14);
const SLATE: Paint = Paint('n', 0, 4);
const IRON: Paint = Paint('n', 0, -8);
const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1431));
    walls(&mut it, &mut hand);
    forge(&mut it);
    let top = roof(&mut it, &mut hand);
    chimney(&mut it, &top, STACK, STACK_HALF, [104.0, 252.0], Paint('s', -8, -6));
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| [x - z * 0.02, y, z - x * 0.01 * (z / 80.0).min(1.0)]);
    }
    yard(&mut it.rest, &mut hand);
    it
}

fn walls(it: &mut House, hand: &mut Hand) {
    let [x0, x1] = ENDS;
    // One line of walls: the closed part is whole, and the shed is open before.
    it.base.edged(BOLD, |piece| {
        let (y, x) = (BACK + THICK, x1 - THICK);
        for [a, b] in [
            [[x0, BACK], [x1, BACK]],
            [[x0, BACK], [x0, FRONT_Y]],
            [[x0, FRONT_Y], [SHED, FRONT_Y]],
            [[SHED, FRONT_Y], [SHED, y]],
            [[SHED, y], [x, y]],
            [[x, y], [x, FRONT_Y]],
            [[x, FRONT_Y], [x1, FRONT_Y]],
            [[x1, FRONT_Y], [x1, BACK]],
        ] {
            piece.quad([[a[0], a[1], 0.0], [b[0], b[1], 0.0], [b[0], b[1], PLATE], [a[0], a[1], PLATE]], STONE);
        }
        let floor = [[x0, y], [x0, BACK], [x1, BACK], [x1, FRONT_Y], [x, FRONT_Y], [x, y]];
        piece.fan(&[5, 0, 1, 2, 3, 4].map(|k| [floor[k][0], floor[k][1], 0.0]), STONE);
        piece.quad([[x0, y, 0.0], [SHED, y, 0.0], [SHED, FRONT_Y, 0.0], [x0, FRONT_Y, 0.0]], STONE);
    });
    let out = &mut it.rest;
    // The floor of beaten earth, with the light of the fire on it, and the dark wall
    // behind it.
    out.plain(|piece| {
        piece.level([SHED, BACK + THICK, 0.0], [x1 - THICK, FRONT_Y, 0.0], 0.8, Paint('v', 4, -2));
        let glow = [[-32.0, 6.0], [46.0, 6.0], [62.0, 22.0], [54.0, FRONT_Y - 1.0], [-30.0, FRONT_Y - 1.0]];
        piece.fan(&glow.map(|[x, y]| [x, y, 1.3]), Paint('O', -14, -8));
        let heart = [[-20.0, 6.0], [32.0, 6.0], [34.0, 18.0], [18.0, 28.0], [-14.0, 26.0]];
        piece.fan(&heart.map(|[x, y]| [x, y, 1.9]), Paint('O', -2, 5));
    });
    // The yard is trodden bare before it, and lit where it meets the shed.
    out.edged("M 1.4 fine", |piece| {
        let rim: [P; 9] = [
            [-34.0, FRONT_Y], [104.0, FRONT_Y], [122.0, 46.0], [121.0, 76.0], [100.0, 92.0], [52.0, 104.0], [2.0, 108.0], [-30.0, 98.0], [-44.0, 62.0],
        ];
        piece.fan(&rim.map(|[x, y]| [x, y, 0.8]), Paint('R', -4, -7));
    });
    out.plain(|piece| {
        let spill = [[-26.0, FRONT_Y], [50.0, FRONT_Y], [44.0, 50.0], [14.0, 57.0], [-16.0, 51.0]];
        piece.fan(&spill.map(|[x, y]| [x, y, 1.3]), Paint('O', 2, 14));
    });
    let inner = Wall([0.0, BACK + THICK, 0.0], X, Y);
    out.plain(|piece| piece.fan(&inner.all(&rect(SHED, 0.0, x1 - THICK, PLATE), 0.5), SOOT));
    let part = Wall([SHED, 0.0, 0.0], Y, X);
    out.plain(|piece| piece.fan(&part.all(&rect(BACK + THICK, 1.0, FRONT_Y - 2.0, PLATE), 0.6), Paint('3', -6, -8)));

    // What hangs on the wall: tongs, hammers and shoes.
    let at = |x: f64, z: f64| inner.at([x, z], 6.0);
    out.line(&[at(44.0, 70.0), at(92.0, 71.0)], "w 3");
    for x in [50.0, 60.0, 70.0] {
        out.line(&[at(x, 69.0), at(x + 0.5, 42.0)], "M 2.4");
        out.line(&[at(x - 4.5, 41.0), at(x + 5.0, 41.0)], "l 4");
    }
    for x in [80.0, 90.0] {
        out.line(&[at(x - 3.0, 68.0), at(x + 1.5, 50.0), at(x - 1.5, 41.0)], "l 2");
        out.line(&[at(x + 3.0, 68.0), at(x - 1.5, 50.0), at(x + 1.5, 41.0)], "l 2");
    }

    // The front: a post in the middle of the open part, its stone, and the beam.
    let y = FRONT_Y - 5.0;
    for x in [SHED + 5.0, 50.0] {
        out.edged(EDGE, |piece| {
            piece.walls([x - 7.0, y - 7.0, 0.0], [x + 7.0, y + 7.0, 9.0], Paint('3', 0, 2));
            piece.level([x - 7.0, y - 7.0, 0.0], [x + 7.0, y + 7.0, 0.0], 9.0, Paint('3', 0, 6));
        });
        out.edged(JOINT, |piece| bar(piece, [x, y, 9.0], [x, y, PLATE - 8.0], 9.0, OAK));
        for s in [-1.0, 1.0] {
            if x < 0.0 && s < 0.0 {
                continue;
            }
            out.edged(EDGE, |piece| bar(piece, [x + s * 3.0, y, PLATE - 32.0], [x + s * 19.0, y, PLATE - 10.0], 5.5, OAK));
        }
    }
    out.edged(JOINT, |piece| bar(piece, [SHED, y, PLATE - 5.0], [x1 + 1.0, y, PLATE - 5.0], 11.0, OAK));

    // The closed part has a window with shutters, and stones at its corners.
    let front = Wall([(x0 + SHED) / 2.0, FRONT_Y, 0.0], X, Y);
    hand.window(out, &front, [0.0, 66.0], [27.0, 27.0], Some(Paint('r', -4, 0)), false);
    let left = Wall([x0, (BACK + FRONT_Y) / 2.0, 0.0], Y, [-1.0, 0.0, 0.0]);
    let kind = Kind { door: Paint('r', -4, 0), ..KINDS[1] };
    hand.door(out, &left, 16.0, [40.0, 68.0], &kind);
    hand.window(out, &left, [-32.0, 54.0], [26.0, 27.0], None, false);
    let rear = Wall([0.0, BACK, 0.0], X, [0.0, -1.0, 0.0]);
    hand.window(out, &rear, [-70.0, 56.0], [28.0, 28.0], None, false);
    hand.window(out, &rear, [66.0, 56.0], [28.0, 28.0], None, false);
    let right = Wall([x1, (BACK + FRONT_Y) / 2.0, 0.0], Y, X);
    hand.window(out, &right, [-14.0, 56.0], [28.0, 28.0], None, false);
    // The ends of the roof, of boards.
    let half = (FRONT_Y - BACK) / 2.0;
    for (x, s) in [(x0, -1.0), (x1, 1.0)] {
        let on = Wall([x, (BACK + FRONT_Y) / 2.0, PLATE], [0.0, s, 0.0], [s, 0.0, 0.0]);
        let peak = half * PITCH + 2.0;
        out.edged(BOLD, |piece| piece.tri(on.all(&[[-half, 0.0], [half, 0.0], [0.0, peak]], 0.0).try_into().expect("three"), PLANK));
        for k in -4..=4 {
            let y = f64::from(k) * 12.5;
            out.line(&on.all(&[[y, 1.5], [y + 0.6, peak * (1.0 - y.abs() / half) - 6.0]], 0.5), "u 1 fine");
        }
        hand.beam(out, &on, [-half, 1.0], [half, 1.0], 8.0, 1.8);
    }
}

const PITCH: f64 = 1.18;
/// The chimney: its middle, and half of it each way.
const STACK: P = [6.0, -25.0];
const STACK_HALF: P = [25.0, 18.0];

/// The roof over the origin, then in its place, and the gable over the open front. Gives
/// back its faces.
fn roof(it: &mut House, hand: &mut Hand) -> Piece {
    let half = (FRONT_Y - BACK) / 2.0;
    let roof = Saddle { turned: false, z: PLATE, half, eave: 13.0, pitch: PITCH, thick: 6.5, long: (ENDS[1] - ENDS[0]) / 2.0 + 12.0 };
    let mut top = Sheet::default();
    let mut cover = Sheet::default();
    roof.boards(&mut top, SLATE.0, Paint('w', 0, 3));
    let slope = |s: f64, a: f64, t: f64, h: f64| roof.at(s, a, t, h);
    for _ in 0..2 {
        cover.moved(|[x, y, z]| [-x, -y, z]);
        let mut one = Sheet::default();
        slates(&mut one, &mut hand.0, &slope, (-roof.long, roof.long), roof.length());
        for (_, paint) in one.0.iter_mut().flat_map(|piece| &mut piece.faces) {
            *paint = Paint(SLATE.0, 0, if paint.0 == 'n' { -1 } else { 9 });
        }
        cover.0.append(&mut one.0);
    }
    // At the back the light lies along the roof, and a slate of its own would cast a
    // long shadow there.
    for piece in &mut cover.0 {
        piece.faces.retain(|(points, _)| points[0][1] > 0.0);
    }
    for (_, paint) in top.0.iter_mut().flat_map(|piece| &mut piece.faces) {
        if paint.0 == SLATE.0 && paint.2 == 0 {
            *paint = SLATE;
        }
    }
    let place = [(ENDS[0] + ENDS[1]) / 2.0, (BACK + FRONT_Y) / 2.0, 0.0];
    put(&mut top, place, 0.0);
    put(&mut cover, place, 0.0);
    let whole = Piece { faces: top.0[0].faces.clone(), ..Piece::default() };

    let front = Gablet {
        x: 32.0,
        half: 42.0,
        far: 48.0,
        low: 110.0,
        high: 170.0,
        back: [-20.0, 30.0],
        wash: SLATE,
        nib: "m 1.1 fine",
    };
    let (on, gable) = front.build(&mut it.rest, &whole, Paint('p', 0, 2));
    trim(&mut cover, within(STACK, STACK_HALF));
    trim(&mut cover, |p| height(&gable, [p[0], p[1]]).is_some_and(|z| z > p[2] - 2.0));
    it.rest.0.append(&mut top.0);
    it.rest.0.append(&mut cover.0);
    let out = &mut it.rest;
    out.edged(EDGE, |piece| bar(piece, [-7.0, 44.0, 104.5], [71.0, 44.0, 104.5], 7.5, OAK));
    // The horseshoe, points up.
    let shoe = |r: f64| arc([0.0, 128.0], [r, r * 1.12], [-0.25 * TAU - 2.55, -0.25 * TAU + 2.55], 10);
    let (outer, inner) = (shoe(16.5), shoe(9.0));
    out.edged(EDGE, |piece| {
        for k in 0..10 {
            piece.quad([on.at(outer[k], 1.6), on.at(outer[k + 1], 1.6), on.at(inner[k + 1], 1.6), on.at(inner[k], 1.6)], Paint('m', 0, 0));
        }
    });
    for k in [2, 3, 7, 8] {
        let [a, b] = [outer[k], inner[k]];
        let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        out.line(&on.all(&[[m[0], m[1] - 1.0], [m[0], m[1] + 1.0]], 2.2), "P 2 fine");
    }
    whole
}

/// The hearth with its fire, the hood over it, and the bellows.
fn forge(it: &mut House) {
    let [x0, x1, y0, y1] = HEARTH;
    it.base.edged(JOINT, |piece| {
        piece.walls([x0, y0, 0.0], [x1, y1, FIRE], Paint('3', -6, 0));
    });
    let out = &mut it.rest;
    out.edged(EDGE, |piece| {
        band(
            piece,
            &[[x0 - 2.0, y0, FIRE], [x1 + 2.0, y0, FIRE], [x1 + 2.0, y1 + 2.0, FIRE], [x0 - 2.0, y1 + 2.0, FIRE]],
            &[[x0 + 6.0, y0 + 6.0, FIRE], [x1 - 6.0, y0 + 6.0, FIRE], [x1 - 6.0, y1 - 6.0, FIRE], [x0 + 6.0, y1 - 6.0, FIRE]],
            Paint('3', 0, 6),
        );
    });
    out.plain(|piece| piece.level([x0 + 5.0, y0 + 5.0, 0.0], [x1 - 5.0, y1 - 5.0, 0.0], FIRE - 1.0, Paint('V', 4, 8)));
    // Tongues of fire, a yellow heart before each.
    for (x, y, w, high, lean) in [(-8.0, -19.0, 10.0, 25.0, 3.0), (20.0, -19.0, 9.5, 22.0, -3.0), (6.0, -13.0, 12.5, 32.0, 2.0)] {
        out.piece(Some(("outline", "V 1.6 fine")), |piece| {
            let rows = [(w * 0.75, 0.0, 0.0), (w, 0.28, 0.0), (w * 0.62, 0.6, -0.8)];
            let rings = rows.map(|(r, t, off)| ring([x + lean * off, y, FIRE + high * t], r, 6, 0.0));
            for pair in rings.windows(2) {
                band(piece, &pair[0], &pair[1], Paint('O', -12, 8));
            }
            band(piece, &rings[2], &[[x + lean, y, FIRE + high]; 6], Paint('O', -12, 8));
        });
        let heart = [[-0.3, 0.02], [0.3, 0.02], [0.46, 0.2], [0.24, 0.42], [0.14, 0.76], [-0.14, 0.46], [-0.44, 0.24]];
        out.plain(|piece| {
            piece.fan(&heart.map(|[a, t]| [x + a * w, y + w * 0.95, FIRE + high * t]), Paint('O', 8, 22));
        });
    }
    // The wall behind the fire is lit by it, and the hood stands on that wall.
    out.edged(EDGE, |piece| {
        piece.walls([x0, y0 - 6.0, FIRE], [x1, y0, 80.0], Paint('O', -14, -4));
    });
    out.edged(JOINT, |piece| {
        let rim = |[a, b, c, d]: [f64; 4], z: f64| [[a, c, z], [b, c, z], [b, d, z], [a, d, z]];
        let rings = [rim([x0 - 3.0, x1 + 3.0, y0 - 7.0, y1 - 2.0], 76.0), rim([x0 - 3.0, x1 + 3.0, y0 - 7.0, y1 - 2.0], 83.0), rim([-17.0, 29.0, -42.0, -8.0], 112.0)];
        band(piece, &rings[0], &rings[1], Paint('2', 0, -4));
        band(piece, &rings[1], &rings[2], Paint('3', -6, -6));
        piece.quad(rings[0], Paint('O', -14, -10));
    });
    // The bellows, their nose in the hearth.
    out.edged(EDGE, |piece| {
        let at = |x: f64, half: f64, z: f64| [[x, -18.0 - half, z], [x, -18.0 + half, z]];
        let ([a, b], [c, d]) = (at(37.0, 3.0, 28.0), at(68.0, 13.0, 40.0));
        let ([e, f], [g, h]) = (at(37.0, 3.0, 24.0), at(68.0, 13.0, 18.0));
        piece.quad([a, b, d, c], Paint('w', 0, 6));
        piece.quad([b, f, h, d], Paint('r', 0, 2));
        piece.quad([a, e, g, c], Paint('r', 0, 2));
        piece.quad([c, d, h, g], Paint('r', 0, 2));
        piece.quad([e, f, h, g], Paint('v', 0, 0));
    });
    for z in [33.5, 25.0] {
        out.line(&[[42.0, -11.2, 26.5], [68.0, -4.6, z]], MARK);
    }
    for y in [-28.0, -8.0] {
        out.edged(EDGE, |piece| bar(piece, [63.0, y, 0.0], [63.0, y, 20.0], 4.5, OAK));
    }
}

/// What stands before it: the anvil on its block, the tub, a wheel and a heap of coal.
fn yard(out: &mut Sheet, hand: &mut Hand) {
    set(out, [14.0, 74.0, 0.0], 0.12, |out| {
        let mut rings = Vec::new();
        out.edged("I 1.3 crease 50", |piece| {
            rings = turned(piece, [0.0; 3], &[[14.5, 0.0], [13.0, 6.0], [12.5, 23.0]], 8, 0.5, Paint('w', 0, 2));
        });
        hoop(out, &ring([0.0, 0.0, 18.0], 13.2, 8, 0.5), "I 1.6 fine");
        // Foot, waist, and the face with its horn.
        out.edged(JOINT, |piece| {
            let rim = |w: f64, d: f64, z: f64| [[-w, -d, z], [w, -d, z], [w, d, z], [-w, d, z]];
            let rings = [rim(11.0, 7.0, 23.0), rim(11.0, 7.0, 26.0), rim(5.5, 4.0, 30.0), rim(5.5, 4.0, 33.0), rim(12.0, 6.5, 37.0), rim(12.0, 6.5, 43.5)];
            for pair in rings.windows(2) {
                band(piece, &pair[0], &pair[1], IRON);
            }
            piece.quad(rings[5], Paint('l', 0, 4));
            let ([a, b], tip) = ([[-12.0, -5.0, 43.0], [-12.0, 5.0, 43.0]], [-28.0, 0.0, 42.0]);
            let under = [-12.0, 0.0, 36.5];
            piece.tri([a, b, tip], Paint('l', 0, 4));
            piece.tri([b, under, tip], IRON);
            piece.tri([a, under, tip], IRON);
        });
        // A hammer, and a shoe that is still hot.
        out.edged(EDGE, |piece| bar(piece, [5.0, 5.0, 45.5], [9.0, -3.0, 45.5], 4.6, Paint('m', 0, 0)));
        out.edged(EDGE, |piece| bar(piece, [7.5, 1.0, 45.5], [22.0, 7.0, 45.0], 2.6, PLANK));
        let hot: Vec<V> = arc([-5.0, 0.0], [4.0, 4.0], [0.7, TAU - 0.7], 6).iter().map(|&[x, y]| [x, y, 44.2]).collect();
        out.line(&hot, "O 2.2");
    });
    tub(out, [62.0, 70.0, 0.0], [14.0, 20.0], PLANK);
    out.plain(|piece| piece.fan(&ring([62.0, 70.0, 21.2], 11.5, 8, 0.5), Paint('b', 0, 2)));
    // A wheel leans by the window.
    let mut one = Sheet::default();
    wheel(&mut one, 25.0, 5.5, 5.0, 8, PLANK, "w 3.4");
    one.piece(Some(("edges", "I 1.2 crease 50")), |piece| {
        let at = |y: f64| -> Vec<V> { ring([0.0; 3], 6.0, 8, 0.5).iter().map(|p| [p[0], y, p[1]]).collect() };
        band(piece, &at(-5.0), &at(5.0), OAK);
        piece.fan(&at(5.0), Paint('m', 0, 8));
        piece.fan(&at(-5.0), Paint('m', 0, 8));
    });
    let (sin, cos) = 0.26_f64.sin_cos();
    one.moved(|[x, y, z]| {
        let z = z + 25.0;
        [x - 80.0, 50.0 + y * cos - z * sin, z * cos + y * sin + 1.0]
    });
    out.0.append(&mut one.0);
    // Coal, and the bars that wait for the fire.
    out.edged(EDGE, |piece| {
        let mid = [101.0, 62.0, 0.0];
        let at = |r: f64, z: f64, hand: &mut Hand| -> Vec<V> {
            ring([mid[0], mid[1], z], r, 7, 0.2).iter().map(|p| [p[0] + hand.0.range(-2.0, 2.0), p[1] + hand.0.range(-2.0, 2.0), z]).collect()
        };
        let (a, b) = (at(18.0, 0.8, hand), at(10.0, 10.0, hand));
        band(piece, &a, &b, Paint('m', 0, -10));
        band(piece, &b, &[[100.0, 61.0, 17.0]; 7], Paint('m', 0, -6));
    });
}
