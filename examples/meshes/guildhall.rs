//! The guildhall, the town's one great building: a hall of ashlar with a timbered
//! floor over it, a vermilion roof, and a stair turret under a blue spire.

use crate::houses::*;
use crate::kit::*;

pub const NAME: &str = "guildhall";

/// Half the ground floor, and how far the floor over it stands out all round.
const HX: f64 = 94.0;
const HY: f64 = 72.0;
const OUT: f64 = 7.0;
/// Half the upper floor.
const UX: f64 = HX + OUT;
const UY: f64 = HY + OUT;
const Z1: f64 = 116.0;
const Z2: f64 = 206.0;

/// The roof, whose middle is over the origin, so one slope of tiles does for both.
const PITCH: f64 = 1.5;
const EAVE: f64 = 13.0;
const THICK: f64 = 10.0;
const RX: f64 = UX + 11.0;
const RY: f64 = UY + EAVE;
const RISE: f64 = UY * PITCH;

/// The middle of the turret, and its corners' distance from it, below and at the bells.
const TURRET: P = [-79.0, 71.0];
const SHAFT: f64 = 34.0;
const BELLS: f64 = 39.0;
/// Where the turret widens, where its bells are, and the foot and the tip of its spire.
const FLARE: f64 = 248.0;
const BELFRY: f64 = 268.0;
const SPIRE: f64 = 308.0;
const TIP: f64 = 442.0;
/// A seed that gives many tiles a wash of their own, well apart.
const TILES: u64 = 2074;
/// Where the long side of the hall, on the left, runs into the turret, and how far
/// forward the roof comes there.
const LEFT: f64 = 48.0;
const CUT: f64 = 53.0;

// The light pales what is in no ramp, so these are put on a little darker.
const VERMILION: Paint = Paint('V', 1, -4);
const BLUE: Paint = Paint('A', 0, -3);
const GOLD: Paint = Paint('O', 0, 0);
const WHITE: Paint = Paint('P', 0, 0);
const DRESSED: Paint = Paint('4', 0, 2);
const ASHLAR: Paint = Paint('s', 0, 3);
const ROSE: Paint = Paint('T', -6, 15);
const ROSE_SHADE: Paint = Paint('T', -6, 4);

/// How far the blue band and the stones of an arch stand out of their wall: the ink of
/// what is behind them would come through a card.
const BAND: f64 = 5.5;
const REVEAL: f64 = 9.0;
/// The step before the doors: how far out it comes, and how high.
const STEP: P = [13.0, 5.0];
/// The middle of the doors, and of the oriel over them.
const DOOR: f64 = 22.0;

const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];

/// A place on the slope `s`, at `a` along the ridge, `t` of the way up from the eave
/// and `h` over it.
fn slope(s: f64, a: f64, t: f64, h: f64) -> V {
    let out = unit([0.0, PITCH, 1.0]);
    let k = (a + RX) / (2.0 * RX) * STRIPS as f64;
    let low = k.floor().clamp(0.0, STRIPS as f64 - 1.0);
    let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
    // On the two triangles of its strip and not between them.
    let u = k - low;
    let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
    let b = RY * (1.0 - t);
    let z = Z2 + THICK * 1.6 + (UY - b) * PITCH - sag;
    if t == 1.0 {
        return [a, 0.0, z + h / out[2]];
    }
    [a, s * (b + out[1] * h), z + out[2] * h]
}

/// The place on the roof's cover over or under a place of the ground.
fn on_roof([x, y]: P) -> V {
    slope(y.signum(), x, 1.0 - y.abs() / RY, OVER + 0.2)
}

/// A pointed arch from its foot at `y`, round against the clock.
fn arch(x: f64, y: f64, half: f64, high: f64) -> Vec<P> {
    let bow = [(1.0, 0.0), (0.88, 0.55), (0.53, 1.02), (0.0, 1.4)];
    let spring = y + high - half * 1.4;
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

/// A shape all of whose rim is seen from `middle`, as a fan would not have it.
fn star(out: &mut Sheet, on: &Wall, middle: P, rim: &[P], h: f64, paint: Paint) {
    let mut points = on.all(&[middle], h);
    points.extend(on.all(rim, h));
    points.push(points[1]);
    out.edged(EDGE, |piece| piece.fan(&points, paint));
}

/// Half a shape and its mirror image, from its foot up to its tip and down again.
fn mirrored(half: &[P], tip: P) -> Vec<P> {
    let mut rim = half.to_vec();
    rim.push(tip);
    rim.extend(half.iter().rev().map(|p| [-p[0], p[1]]));
    rim
}

/// How far what is round is turned out of square: a side quite along the light would
/// be shaded in specks.
const TWIST: f64 = 0.08;

/// A corner of a ring of `n` about a place, whose first side faces the front.
fn ring([x, y]: P, n: usize, r: f64, k: usize, z: f64) -> V {
    let turn = (k as f64 - 0.5) / n as f64 * std::f64::consts::TAU - TWIST;
    [x + r * turn.sin(), y + r * turn.cos(), z]
}

/// The sides of what is round, between the radii and heights of its profile.
fn turned(piece: &mut Piece, at: P, n: usize, profile: &[P], paint: Paint) {
    for pair in profile.windows(2) {
        let ([r0, z0], [r1, z1]) = (pair[0], pair[1]);
        for k in 0..n {
            let low = [ring(at, n, r0, k, z0), ring(at, n, r0, k + 1, z0)];
            let high = [ring(at, n, r1, k + 1, z1), ring(at, n, r1, k, z1)];
            piece.quad([low[0], low[1], high[0], high[1]], paint);
        }
    }
}

/// A side of the turret to draw on, the front one first.
fn side(k: usize, r: f64) -> Wall {
    let (a, b) = (ring(TURRET, 8, r, k, 0.0), ring(TURRET, 8, r, k + 1, 0.0));
    let along = unit(add(b, mul(a, -1.0)));
    Wall(mul(add(a, b), 0.5), along, [-along[1], along[0], 0.0])
}

/// A tall window under a pointed arch, of two lights and a red flower over them.
fn lancet(out: &mut Sheet, on: &Wall, [x, y]: P, [half, high]: P) {
    let lift = LIFT * 3.6;
    out.card(on, &arch(x, y, half + 3.4, high + 4.5), lift, WHITE, EDGE);
    let glass = lift + 0.7;
    out.card(on, &arch(x, y, half, high), glass, Paint('B', 0, 0), MARK);
    let spring = y + high - half * 1.4;
    let over = glass + 0.5;
    out.line(&on.all(&[[x, y], [x, spring - 1.0]], over), "P 1.4");
    for s in [-1.0, 1.0] {
        let light = [
            [x, spring - 1.0],
            [x + s * half * 0.5, spring + half * 0.42],
            [x + s * half * 0.94, spring],
        ];
        out.line(&on.all(&light, over), "P 1.4");
        // A lead each way in each light.
        let mut z = y + half;
        while z < spring {
            out.line(
                &on.all(&[[x, z], [x + s * half, z - half]], glass),
                "b 0.5 fine",
            );
            out.line(
                &on.all(&[[x, z - half], [x + s * half, z]], glass),
                "b 0.5 fine",
            );
            z += half;
        }
    }
    let r = half * 0.27;
    let c = spring + half * 0.72;
    let flower = [[x, c - r], [x + r, c], [x, c + r], [x - r, c]];
    out.card(on, &flower, over + 0.3, VERMILION, MARK);
    out.card(
        on,
        &rect(x - half - 5.5, y - 4.5, x + half + 5.5, y),
        lift + 1.0,
        WHITE,
        EDGE,
    );
}

/// An arch of the ground floor: what is seen in it, and its stones in two paints.
fn portal(
    out: &mut Sheet,
    on: &Wall,
    x: f64,
    [half, high]: P,
    wide: f64,
    fill: Paint,
    stones: [Paint; 2],
) {
    let lift = LIFT * 2.0;
    out.card(on, &arch(x, 0.0, half, high), lift, fill, EDGE);
    let (inner, outer) = (
        arch(x, 0.0, half, high),
        arch(x, 0.0, half + wide, high + wide * 1.2),
    );
    // From the right foot over to the left, each bend of the arch two stones.
    let between = |ring: &[P], k: usize| {
        let (p, q) = (ring[1 + k / 2], ring[1 + k.div_ceil(2)]);
        [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]
    };
    // Each stone stands out of the wall, with a side to the opening and one outward.
    let mut stone = |[a, b, c, d]: [P; 4], paint: Paint| {
        out.edged(EDGE, |piece| {
            let face = |p: P| on.at(p, REVEAL);
            piece.quad([a, b, c, d].map(face), paint);
            piece.quad([on.at(a, lift), face(a), face(d), on.at(d, lift)], paint);
            piece.quad([on.at(b, 0.0), face(b), face(c), on.at(c, 0.0)], paint);
        });
    };
    stone([inner[1], outer[1], outer[2], inner[2]], DRESSED);
    stone([inner[8], outer[8], outer[0], inner[0]], DRESSED);
    for k in 2..14 {
        let (low, high) = (k, k + 1);
        stone(
            [
                between(&inner, low),
                between(&outer, low),
                between(&outer, high),
                between(&inner, high),
            ],
            stones[k % 2],
        );
    }
}

/// Boards from foot to arch, hung on two straps.
fn boards(out: &mut Sheet, on: &Wall, x: f64, [half, high]: P, strap: Nib) {
    let lift = LIFT * 2.0 + 0.3;
    for k in 1..6 {
        let t = f64::from(k) / 3.0 - 1.0;
        let top = high - half * 1.4 * t.abs().powf(1.6);
        out.line(
            &on.all(&[[x + t * half, 1.0], [x + t * half, top - 2.0]], lift),
            MARK,
        );
    }
    for t in [0.2, 0.6] {
        for s in [-1.0, 1.0] {
            out.line(
                &on.all(
                    &[[x + s * half, high * t], [x + s * half * 0.25, high * t]],
                    lift,
                ),
                strap,
            );
        }
    }
}

/// A dormer on the slope `s` at `a` along the ridge, its front `y` from under it.
fn dormer(out: &mut Sheet, s: f64, a: f64, y: f64, half: f64) {
    let foot = on_roof([a, s * y])[2] - 3.0;
    let (eave, tip) = (foot + 30.0, foot + 30.0 + half * 1.45);
    // Where the roof is as high as this, by halves.
    let meets = |x: f64, z: f64| {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..24 {
            let t = (low + high) / 2.0;
            if slope(s, x, t, OVER)[2] < z {
                low = t
            } else {
                high = t
            }
        }
        slope(s, x, low, OVER)
    };
    let front = Wall([a, s * y, 0.0], X, [0.0, s, 0.0]);
    out.edged(JOINT, |piece| {
        // Its walls end a little under its roof, or their lines would show on it.
        let top = eave - 4.0;
        let face = [
            [-half, foot],
            [half, foot],
            [half, top],
            [0.0, tip - 6.0],
            [-half, top],
        ];
        piece.fan(&front.all(&face, 0.0), WHITE);
        for x in [-half, half] {
            let cheek = [
                front.at([x, foot], 0.0),
                front.at([x, top], 0.0),
                meets(a + x, top),
            ];
            piece.tri(cheek, ROSE);
        }
    });
    for x in [-half + 2.5, half - 2.5] {
        let post = front.all(&[[x, foot + 3.0], [x, eave - 5.0]], 0.6);
        out.line(&post, "v 4");
    }
    lancet(out, &front, [0.0, foot + 9.0], [half * 0.42, 32.0]);
    out.edged(BOLD, |piece| {
        for x in [-half - 6.0, half + 6.0] {
            let low = eave - 6.0 * 1.45;
            piece.quad(
                [
                    front.at([x, low], 7.0),
                    front.at([0.0, tip], 7.0),
                    meets(a, tip),
                    meets(a + x, low),
                ],
                BLUE,
            );
        }
    });
    out.edged(MARK, |piece| {
        for x in [-half - 6.0, half + 6.0] {
            let low = eave - 6.0 * 1.45;
            piece.fan(
                &front.all(
                    &[[x, low], [0.0, tip], [0.0, tip - 6.0], [x, low - 5.0]],
                    7.0,
                ),
                WHITE,
            );
        }
    });
    bead(out, [a, s * (y + 5.0)], tip + 4.0, [4.0, 7.0]);
}

/// A gilded knob.
fn bead(out: &mut Sheet, at: P, z: f64, [r, high]: P) {
    out.piece(Some(("outline", JOINT)), |piece| {
        turned(
            piece,
            at,
            6,
            &[[0.0, z - high], [r, z - high * 0.2], [0.0, z + high]],
            GOLD,
        );
    });
}

pub fn building() -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(11 * 7919));
    let mut roof = Sheet::default();
    walls(&mut it, &mut hand);
    front(&mut it.rest, &mut hand);
    sides(&mut it.rest, &mut hand);
    turret(&mut it);
    great_roof(&mut roof, &mut it.skin);
    chimney(&mut it.base, &mut it.rest);
    // Its walls lean to stand with their tops under the roof, and its floors are out
    // of level. What is over them stays as it is.
    let settled = |[x, y, z]: V| {
        let low = z.min(Z2);
        let floor = x * 0.06 * low * (Z2 - low) / (Z2 * Z2);
        [x + (low - Z2) * 0.022, y + (low - Z2) * 0.008, z + floor]
    };
    it.base.moved(settled);
    it.rest.moved(settled);
    it.rest.0.append(&mut roof.0);
    it
}

fn walls(it: &mut House, hand: &mut Hand) {
    it.base.edged(BOLD, |piece| {
        let (a, b) = ([-HX, -HY, 0.0], [HX, HY, Z1 + 4.0]);
        piece.walls(a, b, ASHLAR);
        piece.level(a, b, 0.0, ASHLAR);
    });
    // The step before the doors, and the buttresses.
    it.base.edged(JOINT, |piece| {
        // Its left end is within the turret.
        let [out, high] = STEP;
        piece.cuboid([-52.0, HY - 2.0, 0.0], [HX - 2.0, HY + out, high], DRESSED);
    });
    for (x, y, out) in [
        (HX, -HY + 9.0, X),
        (HX, 6.0, X),
        (-HX, -HY + 9.0, mul(X, -1.0)),
    ] {
        let on = Wall([x, y, 0.0], Y, out);
        it.base.edged(JOINT, |piece| {
            let at = |s: f64, z: f64, h: f64| on.at([s * 8.0, z], h);
            for (z, h, u, i) in [(0.0, 17.0, 62.0, 17.0), (62.0, 17.0, 88.0, 0.0)] {
                piece.quad(
                    [at(-1.0, z, h), at(1.0, z, h), at(1.0, u, i), at(-1.0, u, i)],
                    DRESSED,
                );
            }
            for s in [-1.0, 1.0] {
                piece.fan(
                    &[
                        at(s, 0.0, -1.0),
                        at(s, 0.0, 17.0),
                        at(s, 62.0, 17.0),
                        at(s, 88.0, 0.0),
                        at(s, 88.0, -1.0),
                    ],
                    DRESSED,
                );
            }
        });
        // Where it comes out of the wall there is no edge.
        let joint = [[-8.0, 0.0], [-8.0, 88.0], [8.0, 88.0], [8.0, 0.0]];
        it.base.line(&on.all(&joint, 0.3), JOINT);
    }

    it.rest.edged(BOLD, |piece| {
        piece.walls([-UX, -UY, Z1], [UX, UY, Z2], ROSE);
        piece.level([-UX, -UY, Z1], [UX, UY, Z1], Z1, Paint('v', 0, 0));
        for x in [-UX, UX] {
            piece.tri(
                [[x, -UY, Z2], [x, UY, Z2], [x, 0.0, Z2 + THICK * 0.6 + RISE]],
                ROSE,
            );
        }
    });
    // Along the foot of the upper floor a blue band with gold lozenges, and the
    // painted shade under it on the stones. In front and on the left it runs into the turret.
    let left = TURRET[0] + SHAFT * 0.9;
    for (way, out, stone, wall, a, b, many) in [
        (X, Y, HY, UY, left, UX, 7),
        (X, mul(Y, -1.0), HY, UY, -UX, UX, 9),
        (Y, X, HX, UX, -UY, UY, 7),
        (Y, mul(X, -1.0), HX, UX, -UY, LEFT + 10.0, 5),
    ] {
        let on = Wall(mul(out, wall), way, out);
        // Two bands meet at a corner of the hall.
        let outer = |x: f64| {
            if x.abs() < UY {
                x
            } else {
                x + BAND * x.signum()
            }
        };
        let (foot, top) = (Z1 - 5.0, Z1 + 9.0);
        it.rest.edged(JOINT, |piece| {
            let face = rect(outer(a), foot, outer(b), top).map(|p| on.at(p, BAND));
            piece.quad(face, BLUE);
            piece.quad(
                [face[3], face[2], on.at([b, top], 0.0), on.at([a, top], 0.0)],
                BLUE,
            );
        });
        for k in 0..many {
            let x = a + (b - a) * (f64::from(k) + 0.5) / f64::from(many);
            // The oriel's foot hides two of them.
            if out == Y && (x - DOOR).abs() < 20.0 {
                continue;
            }
            let r = hand.0.range(4.2, 5.0);
            let z = Z1 + 2.0;
            let mark = [[x, z - r], [x + r, z], [x, z + r], [x - r, z]];
            it.rest.card(&on, &mark, BAND + 0.7, GOLD, MARK);
        }
        let on = Wall(mul(out, stone), way, out);
        let end = if way == X { HX } else { HY };
        let (a, b) = (a.max(-end), b.min(end));
        it.rest
            .plain(|piece| piece.fan(&on.all(&rect(a, Z1 - 17.0, b, Z1), 0.7), Paint('3', 0, 0)));
    }
}

fn front(out: &mut Sheet, hand: &mut Hand) {
    let on = Wall([0.0, HY, STEP[1]], X, Y);
    let shade = Paint('2', 0, -4);
    portal(
        out,
        &on,
        -26.0,
        [13.0, 67.0],
        5.5,
        shade,
        [VERMILION, WHITE],
    );
    portal(out, &on, 71.0, [13.0, 67.0], 5.5, shade, [VERMILION, WHITE]);
    portal(out, &on, DOOR, [21.0, 80.0], 6.5, VERMILION, [BLUE, WHITE]);
    boards(out, &on, DOOR, [21.0, 80.0], "O 2.4");
    lancet(out, &on, [-26.0, 19.0], [8.0, 36.0]);
    // A counter on the step, with cloths on it.
    let mut heap = |[a, b]: P, [low, high]: P, deep: f64, paint: Paint| {
        out.edged(EDGE, |piece| {
            piece.cuboid(on.at([a, low], 0.5), on.at([b, high], deep), paint)
        });
    };
    heap([58.5, 83.5], [0.0, 21.0], 11.0, Paint('w', 0, 0));
    heap([60.0, 70.0], [21.0, 30.0], 9.0, BLUE);
    heap([72.0, 82.0], [21.0, 27.0], 9.5, Paint('f', 0, 0));
    out.card(
        &on,
        &rect(63.0, 6.0, 79.0, 21.0),
        11.7,
        Paint('k', 0, 0),
        MARK,
    );

    let on = Wall([0.0, UY, Z1], X, Y);
    let high = Z2 - Z1;
    out.plain(|piece| {
        piece.fan(
            &on.all(&rect(-50.0, high - 20.0, UX, high + 2.0), 0.7),
            ROSE_SHADE,
        )
    });
    for x in [-9.0, 53.0, UX - 4.5] {
        hand.beam(out, &on, [x, 8.0], [x, high], 9.0, 1.8);
    }
    hand.beam(out, &on, [-50.0, high - 8.0], [UX, high - 8.0], 8.0, 2.4);
    for x in [-28.0, 75.0] {
        lancet(out, &on, [x, 19.0], [12.0, 50.0]);
    }

    // The oriel over the doors.
    let (foot, top) = (Z1 + 15.0, Z2 - 11.0);
    let rim: [P; 4] = [
        [DOOR - 29.0, UY],
        [DOOR - 20.0, UY + 13.0],
        [DOOR + 20.0, UY + 13.0],
        [DOOR + 29.0, UY],
    ];
    out.edged(JOINT, |piece| {
        for p in rim.windows(2) {
            let at = |k: usize, z: f64| [p[k][0], p[k][1], z];
            piece.quad([at(0, foot), at(1, foot), at(1, top), at(0, top)], BLUE);
        }
        // Its foot comes to a point before the blue band.
        let y = UY + BAND + 0.7;
        let x = 29.0 - 9.0 * (y - UY) / 13.0;
        let foot_rim = [[DOOR - x, y], rim[1], rim[2], [DOOR + x, y]];
        for p in foot_rim.windows(2) {
            let [a, b] = [p[0], p[1]].map(|[x, y]| [x, y, foot]);
            piece.tri([a, b, [DOOR, y, foot - 21.0]], VERMILION);
        }
        piece.fan(&rim.map(|[x, y]| [x, y, top]), BLUE);
    });
    let face = Wall([DOOR, UY + 13.0, foot], X, Y);
    lancet(out, &face, [0.0, 14.0], [12.0, 38.0]);
    out.line(&face.all(&[[-19.0, 5.0], [19.0, 5.0]], 0.5), "O 2");
    for s in [-1.0, 1.0] {
        let (a, b) = (
            [DOOR + s * 20.0, UY + 13.0, foot],
            [DOOR + s * 29.0, UY, foot],
        );
        let along = unit(add(b, mul(a, -1.0)));
        let on = Wall(
            mul(add(a, b), 0.5),
            along,
            [-along[1] * s, along[0] * s, 0.0],
        );
        out.card(
            &on,
            &arch(0.0, 14.0, 5.0, 36.0),
            0.8,
            Paint('B', 0, 0),
            "P 1.6",
        );
    }

    // The guild's sign on its iron, at the corner.
    let sign = Wall([UX + 12.5, UY + 2.0, Z1 + 32.0], X, Y);
    let round = |r: f64| {
        (0..8)
            .map(|k| ring([0.0, 0.0], 8, r, k, 0.0))
            .map(|p| [p[0], p[1]])
            .collect::<Vec<P>>()
    };
    out.line(&sign.all(&[[-15.0, 19.0], [14.0, 19.0]], 0.0), "I 2.2");
    out.line(&sign.all(&[[0.0, 19.0], [0.0, 12.0]], 0.0), "I 1.6");
    out.card(&sign, &round(14.0), 0.0, GOLD, JOINT);
    for s in [-1.0, 1.0] {
        let shield = [
            [0.0, -9.0],
            [7.0, -1.0],
            [7.0, 7.0],
            [-7.0, 7.0],
            [-7.0, -1.0],
        ];
        out.card(&sign, &shield, s, BLUE, MARK);
    }
}

/// The two gables and the back.
fn sides(out: &mut Sheet, hand: &mut Hand) {
    let high = Z2 - Z1;
    for s in [1.0, -1.0] {
        let way = [s, 0.0, 0.0];
        let low = Wall([s * HX, 0.0, 0.0], Y, way);
        lancet(out, &low, [-22.0, 34.0], [10.0, 42.0]);
        if s > 0.0 {
            lancet(out, &low, [39.0, 34.0], [10.0, 42.0]);
        }
        let on = Wall([s * UX, 0.0, Z1], Y, way);
        out.plain(|piece| {
            for t in [-1.0, 1.0] {
                let r = high + RISE;
                let band = [
                    [t * UY, high - 16.0],
                    [t * UY, high],
                    [0.0, r],
                    [0.0, r - 28.0],
                ];
                piece.fan(&on.all(&band, 0.7), ROSE_SHADE);
            }
        });
        let tie = high + RISE * 0.3;
        // On the left the turret stands before the wall's end.
        let end = if s > 0.0 { 0.955 * UY } else { LEFT - 6.0 };
        for x in [-0.955 * UY, end, -26.0, 26.0] {
            hand.beam(out, &on, [x, 8.0], [x, high - 4.0], 9.0, 1.8);
        }
        hand.beam(out, &on, [-0.95 * UY, high * 0.9], [-30.0, 12.0], 7.5, 0.9);
        hand.beam(
            out,
            &on,
            [-UY, high],
            [if s > 0.0 { UY } else { LEFT - 1.0 }, high],
            9.0,
            2.7,
        );
        for t in [-1.0, 1.0] {
            hand.beam(out, &on, [t * 26.0, high + 4.0], [t * 20.0, tie], 8.0, 0.9);
        }
        hand.beam(out, &on, [-52.0, tie], [52.0, tie], 8.5, 1.8);
        lancet(out, &on, [0.0, 20.0], [14.0, 54.0]);
        // A wheel of colored glass under the ridge.
        let c = tie + 24.0;
        let wheel = |r: f64, k: usize| {
            let p = ring([0.0, c], 8, r, k, 0.0);
            [p[0], p[1]]
        };
        let rim = |r: f64| (0..8).map(|k| wheel(r, k)).collect::<Vec<P>>();
        out.card(&on, &rim(16.0), LIFT * 3.0, WHITE, EDGE);
        out.card(&on, &rim(12.5), LIFT * 3.0 + 0.7, BLUE, MARK);
        let points: Vec<P> = (0..8).map(|k| wheel([4.0, 10.0][k % 2], k)).collect();
        star(out, &on, [0.0, c], &points, LIFT * 3.0 + 1.4, GOLD);
    }

    let back = Wall([0.0, -HY, 0.0], X, mul(Y, -1.0));
    let green = Paint('f', 0, 0);
    portal(out, &back, 0.0, [19.0, 78.0], 6.0, green, [DRESSED, WHITE]);
    boards(out, &back, 0.0, [19.0, 78.0], "I 1.8 fine");
    for x in [-57.0, 57.0] {
        lancet(out, &back, [x, 34.0], [10.0, 42.0]);
    }
    let on = Wall([0.0, -UY, Z1], X, mul(Y, -1.0));
    out.plain(|piece| {
        piece.fan(
            &on.all(&rect(-UX, high - 20.0, UX, high + 2.0), 0.7),
            ROSE_SHADE,
        )
    });
    for s in [-1.0, 1.0] {
        for (a, b) in [
            ([s * 90.0, high * 0.85], [s * 56.0, 12.0]),
            ([s * 56.0, high * 0.85], [s * 90.0, 12.0]),
        ] {
            hand.beam(
                out,
                &on,
                a,
                b,
                7.5,
                if a[0] == s * 90.0 { 0.9 } else { 1.4 },
            );
        }
        for x in [UX - 4.5, 50.0, 21.0] {
            hand.beam(out, &on, [s * x, 8.0], [s * x, high], 9.0, 1.8);
        }
    }
    hand.beam(out, &on, [-UX, high - 8.0], [UX, high - 8.0], 8.0, 2.4);
    lancet(out, &on, [0.0, 19.0], [12.0, 50.0]);
}

fn turret(it: &mut House) {
    it.base.edged(BOLD, |piece| {
        turned(
            piece,
            TURRET,
            8,
            &[[0.0, 0.0], [SHAFT, 0.0], [SHAFT, FLARE]],
            ASHLAR,
        );
    });
    let out = &mut it.rest;
    // Where the walls run into it.
    for (k, axis, wall, low, high) in [
        (2, 1, HY, 0.0, Z1),
        (2, 1, UY, Z1, Z2 - 4.0),
        (5, 0, -HX, 0.0, Z1),
        (5, 0, -UX, Z1, FLARE - 2.0),
        (1, 1, HY + STEP[0], 0.0, STEP[1]),
    ] {
        let on = side(k, SHAFT);
        let along = (wall - on.0[axis]) / on.1[axis];
        out.line(&on.all(&[[along, low], [along, high]], 0.3), JOINT);
    }
    // A course round it, the flare under the bells, and a painted band.
    out.edged(EDGE, |piece| {
        turned(
            piece,
            TURRET,
            8,
            &[
                [SHAFT, Z1 + 9.0],
                [SHAFT + 2.5, Z1 + 10.5],
                [SHAFT + 2.5, Z1 + 16.0],
                [SHAFT, Z1 + 18.0],
            ],
            DRESSED,
        );
    });
    out.edged(JOINT, |piece| {
        turned(
            piece,
            TURRET,
            8,
            &[[SHAFT, FLARE - 2.0], [BELLS + 1.5, FLARE + 8.0]],
            DRESSED,
        );
        turned(
            piece,
            TURRET,
            8,
            &[[BELLS + 1.5, FLARE + 8.0], [BELLS + 1.5, BELFRY]],
            VERMILION,
        );
        turned(
            piece,
            TURRET,
            8,
            &[[BELLS + 1.5, BELFRY], [BELLS, BELFRY], [BELLS, SPIRE + 4.0]],
            WHITE,
        );
    });
    for k in 0..8 {
        let on = side(k, BELLS + 1.5);
        let z = (FLARE + 8.0 + BELFRY) / 2.0;
        for x in [-8.0, 8.0] {
            out.card(
                &on,
                &[[x, z - 3.6], [x + 3.6, z], [x, z + 3.6], [x - 3.6, z]],
                0.8,
                WHITE,
                MARK,
            );
        }
        // The roof hides the side turned to it.
        if k == 4 {
            continue;
        }
        let on = side(k, BELLS);
        out.card(
            &on,
            &arch(0.0, BELFRY + 4.0, 10.0, 35.0),
            0.8,
            Paint('u', 0, -6),
            EDGE,
        );
        let bell = [[6.5, 9.0], [6.5, 11.5], [4.5, 14.0], [3.6, 21.0]];
        let bell: Vec<P> = mirrored(&bell, [0.0, 24.0])
            .iter()
            .map(|p| [p[0], p[1] + BELFRY])
            .collect();
        out.card(&on, &bell, 1.5, GOLD, MARK);
    }

    // The spire bends a little toward its tip, and its ribs are gilded.
    let profile: [P; 4] = [
        [50.0, SPIRE],
        [35.0, SPIRE + 35.0],
        [17.0, SPIRE + 87.0],
        [0.0, TIP],
    ];
    let bent = |[x, y, z]: V| {
        let t = ((z - SPIRE) / (TIP - SPIRE)).max(0.0);
        [x + 5.0 * t * t, y - 2.0 * t * t, z]
    };
    let mut spire = Sheet::default();
    spire.edged("I 2 crease 70", |piece| {
        turned(piece, TURRET, 8, &profile, BLUE);
        turned(
            piece,
            TURRET,
            8,
            &[[0.0, SPIRE + 3.0], profile[0]],
            Paint('A', 0, -12),
        );
    });
    for k in 0..8 {
        let rib = |more: f64| profile.map(|[r, z]| ring(TURRET, 8, r + more, k, z));
        spire.line(&rib(0.4), "I 4.2");
        spire.line(&rib(1.6), "O 2.4");
        // A gold star on each side, low and high by turns.
        for (z, r) in [(SPIRE + 17.0, 42.7), (SPIRE + 60.0, 26.4)] {
            let z = z + if k % 2 == 0 { 5.0 } else { -4.0 };
            let r = r - if k % 2 == 0 { 1.9 } else { -1.6 };
            let on = side(k, r);
            let leaf = 3.4;
            // It leans as the slate under it does.
            let star = [[0.0, -leaf], [leaf, 0.0], [0.0, leaf], [-leaf, 0.0]]
                .map(|p| on.at([p[0], z + p[1]], 1.2 - p[1] * 0.4));
            spire.edged(MARK, |piece| piece.fan(&star, GOLD));
        }
        // The feet of its slates.
        for z in [12.0, 27.0, 44.0, 61.0, 78.0] {
            let r = if z < 35.0 {
                50.0 - z * 15.0 / 35.0
            } else {
                35.0 - (z - 35.0) * 18.0 / 52.0
            };
            let on = side(k, r);
            let half = r * 0.383 - 3.0;
            spire.line(
                &on.all(&[[-half, SPIRE + z], [half, SPIRE + z]], 0.6),
                "m 1 fine",
            );
        }
    }
    let [x, y, _] = bent([TURRET[0], TURRET[1], TIP]);
    spire.moved(bent);
    bead(&mut spire, [x, y], TIP + 2.0, [7.0, 10.0]);
    out.0.append(&mut spire.0);
    // The cock on his vane, broad to the side the town is most seen from.
    let vane = Wall(
        [x, y, TIP + 10.0],
        unit([0.9, 0.44, 0.0]),
        unit([-0.44, 0.9, 0.0]),
    );
    out.line(&vane.all(&[[0.0, -2.0], [0.0, 13.0]], 0.0), "I 3");
    for way in [vane.1, vane.2] {
        let on = Wall(vane.0, way, way);
        out.line(&on.all(&[[-11.0, 5.0], [11.0, 5.0]], 0.0), "O 2.6");
    }
    let cock = [
        [-2.0, 10.0],
        [2.0, 10.0],
        [9.0, 15.0],
        [11.0, 22.0],
        [17.0, 27.0],
        [12.0, 29.5],
        [12.5, 34.0],
        [10.0, 32.0],
        [8.0, 35.0],
        [5.5, 30.0],
        [2.5, 25.5],
        [-3.0, 24.5],
        [-9.0, 31.0],
        [-15.0, 34.0],
        [-19.0, 29.0],
        [-19.0, 21.0],
        [-12.0, 15.0],
    ];
    star(
        out,
        &vane,
        [0.0, 16.0],
        &cock.map(|[x, z]| [x, z - 3.0]),
        0.0,
        GOLD,
    );

    // A door, two lights up the stair, and the banner.
    let front = side(0, SHAFT);
    out.card(&front, &arch(0.0, 0.0, 10.5, 54.0), 1.0, DRESSED, EDGE);
    out.card(&front, &arch(0.0, 0.0, 8.0, 50.0), 1.8, BLUE, EDGE);
    for (k, z) in [(1, 62.0), (7, 80.0), (1, 160.0), (6, 170.0)] {
        let on = side(k, SHAFT);
        out.card(&on, &arch(0.0, z, 7.5, 33.0), 1.0, WHITE, EDGE);
        out.card(
            &on,
            &arch(0.0, z + 3.0, 4.5, 26.0),
            1.8,
            Paint('B', 0, 0),
            MARK,
        );
    }
    let (top, mid, low) = (235.0, 186.0, 150.0);
    out.edged(JOINT, |piece| {
        piece.fan(&front.all(&rect(-13.0, mid, 13.0, top), 4.0), VERMILION);
        for s in [-1.0, 1.0] {
            let tail = [
                [0.0, low + 12.0],
                [s * 13.0, low],
                [s * 13.0, mid],
                [0.0, mid],
            ];
            piece.fan(&front.all(&tail, 4.0), BLUE);
        }
    });
    out.line(&front.all(&[[-13.0, mid], [13.0, mid]], 4.4), "O 2.4");
    out.line(&front.all(&[[-17.0, top], [17.0, top]], 5.0), "I 4.6");
    out.line(&front.all(&[[-17.0, top], [17.0, top]], 6.0), "O 3");
    // The builders' badge, a gold tower.
    let tower = [
        [8.0, 194.0],
        [6.6, 198.0],
        [5.5, 214.0],
        [8.5, 217.0],
        [8.5, 226.0],
        [4.0, 226.0],
        [2.8, 221.0],
    ];
    star(
        out,
        &front,
        [0.0, 209.0],
        &mirrored(&tower, [0.0, 221.0]),
        4.8,
        GOLD,
    );
}

fn great_roof(out: &mut Sheet, skin: &mut Sheet) {
    // Of the slope toward the turret, the strip that runs into it ends within it.
    let foot = |s: f64, k: usize| {
        if s == FRONT && k == 0 {
            1.0 - CUT / RY
        } else {
            0.0
        }
    };
    let step = |k: usize| RX * (2.0 * k as f64 / STRIPS as f64 - 1.0);
    out.edged(BOLD, |piece| {
        for s in [-1.0, 1.0] {
            for k in 0..STRIPS {
                // The far slope is the near one half round, triangle by triangle.
                let (p, q) = if s == FRONT {
                    (step(k), step(k + 1))
                } else {
                    (step(STRIPS - k), step(STRIPS - k - 1))
                };
                let strip = |t: f64, u: f64, h: f64, i: f64| {
                    [
                        slope(s, p, t, h),
                        slope(s, q, t, h),
                        slope(s, q, u, i),
                        slope(s, p, u, i),
                    ]
                };
                let low = foot(s, k);
                for (h, paint) in [(0.0, VERMILION), (-THICK, Paint('u', 0, 0))] {
                    let [p0, q0, q1, p1] = strip(low, 1.0, h, h);
                    // The next strip has a corner where that one ends, for them to be
                    // one roof with no line between.
                    let end = slope(s, p, foot(FRONT, 0), h);
                    let rim = if s == FRONT && k == 1 {
                        vec![q1, p1, end, p0, q0]
                    } else {
                        vec![q1, p1, p0, q0]
                    };
                    piece.fan(&rim, paint);
                }
                piece.quad(strip(low, low, 0.0, -THICK), Paint('V', 0, -16));
            }
            // Its ends are boards painted blue.
            for (a, k) in [(-RX, 0), (RX, STRIPS - 1)] {
                let low = foot(s, k);
                let end = [(low, 0.0), (1.0, 0.0), (1.0, -THICK), (low, -THICK)];
                piece.quad(end.map(|(t, h)| slope(s, a, t, h)), BLUE);
            }
        }
    });
    for (a, k) in [(-RX - 0.6, 0), (RX + 0.6, STRIPS - 1)] {
        let vine = [(-1.0, 0.02), (-1.0, 1.0), (1.0, foot(1.0, k) + 0.02)]
            .map(|(s, t)| slope(s, a, t, -THICK * 0.5));
        out.line(&vine, "P 1.6");
    }

    let length = RY * (1.0 + PITCH * PITCH).sqrt();
    tiles(skin, &mut Rng(TILES), &slope, (-RX, RX), length);
    // The plain houses' tiles in vermilion, on which their own ink is a green, and the
    // line of their ridge left out.
    skin.0.pop();
    for line in skin.0.iter_mut().flat_map(|piece| &mut piece.lines) {
        line.2 = "u 1 fine";
    }
    for (_, paint) in skin.0.iter_mut().flat_map(|piece| &mut piece.faces) {
        *paint = if paint.0 == 'r' {
            Paint('V', 0, -11)
        } else {
            Paint('V', 5, 0)
        };
    }
    // Those before the turret, where that slope is cut, are drawn on the far one alone.
    let cut = |p: &V| p[0] < TURRET[0] + 24.0 && p[1] > CUT;
    let mut far = Sheet::default();
    for piece in &mut skin.0 {
        far.0.push(Piece {
            faces: piece
                .faces
                .extract_if(.., |(p, _)| p.iter().any(cut))
                .collect(),
            ink: None,
            lines: piece
                .lines
                .extract_if(.., |(a, b, _)| cut(a) || cut(b))
                .collect(),
        });
    }
    far.0
        .retain(|piece| !piece.faces.is_empty() || !piece.lines.is_empty());
    far.moved(|[x, y, z]| [-x, -y, z]);
    out.0.append(&mut far.0);
    // Half of the blue ridge.
    let cap = |a: f64, t: f64| slope(FRONT, a, t, OVER * 2.0);
    skin.edged(JOINT, |piece| {
        for k in 0..STRIPS {
            let (p, q) = (step(k), step(k + 1));
            piece.quad(
                [cap(p, 0.915), cap(q, 0.915), cap(q, 1.0), cap(p, 1.0)],
                BLUE,
            );
        }
    });
    for k in 1..14 {
        let a = RX * (f64::from(k) / 7.0 - 1.0);
        skin.line(&[cap(a, 0.92), cap(a, 0.995)], MARK);
    }

    // Half of the gold fleurs along it, each with a leaf across for the view from its
    // end. The light runs nearly along the far slope, so here, where they cast no
    // shadow, they do not stripe it.
    for k in 0..5 {
        let foot = slope(FRONT, RX * (0.965 - 0.2144 * f64::from(k)), 1.0, OVER);
        let high = if k == 0 { 1.25 } else { 1.0 };
        let fleur = [
            [2.0, 0.0],
            [2.0, 7.0],
            [9.0, 6.0],
            [10.5, 13.0],
            [7.0, 17.0],
            [3.8, 14.0],
        ]
        .map(|p| [p[0], p[1] * high]);
        let tip = [0.0, 27.0 * high];
        let rim = mirrored(&fleur, tip);
        star(skin, &Wall(foot, X, Y), [0.0, 10.0 * high], &rim, 0.0, GOLD);
        let leaf = [[0.0, 0.0], [6.0, 12.0 * high], tip, [-6.0, 12.0 * high]];
        skin.card(&Wall(foot, Y, X), &leaf, 0.0, GOLD, EDGE);
    }
    dormer(out, 1.0, 34.0, 61.0, 22.0);
    dormer(out, -1.0, -38.0, 61.0, 18.0);

    // Where the turret comes out of the roof, which is where it is both.
    let joint: Vec<V> = (0..=32)
        .map(|k| {
            let along = |r: f64| {
                let (a, b) = (
                    ring(TURRET, 8, r, k / 4, 0.0),
                    ring(TURRET, 8, r, k / 4 + 1, 0.0),
                );
                let p = add(a, mul(add(b, mul(a, -1.0)), (k % 4) as f64 / 4.0));
                [p[0], p[1]]
            };
            let z = on_roof(along(SHAFT))[2];
            let wide = (z - FLARE + 2.0) / 10.0;
            let r = if z > BELFRY {
                BELLS
            } else {
                SHAFT + (BELLS + 1.5 - SHAFT) * wide.clamp(0.0, 1.0)
            };
            on_roof(along(r + 0.5))
        })
        .collect();
    for pair in joint.windows(2) {
        if pair
            .iter()
            .all(|p| p[1] < if p[0] < TURRET[0] { CUT } else { RY })
        {
            out.line(pair, JOINT);
        }
    }
}

/// The chimney by the ridge: a square stack, and an eight-sided shaft under a cone.
fn chimney(base: &mut Sheet, out: &mut Sheet) {
    let (at, half, top): (P, f64, f64) = ([64.0, -31.0], 14.0, 352.0);
    let [x, y] = at;
    base.edged(BOLD, |piece| {
        let foot = on_roof([x, y - half])[2] - 6.0;
        piece.walls(
            [x - half, y - half, foot],
            [x + half, y + half, top],
            Paint('s', -10, -4),
        );
    });
    let corners = [
        [-1.0, -1.0],
        [1.0, -1.0],
        [1.0, 1.0],
        [-1.0, 1.0],
        [-1.0, -1.0],
    ]
    .map(|[a, b]| on_roof([x + a * half, y + b * half]));
    base.line(&corners, JOINT);
    out.edged(EDGE, |piece| {
        let more = half + 3.0;
        piece.cuboid(
            [x - more, y - more, top - 4.0],
            [x + more, y + more, top + 4.0],
            DRESSED,
        );
    });
    out.edged(EDGE, |piece| {
        turned(
            piece,
            at,
            8,
            &[[11.0, top + 4.0], [9.0, top + 10.0], [9.0, top + 32.0]],
            Paint('s', -10, -4),
        );
        turned(
            piece,
            at,
            8,
            &[[9.0, top + 32.0], [13.0, top + 34.0], [0.0, top + 54.0]],
            DRESSED,
        );
    });
    for k in [0, 2, 4, 6] {
        let middle = mul(
            add(ring(at, 8, 9.4, k, 0.0), ring(at, 8, 9.4, k + 1, 0.0)),
            0.5,
        );
        let slit = |z: f64| add(middle, [0.0, 0.0, top + z]);
        out.line(&[slit(15.0), slit(28.0)], "I 2.6 fine");
    }
}
