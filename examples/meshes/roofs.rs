//! Roofs and what belongs to them: the triangle of wall under each end, dormers and
//! chimneys. Every part has the roof's own place: the middle of the upper floor's
//! box, at the top of its walls.

use crate::houses::*;
use crate::kit::*;

const PITCH: f64 = 1.25;
/// Half the depth of an upper floor, which a side roof spans.
const DEEP: f64 = 92.5;
/// The widths of a plot, and half of what the walls under a roof are wide.
const WIDTHS: [(char, f64); 3] = [('a', 78.0), ('b', 103.0), ('c', 128.0)];

struct Cover {
    name: &'static str,
    roof: Roof,
    wash: Paint,
    /// Two washes, of which a tile here and there has one.
    odd: [Paint; 2],
    /// The boards along its ends, or the cut straw there.
    verge: Paint,
    /// Straws of three washes, the middle one of them the most.
    straws: [Nib; 3],
}

const STRAWS: [Nib; 3] = ["w 1.2 fine", "j 1.4 fine", "k 1.6 fine"];
const WOOD: Paint = Paint('w', 0, 5);

/// Tiles, slates and straw, and then the older tiles and straw, darker, for two
/// houses side by side to have not one roof.
const COVERS: [Cover; 5] = [
    Cover {
        name: "tile",
        roof: Roof::Tile,
        wash: Paint('t', 0, 0),
        odd: [Paint('r', 0, 0), Paint('T', 0, 0)],
        verge: WOOD,
        straws: STRAWS,
    },
    Cover {
        name: "slate",
        roof: Roof::Slate,
        wash: Paint('l', 0, 0),
        odd: [Paint('n', 0, 0), Paint('L', 0, 0)],
        verge: WOOD,
        straws: STRAWS,
    },
    Cover {
        name: "thatch",
        roof: Roof::Thatch,
        wash: Paint('h', 0, 0),
        odd: [SEWN; 2],
        verge: Paint('j', 0, -14),
        straws: STRAWS,
    },
    Cover {
        name: "brown",
        roof: Roof::Tile,
        wash: Paint('w', -7, 4),
        odd: [Paint('w', -9, -2), Paint('w', -5, 9)],
        verge: Paint('w', 4, -6),
        straws: STRAWS,
    },
    Cover {
        name: "grey",
        roof: Roof::Thatch,
        wash: Paint('w', 13, 15),
        odd: [Paint('w', 10, 2); 2],
        verge: Paint('w', 10, -6),
        straws: ["w 1.2 fine", "v 1.2 fine", "s 1.4 fine"],
    },
];

impl Cover {
    fn straw(&self) -> bool {
        self.roof == Roof::Thatch
    }
    fn thick(&self) -> f64 {
        if self.straw() { 13.0 } else { 6.0 }
    }
    /// How far it stands out past the walls under its slopes.
    fn eave(&self) -> f64 {
        if self.straw() { 22.0 } else { 17.0 }
    }
    /// Its wash, lighter or darker.
    fn lit(&self, by: i32) -> Paint {
        Paint(self.wash.0, self.wash.1, self.wash.2 + by)
    }
    /// How high its top lies over the walls' own, `b` from the ridge of a side roof.
    fn over(&self, b: f64) -> f64 {
        self.thick() * 1.6 + (DEEP - b) * PITCH
    }
    /// The same where the ridge sags as it does between its quarters, where a
    /// dormer or a chimney stands.
    fn sagged(&self, b: f64) -> f64 {
        self.over(b) - SAGGED * (1.0 - b / (DEEP + self.eave()))
    }
    /// What lies on a slope, and on a ridge at its top where it has one.
    fn lines(
        &self,
        out: &mut Sheet,
        rng: &mut Rng,
        slope: Slope<'_>,
        ends: P2,
        length: f64,
        crest: bool,
    ) {
        match self.roof {
            Roof::Tile => round_tiles(out, rng, slope, ends, length, self.odd),
            Roof::Slate => slates(out, rng, slope, ends, length),
            Roof::Thatch => return straw(out, rng, slope, ends, length, self.straws),
        }
        if self.roof == Roof::Tile && crest {
            ridge(out, slope, ends);
        }
        // The joints of the ridge's own tiles.
        let many = if crest {
            ((ends.1 - ends.0) / 31.0).round()
        } else {
            0.0
        };
        let nib = if self.roof == Roof::Tile {
            "v 1.1 fine"
        } else {
            "m 1.1 fine"
        };
        for k in 1..many as usize {
            let a = ends.0 + (ends.1 - ends.0) * (k as f64 + rng.range(-0.1, 0.1)) / many;
            out.line(
                &[slope(FRONT, a, 0.94, OVER), slope(FRONT, a, 0.995, OVER)],
                nib,
            );
        }
        // Crumbs where a joint fell on the roof's end.
        for piece in &mut out.0 {
            (piece.lines).retain(|(a, b, _)| long(add(*a, mul(*b, -1.0))) > 0.5);
        }
    }
}

const SAGGED: f64 = 3.6;
/// How high the sewn cap of a ridge of straw lies over the straw.
const CAP: f64 = 2.6;
const SEWN: Paint = Paint('j', 0, -9);

/// Round tiles as the plain houses have them, a little larger, for a slope to be one
/// mesh.
fn round_tiles(
    out: &mut Sheet,
    rng: &mut Rng,
    slope: Slope<'_>,
    ends: P2,
    length: f64,
    odd: [Paint; 2],
) {
    courses(ends, length, [31.0, 27.0], |row, rows, joints| {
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
                one.fan(&whole, odd[usize::from(rng.f() >= 0.6)]);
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
}

/// Straw as the plain houses have it, by the size of the slope, and none of it
/// under the cap.
fn straw(
    out: &mut Sheet,
    rng: &mut Rng,
    slope: Slope<'_>,
    ends: P2,
    length: f64,
    [dark, most, light]: [Nib; 3],
) {
    let columns = ((ends.1 - ends.0) / 20.0).round() as usize;
    let rows = (length / 30.0).round() as usize;
    for k in 0..columns * rows {
        let (column, row) = ((k % columns) as f64, (k / columns) as f64);
        let a = ends.0 + (ends.1 - ends.0) * (column + rng.range(0.1, 0.9)) / columns as f64;
        let t = 0.12 + 0.68 * (row + rng.range(0.0, 1.0)) / rows as f64;
        let l = rng.range(12.0, 30.0) / length;
        let nib = match k % 4 {
            0 => dark,
            1 | 2 => most,
            _ => light,
        };
        let a = a.clamp(ends.0 + 3.0, ends.1 - 3.0);
        let foot = slope(FRONT, a + rng.range(-1.6, 1.6), (t - l).max(0.02), OVER);
        out.line(&[slope(FRONT, a, t, OVER), foot], nib);
    }
}

/// The cap of a ridge of straw on one slope: scallops from `low` along its foot to
/// `top` along the ridge, and the crossed stitches that hold it.
fn cap(out: &mut Sheet, slope: Slope<'_>, s: f64, low: P2, top: P2, many: usize, sewn: Paint) {
    let at = |k: f64, t: f64| {
        let k = k / many as f64;
        let along = |(a, b): P2| a + (b - a) * k;
        let up = ((t - 0.86) / 0.14).clamp(0.0, 1.0);
        let a = along(low) * (1.0 - up) + along(top) * up;
        add(slope(s, a, t, 0.0), [0.0, 0.0, CAP])
    };
    out.edged(EDGE, |piece| {
        for k in 0..many {
            let k = k as f64;
            let half = [
                at(k + 0.5, 1.0),
                at(k, 1.0),
                at(k, 0.86),
                at(k + 0.5, 0.835),
            ];
            piece.quad(half, sewn);
            piece.quad(
                [half[0], half[3], at(k + 1.0, 0.86), at(k + 1.0, 1.0)],
                sewn,
            );
        }
    });
    if top.0 == top.1 {
        return;
    }
    let mut stitch = |p: P, q: P| {
        let up = |p: P| add(at(p[0], p[1]), [0.0, 0.0, 0.8]);
        out.line(&[up(p), up(q)], "u 1.2 fine");
    };
    for k in 0..many {
        let k = k as f64;
        stitch([k + 0.04, 0.885], [k + 0.96, 0.975]);
        stitch([k + 0.04, 0.975], [k + 0.96, 0.885]);
    }
}

/// A roof with two slopes, of `half` across and `long` along the ridge, that is
/// how far the walls go; `turned` has its gable to the street. The second sheet
/// is what lies on one slope.
fn gabled(cover: &Cover, half: f64, long: f64, turned: bool, rng: &mut Rng) -> [Sheet; 2] {
    let (thick, reach) = (cover.thick(), half + cover.eave());
    let out_by = if cover.straw() { 16.0 } else { 12.0 };
    let (a0, a1) = (-long - out_by, long + out_by);
    let out = unit([0.0, PITCH, 1.0]);
    let step = |k: usize| a0 + (a1 - a0) * k as f64 / STRIPS as f64;
    let slope = |s: f64, a: f64, t: f64, h: f64| {
        let k = (a - a0) / (a1 - a0) * STRIPS as f64;
        let low = k.floor().clamp(0.0, STRIPS as f64 - 1.0);
        let sags = |k: f64| SAG * (1.0 - (k / STRIPS as f64 * 2.0 - 1.0).powi(2));
        // On the two triangles of its strip and not between them.
        let u = k - low;
        let sag = sags(low + 1.0) * u.min(t) + sags(low) * (t - u).max(0.0);
        let b = reach * (1.0 - t);
        let z = thick * 1.6 + (half - b) * PITCH - sag;
        // The undersides meet under the ridge, and do not come out past it.
        let (b, z) = if h < 0.0 && t == 1.0 {
            (0.0, z + h / out[2])
        } else {
            (s * (b + out[1] * h), z + out[2] * h)
        };
        if turned { [b, a, z] } else { [a, b, z] }
    };
    let straw = cover.straw();
    let mut body = Sheet::default();
    body.edged(BOLD, |piece| {
        for s in [-1.0, 1.0] {
            for k in 0..STRIPS {
                // The far slope is the near one half round, triangle by triangle.
                let (p, q) = if s == FRONT {
                    (step(k), step(k + 1))
                } else {
                    (step(STRIPS - k), step(STRIPS - k - 1))
                };
                let strip = |t: f64, u: f64, h: f64, i: f64| {
                    [(p, t, h), (q, t, h), (q, u, i), (p, u, i)].map(|(a, t, h)| slope(s, a, t, h))
                };
                piece.quad(strip(0.0, 1.0, 0.0, 0.0), cover.wash);
                piece.quad(strip(0.0, 0.0, 0.0, -thick), cover.lit(-12));
                piece.quad(strip(0.0, 1.0, -thick, -thick), Paint('u', 0, 0));
            }
            for a in [a0, a1] {
                // A barge board hangs a little under the roof it ends.
                let deep = if straw { thick } else { thick + 4.0 };
                let end = [
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0, -deep),
                    (0.05, -deep),
                    (0.0, -thick),
                ];
                piece.fan(&end.map(|(t, h)| slope(s, a, t, h)), cover.verge);
            }
        }
    });
    if straw {
        let many = ((a1 - a0) / 26.0).round() as usize;
        for s in [-1.0, 1.0] {
            cap(&mut body, &slope, s, (a0, a1), (a0, a1), many, cover.odd[0]);
        }
        // The ends of the cap, down to the straw it lies on.
        body.plain(|piece| {
            for (a, s) in [(a0, -1.0), (a0, 1.0), (a1, -1.0), (a1, 1.0)] {
                let [p, q] = [slope(s, a, 0.86, 0.0), slope(s, a, 1.0, 0.0)];
                let up = |p: V| add(p, [0.0, 0.0, CAP]);
                piece.quad([p, q, up(q), up(p)], cover.odd[0]);
            }
        });
    }
    let mut skin = Sheet::default();
    let length = reach * 1.0_f64.hypot(PITCH);
    cover.lines(&mut skin, rng, &slope, (a0, a1), length, true);
    [body, skin]
}

/// The slope of a hipped roof's ends, steeper, for a longer ridge.
const HIP: f64 = 1.7;

/// A roof with four slopes over walls of `wide` to each side: the front slope and
/// the end to +x have the lines, which half round lie on the two others.
fn hipped(cover: &Cover, wide: f64, rng: &mut Rng) -> [Sheet; 2] {
    let (thick, deep) = (cover.thick(), DEEP + cover.eave());
    let foot = cover.over(deep);
    let high = deep * PITCH;
    let long = wide + cover.eave() * PITCH / HIP;
    let crown = long - high / HIP;
    let (out, side) = (unit([0.0, PITCH, 1.0]), unit([HIP, 0.0, 1.0]));
    let front = |s: f64, a: f64, t: f64, h: f64| {
        // The ridge alone sags: its middle lies lower, and no other corner does.
        let sag = SAG * (t - a.abs() / crown).max(0.0);
        [
            a,
            s * (deep * (1.0 - t) + out[1] * h),
            foot + high * t - sag + out[2] * h,
        ]
    };
    let end = |s: f64, a: f64, t: f64, h: f64| {
        [
            s * (long - (long - crown) * t + side[0] * h),
            a,
            foot + high * t + side[2] * h,
        ]
    };
    let wash = cover.wash;
    let mut body = Sheet::default();
    body.edged(BOLD, |piece| {
        for s in [-1.0, 1.0] {
            let at = |a: f64, t: f64| front(s, a, t, 0.0);
            let middle = at(0.0, 0.0);
            for e in [-1.0, 1.0] {
                let ridge = at(e * crown, 1.0);
                piece.tri([middle, at(e * long, 0.0), ridge], wash);
                piece.tri([middle, ridge, at(0.0, 1.0)], wash);
            }
            piece.tri(
                [(-deep, 0.0), (deep, 0.0), (0.0, 1.0)].map(|(a, t)| end(s, a, t, 0.0)),
                wash,
            );
        }
        // The thickness of the eave, and what shuts it from below.
        let ring = |by: f64, down: f64| {
            let (x, y, z) = (long - by, deep - by, foot - down);
            [
                [-x, -y, z],
                [0.0, -y, z],
                [x, -y, z],
                [x, y, z],
                [0.0, y, z],
                [-x, y, z],
            ]
        };
        let (rim, lower) = (ring(0.0, 0.0), ring(thick * 0.6, thick * 0.65));
        for k in 0..6 {
            let n = (k + 1) % 6;
            piece.quad([rim[k], rim[n], lower[n], lower[k]], cover.lit(-12));
        }
        piece.fan(&lower, Paint('u', 0, 0));
    });
    if cover.straw() {
        let low = crown + (long - crown) * 0.14;
        for s in [-1.0, 1.0] {
            let many = (crown / 13.0).round() as usize;
            cap(
                &mut body,
                &front,
                s,
                (-low, low),
                (-crown, crown),
                many,
                cover.odd[0],
            );
            cap(
                &mut body,
                &end,
                s,
                (-deep * 0.14, deep * 0.14),
                (0.0, 0.0),
                1,
                cover.odd[0],
            );
        }
    }
    let mut skin = Sheet::default();
    for (slope, half, top) in [(&front as Slope<'_>, long, crown), (&end, deep, 0.0)] {
        let steep = if top > 0.0 { deep } else { long - crown };
        let mut one = Sheet::default();
        cover.lines(
            &mut one,
            rng,
            slope,
            (-half, half),
            steep.hypot(high),
            top > 0.0,
        );
        // What would lie past the hips is cut off a little short of them.
        clip(&mut one, |p| {
            let a = if top > 0.0 { p[0] } else { p[1] };
            half - (half - top) * (p[2] - foot) / high - a.abs() - SHORT
        });
        skin.0.append(&mut one.0);
    }
    [body, skin]
}

/// Cuts lines and faces off where `inside` is under 0.
fn clip(sheet: &mut Sheet, inside: impl Fn(V) -> f64) {
    let cut = |a: V, b: V| {
        let (u, v) = (inside(a), inside(b));
        add(a, mul(add(b, mul(a, -1.0)), u / (u - v)))
    };
    for piece in &mut sheet.0 {
        for (points, paint) in std::mem::take(&mut piece.faces) {
            let mut left = Vec::new();
            for k in 0..3 {
                let (p, q) = (points[k], points[(k + 1) % 3]);
                if inside(p) > 0.0 {
                    left.push(p);
                }
                if inside(p) * inside(q) < 0.0 {
                    left.push(cut(p, q));
                }
            }
            if left.len() > 2 {
                piece.fan(&left, paint);
            }
        }
        piece.lines.retain_mut(|(a, b, _)| {
            let (u, v) = (inside(*a), inside(*b));
            if u < 0.0 && v > 0.0 {
                *a = cut(*a, *b);
            } else if v < 0.0 && u > 0.0 {
                *b = cut(*a, *b);
            }
            u.max(v) > 0.0
        });
    }
    sheet
        .0
        .retain(|piece| !piece.faces.is_empty() || !piece.lines.is_empty());
}

const BOARDS: (Paint, Paint) = (Paint('w', 4, 9), Paint('w', 0, -3));

/// What an end has in its middle.
#[derive(Clone, Copy)]
enum Loft {
    Window,
    Door,
    Crosses,
    Vent,
}

/// The triangle of wall under an end of a roof that spans `half` to each side.
struct End {
    on: Wall,
    half: f64,
    /// How high a stout sill at its foot stands, or 0 for a plain beam.
    sill: f64,
}

impl End {
    fn rise(&self) -> f64 {
        self.half * PITCH
    }
    /// How far to each side the wall goes at a height.
    fn at(&self, z: f64) -> f64 {
        self.half - z / PITCH
    }

    fn wall(&self, out: &mut Sheet, (wash, shade): (Paint, Paint)) {
        let (half, rise) = (self.half, self.rise());
        // Its top is within the thickness of the roof.
        let whole = [[-half, 0.0], [half, 0.0], [0.0, rise + 3.6]];
        out.plain(|piece| {
            piece.fan(&self.on.all(&whole, 0.0), wash);
            // On a ground floor it stands out over the wall below.
            let under = [(-half, 0.0), (half, 0.0), (half, -13.0), (-half, -13.0)];
            piece.fan(
                &under.map(|(x, h)| self.on.at([x, -1.0], h)),
                Paint('u', 0, 0),
            );
        });
        out.plain(|piece| {
            for s in [-1.0, 1.0] {
                let band = [
                    [s * half, 0.0],
                    [0.0, rise + 3.0],
                    [0.0, rise - 24.0],
                    [s * (half - 20.0), 0.0],
                ];
                piece.fan(&self.on.all(&band, 0.7), shade);
            }
        });
    }

    /// The beam at the foot, over the seam between the end and the floor below.
    fn foot(&self, out: &mut Sheet, hand: &mut Hand) {
        let (half, h) = (self.half, self.sill);
        if h == 0.0 {
            hand.beam(
                out,
                &self.on,
                [-half + 2.0, 3.0],
                [half - 2.0, 3.0],
                10.0,
                3.3,
            );
            return;
        }
        out.edged(EDGE, |piece| {
            let deep = 5.5;
            // Its ends are in the roof, and do not come out on top of it.
            let ends = [-1.0, 1.0].map(|s| s * (self.at(h) + 1.0));
            let [low, high] = [-2.0, h].map(|z| ends.map(|x| self.on.at([x, z], deep)));
            let back = ends.map(|x| self.on.at([x, h], 0.0));
            piece.quad([low[0], low[1], high[1], high[0]], Paint('w', 0, 0));
            piece.quad([high[0], high[1], back[1], back[0]], Paint('w', 0, 9));
            for k in 0..2 {
                let under = self.on.at([ends[k], -2.0], 0.0);
                piece.quad([low[k], high[k], back[k], under], Paint('w', 0, -4));
            }
        });
    }

    fn framed(&self, hand: &mut Hand, tone: (Paint, Paint), loft: Loft) -> Sheet {
        let mut out = Sheet::default();
        let on = &self.on;
        self.wall(&mut out, tone);
        let rise = self.rise();
        let foot = self.sill.max(7.0);
        let tie = if rise > 140.0 {
            64.0
        } else {
            foot + rise * 0.42
        };
        let b = 8.0;
        let mut beam = |out: &mut Sheet, a: P, c: P, w: f64, level: f64| {
            hand.beam(out, on, a, c, w, level);
        };
        // Over the tie: a king post, and in a high gable a second tie between.
        let upper = tie + (rise - tie) * 0.46;
        beam(&mut out, [0.0, tie], [0.0, rise - 6.0], b, 0.9);
        if rise > 140.0 {
            for s in [-1.0, 1.0] {
                let (low, top) = (self.at(tie) * 0.62, self.at(upper) * 0.3);
                beam(&mut out, [s * low, tie], [s * top, upper], b * 0.85, 0.9);
            }
            beam(
                &mut out,
                [-self.at(upper), upper],
                [self.at(upper), upper],
                b,
                1.8,
            );
        }
        // Under it, by what is in the middle.
        let near = match loft {
            Loft::Window => 27.0 + (rise - 97.0) * 0.12,
            Loft::Door => 25.0,
            Loft::Crosses => 0.0,
            Loft::Vent => 18.0,
        };
        for s in [-1.0, 1.0] {
            let far = self.at(tie) + 2.0;
            if let Loft::Crosses = loft {
                beam(&mut out, [s * 3.0, foot], [s * far, tie], b * 0.85, 0.9);
                beam(&mut out, [s * far, foot], [s * 3.0, tie], b * 0.85, 1.2);
                beam(&mut out, [s * far, foot - 3.0], [s * far, tie], b, 1.8);
            } else {
                let low = near + (self.at(foot) - near) * 0.62;
                beam(
                    &mut out,
                    [s * low, foot],
                    [s * near, tie - 6.0],
                    b * 0.85,
                    0.9,
                );
            }
            beam(&mut out, [s * near, foot - 3.0], [s * near, tie], b, 1.8);
        }
        beam(
            &mut out,
            [-self.at(tie) - 3.0, tie],
            [self.at(tie) + 3.0, tie],
            b,
            2.7,
        );
        let middle = (foot + tie) / 2.0;
        match loft {
            Loft::Window => {
                let size = [near * 2.0 - 14.0, tie - foot - 14.0];
                hand.window(&mut out, on, [0.0, middle + 0.5], size, None, true);
            }
            Loft::Door => {
                let kind = Kind {
                    door: Paint('r', 4, -6),
                    ..KINDS[0]
                };
                let raised = Wall(on.at([0.0, foot], 0.0), on.1, on.2);
                hand.door(&mut out, &raised, 0.0, [34.0, tie - foot - 11.0], &kind);
                self.hoist(&mut out);
            }
            Loft::Vent => hole(&mut out, on, [0.0, middle], 7.0),
            Loft::Crosses => {}
        }
        self.foot(&mut out, hand);
        out
    }

    /// Upright boards, and a hatch or a hole in them.
    fn boarded(&self, hand: &mut Hand, hatch: bool) -> Sheet {
        let mut out = Sheet::default();
        self.wall(&mut out, BOARDS);
        let many = (self.half / 9.0).round();
        for k in 1..(many * 2.0) as usize {
            let x = self.half * (k as f64 / many - 1.0) + hand.0.range(-1.2, 1.2);
            let ends = [[x, 4.0], [x + 0.6, (self.half - x.abs()) * PITCH + 1.0]];
            if ends[1][1] > 12.0 {
                out.line(&self.on.all(&ends, 0.9), "u 1 fine");
            }
        }
        let foot = self.sill.max(7.0);
        let rail = foot + self.rise() * 0.44;
        let reach = self.at(rail) + 3.0;
        hand.beam(&mut out, &self.on, [-reach, rail], [reach, rail], 8.0, 1.8);
        if hatch {
            let shut = self
                .on
                .all(&rect(-17.0, foot, 17.0, rail - 8.0), LIFT * 1.6);
            out.edged(EDGE, |piece| piece.fan(&shut, Paint('v', 0, 4)));
            for ends in [
                [[-17.0, foot], [17.0, rail - 8.0]],
                [[0.0, foot], [0.0, rail - 8.0]],
            ] {
                out.line(&self.on.all(&ends, LIFT * 1.6), MARK);
            }
            self.hoist(&mut out);
        } else if self.sill == 0.0 {
            hole(&mut out, &self.on, [0.0, rail + 20.0], 7.5);
        }
        self.foot(&mut out, hand);
        out
    }

    /// A gable of masonry whose steps stand over the roof behind it and hide its
    /// end, for a roof of tiles or slates.
    fn stepped(&self, hand: &mut Hand) -> Sheet {
        const FRONT_AT: f64 = 18.0;
        const BACK_AT: f64 = -3.0;
        let mut out = Sheet::default();
        let on = &self.on;
        let (wash, shade) = TONES[0];
        // Over the roof at a distance from its middle.
        let over = |x: f64| COVERS[0].thick() * 1.6 + (self.half - x) * PITCH;
        let (wide, top) = (self.half + 20.0, 14.0);
        let many = ((wide - top) / 22.0).round() as usize;
        let edge = |k: usize| wide - (wide - top) * k as f64 / many as f64;
        let level = |k: usize| {
            if k == many {
                over(0.0) + 9.0
            } else {
                over(edge(k + 1)) + 4.0
            }
        };
        let foot = -4.0;
        // To one side: the stone at the eave, and the outer and inner corner of each step.
        let kneeler = [
            [self.half - 2.0, foot],
            [self.half - 2.0, -17.0],
            [wide, -17.0],
        ];
        let outer: Vec<P> = (0..=many).map(|k| [edge(k), level(k)]).collect();
        let inner: Vec<P> = (0..many).map(|k| [edge(k + 1), level(k)]).collect();
        out.edged(EDGE, |piece| {
            for h in [BACK_AT, FRONT_AT] {
                for s in [-1.0, 1.0] {
                    let mut tri = |p: [P; 3]| {
                        piece.tri(p.map(|[x, z]| on.at([x * s, z], h)), wash);
                    };
                    let [a, b, c] = kneeler;
                    tri([a, b, c]);
                    tri([a, c, outer[0]]);
                    tri([a, outer[0], inner[0]]);
                    tri([[0.0, foot], a, inner[0]]);
                    for k in 1..many {
                        tri([[0.0, foot], inner[k - 1], inner[k]]);
                        tri([inner[k - 1], outer[k], inner[k]]);
                    }
                }
                let (p, q) = (inner[many - 1], outer[many]);
                let last = [p, q, [-q[0], q[1]], [-p[0], p[1]]].map(|p| on.at(p, h));
                piece.fan(&last, wash);
                piece.tri([last[0], last[3], on.at([0.0, foot], h)], wash);
            }
            // What joins the two, light on top of each step.
            let mut rim = vec![[0.0, foot]];
            rim.extend(kneeler);
            for k in 0..many {
                rim.extend([outer[k], inner[k]]);
            }
            rim.extend([outer[many], [0.0, level(many)]]);
            for s in [-1.0, 1.0] {
                for (k, pair) in rim.windows(2).enumerate() {
                    let [p, q] = [pair[0], pair[1]].map(|[x, z]| [x * s, z]);
                    let paint = if k > 3 && p[1] == q[1] {
                        Paint('4', 0, 4)
                    } else {
                        wash
                    };
                    let side = [
                        on.at(p, BACK_AT),
                        on.at(q, BACK_AT),
                        on.at(q, FRONT_AT),
                        on.at(p, FRONT_AT),
                    ];
                    piece.quad(side, paint);
                }
            }
        });
        // Where the roof comes out behind it.
        out.plain(|piece| {
            for s in [-1.0, 1.0] {
                let [p, q] = [[s * (wide - 3.0), over(wide - 3.0)], [0.0, over(0.0)]];
                upright(piece, [p, q].map(|p| on.at(p, BACK_AT - 0.4)), INK);
            }
        });
        let face = Wall(on.at([0.0, 0.0], FRONT_AT), on.1, on.2);
        // The stones that lie on the steps, and the course at the foot.
        for (k, &[x, z]) in outer.iter().enumerate() {
            let near = if k == many { 0.0 } else { edge(k + 1) };
            for s in [-1.0, 1.0] {
                let (a, b) = (s * near, s * (x - 0.4));
                let card = rect(a.min(b), z - 6.0, a.max(b), z - 0.4);
                out.plain(|piece| piece.fan(&face.all(&card, LIFT), Paint('4', 0, 0)));
                out.line(&face.all(&[[a, z - 6.0], [b, z - 6.0]], LIFT), MARK);
            }
        }
        let rise = self.rise();
        for z in [0.0, rise * 0.5] {
            let reach = if z == 0.0 {
                self.half - 3.0
            } else {
                self.at(z) + 4.0
            };
            let below = rect(-reach + 1.0, z - 9.0, reach - 1.0, z - 3.0);
            if z > 0.0 {
                out.plain(|piece| piece.fan(&face.all(&below, 0.7), shade));
            }
            out.card(
                &face,
                &rect(-reach, z - 3.0, reach, z + 3.0),
                LIFT * 2.0,
                Paint('4', 0, 0),
                EDGE,
            );
        }
        let tall = (rise * 0.5 - 20.0).min(48.0);
        let size = [tall + 4.0, tall];
        hand.window(&mut out, &face, [0.0, 9.0 + tall / 2.0], size, None, true);
        hole(&mut out, &face, [0.0, rise * 0.5 + 19.0], 7.0);
        // The pen's shade, by the steps to one side.
        for k in 1..many {
            let z = level(k - 1) - 9.0;
            for n in 0..2 {
                let (y, l) = (z - 6.0 * f64::from(n), hand.0.range(7.0, 14.0));
                let x = edge(k) - 3.0;
                out.line(
                    &face.all(&[[x, y], [x - l, y - l * 0.4]], 0.4),
                    "M 0.9 fine",
                );
            }
        }
        out
    }

    /// The beam that sacks are drawn up by, and its hook.
    fn hoist(&self, out: &mut Sheet) {
        let z = self.rise() * 0.72;
        out.edged(EDGE, |piece| {
            let ring = |h: f64| rect(-4.0, z - 4.0, 4.0, z + 4.0).map(|p| self.on.at(p, h));
            let (near, far) = (ring(0.0), ring(20.0));
            for k in 0..4 {
                let n = (k + 1) % 4;
                let light = if k == 2 { 9 } else { 0 };
                piece.quad([near[k], near[n], far[n], far[k]], Paint('w', 0, light));
            }
            piece.fan(&far, Paint('w', 0, 3));
        });
        let hook = [
            [0.0, z - 4.0],
            [0.0, z - 13.0],
            [3.0, z - 16.0],
            [0.0, z - 18.5],
            [-2.5, z - 16.0],
        ];
        out.line(&self.on.all(&hook, 16.0), "I 1.2");
    }
}

/// A round hole for owls, in a rim of wood.
fn hole(out: &mut Sheet, on: &Wall, [x, y]: P, r: f64) {
    let round = |r: f64| -> Vec<P> {
        (0..8)
            .map(|k| {
                let (sin, cos) = ((f64::from(k) + 0.5) / 8.0 * std::f64::consts::TAU).sin_cos();
                [x + cos * r, y + sin * r]
            })
            .collect()
    };
    out.card(on, &round(r + 3.5), LIFT * 1.6, Paint('w', 0, 2), EDGE);
    out.card(on, &round(r), LIFT * 1.6 + 0.8, Paint('I', 0, 4), MARK);
}

/// A dormer's front wall: how far from the ridge it stands and half its width,
/// how high its roof begins and ends, and how far its ridge starts behind its eave.
struct Dormer {
    y: f64,
    half: f64,
    eave: f64,
    ridge: f64,
    hip: f64,
}

/// How far from the ridge a side roof is as high as `z`.
fn back(cover: &Cover, z: f64) -> f64 {
    let (top, foot) = (cover.sagged(0.0), cover.sagged(1.0));
    (top - z) / (top - foot)
}

/// How far over the roof the line lies where something comes out of it: over what
/// covers the roof, wherever along the ridge it is placed. On an upright wall all
/// below it is ink, so that the line meets the roof however much that sags there.
const SEAM: f64 = 3.0;
const INK: Paint = Paint('I', 0, 0);

/// A band of an upright wall from within the roof up to the line where it leaves it.
fn upright(piece: &mut Piece, [a, b]: [V; 2], paint: Paint) {
    let up = |p: V, h: f64| add(p, [0.0, 0.0, h]);
    piece.quad([up(a, -7.0), up(b, -7.0), up(b, SEAM), up(a, SEAM)], paint);
}

/// The walls and the window of a dormer, whose front is `top`, and the line at its foot.
fn cheeks(out: &mut Sheet, hand: &mut Hand, cover: &Cover, it: &Dormer, top: &[P], glass: P) {
    let (y, half, foot) = (it.y, it.half, cover.sagged(it.y));
    // Under the thickness of its roof, or its edge would show through that.
    let head = it.eave - 5.0;
    let wash = TONES[0].0;
    out.edged(JOINT, |piece| {
        let mut front = vec![[-half, y, foot - 9.0], [half, y, foot - 9.0]];
        front.extend(top.iter().map(|&[x, z]| [x, y, z]));
        piece.fan(&front, wash);
        for s in [-1.0, 1.0] {
            let end = back(cover, it.eave) - 6.0;
            let x = s * half;
            piece.quad(
                [
                    [x, y, foot - 9.0],
                    [x, y, head],
                    [x, end, head],
                    [x, end, foot - 9.0],
                ],
                wash,
            );
        }
    });
    for s in [-1.0, 1.0] {
        let x = s * (half + 0.4);
        let line = [[x, y + 0.4, foot], [x, back(cover, head), head]];
        out.plain(|piece| upright(piece, line, INK));
    }
    let line = [-half - 0.4, half + 0.4].map(|x| [x, y + 0.4, foot]);
    out.plain(|piece| upright(piece, line, INK));
    let on = Wall([0.0, y, foot], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    for s in [-1.0, 1.0] {
        let post = s * (half - 2.5);
        hand.beam(out, &on, [post, 1.0], [post, head - foot], 5.0, 1.0);
    }
    hand.window(out, &on, [0.0, 8.5 + glass[1] / 2.0], glass, None, false);
}

/// A dormer with a roof of its own in two slopes, or three where it is hipped.
fn dormer(cover: &Cover, it: &Dormer, hand: &mut Hand) -> Sheet {
    let mut out = Sheet::default();
    let gable = [
        [it.half, it.eave - 5.0],
        [0.0, it.ridge - 6.0],
        [-it.half, it.eave - 5.0],
    ];
    let level = [gable[0], gable[2]];
    let hipped = it.hip > 0.0;
    let front: &[P] = if hipped { &level } else { &gable };
    cheeks(
        &mut out,
        hand,
        cover,
        it,
        front,
        [it.half * 2.0 - 13.0, it.eave - cover.sagged(it.y) - 15.0],
    );

    let (wide, lip) = (it.half + 6.0, it.y + 8.0);
    let low = it.eave - 6.0 * (it.ridge - it.eave) / it.half;
    let wash = cover.lit(3);
    let down = |p: V| add(p, [0.0, 0.0, -4.5]);
    // A place on one of its slopes, `t` up it and from its front, 0, to the big roof.
    let at = |s: f64, y: f64, t: f64| {
        let (near, z) = (lip - it.hip * t, low + (it.ridge - low) * t);
        let far = back(cover, z);
        [s * wide * (1.0 - t), near + (far - near) * y, z]
    };
    out.edged(JOINT, |piece| {
        for s in [-1.0, 1.0] {
            // It goes on into the big roof, which sags more in one place than another.
            let deep = |t: f64| add(at(s, 1.0, t), [0.0, -6.0, 0.0]);
            let slope = [at(s, 0.0, 0.0), at(s, 0.0, 1.0), deep(1.0), deep(0.0)];
            piece.quad(slope, wash);
            piece.quad(
                [slope[0], slope[3], down(slope[3]), down(slope[0])],
                cover.lit(-12),
            );
            if !hipped {
                piece.quad(
                    [slope[0], slope[1], down(slope[1]), down(slope[0])],
                    cover.verge,
                );
            }
            piece.quad(slope.map(down), Paint('u', 0, 0));
        }
        if hipped {
            let [a, b] = [-1.0, 1.0].map(|s| at(s, 0.0, 0.0));
            piece.tri([a, b, at(1.0, 0.0, 1.0)], wash);
            piece.quad([a, b, down(b), down(a)], cover.lit(-12));
        }
    });
    let up = |p: V, h: f64| add(p, [0.0, 0.0, h]);
    for s in [-1.0, 1.0] {
        out.line(
            &[up(at(s, 1.0, 0.0), SEAM), up(at(s, 1.0, 1.0), SEAM)],
            JOINT,
        );
        let tile = cover.roof == Roof::Tile;
        for t in [0.34, 0.68] {
            if tile {
                let foot = [
                    (0.0, 0.0),
                    (0.13, -0.12),
                    (0.5, -0.17),
                    (0.87, -0.12),
                    (1.0, 0.0),
                ];
                for k in [0.0, 1.0] {
                    let row = foot.map(|(y, z)| up(at(s, 0.05 + 0.44 * (k + y), t + z), 1.0));
                    out.line(&row, "v 1.1 fine");
                }
            } else {
                out.line(&[0.04, 0.94].map(|y| up(at(s, y, t), 1.0)), "m 1.1 fine");
                for y in [0.3, 0.7] {
                    let y = y + hand.0.range(-0.12, 0.12);
                    out.line(
                        &[up(at(s, y, t - 0.02), 1.0), up(at(s, y, t - 0.3), 1.0)],
                        "m 1.1 fine",
                    );
                }
            }
        }
    }
    out
}

/// A dormer that the straw is lifted over like a brow.
fn brow(cover: &Cover, hand: &mut Hand) -> Sheet {
    let mut out = Sheet::default();
    let it = Dormer {
        y: 58.0,
        half: 20.0,
        eave: 90.0,
        ridge: 100.0,
        hip: 0.0,
    };
    let lip = it.y + 10.0;
    let foot = cover.sagged(lip);
    let top = [[20.0, 85.0], [9.0, 98.0], [-9.0, 98.0], [-20.0, 85.0]];
    cheeks(&mut out, hand, cover, &it, &top, [27.0, 26.0]);
    // Its back and its underside at the lip, by how far out and how high.
    let over: [P; 7] = [
        [-52.0, foot - 3.0],
        [-31.0, foot + 28.0],
        [-14.0, foot + 53.0],
        [0.0, foot + 58.0],
        [14.0, foot + 53.0],
        [31.0, foot + 28.0],
        [52.0, foot - 3.0],
    ];
    let under: [P; 7] = [
        [-33.0, foot - 3.0],
        [-22.0, foot + 24.0],
        [-10.0, foot + 41.0],
        [0.0, foot + 44.0],
        [10.0, foot + 41.0],
        [22.0, foot + 24.0],
        [33.0, foot - 3.0],
    ];
    let near = |[x, z]: P| [x, lip, z];
    let far = |[x, z]: P, more: f64| [x, back(cover, z).min(lip) - more, z];
    out.piece(Some(("outline", JOINT)), |piece| {
        for k in 0..6 {
            let (p, q) = (over[k], over[k + 1]);
            piece.quad([near(p), near(q), far(q, 6.0), far(p, 6.0)], cover.lit(3));
        }
    });
    out.edged(JOINT, |piece| {
        for k in 0..6 {
            let front = [
                near(over[k]),
                near(over[k + 1]),
                near(under[k + 1]),
                near(under[k]),
            ];
            piece.quad(front, cover.verge);
            let [p, q] = [under[k], under[k + 1]].map(|[x, z]| [x, it.y - 1.0, z]);
            piece.quad([front[3], front[2], q, p], Paint('u', 0, 0));
        }
    });
    let seam: Vec<V> = over
        .iter()
        .map(|&p| add(far(p, 0.0), [0.0, 0.0, SEAM]))
        .collect();
    out.line(&seam, JOINT);
    // Straws over the brow, down its sides.
    for k in 0..6 {
        let (p, q) = (over[k], over[k + 1]);
        for n in 0..2 {
            let (a, b) = (hand.0.range(0.05, 0.35), hand.0.range(0.6, 0.95));
            let y = hand.0.range(0.1, 0.45) + 0.4 * n as f64;
            let at = |t: f64| {
                let [x, z] = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                [x, lip + (back(cover, z).min(lip) - lip) * y, z + 1.0]
            };
            if at(a)[1] < lip - 1.5 {
                out.line(&[at(a), at(b)], cover.straws[1 - n]);
            }
        }
    }
    out
}

/// A chimney astride the ridge of a side roof, `wide` and `deep` to each side of its
/// middle: its stack, which may have a surface, and the line at its foot.
fn chimney(cover: &Cover, [wide, deep]: P, top: f64, stack: Paint) -> [Sheet; 2] {
    let mut body = Sheet::default();
    body.edged(BOLD, |piece| {
        let foot = cover.sagged(deep) - 5.0;
        piece.walls([-wide, -deep, foot], [wide, deep, top - 4.0], stack);
    });
    let (wide, deep) = (wide + 0.5, deep + 0.5);
    let more = if cover.straw() { CAP } else { 0.0 };
    let low = [
        [wide, -deep],
        [wide, 0.0],
        [wide, deep],
        [-wide, deep],
        [-wide, 0.0],
        [-wide, -deep],
    ]
    .map(|[x, y]| [x, y, cover.sagged(y.abs()) + more]);
    let mut line = Sheet::default();
    line.plain(|piece| {
        for k in 0..6 {
            upright(piece, [low[k], low[(k + 1) % 6]], INK);
        }
    });
    [body, line]
}

/// A flat stone or a course of bricks round the top of a chimney, `z` from and to.
fn slab(out: &mut Sheet, [wide, deep]: P, z: P2, paint: Paint) {
    out.edged(EDGE, |piece| {
        piece.cuboid([-wide, -deep, z.0], [wide, deep, z.1], paint);
    });
}

fn flue(out: &mut Sheet, x: f64, [wide, deep]: P, z: f64) {
    out.edged(EDGE, |piece| {
        piece.level(
            [x - wide, -deep, 0.0],
            [x + wide, deep, 0.0],
            z,
            Paint('I', 0, 0),
        );
    });
}

/// The four sides of a stack, each with half its width.
fn sides([wide, deep]: P) -> [(Wall, f64); 4] {
    let side = |x: f64, y: f64| {
        let half = if x == 0.0 { wide } else { deep };
        let on = Wall(
            [x * wide, y * deep, 0.0],
            [y.abs(), x.abs(), 0.0],
            [x, y, 0.0],
        );
        (on, half)
    };
    [
        side(1.0, 0.0),
        side(-1.0, 0.0),
        side(0.0, 1.0),
        side(0.0, -1.0),
    ]
}

/// A stack of bricks with a stepped top of bricks and a pot of clay.
fn brick(cover: &Cover) -> Sheet {
    let (size, top) = ([15.0, 12.5], 172.0);
    let [mut body, mut rest] = chimney(cover, size, top, Paint('t', 0, 8));
    body.0.append(&mut rest.0);
    let out = &mut body;
    // A few courses, for it is small.
    let mut rng = Rng(91);
    for (on, half) in sides(size) {
        for z in [130.0, 137.0, 144.0, 151.0, 158.0] {
            let a = rng.range(-half, half * 0.2);
            let l = rng.range(6.0, 13.0);
            let course = [[a, z], [(a + l).min(half), z]];
            out.line(&on.all(&course, 0.3), "r 1.1 fine");
        }
    }
    let step = |more: f64| size.map(|half| half + more);
    slab(out, step(2.5), (top - 10.0, top - 5.0), Paint('t', 0, 0));
    slab(out, step(4.5), (top - 5.0, top), Paint('T', 0, 6));
    // The pot is on one of its two flues.
    flue(out, -7.5, [4.0, 6.5], top + 0.5);
    let round = |r: f64, z: f64| -> Vec<V> {
        (0..7)
            .map(|k| {
                let (sin, cos) = (f64::from(k) / 7.0 * std::f64::consts::TAU).sin_cos();
                [7.0 + cos * r, sin * r, z]
            })
            .collect()
    };
    let (low, high) = (round(6.5, top), round(5.2, top + 14.0));
    out.piece(Some(("outline", JOINT)), |piece| {
        for k in 0..7 {
            let n = (k + 1) % 7;
            piece.quad([low[k], low[n], high[n], high[k]], Paint('T', 0, 4));
        }
    });
    out.edged(EDGE, |piece| piece.fan(&high, Paint('I', 0, 0)));
    body
}

fn stone(cover: &Cover) -> [Sheet; 2] {
    let ([wide, deep], top) = ([19.0, 14.0], 164.0);
    let [body, mut out] = chimney(cover, [wide, deep], top, Paint('s', -8, -4));
    slab(
        &mut out,
        [wide + 4.0, deep + 4.0],
        (top - 7.0, top),
        Paint('4', 0, 0),
    );
    flue(&mut out, 0.0, [wide - 5.0, deep - 5.0], top + 0.5);
    [body, out]
}

/// A small stack in plaster that keeps the rain out with a roof of two tiles: the
/// smoke leaves by a hole in each side.
fn hood(cover: &Cover) -> Sheet {
    let (size, top) = ([12.0, 12.0], 156.0);
    let [mut out, mut rest] = chimney(cover, size, top, Paint('p', 0, 0));
    out.0.append(&mut rest.0);
    for (on, half) in sides(size) {
        let hole = rect(3.5 - half, top - 14.0, half - 3.5, top - 5.0);
        out.card(&on, &hole, 0.8, Paint('I', 0, 0), MARK);
    }
    // Two tiles against each other, with their ridge along the roof's.
    let (long, wide, low, high) = (17.0, 18.0, top - 4.0, top + 13.0);
    out.edged(JOINT, |piece| {
        for x in [-long, long] {
            piece.tri(
                [[x, -wide, low], [x, wide, low], [x, 0.0, high]],
                Paint('w', 0, 0),
            );
        }
        for y in [-wide, wide] {
            piece.quad(
                [
                    [-long, y, low],
                    [long, y, low],
                    [long, 0.0, high],
                    [-long, 0.0, high],
                ],
                Paint('T', 0, 0),
            );
        }
        piece.level(
            [-long, -wide, 0.0],
            [long, wide, 0.0],
            low,
            Paint('u', 0, 0),
        );
    });
    out
}

pub fn parts() -> Vec<(String, Sheet)> {
    let mut all = Vec::new();
    let mut add = |name: String, sheet: Sheet| all.push((name, sheet));
    let hand = |seed: usize| Hand(Rng(seed as u64 * 7919));
    let gabled_dormer = Dormer {
        y: 62.0,
        half: 21.0,
        eave: 82.0,
        ridge: 106.0,
        hip: 0.0,
    };
    let hipped_dormer = Dormer {
        y: 58.0,
        half: 19.0,
        eave: 88.0,
        ridge: 112.0,
        hip: 17.0,
    };
    for (c, cover) in COVERS.iter().enumerate() {
        for (w, &(letter, half)) in WIDTHS.iter().enumerate() {
            let name = |shape: &str| format!("{shape}_{letter}_{}", cover.name);
            let rng = &mut hand(3 + c * 3 + w).0;
            let mut both = |name: String, [body, skin]: [Sheet; 2]| {
                add(format!("{name}_skin"), skin);
                add(name, body);
            };
            both(name("roof_side"), gabled(cover, DEEP, half, false, rng));
            both(name("roof_gable"), gabled(cover, half, DEEP, true, rng));
            if letter != 'a' {
                both(name("hip"), hipped(cover, half, rng));
            }
        }
        let hand = &mut hand(40 + c);
        let name = format!("dormer_{}", cover.name);
        if cover.straw() {
            add(name, brow(cover, hand));
            continue;
        }
        // Each cover has both, and the one it has more is its plain name's.
        let (first, second, other) = if cover.roof == Roof::Tile {
            (&gabled_dormer, &hipped_dormer, "hip")
        } else {
            (&hipped_dormer, &gabled_dormer, "gable")
        };
        add(format!("{name}_{other}"), dormer(cover, second, hand));
        add(name, dormer(cover, first, hand));
    }

    let side = End {
        on: Wall([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        half: DEEP,
        sill: 0.0,
    };
    let lofts = [Loft::Window, Loft::Vent, Loft::Crosses];
    for (k, (tone, loft)) in TONES.into_iter().zip(lofts).enumerate() {
        add(
            format!("end_side_{k}"),
            side.framed(&mut hand(50 + k), tone, loft),
        );
    }
    add("end_side_b".into(), side.boarded(&mut hand(53), false));
    let lofts = [
        (Loft::Window, "window"),
        (Loft::Door, "door"),
        (Loft::Crosses, "cross"),
    ];
    for (w, &(letter, half)) in WIDTHS.iter().enumerate() {
        let end = End {
            on: Wall([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            half,
            sill: 9.0,
        };
        for (k, tone) in TONES.into_iter().enumerate() {
            for (n, (loft, called)) in lofts.into_iter().enumerate() {
                let sheet = end.framed(&mut hand(60 + w * 4 + k + n * 20), tone, loft);
                // The plain name is another loft in each width, and the others say theirs.
                let name = format!("end_gable_{letter}_{k}");
                add(
                    if n == (k + w) % 3 {
                        name
                    } else {
                        format!("{name}_{called}")
                    },
                    sheet,
                );
            }
        }
        add(
            format!("end_gable_{letter}_b"),
            end.boarded(&mut hand(63 + w * 4), true),
        );
        add(
            format!("end_gable_{letter}_b_plain"),
            end.boarded(&mut hand(63 + w * 4), false),
        );
        add(
            format!("end_gable_{letter}_step"),
            end.stepped(&mut hand(90 + w)),
        );
    }

    // Straw is thicker than tiles, so where a chimney leaves the roof is higher.
    for (cover, end) in [(&COVERS[0], ""), (&COVERS[2], "_thatch")] {
        add(format!("chimney_brick{end}"), brick(cover));
        add(format!("chimney_hood{end}"), hood(cover));
        let [stack, rest] = stone(cover);
        add(format!("chimney_ashlar{end}_stone"), stack);
        add(format!("chimney_ashlar{end}"), rest);
    }
    all
}
