//! The inn: a tall gabled house whose storeys jut, with a lower wing at its side that
//! has a gallery along its front, every window lit, and before it a goose on a post, a
//! table with mugs and the barrels.

use std::f64::consts::TAU;

use crate::houses::*;
use crate::kit::*;
use crate::parts::bar;
use crate::townhouse::Saddle;
use crate::yard::*;

pub const NAME: &str = "inn";

/// The tall house: its middle along the street, half of its upper floors, its back, the
/// fronts of its three floors, and where each begins and the last ends.
const MID: f64 = -52.0;
const HALF: f64 = 55.0;
const BACK: f64 = -101.0;
const FRONTS: [f64; 3] = [46.0, 57.0, 67.0];
const FLOORS: [f64; 4] = [0.0, 92.0, 174.0, 250.0];
/// The wing: where it begins and ends along the street, its back, its wall, the front of
/// its gallery, the gallery's floor, its rail and the plate its posts carry.
const LEFT: f64 = MID + HALF - 3.0;
const RIGHT: f64 = 108.0;
const REAR: f64 = -74.0;
const WALL: f64 = 30.0;
const DECK: f64 = 62.0;
const FLOOR: f64 = 92.0;
const RAIL: f64 = 118.0;
const PLATE: f64 = 157.0;

const OCHRE: Paint = Paint('k', 0, 7);
const SHADE: Paint = Paint('h', 0, 5);
const IVORY: Paint = Paint('p', 0, 1);
const DOOR: Paint = Paint('V', 0, 0);
const LEAF: Paint = Paint('f', 4, 4);
const LIT: Paint = Paint('O', 4, 14);
const X: V = [1.0, 0.0, 0.0];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(1387));
    tall(&mut it, &mut hand);
    wing(&mut it, &mut hand);
    // It leans a little to its own wing.
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|[x, y, z]| [x + (z - 90.0).max(-20.0) * 0.018, y, z + x * 0.012 * (z / 90.0).min(1.0)]);
    }
    yard(&mut it.rest);
    it
}

/// A window with a light behind it: its middle, its size, how many lights it has, and
/// shutters if it has them.
fn window(out: &mut Sheet, hand: &mut Hand, on: &Wall, [x, y]: P, [w, h]: P, lights: usize, shut: bool) {
    let (half, up, lift) = (w / 2.0, h / 2.0, LIFT * 3.4);
    if shut {
        for s in [-1.0, 1.0] {
            let (a, b) = (x + s * (half + 1.0), x + s * (half + 11.0));
            let points = hand.shaken(&rect(a.min(b), y - up, a.max(b), y + up), 0.8);
            out.card(on, &points, lift, LEAF, EDGE);
            for t in [-0.26, 0.28] {
                out.line(&on.all(&[[a, y + h * t], [b, y + h * t]], lift), MARK);
            }
        }
    }
    let frame = hand.shaken(&rect(x - half, y - up, x + half, y + up), 0.5);
    out.card(on, &frame, lift, Paint('w', 0, -4), EDGE);
    let step = (w - 4.4) / lights as f64;
    for k in 0..lights {
        let a = x - half + 2.2 + step * k as f64 + 1.3;
        let (b, c, d) = (a + step - 2.6, y - up + 3.6, y + up - 3.6);
        let glass = lift + 0.7;
        out.card(on, &rect(a, c, b, d), glass, LIT, MARK);
        let m = (c + d) / 2.0 + 1.0;
        out.line(&on.all(&[[a, m], [b, m]], glass), "w 0.9 fine");
        out.line(&on.all(&[[(a + b) / 2.0, c], [(a + b) / 2.0, d]], glass), "w 0.7 fine");
    }
    let sill = rect(x - half - 3.5, y - up - 4.5, x + half + 3.5, y - up);
    out.card(on, &sill, lift + 1.0, Paint('P', 0, 0), EDGE);
}

/// A box of flowers under a window or on a rail, by the middle of its top's back.
fn flowers(out: &mut Sheet, at: V, half: f64, paints: [Paint; 2]) {
    out.edged(EDGE, |piece| {
        let ([x, y, z], d) = (at, 9.0);
        piece.walls([x - half, y, z - 8.0], [x + half, y + d, z], PLANK);
        piece.level([x - half, y, z - 8.0], [x + half, y + d, z], z - 8.0, PLANK);
    });
    let many = (half / 5.2).round().max(2.0) as usize;
    out.piece(Some(("outline", "e 1.3")), |piece| {
        for k in 0..many {
            let x = at[0] - half + 2.0 * half * (k as f64 + 0.5) / many as f64;
            turned(piece, [x, at[1] + 5.0, at[2] - 1.0], &[[half / many as f64 * 1.25, 0.0], [0.0, 9.0]], 6, 0.3, Paint('f', 0, 6));
        }
    });
    for k in 0..many * 2 {
        let x = at[0] - half + 2.0 * half * (k as f64 + 0.5) / (many * 2) as f64;
        let (y, z) = if k % 2 == 0 { (8.0, 0.5) } else { (6.5, 4.5) };
        bloom(out, [x, at[1] + y, at[2] + z], 3.1, paints[k % 2]);
    }
}

/// The timbers of a wall: sole, plate, posts, and braces that cross in the bays given,
/// each by its middle and half its width.
fn timbers(out: &mut Sheet, hand: &mut Hand, on: &Wall, [half, high]: P, posts: &[f64], crossed: &[P]) {
    let (sole, plate) = (8.0, high - 4.0);
    for &[x, w] in crossed {
        let foot = sole + 2.0;
        let top = foot + (plate - foot) * 0.42;
        hand.beam(out, on, [x - w, foot], [x + w, top], 5.5, 0.8);
        hand.beam(out, on, [x - w, top], [x + w, foot], 5.5, 1.3);
        hand.beam(out, on, [x - w, top + 2.0], [x + w, top + 2.0], 6.0, 1.8);
    }
    for &x in posts {
        hand.beam(out, on, [x, sole], [x, plate], 8.0, 1.8);
    }
    hand.beam(out, on, [-half, sole], [half, sole], 8.5, 2.7);
    hand.beam(out, on, [-half, plate], [half, plate], 8.5, 2.7);
}

/// The ends of the joists under a floor that juts.
fn joists(out: &mut Sheet, on: &Wall, half: f64) {
    out.card(on, &rect(-half, -4.0, half, 5.0), 0.5, Paint('u', 0, 0), EDGE);
    for k in 0..6 {
        let x = half * ((f64::from(k) + 0.5) / 3.0 - 1.0);
        out.plain(|piece| piece.fan(&on.all(&rect(x - 4.5, -2.8, x + 4.5, 3.8), 1.1), Paint('w', 0, 6)));
    }
}

/// Tiles on both slopes of a roof about the origin, the odd one a shade of the others.
fn tiled(roof: &Saddle, hand: &mut Hand) -> Sheet {
    let slope = |s: f64, a: f64, t: f64, h: f64| roof.at(s, a, t, h);
    let mut cover = Sheet::default();
    for _ in 0..2 {
        cover.moved(|[x, y, z]| [-x, -y, z]);
        tiles(&mut cover, &mut hand.0, &slope, (-roof.long, roof.long), roof.length());
    }
    for piece in &mut cover.0 {
        // On the slope the light lies along, a tile of its own would cast a long shadow.
        piece.faces.retain(|(points, _)| if roof.turned { points[0][0] < 0.0 } else { points[0][1] > 0.0 });
        for (_, paint) in &mut piece.faces {
            *paint = Paint('t', 0, if paint.0 == 'r' { -5 } else { 5 });
        }
    }
    cover
}

fn tall(it: &mut House, hand: &mut Hand) {
    let [_, z1, _, z3] = FLOORS;
    let low = HALF - 4.0;
    it.base.edged(BOLD, |piece| {
        let (a, b) = ([MID - low, BACK + 4.0, 0.0], [MID + low, FRONTS[0], z1 + 3.0]);
        piece.walls(a, b, Paint('s', 0, 1));
        piece.level(a, b, 0.0, Paint('s', 0, 1));
    });
    let out = &mut it.rest;
    // The ground floor: a wide door under an arch, and a window.
    let front = Wall([MID, FRONTS[0], 0.0], X, [0.0, 1.0, 0.0]);
    out.plain(|piece| piece.fan(&front.all(&rect(0.5 - low, z1 - 15.0, low - 0.5, z1), 0.7), Paint('3', 0, 0)));
    let kind = Kind { door: DOOR, ..KINDS[1] };
    hand.door(out, &front, 18.0, [42.0, 72.0], &kind);
    window(out, hand, &front, [-27.0, 46.0], [27.0, 33.0], 2, false);
    flowers(out, [MID - 27.0, FRONTS[0] + 1.0, 27.0], 15.0, [RED, WHITE]);

    for k in 1..3 {
        let (z, top, y) = (FLOORS[k], FLOORS[k + 1], FRONTS[k]);
        let half = HALF - if k == 1 { 2.0 } else { 0.0 };
        let high = top - z;
        let wall = [OCHRE, IVORY][k - 1];
        out.edged(BOLD, |piece| {
            let (a, b) = ([MID - half, BACK, z], [MID + half, y, top + if k == 1 { 3.0 } else { 0.0 }]);
            piece.walls(a, b, wall);
            piece.level(a, b, z, Paint('v', 0, 0));
        });
        let on = Wall([MID, y, z], X, [0.0, 1.0, 0.0]);
        let back = Wall([MID, BACK, z], X, [0.0, -1.0, 0.0]);
        let shade = if k == 1 { SHADE } else { Paint('o', 0, 0) };
        joists(out, &on, half);
        out.plain(|piece| piece.fan(&on.all(&rect(1.0 - half, high - 15.0, half - 1.0, high - 6.0), 0.6), shade));
        let edge = half - 4.0;
        if k == 1 {
            timbers(out, hand, &on, [half, high], &[-edge, -27.0, 27.0, edge], &[[-39.0, 8.0], [0.0, 23.0], [39.0, 8.0]]);
            window(out, hand, &on, [0.0, 56.0], [44.0, 33.0], 3, false);
            flowers(out, [MID, y + 2.0, z + 36.0], 24.0, [RED, GOLD]);
        } else {
            timbers(out, hand, &on, [half, high], &[-edge, 0.0, edge], &[]);
            for s in [-1.0, 1.0] {
                window(out, hand, &on, [s * 25.5, 40.0], [22.0, 34.0], 2, true);
            }
        }
        timbers(out, hand, &back, [half, high], &[-edge, 0.0, edge], &[]);
        window(out, hand, &back, [half * 0.46, high * 0.52], [28.0, 30.0], 2, false);
        let slant = if k == 1 { [-46.0, -8.0] } else { [-8.0, -46.0] };
        hand.beam(out, &back, [slant[0], 12.0], [slant[1], high - 8.0], 6.0, 0.8);
        // The side to the open, and that over the wing, which is seen from the third floor up.
        let (mid, deep) = ((BACK + y) / 2.0, (y - BACK) / 2.0);
        for s in [-1.0, 1.0] {
            let side = Wall([MID + s * half, mid, z], [0.0, 1.0, 0.0], [s, 0.0, 0.0]);
            if k == 1 && s > 0.0 {
                continue;
            }
            let edge = deep - 4.0;
            timbers(out, hand, &side, [deep, high], &[-edge, -26.0, 26.0, edge], &[]);
            for t in [-1.0, 1.0] {
                hand.beam(out, &side, [t * 74.0, 12.0], [t * 34.0, high - 8.0], 6.0, 0.8);
            }
            if s < 0.0 {
                window(out, hand, &side, [0.0, high * 0.5], [30.0, 32.0], 2, false);
            }
        }
    }
    let side = Wall([MID - low, (BACK + FRONTS[0]) / 2.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    window(out, hand, &side, [10.0, 48.0], [30.0, 32.0], 2, false);

    // The gables and the roof, made about the origin and set in its place. A steeper
    // roof would lie along the light, which specks it with shade from far off.
    let (g0, g1) = (BACK, FRONTS[2]);
    let roof = Saddle { turned: true, z: z3, half: HALF, eave: 10.0, pitch: 1.36, thick: 6.0, long: (g1 - g0) / 2.0 + 12.0 };
    let rise = HALF * roof.pitch;
    let y = (g0 + g1) / 2.0;
    out.edged(BOLD, |piece| {
        for a in [g0, g1] {
            piece.tri([[MID - HALF, a, z3], [MID + HALF, a, z3], [MID, a, z3 + rise + 3.0]], OCHRE);
        }
    });
    for (a, s) in [(g1, 1.0), (g0, -1.0)] {
        let on = Wall([MID, a, z3], X, [0.0, s, 0.0]);
        out.plain(|piece| {
            for t in [-1.0, 1.0] {
                piece.fan(&on.all(&[[t * HALF, 0.0], [0.0, rise], [0.0, rise - 17.0], [t * (HALF - 11.0), 0.0]], 0.7), SHADE);
            }
        });
        // A fan of timbers about the light of the loft.
        for t in [-1.0, 1.0] {
            hand.beam(out, &on, [t * 15.0, 33.0], [t * 35.0, 3.0], 5.5, 0.8);
        }
        hand.beam(out, &on, [0.0, 34.0], [0.0, rise - 8.0], 6.5, 0.9);
        hand.beam(out, &on, [-30.0, 36.0], [30.0, 36.0], 6.5, 1.8);
        window(out, hand, &on, [0.0, 17.0], [22.0, 24.0], 2, false);
    }
    let mut top = Sheet::default();
    roof.boards(&mut top, 't', Paint('w', 0, 7));
    let (at, half) = ([MID - 22.0, -40.0], [15.0, 13.0]);
    top.0.append(&mut tiled(&roof, hand).0);
    put(&mut top, [MID, y, 0.0], 0.0);
    trim(&mut top, within(at, half));
    chimney(it, &top.0[0], at, half, [268.0, 368.0], Paint('s', -10, -2));
    it.rest.0.append(&mut top.0);
    // A gilded knob on the peak.
    let peak = z3 + 9.6 + rise;
    it.rest.piece(Some(("outline", EDGE)), |piece| {
        let rows = [[2.0, 0.0], [2.0, 8.0], [5.2, 12.0], [5.2, 16.0], [0.0, 22.0]];
        turned(piece, [MID, g1 + 8.0, peak - 5.0], &rows, 6, 0.0, GOLD);
    });
}

fn wing(it: &mut House, hand: &mut Hand) {
    it.base.edged(BOLD, |piece| {
        let (a, b) = ([LEFT - 4.0, REAR, 0.0], [RIGHT, WALL, FLOOR]);
        piece.walls(a, b, Paint('s', 0, 1));
        piece.level(a, b, 0.0, Paint('s', 0, 1));
    });
    let out = &mut it.rest;
    out.edged(BOLD, |piece| {
        piece.walls([LEFT - 4.0, REAR, FLOOR - 2.0], [RIGHT, WALL, PLATE + 4.0], IVORY);
    });
    let mid = (LEFT + RIGHT) / 2.0;
    let half = (RIGHT - LEFT) / 2.0;
    let low = Wall([mid, WALL, 0.0], X, [0.0, 1.0, 0.0]);
    window(out, hand, &low, [-26.0, 40.0], [34.0, 32.0], 2, false);
    window(out, hand, &low, [22.0, 40.0], [34.0, 32.0], 2, false);
    let up = Wall([mid, WALL, FLOOR], X, [0.0, 1.0, 0.0]);
    for x in [-30.0, 4.0, 38.0] {
        window(out, hand, &up, [x, 32.0], [24.0, 34.0], 2, false);
    }
    // The gallery: its floor on posts, and the posts on to the plate.
    out.edged(EDGE, |piece| {
        piece.cuboid([LEFT + 1.0, WALL - 2.0, FLOOR - 6.0], [RIGHT, DECK, FLOOR], Paint('w', 0, 6));
    });
    let posts = [LEFT + 7.0, mid, RIGHT - 5.0];
    for x in posts {
        out.edged(JOINT, |piece| bar(piece, [x, DECK - 5.0, 0.0], [x, DECK - 5.0, PLATE], 8.0, OAK));
        for (s, z) in [(-1.0, PLATE), (1.0, PLATE), (-1.0, FLOOR - 5.0), (1.0, FLOOR - 5.0)] {
            if x + s * 14.0 > LEFT && x + s * 14.0 < RIGHT {
                out.edged(EDGE, |piece| {
                    bar(piece, [x + s * 2.0, DECK - 5.0, z - 17.0], [x + s * 14.0, DECK - 5.0, z - 3.0], 4.6, OAK);
                });
            }
        }
    }
    out.edged(JOINT, |piece| bar(piece, [LEFT + 1.0, DECK - 5.0, PLATE - 4.0], [RIGHT + 4.0, DECK - 5.0, PLATE - 4.0], 8.0, OAK));
    // Its rail, of boards cut with a heart in each.
    let rail = Wall([0.0, DECK - 1.0, 0.0], X, [0.0, 1.0, 0.0]);
    for pair in posts.windows(2) {
        let (a, b) = (pair[0] + 3.0, pair[1] - 3.0);
        let many = 5;
        for k in 0..many {
            let w = (b - a) / f64::from(many);
            let x = a + w * f64::from(k);
            let paint = if k % 2 == 0 { LEAF } else { Paint('P', 0, 0) };
            out.card(&rail, &rect(x, FLOOR + 1.0, x + w, RAIL - 3.0), 0.0, paint, "I 1 fine");
        }
    }
    let end = Wall([RIGHT - 3.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    for k in 0..3 {
        let y = WALL + 9.0 * f64::from(k);
        let paint = if k % 2 == 0 { LEAF } else { Paint('P', 0, 0) };
        out.card(&end, &rect(y, FLOOR + 1.0, y + 9.0, RAIL - 3.0), 0.0, paint, "I 1 fine");
    }
    out.edged(EDGE, |piece| {
        piece.cuboid([LEFT + 2.0, DECK - 5.0, RAIL - 3.0], [RIGHT, DECK + 1.5, RAIL + 1.5], Paint('w', 0, 6));
        piece.cuboid([RIGHT - 6.0, WALL, RAIL - 3.0], [RIGHT, DECK - 5.0, RAIL + 1.5], Paint('w', 0, 6));
    });
    for (pair, paints) in posts.windows(2).zip([[RED, WHITE], [GOLD, RED]]) {
        flowers(out, [(pair[0] + pair[1]) / 2.0, DECK + 1.5, RAIL - 1.0], 15.0, paints);
    }

    // Pennants in two swags under its eave.
    for pair in posts.windows(2) {
        let (a, b) = (pair[0] + 4.0, pair[1] - 4.0);
        let at = |t: f64, drop: f64| [a + (b - a) * t, DECK + 1.5, PLATE - 9.0 - 26.0 * t * (1.0 - t) - drop];
        out.line(&[0.0, 0.25, 0.5, 0.75, 1.0].map(|t| at(t, 0.0)), "I 1 fine");
        for k in 0..5 {
            let t = (f64::from(k) + 0.5) / 5.0;
            let paint = [RED, GOLD, BLUE, WHITE, RED][k as usize];
            out.edged("I 0.8 fine", |piece| piece.tri([at(t - 0.085, 0.4), at(t + 0.085, 0.4), at(t, 11.0)], paint));
        }
    }

    // The end of the wing, and its back.
    let deep = (WALL - REAR) / 2.0;
    let side = Wall([RIGHT, (WALL + REAR) / 2.0, FLOOR], [0.0, 1.0, 0.0], X);
    let edge = deep - 4.0;
    timbers(out, hand, &side, [deep, PLATE - FLOOR + 4.0], &[-edge, 0.0, edge], &[]);
    window(out, hand, &side, [-deep * 0.48, 36.0], [26.0, 30.0], 2, false);
    window(out, hand, &Wall([RIGHT, side.0[1], 0.0], side.1, side.2), [6.0, 46.0], [30.0, 32.0], 2, false);
    let back = Wall([mid, REAR, FLOOR], X, [0.0, -1.0, 0.0]);
    timbers(out, hand, &back, [half, PLATE - FLOOR + 4.0], &[-half * 0.4, half * 0.3, half - 4.0], &[]);
    window(out, hand, &back, [-half * 0.05, 34.0], [28.0, 28.0], 2, false);
    window(out, hand, &Wall([mid, REAR, 0.0], back.1, back.2), [10.0, 46.0], [30.0, 32.0], 2, false);

    // Its roof, from the tall house's wall to over its end.
    let (r0, r1) = (LEFT + 3.5, RIGHT + 13.0);
    let (b0, b1) = (REAR, DECK - 1.0);
    let roof = Saddle { turned: false, z: PLATE, half: (b1 - b0) / 2.0, eave: 10.0, pitch: 1.12, thick: 6.0, long: (r1 - r0) / 2.0 };
    let at = [(r0 + r1) / 2.0, (b0 + b1) / 2.0, 0.0];
    let rise = roof.half * roof.pitch;
    out.edged(BOLD, |piece| {
        piece.tri([[RIGHT, b0, PLATE], [RIGHT, b1, PLATE], [RIGHT, at[1], PLATE + rise + 3.0]], OCHRE);
    });
    let gable = Wall([RIGHT, at[1], PLATE], [0.0, 1.0, 0.0], X);
    hand.beam(out, &gable, [-roof.half, 2.0], [roof.half, 2.0], 8.0, 1.8);
    hand.beam(out, &gable, [0.0, 4.0], [0.0, rise - 6.0], 7.0, 0.9);
    window(out, hand, &gable, [0.0, 26.0], [22.0, 22.0], 2, false);
    let mut top = Sheet::default();
    roof.boards(&mut top, 't', Paint('w', 0, 7));
    top.0.append(&mut tiled(&roof, hand).0);
    put(&mut top, at, 0.0);
    let (at, half) = ([84.0, -34.0], [13.0, 12.0]);
    trim(&mut top, within(at, half));
    chimney(it, &top.0[0], at, half, [205.0, 288.0], Paint('s', -10, -2));
    it.rest.0.append(&mut top.0);
}

/// What stands before it.
fn yard(out: &mut Sheet) {
    // The sign: a post with an arm, and a white goose on a blue board that hangs from it.
    let (x, y) = (-119.0, 92.0);
    out.edged(JOINT, |piece| bar(piece, [x, y, 0.0], [x + 1.0, y, 146.0], 7.5, OAK));
    out.edged(EDGE, |piece| bar(piece, [x - 3.0, y, 138.0], [x + 50.0, y, 140.0], 6.0, OAK));
    out.edged(EDGE, |piece| bar(piece, [x + 1.0, y, 116.0], [x + 17.0, y, 137.0], 4.6, OAK));
    let mid = [x + 30.0, y, 109.0];
    for s in [-11.0, 11.0] {
        out.line(&[[mid[0] + s, y, 127.0], [mid[0] + s, y, 137.0]], "I 1.8");
    }
    let board: Vec<P> = arc([0.0, 0.0], [20.0, 20.0], [0.0, TAU], 12)[..12].to_vec();
    let on = |s: f64| Wall(mid, X, [0.0, s, 0.0]);
    out.edged(JOINT, |piece| {
        let [p, q] = [1.0, -1.0].map(|s| on(s).all(&board, 2.0));
        band(piece, &p, &q, GOLD);
        for s in [1.0, -1.0] {
            piece.fan(&on(s).all(&board, 2.0), GOLD);
        }
    });
    for s in [1.0, -1.0] {
        let on = on(s);
        out.card(&on, &board.iter().map(|p| p.map(|v| v * 0.83)).collect::<Vec<P>>(), 2.6, BLUE, SMALL);
        // Body and tail, neck and head, bill and feet.
        out.edged(EDGE, |piece| {
            let body = [[-12.0, 1.5], [-9.0, -5.0], [-2.0, -8.0], [5.0, -5.5], [7.5, 0.0], [3.0, 3.0], [-6.0, 1.0]];
            piece.fan(&on.all(&body, 3.2), WHITE);
            let neck = [[7.5, 0.0], [7.0, 8.0], [9.5, 11.0], [6.0, 13.5], [3.0, 11.0], [3.0, 3.0]];
            piece.fan(&on.all(&neck, 3.2), WHITE);
        });
        out.plain(|piece| {
            piece.tri(on.all(&[[8.6, 12.2], [14.0, 9.6], [9.4, 9.6]], 3.3).try_into().expect("three"), GOLD);
        });
        for x in [-2.0, 2.0] {
            out.line(&on.all(&[[x, -7.6], [x + 0.6, -12.0], [x + 3.4, -12.2]], 3.3), "O 1.8 fine");
        }
        out.line(&on.all(&[[-6.0, -1.0], [-1.0, -3.5], [4.0, -1.0]], 3.6), MARK);
    }

    // The table with its two benches.
    let turn = -0.06;
    set(out, [66.0, 93.0, 0.0], turn, |out| {
        for s in [-1.0, 1.0] {
            let x = s * 25.0;
            out.edged(EDGE, |piece| {
                piece.walls([x - 2.5, -9.0, 0.0], [x + 2.5, 9.0, 27.0], OAK);
            });
        }
        out.edged(JOINT, |piece| piece.cuboid([-36.0, -11.5, 27.0], [36.0, 11.5, 31.5], PLANK));
        out.line(&[[-35.0, 0.4, 31.8], [35.0, -0.6, 31.8]], MARK);
        for ([x, y], paint) in [([-24.0, 3.0], WHITE), ([-6.0, -4.0], Paint('b', 0, 0)), ([22.0, 4.0], WHITE), ([27.0, -4.0], Paint('t', 0, 0))] {
            mug(out, [x, y, 31.5], paint);
        }
        // A loaf on a board.
        out.piece(Some(("outline", SMALL)), |piece| {
            turned(piece, [8.0, 2.0, 31.5], &[[7.0, 0.0], [5.5, 4.5], [0.0, 6.5]], 7, 0.2, Paint('j', -6, 8));
        });
        for y in [-22.0, 20.0] {
            set(out, [0.0, y, 0.0], 0.0, |out| {
                out.edged(EDGE, |piece| {
                    for s in [-1.0, 1.0] {
                        piece.walls([s * 24.0 - 2.5, -4.0, 0.0], [s * 24.0 + 2.5, 4.0, 14.0], OAK);
                    }
                    piece.cuboid([-31.0, -5.5, 14.0], [31.0, 5.5, 18.0], Paint('w', 0, 6));
                });
            });
        }
    });
    // Barrels by the door: two stand and one lies on them.
    barrel(out, [8.0, 62.0, 0.0], 1.0, Paint('w', 4, 12));
    barrel(out, [6.0, 88.0, 0.0], 0.92, Paint('w', 4, 12));
    mug(out, [4.0, 87.0, 28.6], WHITE);
    barrel(out, [-113.0, 63.0, 0.0], 0.95, Paint('w', 4, 12));
}

fn mug(out: &mut Sheet, at: V, paint: Paint) {
    out.edged("I 0.9 fine crease 65", |piece| {
        turned(piece, at, &[[3.7, 0.0], [3.4, 8.5]], 6, 0.5, paint);
    });
    let [x, y, z] = at;
    out.line(&[[x + 3.4, y, z + 6.8], [x + 6.4, y, z + 6.0], [x + 6.2, y, z + 2.6], [x + 3.5, y, z + 1.8]], "I 1.2 fine");
}
