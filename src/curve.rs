//! The line a road goes along: a bow with one bend, or straight, and its many short
//! straight steps, which is what everything is measured on.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ground::{Slab, crossing, nearest};

/// How far its line turns in one step at the most, in radians, how far a step can be
/// from the curve, and the most steps there are.
const STEP: f32 = 0.09;
const ERROR: f32 = 0.4;
const STEPS: f32 = 70.0;
/// How far the bend of a line can be from its middle, for the line to be straight.
const FLAT: f32 = 0.5;

/// From one place to another, drawn toward `bend` on the way: it sets out from each end
/// toward the bend, and never comes to it. A straight one has it in the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    pub from: Vec2,
    pub bend: Vec2,
    pub to: Vec2,
}

impl Curve {
    pub fn straight(from: Vec2, to: Vec2) -> Curve {
        Curve {
            from,
            bend: (from + to) * 0.5,
            to,
        }
    }

    pub fn is_straight(&self) -> bool {
        self.bend.distance((self.from + self.to) * 0.5) < FLAT
    }

    pub fn reversed(self) -> Curve {
        Curve {
            from: self.to,
            bend: self.bend,
            to: self.from,
        }
    }

    /// The way it sets out from its beginning.
    pub fn way(&self) -> Vec2 {
        let toward = if self.is_straight() { self.to } else { self.bend };
        (toward - self.from).normalized()
    }

    /// Its line, in steps that each have the same share of it.
    pub fn line(&self) -> Line {
        if self.is_straight() {
            return Line(vec![self.from, self.to]);
        }
        let turn = turned((self.bend - self.from).angle(), (self.to - self.bend).angle());
        // A step of `t` is off the curve by this much of its square, wherever it is.
        let bow = (self.from + self.to - self.bend * 2.0).length() / 4.0;
        let count = (turn / STEP).max((bow / ERROR).sqrt()).ceil().clamp(2.0, STEPS) as usize;
        let place = |k: usize| {
            let t = k as f32 / count as f32;
            let (a, b) = (toward(self.from, self.bend, t), toward(self.bend, self.to, t));
            toward(a, b, t)
        };
        // Its ends are its ends to the bit, since roads that meet hold the same place.
        let between = (1..count).map(place);
        Line([self.from].into_iter().chain(between).chain([self.to]).collect())
    }

    /// The least radius it turns by, and no end of it for a straight one.
    pub fn tightest(&self) -> f32 {
        if self.is_straight() {
            return f32::INFINITY;
        }
        let (u, v) = (self.bend - self.from, self.to - self.bend);
        let slowest = nearest(u, v, Vec2::ZERO).length();
        // It stops there, and comes back over itself.
        if slowest < 1.0 {
            return 0.0;
        }
        2.0 * slowest * slowest * slowest / (u.x * v.y - u.y * v.x).abs()
    }

    /// The two parts of it, cut `far` along its line, at `at`.
    pub fn split(&self, far: f32, at: Vec2) -> [Curve; 2] {
        if self.is_straight() {
            return [Curve::straight(self.from, at), Curve::straight(at, self.to)];
        }
        let line = self.line();
        let (step, part) = line.step_at(far);
        let t = (step as f32 + part) / (line.0.len() - 1) as f32;
        [
            Curve {
                from: self.from,
                bend: toward(self.from, self.bend, t),
                to: at,
            },
            Curve {
                from: at,
                bend: toward(self.bend, self.to, t),
                to: self.to,
            },
        ]
    }

    /// The one curve that this and `next`, which begins where this ends, are the parts
    /// of, if they are.
    pub fn joined(&self, next: &Curve) -> Option<Curve> {
        let at = self.to;
        let one = if self.is_straight() && next.is_straight() {
            Curve::straight(self.from, next.to)
        } else {
            let share = at.distance(self.bend) / self.bend.distance(next.bend).max(0.001);
            if !(0.01..=0.99).contains(&share) {
                return None;
            }
            // Where each part has the bend of the whole. The longer part knows it better.
            let first = self.from + (self.bend - self.from) * (1.0 / share);
            let last = next.to + (next.bend - next.to) * (1.0 / (1.0 - share));
            Curve {
                from: self.from,
                bend: toward(last, first, share),
                to: next.to,
            }
        };
        // The one through where they meet, for parts too short to show how they bend.
        let (a, b) = (self.line().length(), next.line().length());
        let t = a / (a + b);
        let rest = 1.0 - t;
        let through = Curve {
            bend: (at - self.from * (rest * rest) - next.to * (t * t)) * (0.5 / (t * rest)),
            ..one
        };
        let goes_on = self.reversed().way().dot(next.way()) < -0.99;
        let holds_both = |one: &Curve| {
            let line = one.line();
            let far = if one.is_straight() { FLAT } else { 1.5 };
            [self, next].iter().all(|part| part.line().0.iter().all(|&place| line.off(place) < far))
        };
        [one, through].into_iter().find(|one| goes_on && holds_both(one))
    }
}

/// `part` of the way from `a` to `b`.
fn toward(a: Vec2, b: Vec2, part: f32) -> Vec2 {
    a + (b - a) * part
}

/// How far two angles are from each other.
fn turned(a: f32, b: f32) -> f32 {
    let turn = b - a;
    let whole = std::f32::consts::TAU;
    (turn - whole * (turn / whole).round()).abs()
}

/// Straight steps from place to place, two places at the least. A place on it is told
/// by how far along it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line(pub Vec<Vec2>);

impl Line {
    pub fn from(&self) -> Vec2 {
        self.0[0]
    }

    pub fn to(&self) -> Vec2 {
        self.0[self.0.len() - 1]
    }

    pub fn steps(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.0.windows(2).map(|pair| (pair[0], pair[1]))
    }

    pub fn length(&self) -> f32 {
        self.steps().map(|(a, b)| a.distance(b)).sum()
    }

    /// The step that a place `far` along is in, and the share of that step before it.
    fn step_at(&self, far: f32) -> (usize, f32) {
        let mut left = far.max(0.0);
        let last = self.0.len() - 2;
        for (k, (a, b)) in self.steps().enumerate() {
            let long = a.distance(b);
            if left <= long || k == last {
                return (k, if long > 0.0 { (left / long).min(1.0) } else { 0.0 });
            }
            left -= long;
        }
        (last, 1.0)
    }

    /// The place `far` along it, and the way it goes there.
    pub fn at(&self, far: f32) -> (Vec2, Vec2) {
        let (step, part) = self.step_at(far);
        let (a, b) = (self.0[step], self.0[step + 1]);
        (toward(a, b, part), (b - a).normalized())
    }

    /// The place on it nearest `place`, and how far along that is.
    pub fn nearest(&self, place: Vec2) -> (Vec2, f32) {
        let (mut best, mut least, mut before) = ((self.from(), 0.0), f32::INFINITY, 0.0);
        for (a, b) in self.steps() {
            let on = nearest(a, b, place);
            let far = on.distance(place);
            if far < least {
                (best, least) = ((on, before + a.distance(on)), far);
            }
            before += a.distance(b);
        }
        best
    }

    /// The box round it.
    pub fn bounds(&self) -> Rect {
        let (mut low, mut high) = (self.from(), self.from());
        for place in &self.0 {
            low = vec2(low.x.min(place.x), low.y.min(place.y));
            high = vec2(high.x.max(place.x), high.y.max(place.y));
        }
        Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
    }

    /// How far `place` is from it.
    pub fn off(&self, place: Vec2) -> f32 {
        self.nearest(place).0.distance(place)
    }

    /// Where the two cross: each place, and how far along each line it is.
    pub fn crossings(&self, other: &Line) -> Vec<(Vec2, f32, f32)> {
        let mut found: Vec<(Vec2, f32, f32)> = Vec::new();
        let mut before = 0.0;
        for (a, b) in self.steps() {
            let mut other_before = 0.0;
            for (c, d) in other.steps() {
                if let Some(at) = crossing(a, b, c, d) {
                    // One at the end of a step is in the next step too.
                    if found.iter().all(|cross| cross.0.distance(at) > 1.0) {
                        found.push((at, before + a.distance(at), other_before + c.distance(at)));
                    }
                }
                other_before += c.distance(d);
            }
            before += a.distance(b);
        }
        found
    }

    /// How far the two are from each other at their nearest.
    pub fn apart(&self, other: &Line) -> f32 {
        let mut least = f32::INFINITY;
        for (a, b) in self.steps() {
            for (c, d) in other.steps() {
                least = least.min(crate::ground::apart(a, b, c, d));
            }
        }
        least
    }

    /// The ground a strip `wide` along it covers, which goes on by `past` at its two
    /// ends.
    pub fn slabs(&self, wide: f32, past: [f32; 2]) -> Vec<Slab> {
        let mut slabs: Vec<Slab> = self.steps().map(|(a, b)| Slab::between(a, b, wide)).collect();
        if let Some(first) = slabs.first_mut() {
            *first = first.longer(past[0], 0.0);
        }
        if let Some(last) = slabs.last_mut() {
            *last = last.longer(0.0, past[1]);
        }
        slabs
    }

    /// This and `next`, which begins where this ends. The place where they meet is left
    /// out where the line does not turn, so that a cut does not show.
    pub fn and(mut self, next: Line) -> Line {
        let (at, before, after) = (self.to(), self.0[self.0.len() - 2], next.0[1]);
        if nearest(before, after, at).distance(at) < 0.05 {
            self.0.pop();
        }
        self.0.extend(next.0.into_iter().skip(1));
        self
    }

    pub fn reversed(mut self) -> Line {
        self.0.reverse();
        self
    }
}
