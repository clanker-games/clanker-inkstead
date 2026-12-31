//! The menu Esc opens (the engine's A201), as the owner picked it on 2026-12-31: a
//! leaf of the book with the game's own painted border and two of its beasts, each
//! row begun with a letter in a box, and the purse on a slip beside it. The menu at
//! the foot of the page is `menu.rs`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use engine::assets::{Assets, Facet, Mesh, nudged};
use engine::prelude::*;

use crate::World;
use crate::shapes::PAINTED;
use crate::view::{PAGE, WORDS};

const RED: Color = Color::hex(0xc6_3a_24);
const BLUE: Color = Color::hex(0x2c_4c_9e);
const GOLD: Color = Color::hex(0xdf_a3_2c);
const LEAF: Color = Color::hex(0x56_87_50);
const OAK: Color = Color::hex(0x6c_4b_38);
const TILE: Color = Color::hex(0x9d_5d_49);
const PALE: Color = Color::hex(0xfa_f0_d9);
const LIT: Color = Color::hex(0xf7_dc_92);
const SHADE: Color = Color::rgba(0, 0, 0, 120);

/// The leaf, and the line its border goes along.
const SHEET: Rect = Rect::new(107.0, 7.0, 426.0, 346.0);
const FRAME: Rect = Rect::new(144.0, 43.0, 352.0, 277.0);
/// How large the border is painted, how long one of its bars is as it is painted, and
/// how many there are along the top and down a side.
const PAINT: f32 = 0.15;
const BAR: f32 = 400.0;
const ACROSS: usize = 6;
const DOWN: usize = 5;

/// Where words may be on the leaf, inside the border, and the places of the heading,
/// the line under it and what the menu says.
pub const INSIDE: Rect = Rect::new(158.0, 48.0, 324.0, 268.0);
const HEADING: Vec2 = vec2(320.0, 68.0);
const UNDER: Vec2 = vec2(320.0, 94.5);
const NOTE: Vec2 = vec2(320.0, 308.0);
/// The slip with the purse.
pub const PURSE: Rect = Rect::new(546.0, 30.0, 88.0, 88.0);

/// How large the hare and the cat are.
const HARE: f32 = 0.36;
pub const CAT: f32 = 0.35;

/// The height of a row that is as high as it gets, which its box and its words are
/// drawn for.
const HIGH: f32 = 36.0;

/// The page's colors, for the title screen and the controls, and where the rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0xf0_e3_c2,
    row: 0xe8_d5_a8,
    chosen: 0xf7_dc_92,
    edge: 0xdf_a3_2c,
    ink: 0x33_21_1a,
    dim: 0x6c_4b_38,
    warn: 0x9d_3a_2a,
    rows: Some(MenuRows { at: (171.0, 105.0), wide: 298.0, pitch: HIGH + 3.0, gap: 3.0, foot: 300.0 }),
};

/// What is painted at once: a color, and an outline of all that has it.
type Stroke = (Color, Vec<Vec2>);

/// The outlines of the triangles of one color, each piece of them one after another and
/// joined to the first by a line there and back, which is how a polygon has several.
/// Triangles meet at hard edges, and a polygon is smooth at the window's own size.
fn outline(mesh: &Mesh, facets: &[&Facet]) -> Vec<Vec2> {
    let at = |corner: usize| vec2(mesh.corners()[corner].x, mesh.corners()[corner].y);
    // An edge two triangles share goes both ways and is none of the outline's.
    let mut edges: BTreeMap<(usize, usize), i32> = BTreeMap::new();
    for facet in facets {
        let [a, b, c] = facet.corners;
        let (u, v) = (at(b) - at(a), at(c) - at(a));
        let round = if u.x * v.y - u.y * v.x > 0.0 { [a, b, c] } else { [a, c, b] };
        for (from, to) in [(round[0], round[1]), (round[1], round[2]), (round[2], round[0])] {
            match edges.get_mut(&(to, from)) {
                Some(back) if *back > 0 => *back -= 1,
                _ => *edges.entry((from, to)).or_default() += 1,
            }
        }
    }
    edges.retain(|_, count| *count > 0);
    let mut out: Vec<Vec2> = Vec::new();
    while let Some((&(first, _), _)) = edges.first_key_value() {
        let mut here = first;
        let begun = out.len();
        while let Some((&edge, _)) = edges.range((here, 0)..=(here, usize::MAX)).next() {
            if let Some(count) = edges.get_mut(&edge) {
                *count -= 1;
                if *count == 0 {
                    edges.remove(&edge);
                }
            }
            out.push(at(here));
            here = edge.1;
            if here == first {
                break;
            }
        }
        out.push(at(first));
        if begun > 0 {
            out.push(out[0]);
        }
    }
    out
}

/// Every piece of the page, as it is painted from the lowest up.
fn painted() -> &'static BTreeMap<&'static str, Vec<Stroke>> {
    static ALL: OnceLock<BTreeMap<&'static str, Vec<Stroke>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let Ok(assets) = Assets::of::<World>() else { return BTreeMap::new() };
        let mut all: BTreeMap<&'static str, Vec<Stroke>> = BTreeMap::new();
        for (name, meshes) in PAINTED {
            let strokes = all.entry(name).or_default();
            for mesh in meshes.iter().filter_map(|mesh| assets.mesh(mesh)) {
                let facets: Vec<&Facet> = mesh.triangles().iter().collect();
                let same = |a: &&Facet, b: &&Facet| (a.color, a.nudge) == (b.color, b.nudge);
                for one in facets.chunk_by(same) {
                    let color = one[0].nudge.map_or(one[0].color, |nudge| nudged(one[0].color, nudge));
                    strokes.push((color, outline(mesh, one)));
                }
            }
        }
        all
    })
}

/// A piece of the page, its own middle on `at`, turned by `turn` once it is mirrored.
fn piece(d: &mut DrawList, name: &'static str, at: Vec2, scale: f32, turn: f32, mirrored: bool) {
    let (sin, cos) = trig::sin_cos(turn);
    let side = if mirrored { -1.0 } else { 1.0 };
    for (color, points) in painted().get(name).into_iter().flatten() {
        let place = |&p: &Vec2| {
            let (x, y) = (p.x * side, p.y);
            at + vec2(x * cos - y * sin, x * sin + y * cos) * scale
        };
        d.polygon(&points.iter().map(place).collect::<Vec<_>>(), *color).tag(name, 0);
    }
}

/// The border, as it goes round the green. The outer side of a piece is its +y.
fn border(d: &mut DrawList) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let Rect { x, y, w, h } = FRAME;
    let sides = [
        (vec2(x, y), vec2(w, 0.0), ACROSS, PI, 0),
        (vec2(x, y + h), vec2(w, 0.0), ACROSS, 0.0, 1),
        (vec2(x, y), vec2(0.0, h), DOWN, FRAC_PI_2, 2),
        (vec2(x + w, y), vec2(0.0, h), DOWN, -FRAC_PI_2, 0),
    ];
    for (corner, along, count, turn, first) in sides {
        let step = along / count as f32;
        for k in 0..count {
            let at = corner + step * (k as f32 + 0.5);
            piece(d, "bar", at, step.length() / BAR, turn, false);
            let vine = ["vine_0", "vine_1", "vine_2"][(k + first) % 3];
            piece(d, vine, at, PAINT * 0.86, turn, k % 2 == 0);
        }
    }
    let corners = [vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)];
    for (k, at) in corners.into_iter().enumerate() {
        piece(d, "corner", at, PAINT * 0.95, k as f32 * FRAC_PI_2, false);
    }
}

/// The largest size up to `size` at which `words` are no wider than `room`.
fn fitted(words: &str, size: f32, room: f32) -> f32 {
    size * (room / bold_width(words, size).max(1.0)).min(1.0)
}

/// Bold words about their middle, no wider than `room`.
fn centered(d: &mut DrawList, middle: Vec2, words: &str, size: f32, room: f32, color: Color) {
    let size = fitted(words, size, room);
    let corner = middle - vec2(bold_width(words, size), size) / 2.0;
    d.bold_words(corner, words, size, color);
}

/// The heading and the line under it: the town, and what it is by now, while the game
/// is paused, and otherwise what the menu is called over the town.
pub fn heading(world: &World, title: &str) -> [String; 2] {
    let families = world.town.count().families;
    let rank = world.town.rank.name().to_lowercase();
    let word = if families == 1 { "family" } else { "families" };
    let town = format!("a {rank} of {families} {word}");
    match title {
        "Paused" => [world.name.clone(), format!("{town}, paused")],
        _ => [title.to_string(), format!("{}, {town}", world.name)],
    }
}

/// The gold there is and what comes in in a minute, in a town where things cost gold.
pub fn purse(world: &World) -> Option<[String; 2]> {
    let purse = &world.town.purse;
    world.tuning.money.then(|| [purse.gold.to_string(), format!("+{}", purse.rate / 100)])
}

/// A row: its first letter painted in a box, the rest of its words, and what it is at.
fn row(d: &mut DrawList, place: usize, row: &MenuRow) {
    let [x, y, w, h] = row.at;
    let k = h / HIGH;
    if row.chosen {
        d.round_rect(Rect::new(x, y, w, h), 3.0 * k, GOLD);
        d.round_rect(Rect::new(x + 1.5, y + 1.5, w - 3.0, h - 3.0), 2.5 * k, LIT);
    }
    let own = [TILE, BLUE, RED, LEAF, OAK][place % 5];
    let (paint, line) = if row.chosen { (BLUE, GOLD) } else { (own, PAGE) };
    let (left, top) = (x + 4.0, y + 3.0 * k);
    let side = 29.0 * k;
    for (inset, color) in [(0.0, WORDS), (1.0, paint), (3.0, line), (4.0, paint)] {
        let by = inset * k;
        let within = Rect::new(left + by, top + by, side - 2.0 * by, side - 2.0 * by);
        // Not a `rect`, which would lie on whole pixels and leave a line uneven.
        d.round_rect(within, 0.0, color);
    }
    for (dot_x, dot_y) in [(6.5, 6.5), (22.5, 6.5), (6.5, 22.5), (22.5, 22.5)] {
        d.ellipse(vec2(left + dot_x * k, top + dot_y * k), 1.3 * k, 1.3 * k, PALE);
    }
    let mut letters = row.words.chars();
    let first = letters.next().map(String::from).unwrap_or_default();
    let size = 25.0 * k;
    let middle = left + (side - bold_width(&first, size)) / 2.0;
    d.bold_words(vec2(middle, top + (side - size) / 2.0), &first, size, PALE);

    let ink = if row.chosen { RED } else { WORDS };
    let from = left + 32.0 * k;
    let mut room = x + w - 8.0 - from;
    if let Some(value) = &row.value {
        let value = format!("< {value} >");
        let size = 21.0 * k;
        let long = bold_width(&value, size);
        d.bold_words(vec2(x + w - 8.0 - long, y + (h - size) / 2.0), &value, size, ink);
        room -= long + 6.0;
    }
    let rest = letters.as_str();
    let size = fitted(rest, 27.0 * k, room);
    d.bold_words(vec2(from, y + (h - size) / 2.0), rest, size, ink);
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    let Rect { x, y, w, h } = SHEET;
    let shade = [
        vec2(x + 5.0, y + 7.0),
        vec2(x + w + 6.0, y + 5.0),
        vec2(x + w + 5.0, y + h + 5.0),
        vec2(x + 6.0, y + h + 6.0),
    ];
    d.polygon(&shade, SHADE).tag("shade", 0);
    d.round_rect(SHEET, 0.0, WORDS);
    d.round_rect(Rect::new(x + 1.0, y + 1.0, w - 2.0, h - 2.0), 0.0, PAGE);
    border(d);
    let [heading, under] = heading(world, &menu.title);
    centered(d, HEADING, &heading, 31.0, INSIDE.w - 24.0, WORDS);
    centered(d, UNDER, &under, 13.0, INSIDE.w - 24.0, RED);
    for (place, of) in menu.rows.iter().enumerate() {
        row(d, place, of);
    }
    if let Some((note, warns)) = &menu.note {
        centered(d, NOTE, note, 13.0, INSIDE.w - 60.0, if *warns { RED } else { WORDS });
    }
    // They sit over the corners of the leaf, clear of the words.
    piece(d, "beast_hare", vec2(575.0, 347.0), HARE, 0.0, true);
    piece(d, "beast_cat", vec2(61.0, 348.0), CAT, 0.0, false);
    if let Some([gold, rate]) = purse(world) {
        d.round_rect(PURSE, 5.0, WORDS);
        d.round_rect(Rect::new(PURSE.x + 1.0, PURSE.y + 1.0, PURSE.w - 2.0, PURSE.h - 2.0), 4.5, PALE);
        let lines = [
            ("Gold", 13.5, 15.0, RED),
            (&gold, 33.5, 23.0, WORDS),
            ("a minute", 54.5, 13.0, RED),
            (&rate, 72.0, 20.0, WORDS),
        ];
        for (words, down, size, color) in lines {
            centered(d, vec2(PURSE.center().x, PURSE.y + down), words, size, PURSE.w - 10.0, color);
        }
    }
}
