//! The chapel: a stone nave with its long side to the street, a porch with a gable
//! before its door, an apse at its right end, and a bell turret astride the ridge
//! under a blue spire.

use crate::houses::*;
use crate::kit::*;
use crate::townhouse::{Saddle, lean, ring};

pub const NAME: &str = "chapel";

const STONE: Paint = Paint('s', 0, 2);
const PALE: Paint = Paint('4', 0, 2);
const BLUE: Paint = Paint('A', 0, 0);
const GOLD: Paint = Paint('O', 0, 0);

const NAVE: Saddle = Saddle {
    turned: false,
    z: 148.0,
    half: 72.0,
    eave: 12.0,
    pitch: 1.6,
    thick: 6.0,
    long: 94.0,
};
/// Half the length of the nave's walls.
const LONG: f64 = 86.0;
/// About its own middle, which is at `PORCH_AT`.
const PORCH: Saddle = Saddle {
    turned: true,
    z: 112.0,
    half: 34.0,
    eave: 7.0,
    pitch: 1.7,
    thick: 5.0,
    long: 40.0,
};
const PORCH_AT: P = [-40.0, 79.0];
const PORCH_FRONT: f64 = 111.0;
/// The turret's place on the ridge, half its width, and the foot of its spire.
const TURRET: f64 = -62.0;
const SLIM: f64 = 17.0;
const SPIRE: f64 = 312.0;
const LEAN: P = [0.02, 0.012];

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(11 * 7919));
    walls(&mut it);
    openings(&mut it.rest, &mut hand);
    apse(&mut it);
    turret(&mut it);

    let mut top = Sheet::default();
    NAVE.boards(&mut top, 'l', PALE);
    let slope = |s: f64, a: f64, t: f64, h: f64| NAVE.at(s, a, t, h);
    slates(
        &mut it.skin,
        &mut hand.0,
        &slope,
        (-NAVE.long, NAVE.long),
        NAVE.length(),
    );
    porch_roof(&mut top, &mut hand);

    // What is over the walls is moved as one, so that the roof stays about the origin.
    let bent = lean(NAVE.z, LEAN);
    it.base.moved(&bent);
    it.rest.moved(&bent);
    for sheet in [&mut it.skin, &mut top] {
        sheet.moved(|[x, y, z]| {
            let [x, y, _] = bent([x, y, NAVE.z]);
            [x, y, z]
        });
    }
    it.rest.0.append(&mut top.0);
    it
}

/// The walls of the nave and the porch, and the buttresses that stand against them.
fn walls(it: &mut House) {
    let (hd, z) = (NAVE.half, NAVE.z);
    it.base.edged(BOLD, |piece| {
        piece.walls([-LONG, -hd, 0.0], [LONG, hd, z], STONE);
        piece.level([-LONG, -hd, 0.0], [LONG, hd, 0.0], 0.0, STONE);
        for x in [-LONG, LONG] {
            piece.tri([[x, -hd, z], [x, hd, z], [x, 0.0, under(&NAVE)]], STONE);
        }
    });
    let (x0, x1) = (PORCH_AT[0] - PORCH.half, PORCH_AT[0] + PORCH.half);
    it.base.edged(BOLD, |piece| {
        let (a, b, y) = ([x0, hd - 3.0, 0.0], [x1, PORCH_FRONT, PORCH.z], PORCH_FRONT);
        piece.walls(a, b, STONE);
        piece.level(a, b, 0.0, STONE);
        piece.tri(
            [
                [x0, y, PORCH.z],
                [x1, y, PORCH.z],
                [PORCH_AT[0], y, under(&PORCH)],
            ],
            STONE,
        );
    });
    for x in [x0, x1] {
        it.base
            .line(&[[x, hd + 0.3, 0.0], [x, hd + 0.3, PORCH.z]], JOINT);
    }
    // The step before the door.
    let (a, b) = (
        [PORCH_AT[0] - 27.0, PORCH_FRONT - 1.0, 0.0],
        [PORCH_AT[0] + 27.0, PORCH_FRONT + 9.0, 5.0],
    );
    it.base.edged(EDGE, |piece| piece.cuboid(a, b, PALE));
    let front = Wall([0.0, hd, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let back = Wall([0.0, -hd, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let left = Wall([-LONG, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    for (on, places) in [
        (&front, &[39.0, 80.0][..]),
        (&back, &[-80.0, -27.0, 27.0, 80.0]),
        (&left, &[-62.0, 62.0]),
    ] {
        for &x in places {
            buttress(&mut it.base, on, x);
        }
    }
    // The painted shade under the eaves.
    for on in [front, back] {
        let shade = on.all(&rect(-LONG, z - 24.0, LONG, z), 0.4);
        it.rest.plain(|piece| piece.fan(&shade, Paint('3', 0, 0)));
    }
}

/// How high a gable goes: to the underside of its roof's ridge.
fn under(roof: &Saddle) -> f64 {
    roof.z + roof.thick * 0.6 + roof.half * roof.pitch
}

/// A pier in two stages, each with a pale slope over it.
fn buttress(out: &mut Sheet, on: &Wall, x: f64) {
    let shape = [
        [17.0, 0.0],
        [17.0, 52.0],
        [11.0, 65.0],
        [11.0, 104.0],
        [0.4, 125.0],
        [0.4, 0.0],
    ];
    let at = |s: f64, [d, z]: P| on.at([x + s * 6.0, z], d);
    out.edged(JOINT, |piece| {
        for s in [-1.0, 1.0] {
            piece.quad([0, 1, 2, 5].map(|k| at(s, shape[k])), STONE);
            piece.quad([2, 3, 4, 5].map(|k| at(s, shape[k])), STONE);
        }
        for k in [0, 1, 2, 3, 5] {
            let (p, q) = (shape[k], shape[(k + 1) % 6]);
            let paint = if k % 2 == 1 && k < 5 { PALE } else { STONE };
            piece.quad([at(-1.0, p), at(1.0, p), at(1.0, q), at(-1.0, q)], paint);
        }
    });
}

/// The outline of a pointed window, from its sill round.
fn lancet([x, y]: P, half: f64, h: f64) -> Vec<P> {
    let bow = [(1.0, 0.0), (0.88, 0.6), (0.55, 1.15), (0.0, 1.65)];
    let spring = y + h - half * 1.65;
    let mut points = vec![[x - half, y], [x + half, y]];
    points.extend(bow.map(|(a, b)| [x + half * a, spring + half * b]));
    points.extend(
        bow[..3]
            .iter()
            .rev()
            .map(|&(a, b)| [x - half * a, spring + half * b]),
    );
    points
}

/// A pointed window of blue glass in a pale stone frame, by the middle of its sill.
fn pointed(out: &mut Sheet, on: &Wall, [x, y]: P, half: f64, h: f64) {
    out.card(
        on,
        &lancet([x, y - 1.0], half + 4.0, h + 7.0),
        LIFT * 1.5,
        PALE,
        EDGE,
    );
    let glass = LIFT * 2.2;
    out.card(on, &lancet([x, y], half, h), glass, BLUE, MARK);
    out.line(&on.all(&[[x, y + 1.0], [x, y + h - 2.0]], glass), "P 1.6");
    for k in 1..3 {
        let z = y + h * 0.27 * f64::from(k);
        out.line(
            &on.all(&[[x - half + 0.8, z], [x + half - 0.8, z]], glass),
            "b 0.8 fine",
        );
    }
    let sill = rect(x - half - 6.0, y - 5.0, x + half + 6.0, y);
    out.card(on, &sill, LIFT * 3.0, Paint('P', 0, 0), EDGE);
}

/// A round window: glass in a pale ring, its lights parted by spokes about an eye.
fn round(out: &mut Sheet, on: &Wall, [x, y]: P, r: f64) {
    let glass = LIFT * 2.4;
    out.card(on, &ring([x, y], r * 1.24, 12), LIFT * 1.6, PALE, EDGE);
    out.card(on, &ring([x, y], r, 12), glass, BLUE, EDGE);
    for (p, q) in ring([x, y], r * 0.34, 6)
        .into_iter()
        .zip(ring([x, y], r * 0.96, 6))
    {
        out.line(&on.all(&[p, q], glass), "P 1.8");
    }
    out.card(
        on,
        &ring([x, y], r * 0.34, 6),
        glass + 0.7,
        Paint('V', 0, 0),
        MARK,
    );
}

fn openings(out: &mut Sheet, hand: &mut Hand) {
    let hd = NAVE.half;
    let front = Wall([0.0, hd, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    for x in [19.0, 60.0] {
        pointed(out, &front, [x, 34.0], 11.5, 88.0);
    }
    let back = Wall([0.0, -hd, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    for x in [-54.0, 0.0, 54.0] {
        pointed(out, &back, [x, 34.0], 11.5, 88.0);
    }
    let left = Wall([-LONG, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    round(out, &left, [0.0, 171.0], 30.0);
    for y in [-22.0, 22.0] {
        pointed(out, &left, [y, 34.0], 11.0, 78.0);
    }
    let [x, _] = PORCH_AT;
    let gable = Wall([x, PORCH_FRONT, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let kind = Kind {
        door: Paint('w', 0, 0),
        ..KINDS[1]
    };
    hand.door(out, &gable, 0.0, [46.0, 82.0], &kind);
    round(out, &gable, [0.0, 121.0], 15.5);
}

/// The porch's roof, from its gable into the slope of the nave's.
fn porch_roof(out: &mut Sheet, hand: &mut Hand) {
    let [x, y] = PORCH_AT;
    let mut roof = Sheet::default();
    PORCH.boards(&mut roof, 'l', PALE);
    for s in [-1.0, 1.0] {
        let slope = |_: f64, a: f64, t: f64, h: f64| PORCH.at(s, a, t, h);
        slates(
            &mut roof,
            &mut hand.0,
            &slope,
            (-PORCH.long, PORCH.long),
            PORCH.length(),
        );
        // The valley, from the nave's eave to this ridge: where, up each part of this
        // slope, the nave's roof is as high.
        let eave = NAVE.at(FRONT, x, 0.0, 0.0)[2];
        let rise = (PORCH.half + PORCH.eave) * PORCH.pitch;
        let foot = (eave - PORCH.at(s, 0.0, 0.0, 0.0)[2]) / rise;
        let valley = [0.0, 0.33, 0.67, 1.0].map(|k| {
            let t = foot + (1.0 - foot) * k;
            let (mut inner, mut outer) = (-PORCH.long, NAVE.half + NAVE.eave - y);
            for _ in 0..20 {
                let a = (inner + outer) / 2.0;
                let [across, along, z] = PORCH.at(s, a, t, 0.0);
                let nave = NAVE.at(FRONT, x + across, NAVE.up(y + along), 0.0)[2];
                if z > nave { outer = a } else { inner = a }
            }
            PORCH.at(s, outer, t, OVER + 0.4)
        });
        roof.line(&valley, JOINT);
        // And under that eave, where it ends against the wall.
        let wall = NAVE.half - y + 0.4;
        roof.line(
            &[0.0, foot].map(|t| PORCH.at(s, wall, t, OVER + 0.4)),
            JOINT,
        );
    }
    roof.moved(|p| add(p, [x, y, 0.0]));
    out.0.append(&mut roof.0);
}

/// The round end of the nave: five walls, and a roof of as many slopes up to its gable.
fn apse(it: &mut House) {
    let z = 122.0;
    let plan = [
        [LONG, 48.0],
        [100.0, 48.0],
        [118.0, 21.0],
        [118.0, -21.0],
        [100.0, -48.0],
        [LONG, -48.0],
    ];
    it.base.edged(BOLD, |piece| {
        for pair in plan.windows(2) {
            let [[a, b], [c, d]] = [pair[0], pair[1]];
            piece.quad([[a, b, 0.0], [c, d, 0.0], [c, d, z], [a, b, z]], STONE);
        }
        piece.fan(&plan.map(|[a, b]| [a, b, 0.0]), STONE);
    });
    let eaves = [
        [LONG, 55.0],
        [103.0, 55.0],
        [125.0, 24.0],
        [125.0, -24.0],
        [103.0, -55.0],
        [LONG, -55.0],
    ];
    let tip = [LONG, 0.0, 222.0];
    let low = eaves.map(|[a, b]| [a, b, z - 2.0]);
    it.rest.edged(BOLD, |piece| {
        for pair in low.windows(2) {
            let drop = |p: V| add(p, [0.0, 0.0, -5.0]);
            piece.tri([pair[0], pair[1], tip], Paint('l', 0, 0));
            piece.quad(
                [pair[0], pair[1], drop(pair[1]), drop(pair[0])],
                Paint('l', 0, -12),
            );
        }
        piece.fan(&low.map(|p| add(p, [0.0, 0.0, -5.0])), Paint('u', 0, 0));
    });
    // Its slates: rows, and joints in each that stand between those of the next.
    for pair in low.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let side = add(q, mul(p, -1.0));
        let out = unit(cross(add(tip, mul(p, -1.0)), side));
        let at = |along: f64, up: f64| {
            let foot = add(p, mul(side, along));
            let on = add(mul(foot, 1.0 - up), mul(tip, up));
            add(on, mul(out, if out[2] > 0.0 { 0.5 } else { -0.5 }))
        };
        let rows = 3;
        for row in 0..rows {
            let up = |k: f64| (f64::from(row) + k) / f64::from(rows);
            if row > 0 {
                it.rest
                    .line(&[at(0.03, up(0.0)), at(0.97, up(0.03))], "m 1.1 fine");
            }
            let many = (long(side) * (1.0 - up(0.5)) / 28.0).round();
            for k in 0..many as usize {
                let along = (k as f64 + if row % 2 == 0 { 0.65 } else { 0.35 }) / many;
                it.rest
                    .line(&[at(along, up(0.05)), at(along, up(0.92))], "m 1.1 fine");
            }
        }
    }
    // A window in each of the walls that is not against the nave.
    for pair in plan.windows(2).skip(1).take(3) {
        let [[a, b], [c, d]] = [pair[0], pair[1]];
        let way = unit([c - a, d - b, 0.0]);
        let on = Wall(
            [(a + c) / 2.0, (b + d) / 2.0, 0.0],
            way,
            [-way[1], way[0], 0.0],
        );
        pointed(&mut it.rest, &on, [0.0, 34.0], 9.0, 72.0);
    }
}

/// The bell turret: a slim stone shaft with an opening to each side, a blue spire
/// with eight slopes, and a gilded cross.
fn turret(it: &mut House) {
    let (x, w) = (TURRET, SLIM);
    let foot = NAVE.at(1.0, x, NAVE.up(w), 0.0)[2] - 12.0;
    let mut shaft = Sheet::default();
    shaft.edged(BOLD, |piece| {
        piece.walls([x - w, -w, foot], [x + w, w, SPIRE - 3.0], STONE);
    });
    // The line round its foot leans with it, or one side of it would be under the stone.
    NAVE.foot(&mut shaft, [x, 0.0], [w, w]);
    let mut rest = Sheet::default();
    for (along, way) in [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
    ] {
        let on = Wall(add([x, 0.0, SPIRE - 34.0], mul(way, w)), along, way);
        rest.card(&on, &lancet([0.0, 0.0], 9.5, 29.0), 0.8, PALE, EDGE);
        rest.card(
            &on,
            &lancet([0.0, 2.0], 6.5, 23.0),
            1.5,
            Paint('u', 0, -6),
            MARK,
        );
        let bell = [
            [-5.0, 6.0],
            [5.0, 6.0],
            [3.2, 9.0],
            [2.6, 15.0],
            [-2.6, 15.0],
            [-3.2, 9.0],
        ];
        rest.card(&on, &bell, 2.2, GOLD, MARK);
    }
    let eight = |r: f64, z: f64| -> Vec<V> {
        (0..8)
            .map(|k| (f64::from(k) + 0.5) * std::f64::consts::FRAC_PI_4)
            .map(|a| [x + r * a.cos(), r * a.sin(), z])
            .collect()
    };
    let tip = [x, 0.0, SPIRE + 116.0];
    // Its foot goes out over the shaft as a bell does.
    let (rim, waist, under) = (
        eight(29.0, SPIRE),
        eight(18.5, SPIRE + 25.0),
        eight(21.0, SPIRE - 6.0),
    );
    // Its ribs pale far off, so that it stays blue there.
    rest.piece(Some(("outline", JOINT)), |piece| {
        for k in 0..8 {
            let next = (k + 1) % 8;
            piece.quad([rim[k], rim[next], waist[next], waist[k]], BLUE);
            piece.tri([waist[k], waist[next], tip], BLUE);
        }
    });
    shaft.edged(EDGE, |piece| {
        for k in 0..8 {
            let next = (k + 1) % 8;
            piece.quad([under[k], under[next], rim[next], rim[k]], PALE);
        }
        piece.fan(&under, PALE);
    });
    for (low, high) in rim.into_iter().zip(waist) {
        rest.line(&[low, high, tip], "I 1.2 fine");
    }
    let z = tip[2] - 5.0;
    // Edges that pale too, or it would be a black cross far off and not a gold one.
    rest.edged("I 1.1 fine", |piece| {
        piece.cuboid([x - 5.0, -5.0, z], [x + 5.0, 5.0, z + 8.0], GOLD);
        piece.cuboid([x - 2.6, -2.6, z + 8.0], [x + 2.6, 2.6, z + 38.0], GOLD);
        for (a, b) in [(x - 12.0, x - 2.6), (x + 2.6, x + 12.0)] {
            piece.cuboid([a, -2.6, z + 21.0], [b, 2.6, z + 26.2], GOLD);
        }
    });
    // It leans a little more than the walls do, out of its foot.
    let bowed = |[x, y, z]: V| [x - (z - foot) * 0.035, y + (z - foot) * 0.01, z];
    shaft.moved(bowed);
    rest.moved(bowed);
    it.base.0.append(&mut shaft.0);
    it.rest.0.append(&mut rest.0);
}
