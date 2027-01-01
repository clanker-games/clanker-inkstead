//! What every mesh is made with: triangles and strokes in pieces, walls to draw on,
//! and the writer of the files.

use std::collections::HashMap;
use std::fmt::Write as _;

pub type V = [f64; 3];
pub type P = [f64; 2];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V, k: f64) -> V {
    a.map(|v| v * k)
}
pub fn cross(u: V, v: V) -> V {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}
pub fn long(a: V) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
pub fn unit(a: V) -> V {
    mul(a, 1.0 / long(a))
}

/// Chance that is the same at every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

/// A palette key, and the nudge of its hue and its lightness.
#[derive(Clone, Copy)]
pub struct Paint(pub char, pub i32, pub i32);

/// The washes of plaster, ivory, ochre and sage, each with that of its painted shade.
/// The walls of a home, the ends of its roof and its bays are of one of them.
pub const TONES: [(Paint, Paint); 3] = [
    (Paint('p', 0, 0), Paint('o', 0, 0)),
    (Paint('k', 0, 6), Paint('h', 0, 4)),
    (Paint('s', 45, -2), Paint('3', 45, 4)),
];

/// What an `ink` line says after its corners: key, width and words.
pub type Nib = &'static str;

pub const BOLD: Nib = "I 2";
pub const EDGE: Nib = "I 1.1";
/// Where one part comes out of another.
pub const JOINT: Nib = "I 1.4";
pub const MARK: Nib = "I 0.8 fine";

/// Triangles that are inked together, and strokes of their own.
#[derive(Clone, Default)]
pub struct Piece {
    pub faces: Vec<([V; 3], Paint)>,
    /// `edges` or `outline`, and its nib.
    pub ink: Option<(&'static str, Nib)>,
    pub lines: Vec<(V, V, Nib)>,
}

impl Piece {
    pub fn tri(&mut self, p: [V; 3], paint: Paint) {
        self.faces.push((p, paint));
    }
    pub fn quad(&mut self, [a, b, c, d]: [V; 4], paint: Paint) {
        self.tri([a, b, c], paint);
        self.tri([a, c, d], paint);
    }
    pub fn fan(&mut self, points: &[V], paint: Paint) {
        for k in 1..points.len() - 1 {
            self.tri([points[0], points[k], points[k + 1]], paint);
        }
    }
    /// The four sides of a box, with no floor and no top.
    pub fn walls(&mut self, a: V, b: V, paint: Paint) {
        let at = |x: usize, y: usize, z: f64| [[a, b][x][0], [a, b][y][1], z];
        for [p, q] in [
            [[0, 0], [1, 0]],
            [[1, 0], [1, 1]],
            [[1, 1], [0, 1]],
            [[0, 1], [0, 0]],
        ] {
            let (p0, q0) = (at(p[0], p[1], a[2]), at(q[0], q[1], a[2]));
            self.quad([p0, q0, at(q[0], q[1], b[2]), at(p[0], p[1], b[2])], paint);
        }
    }
    pub fn level(&mut self, a: V, b: V, z: f64, paint: Paint) {
        self.quad(
            [
                [a[0], a[1], z],
                [b[0], a[1], z],
                [b[0], b[1], z],
                [a[0], b[1], z],
            ],
            paint,
        );
    }
    pub fn cuboid(&mut self, a: V, b: V, paint: Paint) {
        self.walls(a, b, paint);
        self.level(a, b, a[2], paint);
        self.level(a, b, b[2], paint);
    }
}

/// Pieces, none of which is cut in two between meshes.
#[derive(Clone, Default)]
pub struct Sheet(pub Vec<Piece>);

impl Sheet {
    pub fn piece(&mut self, ink: Option<(&'static str, Nib)>, make: impl FnOnce(&mut Piece)) {
        let mut piece = Piece {
            ink,
            ..Piece::default()
        };
        make(&mut piece);
        self.0.push(piece);
    }
    pub fn edged(&mut self, nib: Nib, make: impl FnOnce(&mut Piece)) {
        self.piece(Some(("edges", nib)), make);
    }
    pub fn plain(&mut self, make: impl FnOnce(&mut Piece)) {
        self.piece(None, make);
    }
    pub fn line(&mut self, points: &[V], nib: Nib) {
        let lines = points.windows(2).map(|p| (p[0], p[1], nib)).collect();
        self.0.push(Piece {
            lines,
            ..Piece::default()
        });
    }
    /// A flat shape on a wall, `h` out from it, its rim inked.
    pub fn card(&mut self, on: &Wall, points: &[P], h: f64, paint: Paint, nib: Nib) {
        self.edged(nib, |piece| piece.fan(&on.all(points, h), paint));
    }
    /// The same with its faces painted otherwise, and every line as it is.
    pub fn painted(&self, mut with: impl FnMut(Paint) -> Paint) -> Sheet {
        let mut all = self.clone();
        for (_, paint) in all.0.iter_mut().flat_map(|piece| &mut piece.faces) {
            *paint = with(*paint);
        }
        all
    }
    /// It as it is drawn before it is painted: paper between its lines. Each paint is a
    /// paper of its own, a degree of hue from the next, since two faces in one plane have a
    /// line between them only where their paints are not the same.
    pub fn bare(&self) -> Sheet {
        let mut seen: Vec<(char, i32, i32)> = Vec::new();
        self.painted(|Paint(key, hue, light)| {
            let paint = (key, hue, light);
            let place = seen.iter().position(|&one| one == paint).unwrap_or_else(|| {
                seen.push(paint);
                seen.len() - 1
            });
            Paint('R', (place % 13) as i32 - 6, 11)
        })
    }
    /// It with a first thin wash on it: each color nearly half way to white. `light` has
    /// how light the color of a key is, of a hundred.
    pub fn thin(&self, light: &HashMap<char, f64>) -> Sheet {
        self.painted(|Paint(key, hue, nudge)| {
            let is = light[&key] + f64::from(nudge);
            Paint(key, hue, nudge + ((94.0 - is).max(0.0) * 0.42).round() as i32)
        })
    }
    pub fn moved(&mut self, by: impl Fn(V) -> V) {
        for piece in &mut self.0 {
            for (points, _) in &mut piece.faces {
                *points = points.map(&by);
            }
            for (a, b, _) in &mut piece.lines {
                (*a, *b) = (by(*a), by(*b));
            }
        }
    }
}

/// A wall to draw on: where its foot's middle is, the way along it and out of it.
pub struct Wall(pub V, pub V, pub V);

impl Wall {
    pub fn at(&self, p: P, h: f64) -> V {
        add(
            add(self.0, mul(self.1, p[0])),
            add(mul(self.2, h), [0.0, 0.0, p[1]]),
        )
    }
    pub fn all(&self, points: &[P], h: f64) -> Vec<V> {
        points.iter().map(|&p| self.at(p, h)).collect()
    }
}

pub fn rect(a: f64, b: f64, c: f64, d: f64) -> [P; 4] {
    [[a, b], [c, b], [c, d], [a, d]]
}

/// A place in tenths of a unit, as the file has it.
pub type Key = [i64; 3];

pub fn key(p: V) -> Key {
    // A little off a half, which two ways to one place would round apart.
    p.map(|v| (v * 10.0 + 1e-4).round() as i64)
}

/// A mesh as it is filled.
#[derive(Default)]
pub struct Filled {
    ids: HashMap<Key, usize>,
    order: Vec<Key>,
    faces: String,
    lines: String,
    count: usize,
}

impl Filled {
    /// The corner at a place, named by letters: a, b and on to z, then ba.
    pub fn corner(&mut self, p: V) -> String {
        let key = key(p);
        let id = *self.ids.entry(key).or_insert_with(|| {
            self.order.push(key);
            self.order.len() - 1
        });
        name_of(id)
    }
}

pub fn name_of(id: usize) -> String {
    let letter = |k: usize| (b'a' + k as u8) as char;
    if id < 26 {
        letter(id).to_string()
    } else {
        [letter(id / 26), letter(id % 26)].iter().collect()
    }
}

/// Writes the sheet as meshes named `name_0` and on, or `name` for one alone,
/// each within the engine's 256 corners, two of them kept for a mesh of lines
/// alone, and 512 triangles.
pub fn write(name: &str, sheet: &Sheet, out: &mut String) {
    let mut all = vec![Filled::default()];
    for piece in &sheet.0 {
        let mut fresh: Vec<Key> = (piece.faces.iter().flat_map(|(p, _)| *p))
            .chain(piece.lines.iter().flat_map(|l| [l.0, l.1]))
            .map(key)
            .collect();
        fresh.sort_unstable();
        fresh.dedup();
        let last = all.last().expect("one at the least");
        let more = fresh
            .iter()
            .filter(|key| !last.ids.contains_key(*key))
            .count();
        if last.order.len() + more > 254 || last.count + piece.faces.len() > 512 {
            all.push(Filled::default());
        }
        let now = all.last_mut().expect("one at the least");
        let mut count = 0;
        for (points, Paint(paint, hue, light)) in &piece.faces {
            let [a, b, c] = points.map(|p| key(p).map(|v| v as f64 / 10.0));
            let side = |p: V, q: V| [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
            if long(cross(side(a, b), side(a, c))) < 0.02 {
                continue;
            }
            let [a, b, c] = points.map(|p| now.corner(p));
            let _ = write!(now.faces, "triangle {a} {b} {c} {paint}");
            if (*hue, *light) != (0, 0) {
                let _ = write!(now.faces, " nudge {hue} {light}");
            }
            now.faces.push('\n');
            count += 1;
        }
        now.count += count;
        match piece.ink {
            Some((what, nib)) if count > 0 => {
                let _ = writeln!(now.faces, "ink {what} {nib}");
            }
            None if count > 0 => now.faces.push_str("ink none\n"),
            _ => {}
        }
        for (a, b, nib) in &piece.lines {
            let (a, b) = (now.corner(*a), now.corner(*b));
            if a != b {
                let _ = writeln!(now.lines, "ink {a} {b} {nib}");
            }
        }
    }
    let many = all.len() > 1;
    for (k, mut mesh) in all.into_iter().enumerate() {
        let whole = if many {
            format!("{name}_{k}")
        } else {
            name.to_string()
        };
        let _ = writeln!(out, "\nsolid {whole}");
        if mesh.count == 0 {
            // A mesh has a triangle: one too small to see.
            let [x, y, z] = mesh.order[0].map(|v| v as f64 / 10.0);
            let _ = writeln!(mesh.faces, "triangle a none_a none_b I\nink none");
            let _ = writeln!(out, "corner none_a {x} {y} {}", z - 0.1);
            let _ = writeln!(out, "corner none_b {x} {} {z}", y - 0.1);
        }
        for (id, place) in mesh.order.iter().enumerate() {
            let [x, y, z] = place.map(|v| v as f64 / 10.0);
            let _ = writeln!(out, "corner {} {x} {y} {z}", name_of(id));
        }
        out.push_str(&mesh.faces);
        out.push_str(&mesh.lines);
    }
}
