//! Shapes on the ground and how they meet: the arithmetic that roads and plots are
//! laid out by. It knows nothing of either.

use engine::prelude::*;

/// A rectangle on the ground, turned any way: a stretch of road, or a house's foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    pub at: Vec2,
    /// The way of its length, of length 1.
    pub along: Vec2,
    /// Half its length, then half its width.
    pub half: Vec2,
}

impl Slab {
    /// The slab from one place to another, `wide` across.
    pub fn between(from: Vec2, to: Vec2, wide: f32) -> Slab {
        Slab {
            at: (from + to) * 0.5,
            along: (to - from).normalized(),
            half: vec2(from.distance(to) / 2.0, wide / 2.0),
        }
    }

    /// The slab with `by` more on every side, or less.
    pub fn grown(self, by: f32) -> Slab {
        Slab {
            half: vec2((self.half.x + by).max(0.0), (self.half.y + by).max(0.0)),
            ..self
        }
    }

    /// The slab with more of its length at its low end, and at its high one.
    pub fn longer(self, low: f32, high: f32) -> Slab {
        Slab {
            at: self.at + self.along * ((high - low) / 2.0),
            half: vec2((self.half.x + (low + high) / 2.0).max(0.0), self.half.y),
            ..self
        }
    }

    pub fn corners(&self) -> [Vec2; 4] {
        let (x, y) = (self.along * self.half.x, self.along.perpendicular() * self.half.y);
        [self.at + x + y, self.at + x - y, self.at - x - y, self.at - x + y]
    }

    pub fn holds(&self, place: Vec2) -> bool {
        let to = place - self.at;
        to.dot(self.along).abs() <= self.half.x
            && to.dot(self.along.perpendicular()).abs() <= self.half.y
    }

    /// Whether the two can share any ground, by how far off each other they are.
    pub fn near(&self, other: &Slab) -> bool {
        self.at.distance(other.at) < self.half.length() + other.half.length()
    }

    /// Whether the two share any ground. Two that only touch do not.
    pub fn overlaps(&self, other: &Slab) -> bool {
        let to = other.at - self.at;
        let axes = [
            self.along,
            self.along.perpendicular(),
            other.along,
            other.along.perpendicular(),
        ];
        axes.iter().all(|&axis| to.dot(axis).abs() < self.reach(axis) + other.reach(axis))
    }

    /// How far it goes from its middle along `axis`.
    fn reach(&self, axis: Vec2) -> f32 {
        self.half.x * self.along.dot(axis).abs()
            + self.half.y * self.along.perpendicular().dot(axis).abs()
    }
}

/// A box with `by` more on every side.
pub fn grown(rect: Rect, by: f32) -> Rect {
    Rect::new(rect.x - by, rect.y - by, rect.w + 2.0 * by, rect.h + 2.0 * by)
}

/// The place nearest `place` on the line from `from` to `to`.
pub fn nearest(from: Vec2, to: Vec2, place: Vec2) -> Vec2 {
    let way = to - from;
    let long = way.dot(way);
    if long == 0.0 {
        return from;
    }
    let part = ((place - from).dot(way) / long).clamp(0.0, 1.0);
    // Its ends are its ends to the bit, since roads that meet hold the same place.
    if part == 0.0 {
        from
    } else if part == 1.0 {
        to
    } else {
        from + way * part
    }
}

/// Where the line from `a` to `b` crosses the one from `c` to `d`, if it does. Two
/// within a twentieth of a degree of one way never do: where such lines cross is
/// rounding, and two pieces of one straight road are such lines.
pub fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<Vec2> {
    let cross = |u: Vec2, v: Vec2| u.x * v.y - u.y * v.x;
    let (u, v) = (b - a, d - c);
    let turn = cross(u, v);
    if turn.abs() <= 0.001 * u.length() * v.length() {
        return None;
    }
    let (s, t) = (cross(c - a, v) / turn, cross(c - a, u) / turn);
    ((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)).then(|| a + u * s)
}

/// How far the two lines are from each other at their nearest.
pub fn apart(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    if crossing(a, b, c, d).is_some() {
        return 0.0;
    }
    let ends = [(c, d, a), (c, d, b), (a, b, c), (a, b, d)];
    ends.iter().fold(f32::INFINITY, |least, &(from, to, place)| {
        least.min(place.distance(nearest(from, to, place)))
    })
}

/// How far the green goes from its middle: its rim is between a box and a ring, and a
/// place is on it when this is the more.
pub fn from_middle(place: Vec2) -> f32 {
    let (x, y) = (place.x * place.x, place.y * place.y);
    (x * x + y * y).sqrt().sqrt()
}
