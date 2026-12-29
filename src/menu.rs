//! The build menu at the foot of the page: a card a tool, each road drawn as wide as
//! it is beside the others. It is drawn from [`Tool::ALL`], so a tool added there has
//! its card.

use engine::buttons::{Align, LOOK, Letters, Look};
use engine::prelude::*;

use crate::build::{Build, Tool};
use crate::roads::RoadSize;
use crate::view::{KEYS, PAGE, WORDS, casing, fill};
use crate::{CANVAS, Tuning, World};

const CARD: Vec2 = vec2(78.0, 42.0);
const GAP: f32 = 4.0;
/// From the panel's rim to its cards.
const RIM: f32 = 5.0;
/// Where the panel ends: over the line of keys.
const FOOT: f32 = 344.0;

const PANEL: Color = Color::hex(0xe8_d5_a8);
const CARD_PAPER: Color = Color::hex(0xf7_ee_d6);
const MEADOW: Color = Color::hex(0xb4_c4_84);
const BLUE: Color = Color::hex(0x3f_4a_78);

/// The room before the card of curves, which is no tool and goes with those that are.
const APART: f32 = 8.0;

fn panel() -> Rect {
    let count = Tool::ALL.len() as f32 + 1.0;
    let wide = count * CARD.x + (count - 1.0) * GAP + APART + 2.0 * RIM;
    let high = CARD.y + 2.0 * RIM;
    Rect::new((CANVAS.0 as f32 - wide) / 2.0, FOOT - high, wide, high)
}

/// Where the card of `place` in [`Tool::ALL`] is.
pub fn card(place: usize) -> Rect {
    let panel = panel();
    let x = panel.x + RIM + place as f32 * (CARD.x + GAP);
    Rect::new(x, panel.y + RIM, CARD.x, CARD.y)
}

/// Where the card is that has roads drawn curved.
pub fn curve_card() -> Rect {
    let last = card(Tool::ALL.len());
    Rect::new(last.x + APART, last.y, last.w, last.h)
}

/// Whether a pixel is on that card.
pub fn on_curve(pixel: (i32, i32)) -> bool {
    curve_card().contains(middle(pixel))
}

fn middle((x, y): (i32, i32)) -> Vec2 {
    vec2(x as f32 + 0.5, y as f32 + 0.5)
}

/// Whether a pixel of the canvas is on the menu and not on the ground.
pub fn covers(pixel: (i32, i32)) -> bool {
    panel().contains(middle(pixel)) || pixel.1 >= FOOT as i32
}

/// The tool whose card a pixel is on.
pub fn at(pixel: (i32, i32)) -> Option<Tool> {
    (0..Tool::ALL.len())
        .find(|&place| card(place).contains(middle(pixel)))
        .map(|place| Tool::ALL[place])
}

/// The rim of `rect`, `wide` across and inside it.
fn rim(rect: Rect, wide: f32, color: Color, d: &mut DrawList) {
    let Rect { x, y, w, h } = rect;
    for side in [
        Rect::new(x, y, w, wide),
        Rect::new(x, y + h - wide, w, wide),
        Rect::new(x, y + wide, wide, h - 2.0 * wide),
        Rect::new(x + w - wide, y + wide, wide, h - 2.0 * wide),
    ] {
        d.rect(side, color).tag("menu", 0);
    }
}

fn inset(rect: Rect, by: f32) -> Rect {
    Rect::new(rect.x + by, rect.y + by, rect.w - 2.0 * by, rect.h - 2.0 * by)
}

/// The piece of green on a card, with its road.
fn picture(tool: Tool, on: Rect, tuning: &Tuning, d: &mut DrawList) {
    d.rect(on, MEADOW).tag("menu", 0);
    let middle = on.y + on.h / 2.0;
    match tool {
        Tool::Road(size) => {
            // To the scale of the widest, which leaves some green on either side.
            let widest = RoadSize::ALL
                .iter()
                .fold(1.0, |most: f32, &size| most.max(tuning.road(size).width));
            let wide = (on.h - 4.0) * tuning.road(size).width / widest;
            let strip = |wide: f32| Rect::new(on.x, middle - wide / 2.0, on.w, wide);
            d.rect(strip(wide), casing()).tag("menu", 0);
            d.rect(strip(wide - 2.0), fill(size)).tag("menu", 0);
        }
        Tool::TakeUp => {
            for way in [-1.0, 1.0] {
                let arm = vec2(7.0, 5.0 * way);
                let at = vec2(on.x + on.w / 2.0, middle);
                d.stroke(&[at - arm, at + arm], 2.6, KEYS).tag("menu", 0);
            }
        }
    }
}

pub fn draw(build: &Build, tuning: &Tuning, d: &mut DrawList) {
    let panel = panel();
    d.rect(panel, PANEL).tag("menu", 0);
    rim(panel, 1.0, WORDS, d);
    rim(inset(panel, 2.0), 1.0, BLUE, d);
    for (place, tool) in Tool::ALL.into_iter().enumerate() {
        let card = card(place);
        paper(card, build.tool == Some(tool), place as u32, d);
        picture(tool, picture_on(card), tuning, d);
        name(card, tool.title(), tool.act().1, d);
    }
    let card = curve_card();
    paper(card, build.curved, Tool::ALL.len() as u32, d);
    curve_picture(picture_on(card), d);
    name(card, "Curved", "{curved}", d);
}

/// The paper of a card and its rim, which is red when it is chosen.
fn paper(card: Rect, chosen: bool, id: u32, d: &mut DrawList) {
    d.rect(card, if chosen { Color::WHITE } else { CARD_PAPER })
        .tag("card", id);
    let (color, thick) = if chosen { (KEYS, 2.0) } else { (WORDS, 1.0) };
    rim(card, thick, color, d);
}

fn picture_on(card: Rect) -> Rect {
    Rect::new(card.x + 5.0, card.y + 5.0, card.w - 10.0, 18.0)
}

/// A road that bends, on its piece of green.
fn curve_picture(on: Rect, d: &mut DrawList) {
    d.rect(on, MEADOW).tag("menu", 0);
    let bow: Vec<Vec2> = (0..=16)
        .map(|k| {
            let x = k as f32 / 8.0 - 1.0;
            vec2(on.x + on.w * (0.5 + 0.34 * x), on.y + 4.5 + 9.0 * x * x)
        })
        .collect();
    for (wide, color) in [(7.0, casing()), (5.0, fill(RoadSize::Lane))] {
        d.stroke(&bow, wide, color).tag("menu", 0);
    }
}

/// The name on a card, and its key.
fn name(card: Rect, title: &str, key: &'static str, d: &mut DrawList) {
    let size = 10.0;
    let wide = words_width(title, size);
    d.words(vec2(card.x + (card.w - wide) / 2.0, card.y + 26.0), title, size, WORDS);
    let look = Look {
        align: Align::Left,
        color: KEYS,
        edge: CARD_PAPER,
        letters: Some(Letters {
            face: &engine::FIGTREE_BOLD,
            size: 11.0,
        }),
        ..LOOK
    };
    // On the picture, where a key of any name has room.
    d.button(vec2(card.x + 8.0, card.y + 9.0), key, &look)
        .tag("menu", 0);
}

/// A slip of paper with words on it, its foot at `at`.
pub fn slip(at: Vec2, words: &str, ink: Color, d: &mut DrawList) {
    let size = 11.0;
    let (wide, high) = (words_width(words, size) + 10.0, 15.0);
    let x = (at.x - wide / 2.0).clamp(2.0, CANVAS.0 as f32 - wide - 2.0);
    let y = (at.y - high).clamp(2.0, FOOT - high);
    let rect = Rect::new(x, y, wide, high);
    d.rect(rect, CARD_PAPER).tag("slip", 0);
    rim(rect, 1.0, ink, d);
    d.words(vec2(x + 5.0, y + 2.0), words, size, ink);
}

/// What the keys and the mouse do now: a key, and what it does.
pub fn hints(world: &World) -> Vec<(&'static str, &'static str)> {
    let build = &world.build;
    let mut hints = match (build.tool, &build.draft) {
        (Some(Tool::Road(_)), None) => vec![("drag", "draw a road"), ("right click", "put away")],
        (Some(Tool::Road(_)), Some(draft)) if draft.end.is_some() => {
            let lays = if draft.by_clicks { "lay it and go on" } else { "lay it" };
            vec![("move", "bend it"), ("click", lays), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(draft)) if draft.by_clicks && build.curved => {
            vec![("click", "set its end"), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(draft)) if draft.by_clicks => {
            vec![("click", "end it and go on"), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(_)) => vec![("let go", "end it"), ("right click", "stop")],
        (Some(Tool::TakeUp), _) => vec![("click", "remove a road"), ("right click", "put away")],
        (None, _) => vec![("arrows", "move")],
    };
    hints.push(("wheel", "zoom"));
    hints
}

/// The line along the foot of the page, in the letters of the menu over it.
pub fn draw_hints(world: &World, d: &mut DrawList) {
    let (size, foot) = (10.0, CANVAS.1 as f32);
    d.rect(Rect::new(0.0, foot - 12.0, CANVAS.0 as f32, 12.0), PAGE).tag("hud", 0);
    let mut at = vec2(6.0, foot - 11.0);
    for (key, does) in hints(world) {
        d.bold_words(at, key, size, KEYS);
        at.x += bold_width(key, size) + 4.0;
        d.words(at, does, size, WORDS);
        at.x += words_width(does, size) + 14.0;
    }
    // Last, with its keys last, so that keys of longer names run into nothing.
    d.words(at, "turn", size, WORDS);
    at.x += words_width("turn", size) + 4.0;
    let look = Look {
        align: Align::Left,
        color: KEYS,
        edge: PAGE,
        letters: Some(Letters {
            face: &engine::FIGTREE_BOLD,
            size,
        }),
        ..LOOK
    };
    d.button(at + vec2(0.0, 1.5), "{turn_left}  {turn_right}", &look)
        .tag("hud", 0);
}

/// The quill, its nib on the pointer.
pub fn cursor(at: Vec2, d: &mut DrawList) {
    let of = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| at + vec2(x, y)).collect()
    };
    let feather = [
        (1.0, -1.0),
        (3.0, -7.0),
        (6.0, -13.0),
        (12.0, -20.0),
        (18.0, -23.0),
        (17.0, -17.0),
        (13.0, -10.0),
        (7.0, -5.0),
    ];
    d.polygon(&of(&feather), Color::hex(0xfb_f5_e6)).tag("cursor", 0);
    d.stroke(&of(&feather), 1.0, WORDS).closed().tag("cursor", 0);
    d.stroke(&of(&[(0.0, 0.0), (6.0, -8.0), (15.0, -20.0)]), 1.0, WORDS)
        .tag("cursor", 0);
}
