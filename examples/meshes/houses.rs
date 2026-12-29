//! The plain houses, of tiles, of slates and of thatch: one builder and a [`Kind`]
//! for each, and the roofs, doors, windows and timbers that other buildings take
//! from here.

use crate::kit::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Roof {
    Tile,
    Slate,
    Thatch,
}

/// A house of 200 units or so, its front to +y.
pub struct Kind {
    pub name: &'static str,
    pub wide: f64,
    pub deep: f64,
    /// How high the ground floor is, and the one over it.
    pub low: f64,
    pub high: f64,
    /// Its gable is its front.
    pub gable: bool,
    pub pitch: f64,
    pub roof: Roof,
    pub wall: Paint,
    pub base: Paint,
    pub door: Paint,
    pub arch: bool,
    pub lean: P,
    pub seed: u64,
}

pub const KINDS: [Kind; 3] = [
    Kind {
        name: "tiled",
        wide: 210.0,
        deep: 172.0,
        low: 100.0,
        high: 84.0,
        gable: false,
        pitch: 1.25,
        roof: Roof::Tile,
        wall: Paint('p', 0, 0),
        base: Paint('p', -4, 3),
        door: Paint('r', 0, -4),
        arch: false,
        lean: [0.045, 0.015],
        seed: 3,
    },
    Kind {
        name: "slated",
        wide: 176.0,
        deep: 200.0,
        low: 108.0,
        high: 88.0,
        gable: true,
        pitch: 1.35,
        roof: Roof::Slate,
        wall: Paint('p', 2, 0),
        base: Paint('s', 0, 2),
        door: Paint('b', 0, 0),
        arch: true,
        lean: [-0.035, 0.02],
        seed: 5,
    },
    Kind {
        name: "thatched",
        wide: 216.0,
        deep: 168.0,
        low: 92.0,
        high: 70.0,
        gable: false,
        pitch: 1.12,
        roof: Roof::Thatch,
        wall: Paint('p', -12, 0),
        base: Paint('s', 0, 0),
        door: Paint('f', 0, 0),
        arch: true,
        lean: [0.03, -0.02],
        seed: 8,
    },
];

pub const JETTY: f64 = 14.0;
/// How far a card lies over its wall, for each thing that lies over another.
pub const LIFT: f64 = 1.2;
/// The strips of a roof along its ridge, which sags between its ends.
pub const STRIPS: usize = 4;
pub const SAG: f64 = 5.0;

pub struct Hand(pub Rng);

impl Hand {
    /// Corners not quite where a rule would have them.
    pub fn shaken(&mut self, points: &[P], by: f64) -> Vec<P> {
        let mut off = || self.0.range(-by, by);
        points
            .iter()
            .map(|p| [p[0] + off(), p[1] + off()])
            .collect()
    }
    /// A timber from `a` to `b`: its two long sides are inked, and its ends go
    /// under what it is framed into.
    pub fn beam(&mut self, out: &mut Sheet, on: &Wall, a: P, b: P, w: f64, level: f64) {
        let way = [b[0] - a[0], b[1] - a[1]];
        let l = (way[0] * way[0] + way[1] * way[1]).sqrt();
        let o = [-way[1] / l * w / 2.0, way[0] / l * w / 2.0];
        let side = |p: P, s: f64| [p[0] + o[0] * s, p[1] + o[1] * s];
        let points = self.shaken(
            &[side(a, 1.0), side(b, 1.0), side(b, -1.0), side(a, -1.0)],
            w * 0.07,
        );
        let at = on.all(&points, LIFT * level);
        let light = self.0.range(-3.0, 3.0) as i32;
        out.plain(|piece| piece.fan(&at, Paint('w', 0, light)));
        out.line(&at[..2], EDGE);
        out.line(&at[2..], EDGE);
    }
    /// A window by its middle and its size, with shutters or none.
    pub fn window(
        &mut self,
        out: &mut Sheet,
        on: &Wall,
        [x, y]: P,
        [w, h]: P,
        shut: Option<Paint>,
        leads: bool,
    ) {
        let (half, up) = (w / 2.0, h / 2.0);
        let lift = LIFT * 3.6;
        if let Some(paint) = shut {
            for s in [-1.0, 1.0] {
                let (a, b) = (x + s * (half + 1.0), x + s * (half + w * 0.36));
                let points = self.shaken(&rect(a.min(b), y - up, a.max(b), y + up), 0.8);
                out.card(on, &points, lift, paint, EDGE);
                for t in [-0.28, 0.3] {
                    out.line(
                        &[on.at([a, y + h * t], lift), on.at([b, y + h * t], lift)],
                        MARK,
                    );
                }
            }
        }
        let frame = self.shaken(&rect(x - half, y - up, x + half, y + up), 0.5);
        out.card(on, &frame, lift, Paint('w', 0, -2), EDGE);
        let glass = lift + 0.7;
        for (x0, x1) in [(x - half + 3.6, x - 1.4), (x + 1.4, x + half - 3.6)] {
            let (y0, y1) = (y - up + 3.6, y + up - 3.6);
            out.card(on, &rect(x0, y0, x1, y1), glass, Paint('B', 0, 0), MARK);
            let (pw, ph) = (x1 - x0, y1 - y0);
            if !leads {
                let m = (y0 + y1) / 2.0;
                out.line(
                    &[on.at([x0, m], glass), on.at([x1, m], glass)],
                    "b 0.6 fine",
                );
                continue;
            }
            // Leads across both ways, cut at the pane's sides.
            let mut s = 11.0;
            while s < pw + ph - 4.0 {
                let a = [s.min(pw), (s - pw).max(0.0)];
                let b = [(s - ph).max(0.0), s.min(ph)];
                for flip in [false, true] {
                    let across = |p: P| if flip { x1 - p[0] } else { x0 + p[0] };
                    let at = |p: P| on.at([across(p), y0 + p[1]], glass);
                    out.line(&[at(a), at(b)], "b 0.5 fine");
                }
                s += 11.0;
            }
        }
        let sill = rect(x - half - 3.5, y - up - 4.5, x + half + 3.5, y - up);
        out.card(on, &sill, lift + 1.0, Paint('P', 0, 0), EDGE);
    }
    pub fn door(&mut self, out: &mut Sheet, on: &Wall, x: f64, [w, h]: P, kind: &Kind) {
        let half = w / 2.0;
        let outline = |half: f64, h: f64| -> Vec<P> {
            if !kind.arch {
                return rect(x - half, 0.0, x + half, h).to_vec();
            }
            let spring = h - half * 1.25;
            let mut points = vec![[x - half, 0.0], [x + half, 0.0]];
            let bow = [
                (1.0, 0.0),
                (0.93, 0.38),
                (0.72, 0.75),
                (0.4, 1.06),
                (0.0, 1.25),
            ];
            points.extend(bow.map(|(a, b)| [x + half * a, spring + half * b]));
            points.extend(
                bow[..4]
                    .iter()
                    .rev()
                    .map(|&(a, b)| [x - half * a, spring + half * b]),
            );
            points
        };
        let lift = LIFT * 2.0;
        let jamb = if kind.arch {
            Paint('4', 0, 2)
        } else {
            Paint('w', 0, 0)
        };
        out.card(on, &outline(half + 6.5, h + 6.5), lift, jamb, EDGE);
        let lift = lift + 0.8;
        out.card(on, &outline(half, h), lift, kind.door, EDGE);
        for k in 1..5 {
            let t = f64::from(k) / 5.0 * 2.0 - 1.0;
            let top = if kind.arch {
                h - half * 1.25 * t.abs().powf(2.2)
            } else {
                h
            };
            let foot = on.at([x + t * half, 1.0], lift);
            out.line(&[foot, on.at([x + t * half + 0.8, top - 1.5], lift)], MARK);
        }
        for t in [0.2, 0.68] {
            let hinge = [[x - half, h * t], [x + half * 0.72, h * t + 0.8]];
            out.line(&on.all(&hinge, lift), "I 1.8 fine");
        }
        let ring = [
            [0.0, -3.0],
            [2.4, 0.0],
            [0.0, 3.0],
            [-2.4, 0.0],
            [0.0, -3.0],
        ];
        let ring = ring.map(|p| [x + half * 0.62 + p[0], h * 0.46 + p[1]]);
        out.line(&on.all(&ring, lift), "I 1 fine");
    }
}

/// The parts of a house: its ground floor and chimney, which may have a surface,
/// what lies on the front slope of its roof, which casts no shadow, and the rest.
#[derive(Default)]
pub struct House {
    pub base: Sheet,
    pub skin: Sheet,
    pub rest: Sheet,
}

pub fn house(kind: &Kind) -> House {
    let mut it = House::default();
    let mut hand = Hand(Rng(kind.seed * 7919));
    let (hw, hd) = (kind.wide / 2.0, kind.deep / 2.0);
    let (z1, z2) = (kind.low, kind.low + kind.high);
    // With a floor no one sees: the foot of walls that have none is the rim of a
    // sheet, which pales from high up, and that of a box is an edge.
    it.base.edged(BOLD, |piece| {
        let (a, b) = ([-hw, -hd, 0.0], [hw, hd, z1 + 4.0]);
        piece.walls(a, b, kind.base);
        piece.level(a, b, 0.0, kind.base);
    });

    // The floor that stands out over the lane, and the gables.
    let (x0, x1, y0, y1) = (-hw - 3.0, hw + 3.0, -hd - 3.0, hd + JETTY);
    let swap = kind.gable;
    let (a0, a1, b0, b1) = if swap {
        (y0, y1, x0, x1)
    } else {
        (x0, x1, y0, y1)
    };
    let at = move |a: f64, b: f64, z: f64| if swap { [b, a, z] } else { [a, b, z] };
    let (mid, half) = ((b0 + b1) / 2.0, (b1 - b0) / 2.0);
    let thatch = kind.roof == Roof::Thatch;
    let (eave, verge, thick) = if thatch {
        (22.0, 16.0, 13.0)
    } else {
        (17.0, 12.0, 6.0)
    };
    let rise = half * kind.pitch;
    it.rest.edged(BOLD, |piece| {
        piece.walls([x0, y0, z1], [x1, y1, z2], kind.wall);
        piece.level([x0, y0, z1], [x1, y1, z1], z1, Paint('v', 0, 0));
        for a in [a0, a1] {
            piece.tri(
                [
                    at(a, b0, z2),
                    at(a, b1, z2),
                    at(a, mid, z2 + thick * 0.6 + rise),
                ],
                kind.wall,
            );
        }
    });

    // The roof: a place on the slope `s` by how far along the ridge it is, how
    // far up from the eave, from 0 to 1, and how far over it.
    let (ra0, ra1) = (a0 - verge, a1 + verge);
    let out = unit([0.0, kind.pitch, 1.0]);
    let slope = move |s: f64, a: f64, t: f64, h: f64| {
        let k = (a - ra0) / (ra1 - ra0) * STRIPS as f64;
        let low = k.floor().min(STRIPS as f64 - 1.0);
        let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
        // On the two triangles of its strip and not between them, or what lies
        // over it would go under it.
        let u = k - low;
        let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
        let b = (half + eave) * (1.0 - t);
        let z = z2 + thick * 1.6 + (half - b) * kind.pitch - sag;
        if h < 0.0 && t == 1.0 {
            // The undersides meet under the ridge, and do not come out past it.
            return at(a, mid, z + h / out[2]);
        }
        at(a, mid + s * (b + out[1] * h), z + out[2] * h)
    };
    let slope = &slope;
    let wash = match kind.roof {
        Roof::Tile => 't',
        Roof::Slate => 'l',
        Roof::Thatch => 'h',
    };
    // The strips are of one paint: two paints in one plane have a line between.
    let step = |k: usize| ra0 + (ra1 - ra0) * k as f64 / STRIPS as f64;
    let mut roof = Sheet::default();
    roof.edged(BOLD, |piece| {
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
                piece.quad(strip(0.0, 1.0, 0.0, 0.0), Paint(wash, 0, 0));
                piece.quad(strip(0.0, 0.0, 0.0, -thick), Paint(wash, 0, -12));
                piece.quad(strip(0.0, 1.0, -thick, -thick), Paint('u', 0, 0));
            }
            for a in [ra0, ra1] {
                let paint = if thatch {
                    Paint('j', 0, -14)
                } else {
                    Paint('w', 0, 5)
                };
                let end = [(0.0, 0.0), (1.0, 0.0), (1.0, -thick), (0.0, -thick)];
                piece.quad(end.map(|(t, h)| slope(s, a, t, h)), paint);
            }
        }
    });
    let length = (half + eave) * (1.0 + kind.pitch * kind.pitch).sqrt();
    match kind.roof {
        Roof::Tile => tiles(&mut it.skin, &mut hand.0, slope, (ra0, ra1), length),
        Roof::Slate => slates(&mut it.skin, &mut hand.0, slope, (ra0, ra1), length),
        Roof::Thatch => straw(&mut it.skin, &mut hand.0, slope, (ra0, ra1), length),
    }

    // The chimney.
    let (ca, cb) = (a0 + (a1 - a0) * 0.27, mid - half * 0.34);
    let top = z2 + rise + 36.0;
    let (cw, cd) = (14.0, 12.0);
    let brick = if kind.base.0 == 's' {
        Paint('s', -10, -4)
    } else {
        Paint('t', 0, 8)
    };
    let foot = |b: f64| z2 + thick * 1.6 + (half - (b - mid).abs()) * kind.pitch - 2.0;
    // It ends within its cap, or its rim would lie in the cap's top and break there.
    it.base.edged(BOLD, |piece| {
        piece.walls(
            at(ca - cw, cb - cd, foot(cb - cd) - 8.0),
            at(ca + cw, cb + cd, top - 4.0),
            brick,
        );
    });
    // Where it comes out of the roof there is no edge, so the line there is its own.
    // It bends where the strips of the roof do, and lies over what covers the roof.
    let on_roof = |a: f64, b: f64| {
        let t = 1.0 - (b - mid).abs() / (half + eave);
        slope((b - mid).signum(), a, t, OVER + 0.2)
    };
    let bends = (1..STRIPS)
        .map(step)
        .filter(|a| (ca - cw..ca + cw).contains(a));
    let along: Vec<f64> = [ca - cw]
        .into_iter()
        .chain(bends)
        .chain([ca + cw])
        .collect();
    for b in [cb - cd, cb + cd] {
        let joint: Vec<V> = along.iter().map(|&a| on_roof(a, b)).collect();
        it.base.line(&joint, JOINT);
    }
    for a in [ca - cw, ca + cw] {
        it.base
            .line(&[on_roof(a, cb - cd), on_roof(a, cb + cd)], JOINT);
    }
    let rim = |more: f64, z: f64| {
        let corner = |s: f64| at(ca + s * (cw + more), cb + s * (cd + more), z);
        (corner(-1.0), corner(1.0))
    };
    it.rest.edged(EDGE, |piece| {
        piece.cuboid(rim(3.5, top - 8.0).0, rim(3.5, top).1, Paint('4', 0, 0))
    });
    let (a, b) = rim(-3.0, top);
    it.rest
        .edged(EDGE, |piece| piece.level(a, b, top + 0.5, Paint('I', 0, 0)));

    faces(&mut it.rest, &mut hand, kind, [x0, x1, y0, y1], rise);

    // Its walls lean, its floors are out of level and its front goes out of square.
    // Its roof is moved as one, to stand with its middle over the house's own, so
    // that what lies on the one slope lies on the other, half round.
    let [lx, ly] = kind.lean;
    let bent = |[x, y, z]: V| {
        let low = z.min(z2);
        let floor = x * ly * 4.0 * low * (z2 - low) / (z2 * z2);
        [x + low * lx + y * ly * 0.8, y + low * ly * 0.6, z + floor]
    };
    let [cx, cy, _] = bent(at((a0 + a1) / 2.0, mid, z2));
    for sheet in [&mut it.base, &mut it.rest] {
        sheet.moved(|p| add(bent(p), [-cx, -cy, 0.0]));
    }
    for sheet in [&mut it.skin, &mut roof] {
        sheet.moved(|[x, y, z]| {
            let [x, y, _] = bent([x, y, z2]);
            [x - cx, y - cy, z]
        });
    }
    it.rest.0.append(&mut roof.0);
    it
}

/// What is drawn on the walls: door, windows, timbers and their painted shade.
pub fn faces(out: &mut Sheet, hand: &mut Hand, kind: &Kind, [x0, x1, y0, y1]: [f64; 4], rise: f64) {
    let (hw, hd, z1, high) = (kind.wide / 2.0, kind.deep / 2.0, kind.low, kind.high);
    let shade = Paint('o', kind.wall.1, 0);
    let stone = kind.base.0 == 's';
    let front = Wall([0.0, hd, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let under = if stone { Paint('3', 0, 0) } else { shade };
    out.plain(|piece| {
        piece.fan(
            &front.all(&rect(-hw + 0.5, z1 - 15.0, hw - 0.5, z1), 0.7),
            under,
        )
    });
    let side = if kind.seed.is_multiple_of(2) {
        -1.0
    } else {
        1.0
    };
    hand.door(out, &front, -side * hw * 0.46, [58.0, 82.0], kind);
    hand.window(
        out,
        &front,
        [side * hw * 0.42, z1 * 0.5],
        [44.0, 38.0],
        Some(kind.door),
        true,
    );

    // The ends of the joists that carry the upper floor.
    let joist = Wall([0.0, y1, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    out.card(
        &joist,
        &rect(x0, z1 - 8.0, x1, z1),
        0.4,
        Paint('u', 0, 0),
        EDGE,
    );
    for k in 0..7 {
        let x = x0 + (x1 - x0) * (f64::from(k) + 0.5) / 7.0;
        let end = joist.all(&rect(x - 5.0, z1 - 6.8, x + 5.0, z1 - 1.0), 1.0);
        out.plain(|piece| piece.fan(&end, Paint('w', 0, 4)));
    }
    for (place, along, way, half) in [
        ([hw, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], hd),
        ([-hw, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], hd),
        ([0.0, -hd, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], hw),
    ] {
        let on = Wall(place, along, way);
        hand.window(
            out,
            &on,
            [-half * 0.3, z1 * 0.52],
            [34.0, 32.0],
            None,
            false,
        );
        // The pen's shade by a corner.
        for k in 0..5 {
            let y = 10.0 + f64::from(k) * 15.0;
            let l = hand.0.range(8.0, 21.0);
            let ends = [[half - 2.0, y], [half - 2.0 - l, y - l * 0.4]];
            out.line(
                &on.all(&ends, 0.3),
                if stone { "2 0.9 fine" } else { "M 0.9 fine" },
            );
        }
    }

    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (w, d) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    for (place, along, way, half, gable, is_front) in [
        (
            [cx, y1, z1],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            w,
            kind.gable,
            true,
        ),
        (
            [cx, y0, z1],
            [1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            w,
            kind.gable,
            false,
        ),
        (
            [x1, cy, z1],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            d,
            !kind.gable,
            false,
        ),
        (
            [x0, cy, z1],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            d,
            !kind.gable,
            false,
        ),
    ] {
        let on = Wall(place, along, way);
        // The painted shade under the eave or along the verge.
        out.plain(|piece| {
            if gable {
                for s in [-1.0, 1.0] {
                    let r = high + rise * 0.985;
                    let band = [
                        [s * half, high - 14.0],
                        [s * half, high],
                        [0.0, r],
                        [0.0, r - 24.0],
                    ];
                    piece.fan(&on.all(&band, 0.7), shade);
                }
            } else {
                piece.fan(
                    &on.all(&rect(-half, high - 26.0, half, high + 2.0), 0.7),
                    shade,
                );
            }
        });
        // A few dashes where the wash is worn.
        for _ in 0..2 {
            let p = [
                hand.0.range(-half * 0.9, half * 0.8),
                hand.0.range(12.0, high - 10.0),
            ];
            let l = hand.0.range(5.0, 12.0);
            out.line(&on.all(&[p, [p[0] + l, p[1] + 0.7]], 0.3), "M 0.9 fine");
        }
        let b = 9.0;
        let (sole, plate) = (5.0, high - 4.0);
        let mut beam = |a: P, c: P, w: f64, level: f64| hand.beam(out, &on, a, c, w, level);
        // Braces lie under posts, and posts under rails.
        for s in [-1.0, 1.0] {
            beam(
                [s * half * 0.93, high * 0.92],
                [s * half * 0.6, sole],
                b * 0.8,
                0.9,
            );
        }
        let posts: &[f64] = if gable {
            &[-0.955, -0.38, 0.38, 0.955]
        } else {
            &[-0.955, -0.46, 0.0, 0.46, 0.955]
        };
        for &p in posts {
            beam(
                [p * half, sole + b * 0.5],
                [p * half, plate - b * 0.45],
                b,
                1.8,
            );
        }
        beam([-half, sole], [half, sole], b * 1.1, 2.7);
        beam([-half, plate], [half, plate], b, 2.7);
        if gable {
            let tie = high + rise * 0.36;
            beam(
                [0.0, tie + b * 0.4],
                [0.0, high + rise * 0.82],
                b * 0.9,
                0.9,
            );
            for s in [-1.0, 1.0] {
                beam(
                    [s * half * 0.5, plate + b * 0.5],
                    [s * half * 0.31, tie - b * 0.4],
                    b * 0.8,
                    0.9,
                );
            }
            beam([-half * 0.58, tie], [half * 0.58, tie], b * 0.9, 1.8);
        }
        let y = high * 0.52;
        match (is_front, gable) {
            (true, true) => hand.window(out, &on, [0.0, y], [half * 0.62, 40.0], None, true),
            (true, false) => {
                for x in [-0.23, 0.71] {
                    hand.window(
                        out,
                        &on,
                        [half * x, y - 3.0],
                        [half * 0.33, 36.0],
                        None,
                        true,
                    );
                }
            }
            (_, true) => hand.window(out, &on, [0.0, y], [half * 0.44, 34.0], None, false),
            _ => hand.window(
                out,
                &on,
                [half * 0.23, y - 3.0],
                [half * 0.3, 32.0],
                None,
                false,
            ),
        }
    }
}

pub type Slope<'a> = &'a dyn Fn(f64, f64, f64, f64) -> V;

/// How far over the roof what covers it lies: it clears the bend of a strip.
pub const OVER: f64 = 1.4;

/// The slope of the roof that is covered: the other has the same, turned half round.
pub const FRONT: f64 = 1.0;

/// How far short of the roof's ends its rows stop, for their lines not to nick the
/// ends' own: those are of another mesh, which these may lie over.
pub const SHORT: f64 = 3.0;

/// The rows of a slope and its columns, each near a size: the row, how many there
/// are, and the places of its joints along the ridge.
pub fn courses((a0, a1): P2, length: f64, [wide, high]: P, mut each: impl FnMut(usize, f64, &[f64])) {
    let (a0, a1) = (a0 + SHORT, a1 - SHORT);
    let rows = (length / high).round() as usize;
    let columns = ((a1 - a0) / wide).round();
    let wide = (a1 - a0) / columns;
    for row in 0..rows {
        let odd = (row % 2) as f64 * 0.5;
        let mut joints: Vec<f64> = (0..=columns as usize + 1)
            .map(|k| (a0 + (k as f64 - odd) * wide).clamp(a0, a1))
            .collect();
        joints.dedup();
        each(row, rows as f64, &joints);
    }
}

pub type P2 = (f64, f64);

/// Round tiles: the foot of each is four strokes, and one in seven has a wash
/// of its own.
pub fn tiles(out: &mut Sheet, rng: &mut Rng, slope: Slope<'_>, ends: P2, length: f64) {
    courses(ends, length, [27.0, 23.0], |row, rows, joints| {
        let mut one = Piece::default();
        for pair in joints.windows(2) {
            let (a, wide) = (pair[0], pair[1] - pair[0]);
            let low = rng.range(-0.05, 0.05);
            let at = |x: f64, y: f64| {
                let t = (row as f64 + y) / rows;
                slope(FRONT, a + wide * x, t.clamp(0.0, 1.0), OVER)
            };
            let foot = [
                at(0.0, 0.24),
                at(0.13, low - 0.06),
                at(0.5, low - 0.22),
                at(0.87, low - 0.06),
                at(1.0, 0.24),
            ];
            if rng.f() < 0.15 && row > 0 {
                let mut whole = foot.to_vec();
                whole.extend([at(0.9, 0.95), at(0.1, 0.95)]);
                one.fan(&whole, Paint(if rng.f() < 0.6 { 'r' } else { 'T' }, 0, 0));
            }
            if row > 0 {
                one.lines
                    .extend(foot.windows(2).map(|p| (p[0], p[1], "v 1.1 fine")));
            } else if a > ends.0 + SHORT {
                // The roof's edge is the foot of the lowest row.
                one.lines.push((at(0.0, 0.9), at(0.0, 0.3), "v 1.1 fine"));
            }
        }
        out.0.push(one);
    });
    ridge(out, slope, ends);
}

/// Square slates: each joint, and the foot of the row.
pub fn slates(out: &mut Sheet, rng: &mut Rng, slope: Slope<'_>, ends: P2, length: f64) {
    courses(ends, length, [27.0, 23.0], |row, rows, joints| {
        let mut one = Piece::default();
        let at = |a: f64, y: f64| slope(FRONT, a, ((row as f64 + y) / rows).min(1.0), OVER);
        let feet: Vec<f64> = joints
            .iter()
            .map(|_| {
                if row == 0 {
                    0.2
                } else {
                    rng.range(-0.08, 0.08)
                }
            })
            .collect();
        for k in 1..joints.len() {
            let (a, b) = (joints[k - 1], joints[k]);
            if row > 0 {
                one.lines
                    .push((at(a, feet[k - 1]), at(b, feet[k]), "m 1.1 fine"));
            }
            if k + 1 < joints.len() {
                one.lines.push((at(b, feet[k]), at(b, 0.92), "m 1.1 fine"));
            }
            if rng.f() < 0.15 && row > 0 {
                let whole = [at(a, feet[k - 1]), at(b, feet[k]), at(b, 0.92), at(a, 0.92)];
                one.fan(&whole, Paint(if rng.f() < 0.6 { 'n' } else { 'L' }, 0, 0));
            }
        }
        out.0.push(one);
    });
    ridge(out, slope, ends);
}

/// Straw: strokes down the slope, each its own way, and the ridge sewn down.
pub fn straw(out: &mut Sheet, rng: &mut Rng, slope: Slope<'_>, ends: P2, length: f64) {
    for k in 0..72 {
        // One in each cell of a grid, so none is bare and none is crowded.
        let (column, row) = (f64::from(k % 12), f64::from(k / 12));
        let a = ends.0 + (ends.1 - ends.0) * (column + rng.range(0.1, 0.9)) / 12.0;
        let t = 0.12 + 0.72 * (row + rng.range(0.0, 1.0)) / 6.0;
        let l = rng.range(12.0, 30.0) / length;
        let nib = match k % 4 {
            0 => "w 1.2 fine",
            1 | 2 => "j 1.4 fine",
            _ => "k 1.6 fine",
        };
        let a = a.clamp(ends.0 + 3.0, ends.1 - 3.0);
        let foot = slope(FRONT, a + rng.range(-1.6, 1.6), (t - l).max(0.02), OVER);
        out.line(&[slope(FRONT, a, t, OVER), foot], nib);
    }
    ridge(out, slope, ends);
}

/// A line along the ridge.
pub fn ridge(out: &mut Sheet, slope: Slope<'_>, (a0, a1): P2) {
    let along = |k: usize| slope(FRONT, a0 + (a1 - a0) * k as f64 / STRIPS as f64, 0.94, OVER);
    out.line(&(0..=STRIPS).map(along).collect::<Vec<V>>(), "I 1 fine");
}
